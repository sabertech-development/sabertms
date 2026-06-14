use crate::browser_time::browser_utc_now_rfc3339;
use chrono::{DateTime, Duration, Utc};
use chrono_tz::Tz;
use gloo_net::http::Request;
use gloo_timers::callback::Timeout;
use leptos::*;
use leptos_router::{use_navigate, use_params_map, use_query_map};
use serde::{Deserialize, Serialize};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

const LOADS_DATA_ROUTE: &str = "/api/loadboard/loads";
const LOAD_DETAIL_BROWSER_ROUTE: &str = "/loads/:id";
const LOAD_DETAIL_DATA_ROUTE_TEMPLATE: &str = "/api/loadboard/loads/:id";
const LOADS_EXPORT_ROUTE: &str = "/api/loadboard/loads/export";
const LOADS_SESSION_ROUTE: &str = "/api/auth/session";
const LOADS_PREFERENCES_ROUTE: &str = "/api/loadboard/loads/preferences";
const NEW_LOAD_CUSTOMERS_ROUTE: &str = "/api/customers";
const NEW_LOAD_LOCATIONS_ROUTE: &str = "/api/locations";
const NEW_LOAD_PLACE_AUTOCOMPLETE_ROUTE: &str = "/api/places/autocomplete";
const NEW_LOAD_CARRIERS_ROUTE: &str = "/api/carriers";
const NEW_LOAD_REQUIREMENTS_ROUTE: &str = "/api/loadboard/loads/requirements";
const LOADS_CONTRACT_VERSION: &str = "loads.v1";
const NEW_LOAD_BROWSER_ROUTE: &str = "/loads/new";
const NEW_LOAD_CREATE_ROUTE: &str = LOADS_DATA_ROUTE;
const NEW_LOAD_IMPORT_VALIDATE_ROUTE: &str = "/api/loadboard/loads/import/validate";
const NEW_LOAD_FINAL_CREATE_CONTRACT: &str = "POST /api/loadboard/loads";
const NEW_LOAD_IMPORT_VALIDATE_CONTRACT: &str = "POST /api/loadboard/loads/import/validate";
const NEW_LOAD_TEMPLATE_LIST_ROUTE: &str = "/api/loadboard/loads/templates";
const NEW_LOAD_TEMPLATE_LIST_CONTRACT: &str = "GET /api/loadboard/loads/templates";
const NEW_LOAD_TEMPLATE_CREATE_CONTRACT: &str =
    "POST /api/loadboard/loads/templates/:template_id/create-load";
const NEW_LOAD_TENDER_LIST_ROUTE: &str = "/api/loadboard/loads/tenders";
const NEW_LOAD_TENDER_LIST_CONTRACT: &str = "GET /api/loadboard/loads/tenders";
const NEW_LOAD_TENDER_ACCEPT_CONTRACT: &str = "POST /api/loadboard/loads/tenders/:tender_id/accept";
const NEW_LOAD_TENDER_REJECT_CONTRACT: &str = "POST /api/loadboard/loads/tenders/:tender_id/reject";
const NEW_LOAD_REQUIREMENTS_CONTRACT: &str = "GET /api/loadboard/loads/requirements";
const NEW_LOAD_DOCUMENTS_READ_CONTRACT: &str = "GET /api/loadboard/loads/:id/documents";
const NEW_LOAD_DOCUMENTS_ATTACH_CONTRACT: &str = "POST /api/loadboard/loads/:id/documents";
const NEW_LOAD_DOCUMENTS_PATCH_CONTRACT: &str =
    "PATCH /api/loadboard/loads/:id/documents/:document_id";
const NEW_LOAD_DOCUMENTS_DELETE_CONTRACT: &str =
    "DELETE /api/loadboard/loads/:id/documents/:document_id";
const NEW_LOAD_CSRF_HEADER: &str = "x-sabertms-csrf: loads.v1";
const NEW_LOAD_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const NEW_LOAD_WORKSPACE_CLASSES: &[&str] = &["new-load-workspace", "new-load-workspace-scroll"];
const NEW_LOAD_OBSERVABILITY_EVENTS: &[&str] = &[
    "new_load.open",
    "new_load.validation",
    "new_load.create_attempt",
    "new_load.create_success",
    "new_load.create_failure",
    "new_load.discard",
    "new_load.recover_draft",
];
#[allow(dead_code)]
const LOAD_CUSTOMER_TENDERS_ROUTE: &str = "/api/loadboard/loads/tenders";
#[allow(dead_code)]
const LOAD_CUSTOMER_TENDER_ACCEPT_ROUTE: &str = "/api/loadboard/loads/tenders/:tender_id/accept";
#[allow(dead_code)]
const LOAD_CUSTOMER_TENDER_REJECT_ROUTE: &str = "/api/loadboard/loads/tenders/:tender_id/reject";
#[allow(dead_code)]
const LOAD_RATE_CONFIRMATION_ROUTE: &str = "/api/loadboard/loads/:id/rate-confirmation";
#[allow(dead_code)]
const LOAD_RATE_CONFIRMATION_SEND_ROUTE: &str = "/api/loadboard/loads/:id/rate-confirmation/send";
#[allow(dead_code)]
const LOAD_RATE_CONFIRMATION_ACCEPTANCE_ROUTE: &str =
    "/api/loadboard/loads/:id/rate-confirmation/acceptance";
#[allow(dead_code)]
const LOAD_ACCESSORIALS_ROUTE: &str = "/api/loadboard/loads/:id/accessorials";
#[allow(dead_code)]
const LOAD_ACCESSORIAL_STATUS_ROUTE: &str = "/api/loadboard/loads/:id/accessorials/:accessorial_id";
#[allow(dead_code)]
const LOAD_EXCEPTIONS_ROUTE: &str = "/api/loadboard/loads/:id/exceptions";
#[allow(dead_code)]
const LOAD_EXCEPTION_RESOLVE_ROUTE: &str =
    "/api/loadboard/loads/:id/exceptions/:exception_id/resolve";
#[allow(dead_code)]
const LOAD_EXCEPTION_ESCALATE_ROUTE: &str =
    "/api/loadboard/loads/:id/exceptions/:exception_id/escalate";
#[allow(dead_code)]
const LOAD_APPOINTMENTS_ROUTE: &str = "/api/loadboard/loads/:id/appointments";
#[allow(dead_code)]
const LOAD_APPOINTMENT_CONFIRM_ROUTE: &str =
    "/api/loadboard/loads/:id/appointments/:appointment_id/confirm";
#[cfg(test)]
const LOADS_PERMISSION_TOKENS: &[&str] = &[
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
];
const LOADS_INSPECTOR_WIDTH_DEFAULT: u16 = 380;
const LOADS_INSPECTOR_WIDTH_MIN: u16 = 320;
const LOADS_INSPECTOR_WIDTH_MAX: u16 = 520;
const LOADS_INSPECTOR_WIDTH_OPTIONS: &[(u16, &str)] =
    &[(320, "Narrow"), (380, "Standard"), (460, "Wide")];
const LOADS_TABLE_CLASSES: &[&str] = &["loads-table-scroll", "dense-loads-table"];
const LOADS_VIRTUAL_MIN_ROWS: usize = 60;
const LOADS_VIRTUAL_VIEWPORT_ROWS: usize = 28;
const LOADS_VIRTUAL_OVERSCAN_ROWS: usize = 8;
const LOADS_STATUS_FILTERS: &[(&str, &str)] = &[
    ("", "Status"),
    ("quote", "Quote"),
    ("intake", "Intake"),
    ("entered", "Entered"),
    ("covered", "Covered"),
    ("dispatched", "Dispatched"),
    ("in-transit", "In Transit"),
    ("delivered", "Delivered"),
    ("billed", "Billed"),
    ("cancelled", "Cancelled"),
];
const LOADS_DATE_RANGE_FILTERS: &[(&str, &str)] = &[
    ("", "Dates"),
    ("today", "Today"),
    ("tomorrow", "Tomorrow"),
    ("this_week", "This Week"),
    ("next_week", "Next Week"),
    ("custom", "Custom"),
];
const LOADS_LIMIT_OPTIONS: &[(&str, &str)] = &[("25", "25"), ("50", "50"), ("100", "100")];
const LOADS_SORT_OPTIONS: &[(&str, &str)] = &[
    ("updated_desc", "Updated"),
    ("updated_asc", "Updated Asc"),
    ("load_asc", "Load Asc"),
    ("load_desc", "Load Desc"),
    ("status_asc", "Status Asc"),
    ("status_desc", "Status Desc"),
    ("customer_asc", "Customer Asc"),
    ("customer_desc", "Customer Desc"),
    ("pickup_asc", "Pickup Asc"),
    ("pickup_desc", "Pickup Desc"),
    ("delivery_asc", "Delivery Asc"),
    ("delivery_desc", "Delivery Desc"),
    ("carrier_asc", "Carrier Asc"),
    ("carrier_desc", "Carrier Desc"),
    ("rate_asc", "Rate Asc"),
    ("rate_desc", "Rate Desc"),
    ("margin_asc", "Margin Asc"),
    ("margin_desc", "Margin Desc"),
    ("owner_asc", "Owner Asc"),
    ("owner_desc", "Owner Desc"),
    ("stloads_asc", "Board Asc"),
    ("stloads_desc", "Board Desc"),
];
const LOAD_TIMELINE_FILTERS: &[(&str, &str)] = &[
    ("all", "All"),
    ("status", "Status"),
    ("assignment", "Assign"),
    ("document", "Docs"),
    ("tracking", "Track"),
    ("accounting", "Acct"),
    ("stloads", "STLoads"),
    ("user_action", "Action"),
];
const LOADS_COMMAND_CONTROLS: &[LoadCommandControl] = &[
    LoadCommandControl { id: "q" },
    LoadCommandControl { id: "status" },
    LoadCommandControl { id: "date_range" },
    LoadCommandControl { id: "customer" },
    LoadCommandControl { id: "carrier" },
    LoadCommandControl { id: "refresh" },
    LoadCommandControl { id: "export" },
    LoadCommandControl { id: "new_load" },
];
const LOADS_FRONTEND_CONTRACT_AREAS: &[&str] = &[
    "table_columns",
    "filters",
    "sorting",
    "selection",
    "inspector_sections",
    "empty_states",
    "loading_states",
    "error_states",
    "permissions",
    "responsive_classes",
];

const LOAD_COLUMNS: &[LoadColumn] = &[
    LoadColumn {
        id: "load",
        label: "Load",
        permission: None,
        required: true,
    },
    LoadColumn {
        id: "status",
        label: "Status",
        permission: None,
        required: true,
    },
    LoadColumn {
        id: "lifecycle",
        label: "Lifecycle",
        permission: None,
        required: true,
    },
    LoadColumn {
        id: "customer",
        label: "Customer",
        permission: None,
        required: false,
    },
    LoadColumn {
        id: "origin",
        label: "Origin",
        permission: None,
        required: false,
    },
    LoadColumn {
        id: "destination",
        label: "Destination",
        permission: None,
        required: false,
    },
    LoadColumn {
        id: "pickup",
        label: "Pickup",
        permission: None,
        required: false,
    },
    LoadColumn {
        id: "delivery",
        label: "Delivery",
        permission: None,
        required: false,
    },
    LoadColumn {
        id: "carrier",
        label: "Carrier",
        permission: None,
        required: false,
    },
    LoadColumn {
        id: "equipment",
        label: "Equip",
        permission: None,
        required: false,
    },
    LoadColumn {
        id: "driver",
        label: "Driver",
        permission: None,
        required: false,
    },
    LoadColumn {
        id: "references",
        label: "Refs",
        permission: None,
        required: false,
    },
    LoadColumn {
        id: "rate",
        label: "Rate",
        permission: Some("search.accounting"),
        required: false,
    },
    LoadColumn {
        id: "margin",
        label: "Margin",
        permission: Some("search.accounting"),
        required: false,
    },
    LoadColumn {
        id: "documents",
        label: "Docs",
        permission: None,
        required: false,
    },
    LoadColumn {
        id: "tracking",
        label: "Track",
        permission: None,
        required: false,
    },
    LoadColumn {
        id: "stloads",
        label: "Board",
        permission: None,
        required: false,
    },
    LoadColumn {
        id: "updated",
        label: "Updated",
        permission: None,
        required: false,
    },
    LoadColumn {
        id: "owner",
        label: "Owner",
        permission: None,
        required: false,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LoadColumn {
    id: &'static str,
    label: &'static str,
    permission: Option<&'static str>,
    required: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadColumnState {
    visible_columns: Vec<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LoadCommandControl {
    id: &'static str,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct LoadCommandFilters {
    query: String,
    status: String,
    date_range: String,
    customer: String,
    carrier: String,
    reference: String,
    sort: String,
    limit: String,
    cursor: String,
    selected_id: String,
    inspector: String,
    owner: String,
    origin: String,
    destination: String,
    pickup_from: String,
    pickup_to: String,
    delivery_from: String,
    delivery_to: String,
    document_state: String,
    tracking_state: String,
    accounting_state: String,
    stloads_state: String,
}

#[derive(Clone, Debug, Deserialize)]
struct LoadsListResponse {
    #[serde(default = "default_loads_contract_version")]
    contract_version: String,
    #[serde(default)]
    contract: Option<LoadsContractMeta>,
    loads: Vec<LoadRecord>,
    #[serde(default)]
    next_cursor: Option<usize>,
    #[serde(default)]
    limit: usize,
    #[serde(default)]
    cursor: usize,
    #[serde(default)]
    section_errors: Vec<LoadSectionError>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct LoadsContractMeta {
    #[serde(default)]
    read_models: Vec<String>,
    #[serde(default)]
    mutation_models: Vec<String>,
    #[serde(default)]
    backward_compatible_fields: Vec<String>,
    #[serde(default)]
    breaking_change_rules: Vec<String>,
}

fn default_loads_contract_version() -> String {
    LOADS_CONTRACT_VERSION.to_string()
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct LoadSectionError {
    #[serde(default)]
    section: String,
    #[serde(default)]
    code: String,
    #[serde(default)]
    retryable: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LoadCommandPermissions {
    can_filter: bool,
    can_refresh: bool,
    can_export: bool,
    can_create_load: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadPermissionPolicy {
    can_create_load: bool,
    can_update_load: bool,
    can_export: bool,
    can_view_accounting: bool,
    can_upload_documents: bool,
    can_assign_carrier: bool,
    can_push_stloads: bool,
    hidden_fields: Vec<&'static str>,
    terminal_load: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadDetailSection {
    id: &'static str,
    title: &'static str,
    state: &'static str,
    items: Vec<(String, String)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadDetailErrorKind {
    MissingSelection,
    Forbidden,
    NotFound,
    StaleSelection,
    Degraded,
    Offline,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadDetailErrorState {
    kind: LoadDetailErrorKind,
    title: &'static str,
    message: &'static str,
    action_label: &'static str,
    action_href: &'static str,
    retryable: bool,
}

#[derive(Clone, Debug)]
enum LoadDetailPageState {
    Loading,
    Loaded {
        load: LoadRecord,
        permissions: Vec<String>,
    },
    Error(LoadDetailErrorState),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewLoadPermissionPolicy {
    can_open_workspace: bool,
    can_create_load: bool,
    can_view_accounting: bool,
    can_manage_documents: bool,
    can_prepare_stloads: bool,
    can_view_admin_controls: bool,
    hidden_sections: Vec<&'static str>,
    hidden_controls: Vec<&'static str>,
    create_denial_code: Option<&'static str>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
struct LoadSavedFilter {
    id: String,
    label: String,
    filters: LoadCommandFilters,
    builtin: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
struct LoadPreferences {
    columns: String,
    density: String,
    selected_view: Option<String>,
    sort: String,
    filters: LoadCommandFilters,
    inspector_width_px: u16,
    #[serde(default)]
    timeline_filter: String,
    #[serde(default)]
    display_timezone: Option<String>,
    saved_views: Vec<LoadSavedFilter>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadPreferenceSource {
    Backend,
    Local,
    Default,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadPreferenceRestore {
    source: LoadPreferenceSource,
    preferences: LoadPreferences,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadFilterChip {
    id: &'static str,
    label: &'static str,
    value: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadDensity {
    Compact,
    Standard,
    Expanded,
}

#[derive(Clone, Debug, Deserialize)]
struct LoadsSessionResponse {
    authenticated: bool,
    user: Option<LoadsSessionUser>,
}

#[derive(Clone, Debug, Deserialize)]
struct LoadsSessionUser {
    email: String,
    permissions: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct LoadPreferencesResponse {
    preferences: LoadPreferences,
}

#[derive(Clone, Debug, Deserialize)]
struct LoadRecord {
    #[serde(default = "default_loads_contract_version")]
    contract_version: String,
    id: String,
    load_number: String,
    status: String,
    customer_id: Option<String>,
    #[serde(default)]
    customer: Option<String>,
    origin_location_id: Option<String>,
    #[serde(default)]
    origin: Option<String>,
    destination_location_id: Option<String>,
    #[serde(default)]
    destination: Option<String>,
    #[serde(default)]
    pickup_at: Option<String>,
    #[serde(default)]
    delivery_at: Option<String>,
    #[serde(default)]
    carrier: Option<String>,
    #[serde(default)]
    driver_contact: Option<String>,
    #[serde(default)]
    customer_contact: Option<String>,
    #[serde(default)]
    carrier_contact: Option<String>,
    #[serde(default)]
    after_hours_contact: Option<String>,
    #[serde(default)]
    contact_history: Option<String>,
    #[serde(default)]
    rate: Option<String>,
    #[serde(default)]
    revenue: Option<String>,
    #[serde(default)]
    cost: Option<String>,
    #[serde(default)]
    margin: Option<String>,
    #[serde(default)]
    accessorials: Option<String>,
    #[serde(default)]
    accessorial_state: Option<String>,
    #[serde(default)]
    projected_profit: Option<String>,
    #[serde(default)]
    actual_profit: Option<String>,
    #[serde(default)]
    margin_risk: Option<String>,
    #[serde(default)]
    data_quality_state: Option<String>,
    #[serde(default)]
    data_quality_issues: Option<String>,
    #[serde(default)]
    exception_state: Option<String>,
    #[serde(default)]
    exception_severity: Option<String>,
    #[serde(default)]
    appointment_state: Option<String>,
    #[serde(default)]
    appointment_timezone: Option<String>,
    #[serde(default)]
    equipment_requirements: Option<String>,
    #[serde(default)]
    carrier_eligible: Option<bool>,
    #[serde(default)]
    carrier_eligibility_reason: Option<String>,
    #[serde(default)]
    hazmat_required: Option<bool>,
    #[serde(default)]
    hazmat_compliance_state: Option<String>,
    #[serde(default)]
    hazmat_un_number: Option<String>,
    #[serde(default)]
    hazmat_class: Option<String>,
    #[serde(default)]
    hazmat_emergency_contact: Option<String>,
    #[serde(default)]
    hazmat_override_reason: Option<String>,
    #[serde(default)]
    references: Option<String>,
    #[serde(default)]
    documents: Option<String>,
    #[serde(default)]
    tracking: Option<String>,
    #[serde(default)]
    stloads_state: Option<String>,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    stops: Vec<LoadStopRecord>,
    #[serde(default)]
    carrier_assignments: Vec<LoadCarrierAssignmentRecord>,
    #[serde(default)]
    tracking_events: Vec<LoadTrackingEvent>,
    #[serde(default)]
    document_records: Vec<LoadDocumentRecord>,
    #[serde(default)]
    attachment_records: Vec<LoadAttachmentRecord>,
    #[serde(default)]
    claim_records: Vec<LoadClaimRecord>,
    #[serde(default)]
    message_records: Vec<LoadMessageRecord>,
    #[serde(default)]
    note_records: Vec<LoadNoteRecord>,
    #[serde(default)]
    task_records: Vec<LoadTaskRecord>,
    #[serde(default)]
    accounting_records: Vec<LoadAccountingRecord>,
    #[serde(default)]
    accessorial_records: Vec<LoadAccessorialRecord>,
    #[serde(default)]
    rate_confirmation_records: Vec<LoadRateConfirmationRecord>,
    #[serde(default)]
    exception_records: Vec<LoadExceptionRecord>,
    #[serde(default)]
    appointment_records: Vec<LoadAppointmentRecord>,
    #[serde(default)]
    customer_tender_records: Vec<LoadCustomerTenderRecord>,
    #[serde(default)]
    load_template_records: Vec<LoadTemplateRecord>,
    #[serde(default)]
    stloads_records: Vec<LoadStloadsRecord>,
    #[serde(default)]
    audit_records: Vec<LoadAuditRecord>,
    updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadLifecycleRowSummary {
    phase: String,
    next_safe_action: String,
    blockers: String,
    owner: String,
    sla_state: String,
    source_of_truth: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LoadStopRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    stop_type: String,
    #[serde(default)]
    sequence: Option<i32>,
    #[serde(default)]
    label: Option<String>,
    #[serde(default)]
    location: Option<String>,
    #[serde(default)]
    address: Option<String>,
    #[serde(default)]
    contact_name: Option<String>,
    #[serde(default)]
    contact_phone: Option<String>,
    #[serde(default)]
    appointment_start: Option<String>,
    #[serde(default)]
    appointment_end: Option<String>,
    #[serde(default)]
    facility_timezone: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    arrival_status: Option<String>,
    #[serde(default)]
    departure_status: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    document_ids: Vec<String>,
    #[serde(default)]
    route_target: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadStopInspectorRow {
    label: String,
    location: String,
    window: String,
    state: String,
    route_target: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LoadCarrierAssignmentRecord {
    #[serde(default)]
    carrier_id: Option<String>,
    #[serde(default)]
    carrier: Option<String>,
    #[serde(default)]
    contact: Option<String>,
    #[serde(default)]
    dispatch_contact: Option<String>,
    #[serde(default)]
    driver_contact: Option<String>,
    #[serde(default)]
    equipment: Option<String>,
    #[serde(default)]
    tender_state: Option<String>,
    #[serde(default)]
    assignment_state: Option<String>,
    #[serde(default)]
    compliance_state: Option<String>,
    #[serde(default)]
    insurance_state: Option<String>,
    #[serde(default)]
    authority_state: Option<String>,
    #[serde(default)]
    safety_state: Option<String>,
    #[serde(default)]
    customer_rule_state: Option<String>,
    #[serde(default)]
    eligibility: Option<String>,
    #[serde(default)]
    eligibility_blockers: Vec<String>,
    #[serde(default)]
    blocked_reason: Option<String>,
    #[serde(default)]
    override_reason: Option<String>,
    #[serde(default)]
    audit_route: Option<String>,
    #[serde(default)]
    route_target: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LoadTrackingEvent {
    #[serde(default)]
    id: String,
    #[serde(default)]
    label: Option<String>,
    #[serde(default)]
    occurred_at: Option<String>,
    #[serde(default)]
    location: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    next_expected_at: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadTrackingFreshnessState {
    Current,
    Stale,
    Missing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadTrackingFreshness {
    state: LoadTrackingFreshnessState,
    label: String,
    next_update: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadEtaRiskState {
    OnTime,
    PickupRisk,
    PickupLate,
    DeliveryRisk,
    DeliveryLate,
    MissingSchedule,
    Complete,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadEtaRisk {
    state: LoadEtaRiskState,
    label: String,
    reason: String,
    route_target: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadAccountingReadiness {
    state: String,
    blockers: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LoadDocumentRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    label: Option<String>,
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    route_target: Option<String>,
    #[serde(default)]
    blocker: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LoadAttachmentRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    category: Option<String>,
    #[serde(default)]
    file_name: Option<String>,
    #[serde(default)]
    content_type: Option<String>,
    #[serde(default)]
    size_bytes: Option<i64>,
    #[serde(default)]
    sensitive: Option<bool>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    route_target: Option<String>,
    #[serde(default)]
    event_route: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LoadClaimRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    label: Option<String>,
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    document_ids: Vec<String>,
    #[serde(default)]
    photo_attachment_ids: Vec<String>,
    #[serde(default)]
    accounting_hold: Option<bool>,
    #[serde(default)]
    customer_contact: Option<String>,
    #[serde(default)]
    carrier_contact: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    route_target: Option<String>,
    #[serde(default)]
    document_route: Option<String>,
    #[serde(default)]
    attachment_route: Option<String>,
    #[serde(default)]
    accounting_route: Option<String>,
    #[serde(default)]
    event_route: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LoadMessageRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    channel: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    route_target: Option<String>,
    #[serde(default)]
    subject: Option<String>,
    #[serde(default)]
    body: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LoadNoteRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    visibility: Option<String>,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    actor: Option<String>,
    #[serde(default)]
    route_target: Option<String>,
    #[serde(default)]
    visibility_route: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LoadTaskRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    due_at: Option<String>,
    #[serde(default)]
    route_target: Option<String>,
    #[serde(default)]
    overdue: Option<bool>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LoadAccountingRecord {
    #[serde(default)]
    rate: Option<String>,
    #[serde(default)]
    cost: Option<String>,
    #[serde(default)]
    margin: Option<String>,
    #[serde(default)]
    accessorials: Option<String>,
    #[serde(default)]
    billing_state: Option<String>,
    #[serde(default)]
    invoice_readiness: Option<String>,
    #[serde(default)]
    invoice_id: Option<String>,
    #[serde(default)]
    invoice_route: Option<String>,
    #[serde(default)]
    hold: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LoadAccessorialRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    label: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    amount: Option<String>,
    #[serde(default)]
    billing_state: Option<String>,
    #[serde(default)]
    margin_impact: Option<String>,
    #[serde(default)]
    reason_code: Option<String>,
    #[serde(default)]
    stop_id: Option<String>,
    #[serde(default)]
    timeline_evidence: Option<String>,
    #[serde(default)]
    document_ids: Vec<String>,
    #[serde(default)]
    approval_state: Option<String>,
    #[serde(default)]
    customer_visible: Option<bool>,
    #[serde(default)]
    carrier_visible: Option<bool>,
    #[serde(default)]
    audit_reference: Option<String>,
    #[serde(default)]
    route_target: Option<String>,
    #[serde(default)]
    note: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LoadRateConfirmationRecord {
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    version: Option<i32>,
    #[serde(default)]
    version_history: Vec<LoadRateConfirmationVersion>,
    #[serde(default)]
    carrier: Option<String>,
    #[serde(default)]
    rate: Option<String>,
    #[serde(default)]
    sent_to: Option<String>,
    #[serde(default)]
    accepted_by: Option<String>,
    #[serde(default)]
    document_id: Option<String>,
    #[serde(default)]
    document_route: Option<String>,
    #[serde(default)]
    dispatch_blocked: Option<bool>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LoadRateConfirmationVersion {
    #[serde(default)]
    version: Option<i32>,
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    rate: Option<String>,
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    document_route: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LoadExceptionRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    reason_code: Option<String>,
    #[serde(default)]
    reason_label: Option<String>,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    severity: Option<String>,
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    due_at: Option<String>,
    #[serde(default)]
    root_cause: Option<String>,
    #[serde(default)]
    blocking_state: Option<String>,
    #[serde(default)]
    next_action: Option<String>,
    #[serde(default)]
    sla_at: Option<String>,
    #[serde(default)]
    audit_reference: Option<String>,
    #[serde(default)]
    resolution_note: Option<String>,
    #[serde(default)]
    route_target: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LoadAppointmentRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    stop_type: Option<String>,
    #[serde(default)]
    requested_start_at: Option<String>,
    #[serde(default)]
    requested_end_at: Option<String>,
    #[serde(default)]
    confirmed_start_at: Option<String>,
    #[serde(default)]
    confirmed_end_at: Option<String>,
    #[serde(default)]
    facility_timezone: Option<String>,
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    route_target: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LoadCustomerTenderRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    customer: Option<String>,
    #[serde(default)]
    origin: Option<String>,
    #[serde(default)]
    destination: Option<String>,
    #[serde(default)]
    pickup_at: Option<String>,
    #[serde(default)]
    delivery_at: Option<String>,
    #[serde(default)]
    rate: Option<String>,
    #[serde(default)]
    references: Option<Vec<String>>,
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    route_target: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LoadTemplateRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    customer: Option<String>,
    #[serde(default)]
    origin: Option<String>,
    #[serde(default)]
    destination: Option<String>,
    #[serde(default)]
    equipment: Option<String>,
    #[serde(default)]
    references: Option<Vec<String>>,
    #[serde(default)]
    recurrence: Option<String>,
    #[serde(default)]
    route_target: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LoadStloadsRecord {
    #[serde(default)]
    publish_state: Option<String>,
    #[serde(default)]
    last_push_at: Option<String>,
    #[serde(default)]
    last_response: Option<String>,
    #[serde(default)]
    sync_error: Option<String>,
    #[serde(default)]
    portal_route: Option<String>,
    #[serde(default)]
    push_status: Option<String>,
    #[serde(default)]
    remote_record_id: Option<String>,
    #[serde(default)]
    remote_route: Option<String>,
    #[serde(default)]
    last_successful_sync_at: Option<String>,
    #[serde(default)]
    last_failure_at: Option<String>,
    #[serde(default)]
    last_failure: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LoadAuditRecord {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    event_type: Option<String>,
    #[serde(default)]
    label: Option<String>,
    #[serde(default)]
    occurred_at: Option<String>,
    #[serde(default)]
    actor: Option<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    route_target: Option<String>,
    #[serde(default)]
    summary: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadAuditRow {
    when: String,
    label: String,
    detail: String,
    actor: String,
    source: String,
    route_target: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadOperationalAlert {
    kind: LoadOperationalAlertKind,
    label: String,
    detail: String,
    route_target: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadOperationalAlertKind {
    LatePickup,
    LateDelivery,
    MissingCarrier,
    MissingDocuments,
    StaleTracking,
    FailedStloads,
    BillingHold,
}

impl LoadOperationalAlertKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::LatePickup => "late_pickup",
            Self::LateDelivery => "late_delivery",
            Self::MissingCarrier => "missing_carrier",
            Self::MissingDocuments => "missing_documents",
            Self::StaleTracking => "stale_tracking",
            Self::FailedStloads => "failed_stloads",
            Self::BillingHold => "billing_hold",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadStloadsSyncErrorRow {
    error_id: String,
    issue: String,
    retryable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadActionButton {
    label: &'static str,
    route: String,
    method: &'static str,
    enabled: bool,
    disabled_reason: String,
    idempotency_key: String,
    expected_updated_at: String,
    audit_operation: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadBulkOutcome {
    changed: usize,
    failed: usize,
    skipped: usize,
}

#[derive(Clone, Debug)]
struct LoadRefreshOutcome {
    loads: Vec<LoadRecord>,
    filters: LoadCommandFilters,
    selected_id: Option<String>,
    stale_sections: Vec<String>,
    message: Option<String>,
    error_kind: Option<LoadErrorKind>,
    limit: usize,
    cursor: usize,
    next_cursor: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadEmptyState {
    kind: &'static str,
    title: &'static str,
    detail: &'static str,
    action_label: Option<&'static str>,
    action_href: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadLoadingKind {
    Initial,
    Refresh,
    Pagination,
    Inspector,
    StloadsSync,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadErrorKind {
    PermissionDenied,
    Offline,
    BackendUnavailable,
    PartialFailure,
    RateLimited,
    StloadsUnavailable,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadErrorState {
    kind: LoadErrorKind,
    message: &'static str,
    detail: &'static str,
    retryable: bool,
    retry_label: &'static str,
    preserve_existing_data: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadFeatureDegradationPolicy {
    message: &'static str,
    sections: Vec<&'static str>,
    retry_label: &'static str,
    unaffected_workflows: Vec<&'static str>,
    preserve_table: bool,
    preserve_inspector: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct NewLoadSection {
    id: &'static str,
    label: &'static str,
    collapsible: bool,
    dense_table: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct NewLoadRouteContract {
    browser_route: &'static str,
    final_create_route: &'static str,
    validation_route: &'static str,
    template_list_route: &'static str,
    template_create_route: &'static str,
    tender_list_route: &'static str,
    tender_accept_route: &'static str,
    tender_reject_route: &'static str,
    csrf_header: &'static str,
    idempotency_header: &'static str,
    stloads_publication_separate: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct NewLoadStopDraft {
    id: String,
    stop_type: String,
    #[serde(default)]
    location_id: String,
    location: String,
    window_start: String,
    window_end: String,
    facility_timezone: String,
    appointment_state: String,
    facility_notes: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct NewLoadDraft {
    #[serde(default)]
    create_idempotency_key: String,
    intake_mode: String,
    source_record_id: String,
    source_record_label: String,
    source_already_created: bool,
    load_number: String,
    #[serde(default)]
    customer_id: String,
    customer: String,
    #[serde(default)]
    customer_load_creation_blocked: bool,
    #[serde(default)]
    customer_setup_reason: String,
    #[serde(default)]
    customer_setup_blockers: Vec<String>,
    #[serde(default)]
    customer_setup_warnings: Vec<String>,
    #[serde(default)]
    customer_required_reference_types: Vec<String>,
    customer_contact: String,
    billing_contact: String,
    po_number: String,
    bol_number: String,
    pro_number: String,
    pickup_number: String,
    delivery_number: String,
    custom_references: String,
    #[serde(default)]
    origin_location_id: String,
    origin: String,
    #[serde(default)]
    destination_location_id: String,
    destination: String,
    pickup_window: String,
    delivery_window: String,
    facility_timezone: String,
    appointment_state: String,
    facility_notes: String,
    additional_stops: Vec<NewLoadStopDraft>,
    equipment_type: String,
    weight: String,
    temperature_range: String,
    equipment_length_ft: String,
    weight_lbs: String,
    reefer_required: bool,
    temperature_set_point: String,
    temperature_min: String,
    temperature_max: String,
    temperature_unit: String,
    team_required: bool,
    hazmat_required: bool,
    hazmat_un_number: String,
    hazmat_class: String,
    hazmat_packing_group: String,
    hazmat_quantity: String,
    hazmat_emergency_contact: String,
    special_handling: String,
    customer_rate: String,
    carrier_cost: String,
    fuel_surcharge: String,
    detention_expectation: String,
    layover_expectation: String,
    lumper_expectation: String,
    tolls_expectation: String,
    other_accessorial_expectation: String,
    accessorial_expectations: String,
    currency: String,
    #[serde(default)]
    carrier_id: String,
    carrier: String,
    driver_contact: String,
    carrier_contact: String,
    carrier_equipment: String,
    carrier_compliance_state: String,
    carrier_assignment_state: String,
    required_documents: String,
    document_upload_required: bool,
    #[serde(default)]
    document_previews: Vec<NewLoadDocumentPreviewMetadata>,
    internal_notes: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewLoadReviewItem {
    section: &'static str,
    field: &'static str,
    code: &'static str,
    severity: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewLoadReviewDiffRow {
    section: &'static str,
    label: &'static str,
    value: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewLoadSubmissionPlan {
    route: String,
    method: &'static str,
    csrf_header: (&'static str, &'static str),
    idempotency_header: (&'static str, String),
    body: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewLoadDiscardPlan {
    remove_storage_key: String,
    next_draft: NewLoadDraft,
    submit_state: NewLoadSubmitState,
    creates_backend_row: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewLoadCreateSuccessPlan {
    remove_storage_key: String,
    next_draft: NewLoadDraft,
    submit_state: NewLoadSubmitState,
    route_target: String,
    created_load_id: String,
    created_load_number: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewLoadCreateFailurePlan {
    next_draft: NewLoadDraft,
    submit_state: NewLoadSubmitState,
    route_target: Option<String>,
    retryable: bool,
    clears_draft: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewLoadValidationOnlyOutcome {
    next_draft: NewLoadDraft,
    submit_state: NewLoadSubmitState,
    route_target: Option<String>,
    machine_codes: Vec<String>,
    creates_backend_row: bool,
    clears_draft: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewLoadLookupDegradedState {
    status: &'static str,
    route: String,
    record_count: usize,
    preserve_draft: bool,
    creates_backend_row: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewLoadTemplateListPlan {
    route: String,
    method: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewLoadTemplateCreatePlan {
    route: String,
    method: &'static str,
    csrf_header: (&'static str, &'static str),
    body: serde_json::Value,
    source_metadata: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewLoadTenderListPlan {
    route: String,
    method: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewLoadTenderDecisionPlan {
    route: String,
    method: &'static str,
    csrf_header: (&'static str, &'static str),
    body: serde_json::Value,
    source_metadata: Vec<(String, String)>,
    creates_backend_row: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewLoadValidationPlan {
    route: String,
    method: &'static str,
    csrf_header: (&'static str, &'static str),
    body: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewLoadCustomerLookupPlan {
    route: String,
    state: &'static str,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct NewLoadCustomerLookupRecord {
    id: String,
    name: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    credit_status: Option<String>,
    #[serde(default)]
    credit_hold_reason: Option<String>,
    #[serde(default)]
    status_reason: Option<String>,
    #[serde(default)]
    load_creation_blocked: bool,
    #[serde(default)]
    setup_blockers: Vec<NewLoadCustomerSetupIssue>,
    #[serde(default)]
    data_quality_issues: Vec<NewLoadCustomerSetupIssue>,
    #[serde(default)]
    load_defaults: Option<NewLoadCustomerDefaults>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct NewLoadCustomerSetupIssue {
    #[serde(default)]
    key: Option<String>,
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    label: Option<String>,
    #[serde(default)]
    severity: Option<String>,
    #[serde(default)]
    blocks_production: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct NewLoadCustomerDefaults {
    #[serde(default)]
    default_mode: Option<String>,
    #[serde(default)]
    default_equipment_type: Option<String>,
    #[serde(default)]
    default_commodity: Option<String>,
    #[serde(default)]
    temperature_min_f: Option<String>,
    #[serde(default)]
    temperature_max_f: Option<String>,
    #[serde(default)]
    reference_requirements: Vec<String>,
    #[serde(default)]
    insurance_requirements: Option<String>,
    #[serde(default)]
    special_instructions: Option<String>,
    #[serde(default = "new_load_customer_defaults_override_required")]
    override_permission_required: bool,
}

fn new_load_customer_defaults_override_required() -> bool {
    true
}

#[derive(Clone, Debug, Default, Deserialize)]
struct NewLoadTemplateListResponse {
    #[serde(default)]
    templates: Vec<LoadTemplateRecord>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct NewLoadTenderListResponse {
    #[serde(default)]
    tenders: Vec<LoadCustomerTenderRecord>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct NewLoadCustomerLookupResponse {
    #[serde(default)]
    customers: Vec<NewLoadCustomerLookupRecord>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewLoadCustomerLookupState {
    status: &'static str,
    query: String,
    customers: Vec<NewLoadCustomerLookupRecord>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewLoadLocationLookupPlan {
    route: String,
    state: &'static str,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct NewLoadLocationLookupRecord {
    id: String,
    name: String,
    #[serde(default)]
    city: Option<String>,
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    postal_code: Option<String>,
    #[serde(default)]
    country: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct NewLoadLocationLookupResponse {
    #[serde(default)]
    locations: Vec<NewLoadLocationLookupRecord>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct NewLoadPlaceSuggestion {
    place_id: String,
    description: String,
    main_text: String,
    secondary_text: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct NewLoadPlaceAutocompleteResponse {
    #[serde(default)]
    suggestions: Vec<NewLoadPlaceSuggestion>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewLoadLocationLookupState {
    status: &'static str,
    target: String,
    query: String,
    locations: Vec<NewLoadLocationLookupRecord>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewLoadCarrierLookupPlan {
    route: String,
    state: &'static str,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct NewLoadCarrierLookupRecord {
    id: String,
    name: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    mc_number: Option<String>,
    #[serde(default)]
    dot_number: Option<String>,
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    phone: Option<String>,
    #[serde(default)]
    insurance_state: Option<String>,
    #[serde(default)]
    authority_state: Option<String>,
    #[serde(default)]
    safety_state: Option<String>,
    #[serde(default)]
    compliance_state: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct NewLoadCarrierLookupResponse {
    #[serde(default)]
    carriers: Vec<NewLoadCarrierLookupRecord>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewLoadCarrierLookupState {
    status: &'static str,
    query: String,
    carriers: Vec<NewLoadCarrierLookupRecord>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct NewLoadRequirementConfig {
    #[serde(default)]
    required_documents: Vec<String>,
    #[serde(default)]
    action_rules: Vec<NewLoadRequirementActionRule>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct NewLoadRequirementActionRule {
    action: String,
    #[serde(default)]
    required_documents: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewLoadDocumentRequirementsPlan {
    route: String,
    contract: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewLoadGeneratedDocumentRow {
    kind: String,
    label: String,
    source: &'static str,
    state: &'static str,
    last_updated: &'static str,
    action: &'static str,
    disabled_reason: &'static str,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct NewLoadDocumentPreviewField {
    label: String,
    value: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct NewLoadDocumentPreviewMetadata {
    document_kind: String,
    label: String,
    preview_route: String,
    state: String,
    source_signature: String,
    financial_values_redacted: bool,
    restricted_values_redacted: bool,
    final_document_created: bool,
    fields: Vec<NewLoadDocumentPreviewField>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct NewLoadGeneratedDocumentLibraryRecord {
    load_id: String,
    customer_id: Option<String>,
    carrier_id: Option<String>,
    document_kind: String,
    label: String,
    template_id: String,
    version: u32,
    state: String,
    source_signature: String,
    generation_route: String,
    documents_tab_route: String,
    duplicate_policy: String,
    audit_reference: String,
    created_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewLoadGeneratedDocumentDuplicateDecision {
    document_kind: String,
    next_version: u32,
    reason: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct NewLoadGeneratedDocumentExportAction {
    document_kind: String,
    label: String,
    format: String,
    method: &'static str,
    route: String,
    filename: String,
    content_type: String,
    content_disposition: String,
    redacted: bool,
    enabled: bool,
    state: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct NewLoadGeneratedDocumentPacketExportAction {
    format: String,
    method: &'static str,
    route: String,
    filename: String,
    content_type: String,
    content_disposition: String,
    redacted: bool,
    enabled: bool,
    state: String,
    document_count: usize,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct NewLoadGeneratedDocumentAuditEvent {
    action: String,
    actor: String,
    company: String,
    route: String,
    load_draft_id: Option<String>,
    load_id: Option<String>,
    document_kind: String,
    label: String,
    template_id: Option<String>,
    version: Option<u32>,
    changed_source_fields: Vec<String>,
    reason: Option<String>,
    timestamp: String,
    correlation_id: String,
    audit_reference: Option<String>,
    redaction_policy: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct NewLoadGeneratedDocumentHistoryItem {
    action: String,
    label: String,
    route: String,
    load_draft_id: Option<String>,
    load_id: Option<String>,
    document_kind: String,
    template_id: Option<String>,
    version: Option<u32>,
    reason: Option<String>,
    timestamp: String,
    correlation_id: String,
    audit_reference: Option<String>,
}

impl Default for NewLoadLocationLookupState {
    fn default() -> Self {
        Self {
            status: "idle",
            target: String::new(),
            query: String::new(),
            locations: Vec::new(),
        }
    }
}

impl Default for NewLoadCarrierLookupState {
    fn default() -> Self {
        Self {
            status: "idle",
            query: String::new(),
            carriers: Vec::new(),
        }
    }
}

impl Default for NewLoadCustomerLookupState {
    fn default() -> Self {
        Self {
            status: "idle",
            query: String::new(),
            customers: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewLoadSubmitState {
    status: &'static str,
    message: String,
    route_target: Option<String>,
}

fn new_load_workspace_sections() -> Vec<NewLoadSection> {
    vec![
        NewLoadSection {
            id: "intake",
            label: "Intake",
            collapsible: true,
            dense_table: false,
        },
        NewLoadSection {
            id: "identity",
            label: "Identity",
            collapsible: true,
            dense_table: true,
        },
        NewLoadSection {
            id: "customer",
            label: "Customer",
            collapsible: true,
            dense_table: false,
        },
        NewLoadSection {
            id: "lane",
            label: "Lane",
            collapsible: true,
            dense_table: false,
        },
        NewLoadSection {
            id: "stops",
            label: "Stops",
            collapsible: true,
            dense_table: true,
        },
        NewLoadSection {
            id: "equipment",
            label: "Equipment",
            collapsible: true,
            dense_table: false,
        },
        NewLoadSection {
            id: "financials",
            label: "Financials",
            collapsible: true,
            dense_table: false,
        },
        NewLoadSection {
            id: "carrier",
            label: "Carrier",
            collapsible: true,
            dense_table: false,
        },
        NewLoadSection {
            id: "documents",
            label: "Documents",
            collapsible: true,
            dense_table: true,
        },
        NewLoadSection {
            id: "notes",
            label: "Notes",
            collapsible: true,
            dense_table: false,
        },
        NewLoadSection {
            id: "review",
            label: "Review",
            collapsible: true,
            dense_table: true,
        },
        NewLoadSection {
            id: "submit",
            label: "Submit",
            collapsible: true,
            dense_table: false,
        },
    ]
}

fn new_load_route_contract() -> NewLoadRouteContract {
    NewLoadRouteContract {
        browser_route: NEW_LOAD_BROWSER_ROUTE,
        final_create_route: NEW_LOAD_FINAL_CREATE_CONTRACT,
        validation_route: NEW_LOAD_IMPORT_VALIDATE_CONTRACT,
        template_list_route: NEW_LOAD_TEMPLATE_LIST_CONTRACT,
        template_create_route: NEW_LOAD_TEMPLATE_CREATE_CONTRACT,
        tender_list_route: NEW_LOAD_TENDER_LIST_CONTRACT,
        tender_accept_route: NEW_LOAD_TENDER_ACCEPT_CONTRACT,
        tender_reject_route: NEW_LOAD_TENDER_REJECT_CONTRACT,
        csrf_header: NEW_LOAD_CSRF_HEADER,
        idempotency_header: NEW_LOAD_IDEMPOTENCY_HEADER,
        stloads_publication_separate: true,
    }
}

fn new_load_trimmed_value(value: &str) -> Option<&str> {
    let trimmed = value.trim();
    (!trimmed.is_empty()).then_some(trimmed)
}

fn new_load_custom_reference_values(value: &str) -> Vec<&str> {
    value
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect()
}

fn new_load_has_reference(draft: &NewLoadDraft) -> bool {
    [
        draft.po_number.as_str(),
        draft.bol_number.as_str(),
        draft.pro_number.as_str(),
        draft.pickup_number.as_str(),
        draft.delivery_number.as_str(),
    ]
    .into_iter()
    .any(|value| new_load_trimmed_value(value).is_some())
        || !new_load_custom_reference_values(&draft.custom_references).is_empty()
}

fn new_load_intake_mode(value: &str) -> &'static str {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "customer_tender" | "edi_tender" | "tender" => "customer_tender",
        "template" | "load_template" => "template",
        "recurring_template" | "recurring" | "recurring_lane_template" => "recurring_template",
        _ => "blank",
    }
}

fn new_load_intake_route(draft: &NewLoadDraft) -> String {
    let source_id = new_load_trimmed_value(&draft.source_record_id).unwrap_or("{source_id}");
    match new_load_intake_mode(&draft.intake_mode) {
        "customer_tender" => {
            format!("/api/loadboard/loads/tenders/{source_id}/accept")
        }
        "template" => {
            format!("/api/loadboard/loads/templates/{source_id}/create-load")
        }
        "recurring_template" => {
            format!("/api/loadboard/loads/templates/{source_id}/recurrences")
        }
        _ => NEW_LOAD_CREATE_ROUTE.to_string(),
    }
}

fn new_load_intake_errors(draft: &NewLoadDraft) -> Vec<&'static str> {
    let mut errors = Vec::new();
    let mode = new_load_intake_mode(&draft.intake_mode);
    if mode != "blank" && new_load_trimmed_value(&draft.source_record_id).is_none() {
        errors.push("source_record_required");
    }
    if mode == "customer_tender" && draft.source_already_created {
        errors.push("duplicate_tender_source");
    }
    errors
}

fn new_load_intake_payload(draft: &NewLoadDraft) -> Vec<(String, String)> {
    let mode = new_load_intake_mode(&draft.intake_mode);
    let mut payload = vec![("source_mode".to_string(), mode.to_string())];
    if mode == "blank" {
        return payload;
    }
    for (key, value) in [
        ("source_id", draft.source_record_id.as_str()),
        ("source_label", draft.source_record_label.as_str()),
    ] {
        if let Some(value) = new_load_trimmed_value(value) {
            payload.push((key.to_string(), value.to_string()));
        }
    }
    payload
}

fn new_load_template_list_plan(
    permissions: &[String],
) -> Result<NewLoadTemplateListPlan, &'static str> {
    if !new_load_permission_policy(permissions).can_create_load {
        return Err("loads_permission_forbidden");
    }

    Ok(NewLoadTemplateListPlan {
        route: NEW_LOAD_TEMPLATE_LIST_ROUTE.to_string(),
        method: "GET",
    })
}

fn new_load_source_choice_kind(kind: &str) -> &'static str {
    match kind.trim().to_ascii_lowercase().as_str() {
        "tender" | "customer_tender" | "edi_tender" => "tender",
        _ => "template",
    }
}

fn new_load_source_choice_noun(kind: &str) -> &'static str {
    match new_load_source_choice_kind(kind) {
        "tender" => "tender",
        _ => "template",
    }
}

fn new_load_source_choice_placeholder(kind: &str, state: &str) -> &'static str {
    match (new_load_source_choice_kind(kind), state) {
        ("tender", "empty") => "No tenders available",
        ("tender", "unauthorized") => "Tender access unavailable",
        ("tender", "loading") => "Loading tenders",
        ("tender", "error" | "offline") => "Tenders unavailable",
        ("tender", _) => "Select tender",
        (_, "empty") => "No templates configured",
        (_, "unauthorized") => "Template access unavailable",
        (_, "loading") => "Loading templates",
        (_, "error" | "offline") => "Templates unavailable",
        _ => "Select template",
    }
}

fn new_load_source_choice_status_label(kind: &str, state: &str, count: usize) -> String {
    match state {
        "ready" if count == 1 => format!("1 {} available", new_load_source_choice_noun(kind)),
        "ready" => format!("{} {}s available", count, new_load_source_choice_noun(kind)),
        "loading" => new_load_source_choice_placeholder(kind, "loading").to_string(),
        "empty" => new_load_source_choice_placeholder(kind, "empty").to_string(),
        "unauthorized" => new_load_source_choice_placeholder(kind, "unauthorized").to_string(),
        "error" | "offline" => new_load_source_choice_placeholder(kind, state).to_string(),
        _ => String::new(),
    }
}

fn new_load_apply_template_selection(
    draft: &mut NewLoadDraft,
    template: &LoadTemplateRecord,
) -> Result<(), &'static str> {
    let Some(template_id) = template.id.as_deref().and_then(new_load_trimmed_value) else {
        return Err("template_source_required");
    };
    draft.intake_mode = "template".to_string();
    draft.source_record_id = template_id.to_string();
    draft.source_record_label = template
        .name
        .as_deref()
        .and_then(new_load_trimmed_value)
        .unwrap_or(template_id)
        .to_string();

    if let Some(customer) = template
        .customer
        .as_deref()
        .and_then(new_load_trimmed_value)
    {
        draft.customer = customer.to_string();
    }
    if let Some(origin) = template.origin.as_deref().and_then(new_load_trimmed_value) {
        draft.origin = origin.to_string();
    }
    if let Some(destination) = template
        .destination
        .as_deref()
        .and_then(new_load_trimmed_value)
    {
        draft.destination = destination.to_string();
    }
    if let Some(equipment) = template
        .equipment
        .as_deref()
        .and_then(new_load_trimmed_value)
    {
        draft.equipment_type = equipment.to_string();
    }

    Ok(())
}

fn new_load_template_create_plan(
    draft: &NewLoadDraft,
    permissions: &[String],
) -> Result<NewLoadTemplateCreatePlan, &'static str> {
    if !new_load_permission_policy(permissions).can_create_load {
        return Err("loads_permission_forbidden");
    }
    if new_load_intake_mode(&draft.intake_mode) != "template" {
        return Err("template_mode_required");
    }
    if new_load_intake_errors(draft)
        .into_iter()
        .any(|error| error == "source_record_required")
    {
        return Err("source_record_required");
    }

    let route = new_load_intake_route(draft);
    let mut body = serde_json::Map::new();
    if let Some(load_number) = new_load_trimmed_value(&draft.load_number) {
        body.insert(
            "load_number".to_string(),
            serde_json::Value::String(load_number.to_string()),
        );
    }

    Ok(NewLoadTemplateCreatePlan {
        route,
        method: "POST",
        csrf_header: ("x-sabertms-csrf", LOADS_CONTRACT_VERSION),
        body: serde_json::Value::Object(body),
        source_metadata: new_load_intake_payload(draft),
    })
}

fn new_load_tender_list_plan(
    permissions: &[String],
) -> Result<NewLoadTenderListPlan, &'static str> {
    if !new_load_permission_policy(permissions).can_create_load {
        return Err("loads_permission_forbidden");
    }

    Ok(NewLoadTenderListPlan {
        route: NEW_LOAD_TENDER_LIST_ROUTE.to_string(),
        method: "GET",
    })
}

fn new_load_tender_decision_guard(tender: &LoadCustomerTenderRecord) -> Result<(), &'static str> {
    let state = tender
        .state
        .as_deref()
        .map(str::trim)
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    if matches!(
        state.as_str(),
        "accepted" | "rejected" | "cancelled" | "closed"
    ) {
        return Err("duplicate_tender_source");
    }
    Ok(())
}

fn new_load_apply_tender_selection(
    draft: &mut NewLoadDraft,
    tender: &LoadCustomerTenderRecord,
) -> Result<(), &'static str> {
    new_load_tender_decision_guard(tender)?;
    let Some(tender_id) = tender.id.as_deref().and_then(new_load_trimmed_value) else {
        return Err("source_record_required");
    };
    draft.intake_mode = "customer_tender".to_string();
    draft.source_record_id = tender_id.to_string();
    let source = tender
        .source
        .as_deref()
        .and_then(new_load_trimmed_value)
        .unwrap_or("customer");
    draft.source_record_label = format!("{source} {tender_id}");
    draft.source_already_created = false;

    if let Some(customer) = tender.customer.as_deref().and_then(new_load_trimmed_value) {
        draft.customer = customer.to_string();
    }
    if let Some(origin) = tender.origin.as_deref().and_then(new_load_trimmed_value) {
        draft.origin = origin.to_string();
    }
    if let Some(destination) = tender
        .destination
        .as_deref()
        .and_then(new_load_trimmed_value)
    {
        draft.destination = destination.to_string();
    }
    if let Some(pickup_at) = tender.pickup_at.as_deref().and_then(new_load_trimmed_value) {
        draft.pickup_window = pickup_at.to_string();
    }
    if let Some(delivery_at) = tender
        .delivery_at
        .as_deref()
        .and_then(new_load_trimmed_value)
    {
        draft.delivery_window = delivery_at.to_string();
    }
    if let Some(rate) = tender.rate.as_deref().and_then(new_load_trimmed_value) {
        draft.customer_rate = rate.to_string();
    }
    if let Some(references) = tender.references.as_ref() {
        draft.custom_references = references
            .iter()
            .filter_map(|reference| new_load_trimmed_value(reference))
            .map(str::to_string)
            .collect::<Vec<_>>()
            .join("\n");
    }

    Ok(())
}

fn new_load_tender_decision_plan(
    draft: &NewLoadDraft,
    permissions: &[String],
    action: &str,
) -> Result<NewLoadTenderDecisionPlan, &'static str> {
    if !new_load_permission_policy(permissions).can_create_load {
        return Err("loads_permission_forbidden");
    }
    if new_load_intake_mode(&draft.intake_mode) != "customer_tender" {
        return Err("customer_tender_mode_required");
    }
    if new_load_intake_errors(draft).contains(&"source_record_required") {
        return Err("source_record_required");
    }
    if new_load_intake_errors(draft).contains(&"duplicate_tender_source") {
        return Err("duplicate_tender_source");
    }

    let action = match action.trim().to_ascii_lowercase().as_str() {
        "accept" => "accept",
        "reject" => "reject",
        _ => return Err("invalid_tender_decision"),
    };
    let source_id = new_load_trimmed_value(&draft.source_record_id).unwrap_or_default();
    let route = format!("/api/loadboard/loads/tenders/{source_id}/{action}");
    let mut body = serde_json::Map::new();
    if action == "accept" {
        if let Some(load_number) = new_load_trimmed_value(&draft.load_number) {
            body.insert(
                "load_number".to_string(),
                serde_json::Value::String(load_number.to_string()),
            );
        }
    }

    Ok(NewLoadTenderDecisionPlan {
        route,
        method: "POST",
        csrf_header: ("x-sabertms-csrf", LOADS_CONTRACT_VERSION),
        body: serde_json::Value::Object(body),
        source_metadata: new_load_intake_payload(draft),
        creates_backend_row: action == "accept",
    })
}

fn new_load_observability_event_names() -> &'static [&'static str] {
    NEW_LOAD_OBSERVABILITY_EVENTS
}

fn new_load_observability_correlation_id(existing: Option<&str>) -> String {
    existing
        .and_then(new_load_trimmed_value)
        .filter(|value| {
            value.len() <= 80
                && value
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | ':' | '.'))
        })
        .map(str::to_string)
        .unwrap_or_else(|| format!("new-load-{}", js_timestamp_millis()))
}

fn new_load_entered_field_count(draft: &NewLoadDraft) -> usize {
    let direct_fields = [
        draft.create_idempotency_key.as_str(),
        draft.intake_mode.as_str(),
        draft.source_record_id.as_str(),
        draft.source_record_label.as_str(),
        draft.load_number.as_str(),
        draft.customer_id.as_str(),
        draft.customer.as_str(),
        draft.customer_contact.as_str(),
        draft.billing_contact.as_str(),
        draft.po_number.as_str(),
        draft.bol_number.as_str(),
        draft.pro_number.as_str(),
        draft.pickup_number.as_str(),
        draft.delivery_number.as_str(),
        draft.custom_references.as_str(),
        draft.origin_location_id.as_str(),
        draft.origin.as_str(),
        draft.destination_location_id.as_str(),
        draft.destination.as_str(),
        draft.pickup_window.as_str(),
        draft.delivery_window.as_str(),
        draft.facility_timezone.as_str(),
        draft.appointment_state.as_str(),
        draft.facility_notes.as_str(),
        draft.equipment_type.as_str(),
        draft.weight.as_str(),
        draft.temperature_range.as_str(),
        draft.equipment_length_ft.as_str(),
        draft.weight_lbs.as_str(),
        draft.temperature_set_point.as_str(),
        draft.temperature_min.as_str(),
        draft.temperature_max.as_str(),
        draft.temperature_unit.as_str(),
        draft.hazmat_un_number.as_str(),
        draft.hazmat_class.as_str(),
        draft.hazmat_packing_group.as_str(),
        draft.hazmat_quantity.as_str(),
        draft.hazmat_emergency_contact.as_str(),
        draft.special_handling.as_str(),
        draft.customer_rate.as_str(),
        draft.carrier_cost.as_str(),
        draft.fuel_surcharge.as_str(),
        draft.detention_expectation.as_str(),
        draft.layover_expectation.as_str(),
        draft.lumper_expectation.as_str(),
        draft.tolls_expectation.as_str(),
        draft.other_accessorial_expectation.as_str(),
        draft.accessorial_expectations.as_str(),
        draft.currency.as_str(),
        draft.carrier_id.as_str(),
        draft.carrier.as_str(),
        draft.driver_contact.as_str(),
        draft.carrier_contact.as_str(),
        draft.carrier_equipment.as_str(),
        draft.carrier_compliance_state.as_str(),
        draft.carrier_assignment_state.as_str(),
        draft.required_documents.as_str(),
        draft.internal_notes.as_str(),
    ]
    .into_iter()
    .filter(|value| new_load_trimmed_value(value).is_some())
    .count();

    direct_fields
        + usize::from(draft.source_already_created)
        + usize::from(draft.reefer_required)
        + usize::from(draft.team_required)
        + usize::from(draft.hazmat_required)
        + draft
            .additional_stops
            .iter()
            .map(|stop| {
                [
                    stop.id.as_str(),
                    stop.stop_type.as_str(),
                    stop.location_id.as_str(),
                    stop.location.as_str(),
                    stop.window_start.as_str(),
                    stop.window_end.as_str(),
                    stop.facility_timezone.as_str(),
                    stop.appointment_state.as_str(),
                    stop.facility_notes.as_str(),
                ]
                .into_iter()
                .filter(|value| new_load_trimmed_value(value).is_some())
                .count()
            })
            .sum::<usize>()
}

fn new_load_client_observability_event(
    event_name: &str,
    correlation_id: &str,
    route: &str,
    draft: &NewLoadDraft,
    permissions: &[String],
    outcome: &str,
    creates_backend_row: bool,
) -> serde_json::Value {
    let source_mode = new_load_intake_mode(&draft.intake_mode);
    serde_json::json!({
        "event": if NEW_LOAD_OBSERVABILITY_EVENTS.contains(&event_name) { event_name } else { "new_load.unknown" },
        "correlation_id": new_load_observability_correlation_id(Some(correlation_id)),
        "route": route.trim(),
        "source_mode": source_mode,
        "outcome": outcome.trim(),
        "creates_backend_row": creates_backend_row,
        "field_count": new_load_entered_field_count(draft),
        "blocker_count": new_load_validation_blocker_codes(draft, permissions).len(),
        "warning_count": new_load_validation_warning_codes(draft, permissions).len(),
        "has_source": new_load_trimmed_value(&draft.source_record_id).is_some(),
    })
}

#[cfg(target_arch = "wasm32")]
fn emit_new_load_client_observability_event(event: &serde_json::Value) {
    web_sys::console::info_1(&wasm_bindgen::JsValue::from_str(&format!(
        "sabertms.new_load {}",
        event
    )));
}

#[cfg(not(target_arch = "wasm32"))]
fn emit_new_load_client_observability_event(event: &serde_json::Value) {
    let _ = event.to_string();
}

fn new_load_identity_errors(draft: &NewLoadDraft) -> Vec<&'static str> {
    let mut errors = Vec::new();

    if new_load_trimmed_value(&draft.load_number).is_none() {
        errors.push("load_number_required");
    }
    if new_load_trimmed_value(&draft.customer).is_none() {
        errors.push("customer_required");
    }
    if !new_load_has_reference(draft) {
        errors.push("reference_required");
    }
    if [
        draft.customer_contact.as_str(),
        draft.billing_contact.as_str(),
        draft.carrier_contact.as_str(),
        draft.driver_contact.as_str(),
    ]
    .into_iter()
    .all(|value| new_load_trimmed_value(value).is_none())
    {
        errors.push("contact_required");
    }

    errors
}

fn new_load_identity_reference_payload(draft: &NewLoadDraft) -> Vec<(&'static str, String)> {
    let mut payload = Vec::new();

    for (key, value) in [
        ("load_number", draft.load_number.as_str()),
        ("customer", draft.customer.as_str()),
        ("customer_contact", draft.customer_contact.as_str()),
        ("billing_contact", draft.billing_contact.as_str()),
        ("po_number", draft.po_number.as_str()),
        ("bol_number", draft.bol_number.as_str()),
        ("pro_number", draft.pro_number.as_str()),
        ("pickup_number", draft.pickup_number.as_str()),
        ("delivery_number", draft.delivery_number.as_str()),
    ] {
        if let Some(value) = new_load_trimmed_value(value) {
            payload.push((key, value.to_string()));
        }
    }

    payload.extend(
        new_load_custom_reference_values(&draft.custom_references)
            .into_iter()
            .map(|value| ("custom_reference", value.to_string())),
    );

    payload
}

fn new_load_reference_rule_errors(
    draft: &NewLoadDraft,
    required_reference_types: &[String],
) -> Vec<&'static str> {
    if required_reference_types.is_empty() {
        return Vec::new();
    }
    let references = new_load_reference_values(draft);
    let all_present = required_reference_types.iter().all(|reference_type| {
        references
            .iter()
            .any(|reference| new_load_reference_matches_type(reference, reference_type))
    });
    if all_present {
        Vec::new()
    } else {
        vec!["missing_required_reference"]
    }
}

fn new_load_reference_matches_type(reference: &str, reference_type: &str) -> bool {
    let normalized = reference
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect::<String>();
    match reference_type.trim() {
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
        "custom_reference" => !normalized.trim_matches('_').is_empty(),
        _ => false,
    }
}

fn new_load_datetime_order_valid(start: &str, end: &str) -> bool {
    let start = start.trim();
    let end = end.trim();
    start.is_empty() || end.is_empty() || start <= end
}

fn new_load_appointment_state_valid(value: &str) -> bool {
    matches!(value.trim(), "" | "requested" | "confirmed")
}

fn new_load_stop_type_valid(value: &str) -> bool {
    matches!(value.trim(), "stopoff" | "pickup" | "delivery")
}

fn new_load_lane_errors(draft: &NewLoadDraft) -> Vec<&'static str> {
    let mut errors = Vec::new();

    if new_load_trimmed_value(&draft.origin).is_none() {
        errors.push("origin_required");
    }
    if new_load_trimmed_value(&draft.destination).is_none() {
        errors.push("destination_required");
    }
    if new_load_trimmed_value(&draft.pickup_window).is_none() {
        errors.push("pickup_at_required");
    }
    if new_load_trimmed_value(&draft.delivery_window).is_none() {
        errors.push("delivery_at_required");
    }
    if !new_load_datetime_order_valid(&draft.pickup_window, &draft.delivery_window) {
        errors.push("delivery_before_pickup");
    }
    if !draft.facility_timezone.trim().is_empty()
        && normalize_load_display_timezone(Some(&draft.facility_timezone)).is_none()
    {
        errors.push("invalid_timezone");
    }
    if !new_load_appointment_state_valid(&draft.appointment_state) {
        errors.push("invalid_appointment_state");
    }

    for stop in &draft.additional_stops {
        if !new_load_stop_type_valid(&stop.stop_type) {
            errors.push("stop_type_invalid");
        }
        if new_load_trimmed_value(&stop.location).is_none() {
            errors.push("stop_location_required");
        }
        if !new_load_datetime_order_valid(&stop.window_start, &stop.window_end) {
            errors.push("stop_window_invalid");
        }
        if !stop.facility_timezone.trim().is_empty()
            && normalize_load_display_timezone(Some(&stop.facility_timezone)).is_none()
        {
            errors.push("stop_timezone_invalid");
        }
        if !new_load_appointment_state_valid(&stop.appointment_state) {
            errors.push("stop_appointment_state_invalid");
        }
    }

    errors.sort_unstable();
    errors.dedup();
    errors
}

fn new_load_lane_stop_payload(draft: &NewLoadDraft) -> Vec<(String, String)> {
    let mut payload = Vec::new();

    if let Some(value) = new_load_trimmed_value(&draft.origin_location_id) {
        payload.push(("origin_location_id".to_string(), value.to_string()));
    }
    if let Some(value) = new_load_trimmed_value(&draft.destination_location_id) {
        payload.push(("destination_location_id".to_string(), value.to_string()));
    }

    for (key, value) in [
        ("origin", draft.origin.as_str()),
        ("destination", draft.destination.as_str()),
        ("pickup_window", draft.pickup_window.as_str()),
        ("delivery_window", draft.delivery_window.as_str()),
        ("facility_timezone", draft.facility_timezone.as_str()),
        ("appointment_state", draft.appointment_state.as_str()),
        ("facility_notes", draft.facility_notes.as_str()),
    ] {
        if let Some(value) = new_load_trimmed_value(value) {
            payload.push((key.to_string(), value.to_string()));
        }
    }

    for stop in &draft.additional_stops {
        let id = stop.id.trim();
        if id.is_empty() {
            continue;
        }
        if let Some(value) = new_load_trimmed_value(&stop.location_id) {
            payload.push((format!("stop:{id}:location_id"), value.to_string()));
        }
        for (suffix, value) in [
            ("type", stop.stop_type.as_str()),
            ("location", stop.location.as_str()),
            ("window_start", stop.window_start.as_str()),
            ("window_end", stop.window_end.as_str()),
            ("facility_timezone", stop.facility_timezone.as_str()),
            ("appointment_state", stop.appointment_state.as_str()),
            ("facility_notes", stop.facility_notes.as_str()),
        ] {
            if let Some(value) = new_load_trimmed_value(value) {
                payload.push((format!("stop:{id}:{suffix}"), value.to_string()));
            }
        }
    }

    payload
}

fn new_load_valid_positive_i32(value: &str) -> bool {
    value.trim().parse::<i32>().is_ok_and(|parsed| parsed > 0)
}

fn new_load_valid_optional_i32(value: &str) -> bool {
    value.trim().is_empty() || value.trim().parse::<i32>().is_ok()
}

fn new_load_hazmat_un_number_valid(value: &str) -> bool {
    let value = value.trim();
    value.len() == 6 && value.starts_with("UN") && value[2..].chars().all(|ch| ch.is_ascii_digit())
}

fn new_load_hazmat_class_valid(value: &str) -> bool {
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

fn new_load_hazmat_packing_group_valid(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_uppercase().as_str(),
        "I" | "II" | "III"
    )
}

fn new_load_equipment_errors(draft: &NewLoadDraft) -> Vec<&'static str> {
    let mut errors = Vec::new();

    if new_load_trimmed_value(&draft.equipment_type).is_none() {
        errors.push("equipment_type_required");
    }
    if !draft.equipment_length_ft.trim().is_empty()
        && !new_load_valid_positive_i32(&draft.equipment_length_ft)
    {
        errors.push("length_ft_invalid");
    }
    if !draft.weight_lbs.trim().is_empty() && !new_load_valid_positive_i32(&draft.weight_lbs) {
        errors.push("weight_lbs_invalid");
    }
    if !draft.weight.trim().is_empty() && !new_load_valid_positive_i32(&draft.weight) {
        errors.push("weight_lbs_invalid");
    }
    if !new_load_valid_optional_i32(&draft.temperature_set_point)
        || !new_load_valid_optional_i32(&draft.temperature_min)
        || !new_load_valid_optional_i32(&draft.temperature_max)
    {
        errors.push("temperature_invalid");
    } else if let (Ok(min), Ok(max)) = (
        draft.temperature_min.trim().parse::<i32>(),
        draft.temperature_max.trim().parse::<i32>(),
    ) {
        if min > max {
            errors.push("temperature_range_invalid");
        }
    }
    let has_temperature_values = draft.reefer_required
        || !draft.temperature_set_point.trim().is_empty()
        || !draft.temperature_min.trim().is_empty()
        || !draft.temperature_max.trim().is_empty();
    if has_temperature_values {
        match draft.temperature_unit.trim().to_ascii_uppercase().as_str() {
            "" => errors.push("temperature_unit_required"),
            "F" | "C" => {}
            _ => errors.push("temperature_unit_invalid"),
        }
    }
    if draft.reefer_required && draft.temperature_set_point.trim().is_empty() {
        errors.push("temperature_set_point_required");
    }
    if let (Ok(set_point), Ok(min), Ok(max)) = (
        draft.temperature_set_point.trim().parse::<i32>(),
        draft.temperature_min.trim().parse::<i32>(),
        draft.temperature_max.trim().parse::<i32>(),
    ) {
        if set_point < min || set_point > max {
            errors.push("temperature_set_point_out_of_range");
        }
    }

    if draft.hazmat_required {
        if new_load_trimmed_value(&draft.hazmat_un_number).is_none() {
            errors.push("hazmat_un_number_required");
        } else if !new_load_hazmat_un_number_valid(&draft.hazmat_un_number) {
            errors.push("hazmat_un_number_invalid");
        }
        if new_load_trimmed_value(&draft.hazmat_class).is_none() {
            errors.push("hazmat_class_required");
        } else if !new_load_hazmat_class_valid(&draft.hazmat_class) {
            errors.push("hazmat_class_invalid");
        }
        if new_load_trimmed_value(&draft.hazmat_packing_group).is_none() {
            errors.push("hazmat_packing_group_required");
        } else if !new_load_hazmat_packing_group_valid(&draft.hazmat_packing_group) {
            errors.push("hazmat_packing_group_invalid");
        }
        if new_load_trimmed_value(&draft.hazmat_quantity).is_none() {
            errors.push("hazmat_quantity_required");
        }
        if new_load_trimmed_value(&draft.hazmat_emergency_contact).is_none() {
            errors.push("hazmat_emergency_contact_required");
        }
    }

    errors.sort_unstable();
    errors.dedup();
    errors
}

fn new_load_equipment_payload(draft: &NewLoadDraft) -> Vec<(String, String)> {
    let mut payload = Vec::new();

    for (key, value) in [
        ("equipment_type", draft.equipment_type.as_str()),
        ("length_ft", draft.equipment_length_ft.as_str()),
        (
            "weight_lbs",
            if draft.weight_lbs.trim().is_empty() {
                draft.weight.as_str()
            } else {
                draft.weight_lbs.as_str()
            },
        ),
        (
            "temperature_set_point",
            draft.temperature_set_point.as_str(),
        ),
        ("temperature_min", draft.temperature_min.as_str()),
        ("temperature_max", draft.temperature_max.as_str()),
        ("temperature_unit", draft.temperature_unit.as_str()),
        ("hazmat_un_number", draft.hazmat_un_number.as_str()),
        ("hazmat_class", draft.hazmat_class.as_str()),
        ("hazmat_packing_group", draft.hazmat_packing_group.as_str()),
        ("hazmat_quantity", draft.hazmat_quantity.as_str()),
        (
            "hazmat_emergency_contact",
            draft.hazmat_emergency_contact.as_str(),
        ),
        ("special_requirements", draft.special_handling.as_str()),
    ] {
        if let Some(value) = new_load_trimmed_value(value) {
            payload.push((key.to_string(), value.to_string()));
        }
    }

    if draft.team_required {
        payload.push(("team_required".to_string(), "true".to_string()));
    }
    if draft.reefer_required {
        payload.push(("reefer_required".to_string(), "true".to_string()));
    }
    if draft.hazmat_required {
        payload.push(("hazmat_required".to_string(), "true".to_string()));
    }

    payload.sort_by(|left, right| {
        let order = [
            "equipment_type",
            "length_ft",
            "weight_lbs",
            "reefer_required",
            "temperature_set_point",
            "temperature_min",
            "temperature_max",
            "temperature_unit",
            "team_required",
            "hazmat_required",
            "hazmat_un_number",
            "hazmat_class",
            "hazmat_packing_group",
            "hazmat_quantity",
            "hazmat_emergency_contact",
            "special_requirements",
        ];
        let left_index = order
            .iter()
            .position(|key| key == &left.0)
            .unwrap_or(order.len());
        let right_index = order
            .iter()
            .position(|key| key == &right.0)
            .unwrap_or(order.len());
        left_index.cmp(&right_index).then(left.0.cmp(&right.0))
    });
    payload
}

fn new_load_equipment_dispatch_blockers(draft: &NewLoadDraft) -> Vec<String> {
    let errors = new_load_equipment_errors(draft);
    let mut blockers = Vec::new();

    if errors.iter().any(|error| {
        matches!(
            *error,
            "equipment_type_required"
                | "length_ft_invalid"
                | "weight_lbs_invalid"
                | "temperature_invalid"
                | "temperature_range_invalid"
                | "temperature_unit_required"
                | "temperature_unit_invalid"
                | "temperature_set_point_required"
                | "temperature_set_point_out_of_range"
        )
    }) {
        blockers.push("Equipment requirement incomplete".to_string());
    }
    if errors.iter().any(|error| error.starts_with("hazmat_")) {
        blockers.push("Hazmat compliance incomplete".to_string());
    }

    blockers
}

fn new_load_can_view_financials(permissions: &[String]) -> bool {
    has_load_permission(permissions, "loads.accounting")
}

fn new_load_permission_policy(permissions: &[String]) -> NewLoadPermissionPolicy {
    let can_create_load = has_load_permission(permissions, "loads.create");
    let can_view_accounting = has_load_permission(permissions, "loads.accounting");
    let can_manage_documents = has_load_permission(permissions, "loads.documents");
    let can_prepare_stloads = has_load_permission(permissions, "loads.stloads");
    let can_view_admin_controls = has_load_permission(permissions, "loads.admin");
    let mut hidden_sections = Vec::new();
    let mut hidden_controls = Vec::new();

    if !can_create_load {
        hidden_controls.push("new_load");
        hidden_controls.push("create");
        hidden_sections.push("workspace");
    }
    if !can_view_accounting {
        hidden_sections.push("financials");
    }
    if !can_manage_documents {
        hidden_sections.push("documents");
    }
    if !can_prepare_stloads {
        hidden_sections.push("stloads");
    }
    if !can_view_admin_controls {
        hidden_sections.push("admin");
    }

    NewLoadPermissionPolicy {
        can_open_workspace: can_create_load,
        can_create_load,
        can_view_accounting,
        can_manage_documents,
        can_prepare_stloads,
        can_view_admin_controls,
        hidden_sections,
        hidden_controls,
        create_denial_code: (!can_create_load).then_some("loads_permission_forbidden"),
    }
}

fn new_load_can_manage_documents(permissions: &[String]) -> bool {
    new_load_permission_policy(permissions).can_manage_documents
}

fn new_load_decimal_value(value: &str) -> Option<i64> {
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

fn new_load_optional_money_valid(value: &str) -> bool {
    value.trim().is_empty() || new_load_decimal_value(value).is_some()
}

fn new_load_currency(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        return Some("USD".to_string());
    }
    let upper = value.to_ascii_uppercase();
    (upper.len() == 3 && upper.chars().all(|ch| ch.is_ascii_uppercase())).then_some(upper)
}

fn new_load_financial_errors(draft: &NewLoadDraft) -> Vec<&'static str> {
    let mut errors = Vec::new();
    let has_financial_fields = [
        draft.customer_rate.as_str(),
        draft.carrier_cost.as_str(),
        draft.fuel_surcharge.as_str(),
        draft.detention_expectation.as_str(),
        draft.layover_expectation.as_str(),
        draft.lumper_expectation.as_str(),
        draft.tolls_expectation.as_str(),
        draft.other_accessorial_expectation.as_str(),
        draft.accessorial_expectations.as_str(),
        draft.currency.as_str(),
    ]
    .into_iter()
    .any(|value| new_load_trimmed_value(value).is_some());

    if has_financial_fields && new_load_trimmed_value(&draft.customer_rate).is_none() {
        errors.push("customer_rate_required");
    }
    if has_financial_fields && new_load_trimmed_value(&draft.carrier_cost).is_none() {
        errors.push("carrier_cost_required");
    }
    if !new_load_optional_money_valid(&draft.customer_rate) {
        errors.push("customer_rate_invalid");
    }
    if !new_load_optional_money_valid(&draft.carrier_cost) {
        errors.push("carrier_cost_invalid");
    }
    if !new_load_optional_money_valid(&draft.fuel_surcharge) {
        errors.push("fuel_surcharge_invalid");
    }
    if !new_load_optional_money_valid(&draft.detention_expectation) {
        errors.push("detention_expectation_invalid");
    }
    if !new_load_optional_money_valid(&draft.layover_expectation) {
        errors.push("layover_expectation_invalid");
    }
    if !new_load_optional_money_valid(&draft.lumper_expectation) {
        errors.push("lumper_expectation_invalid");
    }
    if !new_load_optional_money_valid(&draft.tolls_expectation) {
        errors.push("tolls_expectation_invalid");
    }
    if !new_load_optional_money_valid(&draft.other_accessorial_expectation) {
        errors.push("other_accessorial_expectation_invalid");
    }
    if new_load_currency(&draft.currency).is_none() {
        errors.push("currency_invalid");
    }
    errors
}

fn new_load_financial_payload(
    draft: &NewLoadDraft,
    permissions: &[String],
) -> Vec<(String, String)> {
    if !new_load_can_view_financials(permissions) {
        return Vec::new();
    }

    let mut payload = Vec::new();
    for (key, value) in [
        ("customer_rate", draft.customer_rate.as_str()),
        ("carrier_cost", draft.carrier_cost.as_str()),
        ("fuel_surcharge", draft.fuel_surcharge.as_str()),
        (
            "detention_expectation",
            draft.detention_expectation.as_str(),
        ),
        ("layover_expectation", draft.layover_expectation.as_str()),
        ("lumper_expectation", draft.lumper_expectation.as_str()),
        ("tolls_expectation", draft.tolls_expectation.as_str()),
        (
            "other_accessorial_expectation",
            draft.other_accessorial_expectation.as_str(),
        ),
        (
            "accessorial_expectations",
            draft.accessorial_expectations.as_str(),
        ),
    ] {
        if let Some(value) = new_load_trimmed_value(value) {
            payload.push((key.to_string(), value.to_string()));
        }
    }
    if let Some(currency) = new_load_currency(&draft.currency) {
        if !payload.is_empty() {
            payload.push(("currency".to_string(), currency));
        }
    }
    payload
}

fn new_load_margin_preview(draft: &NewLoadDraft, permissions: &[String]) -> Option<String> {
    if !new_load_can_view_financials(permissions) {
        return None;
    }
    let customer_rate = new_load_decimal_value(&draft.customer_rate)?;
    let carrier_cost = new_load_decimal_value(&draft.carrier_cost)?;
    let fuel = if draft.fuel_surcharge.trim().is_empty() {
        0
    } else {
        new_load_decimal_value(&draft.fuel_surcharge)?
    };
    let currency = new_load_currency(&draft.currency)?;
    let margin_cents = customer_rate.checked_sub(carrier_cost)?.checked_sub(fuel)?;
    Some(format!(
        "{}.{:02} {}",
        margin_cents / 100,
        margin_cents.abs() % 100,
        currency
    ))
}

fn new_load_margin_preview_label(draft: &NewLoadDraft, permissions: &[String]) -> String {
    if !new_load_can_view_financials(permissions) {
        return "Not permitted".to_string();
    }
    new_load_margin_preview(draft, permissions)
        .map(|preview| format!("{preview} non-posted"))
        .unwrap_or_else(|| "Not posted".to_string())
}

fn new_load_carrier_assignment_state(value: &str) -> &'static str {
    match value.trim().to_ascii_lowercase().as_str() {
        "selected" | "assigned" | "covered" => "selected",
        "dispatch_ready" | "dispatch-ready" | "ready" => "dispatch_ready",
        _ => "unassigned",
    }
}

fn new_load_carrier_compliance_state(value: &str) -> Option<&'static str> {
    match value.trim().to_ascii_lowercase().as_str() {
        "" => None,
        "eligible" | "approved" | "compliant" | "ok" => Some("eligible"),
        "pending" | "review" | "needs_review" | "needs-review" => Some("pending"),
        "failed" | "blocked" | "ineligible" | "expired" => Some("failed"),
        _ => Some("pending"),
    }
}

fn new_load_carrier_equipment_matches(draft: &NewLoadDraft) -> bool {
    let Some(required) = new_load_trimmed_value(&draft.equipment_type) else {
        return true;
    };
    let Some(carrier_equipment) = new_load_trimmed_value(&draft.carrier_equipment) else {
        return false;
    };
    carrier_equipment
        .to_ascii_lowercase()
        .contains(&required.to_ascii_lowercase())
}

fn new_load_carrier_assignment_errors(draft: &NewLoadDraft) -> Vec<&'static str> {
    let mut errors = Vec::new();
    let state = new_load_carrier_assignment_state(&draft.carrier_assignment_state);

    if state == "dispatch_ready" {
        if new_load_trimmed_value(&draft.carrier).is_none() {
            errors.push("carrier_required");
        }
        if !new_load_carrier_equipment_matches(draft) {
            errors.push("carrier_equipment_mismatch");
        }
        match new_load_carrier_compliance_state(&draft.carrier_compliance_state) {
            Some("eligible") => {}
            Some("failed") => errors.push("carrier_compliance_failed"),
            _ => errors.push("carrier_compliance_missing"),
        }
    }

    errors
}

fn new_load_carrier_dispatch_blockers(draft: &NewLoadDraft) -> Vec<String> {
    new_load_carrier_assignment_errors(draft)
        .into_iter()
        .map(|error| match error {
            "carrier_required" => "Carrier missing",
            "carrier_equipment_mismatch" => "Carrier equipment mismatch",
            "carrier_compliance_failed" => "Carrier compliance failed",
            "carrier_compliance_missing" => "Carrier compliance missing",
            _ => "Carrier assignment blocked",
        })
        .map(str::to_string)
        .collect()
}

fn new_load_carrier_assignment_payload(draft: &NewLoadDraft) -> Vec<(String, String)> {
    let mut payload = Vec::new();
    let state = new_load_carrier_assignment_state(&draft.carrier_assignment_state);
    payload.push(("carrier_assignment_state".to_string(), state.to_string()));

    for (key, value) in [
        ("carrier", draft.carrier.as_str()),
        ("driver_contact", draft.driver_contact.as_str()),
        ("carrier_contact", draft.carrier_contact.as_str()),
        ("carrier_equipment", draft.carrier_equipment.as_str()),
    ] {
        if let Some(value) = new_load_trimmed_value(value) {
            payload.push((key.to_string(), value.to_string()));
        }
    }
    if let Some(compliance) = new_load_carrier_compliance_state(&draft.carrier_compliance_state) {
        payload.push((
            "carrier_compliance_state".to_string(),
            compliance.to_string(),
        ));
    }

    payload
}

fn new_load_document_kind(value: &str) -> Option<String> {
    let normalized = value.trim().to_ascii_lowercase().replace([' ', '-'], "_");
    let normalized = match normalized.as_str() {
        "" => return None,
        "bill_of_lading" | "bol" => "bol".to_string(),
        "proof_of_delivery" | "pod" => "pod".to_string(),
        "rate_confirmation" | "rate_confirm" | "ratecon" => "rate_confirmation".to_string(),
        "lumper" | "lumper_receipt" => "lumper_receipt".to_string(),
        "hazmat" | "hazmat_certificate" | "hazmat_certification" => {
            "hazmat_certification".to_string()
        }
        other => other.to_string(),
    };
    (normalized.len() <= 64
        && normalized
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_'))
    .then_some(normalized)
}

fn new_load_document_label(kind: &str) -> String {
    match new_load_document_kind(kind).as_deref() {
        Some("bol") => "BOL".to_string(),
        Some("pod") => "POD".to_string(),
        Some("rate_confirmation") => "Rate confirmation".to_string(),
        Some("customer_confirmation") => "Customer confirmation".to_string(),
        Some("invoice_packet") => "Invoice packet".to_string(),
        Some("lumper_receipt") => "Lumper receipt".to_string(),
        Some("hazmat_certification") => "Hazmat certification".to_string(),
        Some(value) => value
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
        None => "Document".to_string(),
    }
}

fn new_load_push_document_kind(required: &mut Vec<String>, kind: String) {
    if !required.contains(&kind) {
        required.push(kind);
    }
}

fn new_load_draft_document_tokens(draft: &NewLoadDraft) -> Vec<&str> {
    draft
        .required_documents
        .split([',', '\n', ';'])
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .collect()
}

fn new_load_invalid_document_tokens(draft: &NewLoadDraft) -> Vec<String> {
    new_load_draft_document_tokens(draft)
        .into_iter()
        .filter(|token| new_load_document_kind(token).is_none())
        .map(str::to_string)
        .collect()
}

fn new_load_document_requirements(
    draft: &NewLoadDraft,
    config: Option<&NewLoadRequirementConfig>,
) -> Vec<String> {
    let mut required = Vec::new();

    if let Some(config) = config {
        for kind in config
            .required_documents
            .iter()
            .filter_map(|value| new_load_document_kind(value))
        {
            new_load_push_document_kind(&mut required, kind);
        }
    }

    for kind in new_load_draft_document_tokens(draft)
        .into_iter()
        .filter_map(new_load_document_kind)
    {
        new_load_push_document_kind(&mut required, kind);
    }

    if required.is_empty() && config.is_none() {
        required.extend(
            ["bol", "pod", "rate_confirmation"]
                .into_iter()
                .map(str::to_string),
        );
    }
    if draft.hazmat_required {
        let hazmat = "hazmat_certification".to_string();
        new_load_push_document_kind(&mut required, hazmat);
    }
    required
}

fn new_load_generated_document_base_kinds() -> Vec<String> {
    [
        "bol",
        "rate_confirmation",
        "customer_confirmation",
        "pod",
        "invoice_packet",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

fn new_load_document_readiness_items(
    draft: &NewLoadDraft,
    config: Option<&NewLoadRequirementConfig>,
) -> Vec<(String, String)> {
    new_load_generated_document_rows(draft, config)
        .into_iter()
        .map(|row| (row.label, row.state.to_string()))
        .collect()
}

fn new_load_generated_document_source(kind: &str, required: &[String]) -> &'static str {
    match kind {
        "bol" => "Load draft",
        "rate_confirmation" => "Carrier assignment",
        "customer_confirmation" => "Customer rules",
        "pod" => "Delivery lifecycle",
        "invoice_packet" => "Billing readiness",
        _ if required.iter().any(|required_kind| required_kind == kind) => "Customer requirement",
        _ => "Template",
    }
}

fn new_load_generated_document_state(
    draft: &NewLoadDraft,
    kind: &str,
    required: &[String],
) -> &'static str {
    if !required.contains(&kind.to_string())
        && !new_load_generated_document_base_kinds()
            .iter()
            .any(|base| base == kind)
    {
        return "Needs review";
    }

    match kind {
        "pod" => "Available after delivery",
        "invoice_packet" => {
            if new_load_trimmed_value(&draft.customer_rate).is_some()
                && new_load_trimmed_value(&draft.carrier_cost).is_some()
                && new_load_financial_errors(draft).is_empty()
            {
                "Ready"
            } else {
                "Available after billing review"
            }
        }
        "rate_confirmation" => {
            if new_load_trimmed_value(&draft.carrier).is_some()
                || new_load_carrier_assignment_state(&draft.carrier_assignment_state)
                    == "dispatch_ready"
            {
                "Ready"
            } else {
                "Waiting on carrier"
            }
        }
        "bol" | "customer_confirmation" => {
            if new_load_trimmed_value(&draft.customer).is_none() {
                "Waiting on customer"
            } else if new_load_lane_errors(draft)
                .into_iter()
                .any(|error| matches!(error, "origin_required" | "destination_required"))
            {
                "Waiting on stops"
            } else {
                "Ready"
            }
        }
        _ => {
            if new_load_trimmed_value(&draft.customer).is_none() {
                "Waiting on customer"
            } else {
                "Needs review"
            }
        }
    }
}

fn new_load_generated_document_action(state: &str) -> &'static str {
    match state {
        "Ready" | "Generated" | "Needs review" => "Preview",
        "Available after delivery" => "After delivery",
        "Available after billing review" => "After billing review",
        "Waiting on customer" => "Finish customer",
        "Waiting on carrier" => "Assign carrier",
        "Waiting on stops" => "Finish stops",
        _ => "Review",
    }
}

fn new_load_generated_document_disabled_reason(state: &str) -> &'static str {
    match state {
        "Ready" | "Generated" | "Needs review" => "",
        "Available after delivery" => "Available after delivery",
        "Available after billing review" => "Complete billing details first",
        "Waiting on customer" => "Enter customer and lane details first",
        "Waiting on carrier" => "Assign a carrier first",
        "Waiting on stops" => "Complete origin and destination first",
        _ => "Document is not ready",
    }
}

fn new_load_generated_document_rows(
    draft: &NewLoadDraft,
    config: Option<&NewLoadRequirementConfig>,
) -> Vec<NewLoadGeneratedDocumentRow> {
    let mut kinds = new_load_generated_document_base_kinds();
    let required = new_load_document_requirements(draft, config);
    for kind in &required {
        new_load_push_document_kind(&mut kinds, kind.clone());
    }
    kinds
        .into_iter()
        .map(|kind| {
            let state = new_load_generated_document_state(draft, &kind, &required);
            NewLoadGeneratedDocumentRow {
                label: new_load_document_label(&kind),
                source: new_load_generated_document_source(&kind, &required),
                last_updated: "Draft",
                action: new_load_generated_document_action(state),
                disabled_reason: new_load_generated_document_disabled_reason(state),
                state,
                kind,
            }
        })
        .collect::<Vec<_>>()
}

fn new_load_document_preview_template_available(kind: &str) -> bool {
    matches!(
        kind,
        "bol"
            | "rate_confirmation"
            | "customer_confirmation"
            | "pod"
            | "invoice_packet"
            | "lumper_receipt"
            | "hazmat_certification"
    )
}

fn new_load_preview_checksum(values: &[&str]) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for value in values {
        for byte in value.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        hash ^= 0xff;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn new_load_document_preview_source_signature(draft: &NewLoadDraft, kind: &str) -> String {
    let checksum = new_load_preview_checksum(&[
        kind,
        draft.load_number.as_str(),
        draft.customer.as_str(),
        draft.origin.as_str(),
        draft.destination.as_str(),
        draft.pickup_window.as_str(),
        draft.delivery_window.as_str(),
        draft.equipment_type.as_str(),
        draft.carrier.as_str(),
        draft.carrier_assignment_state.as_str(),
        draft.customer_rate.as_str(),
        draft.carrier_cost.as_str(),
        draft.fuel_surcharge.as_str(),
        draft.internal_notes.as_str(),
        draft.customer_contact.as_str(),
        draft.carrier_contact.as_str(),
        draft.driver_contact.as_str(),
    ]);
    format!("new-load-preview-v1:{kind}:{checksum:016x}")
}

fn new_load_document_preview_route(kind: &str) -> String {
    format!("/loads/new#document-preview-{kind}")
}

fn new_load_document_preview_status(draft: &NewLoadDraft, kind: &str) -> &'static str {
    let Some(kind) = new_load_document_kind(kind) else {
        return "Preview unavailable";
    };
    let Some(preview) = draft
        .document_previews
        .iter()
        .find(|preview| preview.document_kind == kind)
    else {
        return "Not previewed";
    };
    if preview.source_signature == new_load_document_preview_source_signature(draft, &kind) {
        "Preview current"
    } else {
        "Preview stale"
    }
}

fn new_load_preview_field(label: &str, value: impl Into<String>) -> NewLoadDocumentPreviewField {
    NewLoadDocumentPreviewField {
        label: label.to_string(),
        value: value.into(),
    }
}

fn new_load_document_preview_fields(
    draft: &NewLoadDraft,
    kind: &str,
    permissions: &[String],
) -> Vec<NewLoadDocumentPreviewField> {
    let mut fields = vec![
        new_load_preview_field(
            "Load",
            new_load_trimmed_value(&draft.load_number).unwrap_or("-"),
        ),
        new_load_preview_field(
            "Customer",
            new_load_trimmed_value(&draft.customer).unwrap_or("-"),
        ),
        new_load_preview_field(
            "Lane",
            match (
                new_load_trimmed_value(&draft.origin),
                new_load_trimmed_value(&draft.destination),
            ) {
                (Some(origin), Some(destination)) => format!("{origin} to {destination}"),
                _ => "-".to_string(),
            },
        ),
        new_load_preview_field(
            "Carrier",
            new_load_trimmed_value(&draft.carrier).unwrap_or("Unassigned"),
        ),
    ];

    if kind == "rate_confirmation" || kind == "invoice_packet" {
        if new_load_can_view_financials(permissions) {
            fields.push(new_load_preview_field(
                "Customer rate",
                new_load_trimmed_value(&draft.customer_rate).unwrap_or("-"),
            ));
            fields.push(new_load_preview_field(
                "Carrier cost",
                new_load_trimmed_value(&draft.carrier_cost).unwrap_or("-"),
            ));
        } else {
            fields.push(new_load_preview_field("Financials", "[redacted]"));
        }
    }

    if new_load_trimmed_value(&draft.customer_contact).is_some()
        || new_load_trimmed_value(&draft.carrier_contact).is_some()
        || new_load_trimmed_value(&draft.driver_contact).is_some()
        || new_load_trimmed_value(&draft.internal_notes).is_some()
    {
        fields.push(new_load_preview_field("Restricted fields", "[redacted]"));
    }

    fields
}

fn new_load_generate_document_preview(
    draft: &mut NewLoadDraft,
    kind: &str,
    permissions: &[String],
    config: Option<&NewLoadRequirementConfig>,
) -> Result<NewLoadDocumentPreviewMetadata, &'static str> {
    if !new_load_can_manage_documents(permissions) {
        return Err("document_preview_not_permitted");
    }
    let kind = new_load_document_kind(kind).ok_or("document_type_invalid")?;
    let document_known = new_load_generated_document_rows(draft, config)
        .into_iter()
        .any(|row| row.kind == kind);
    if !document_known {
        return Err("document_not_available");
    }
    if !new_load_document_preview_template_available(&kind) {
        return Err("document_template_missing");
    }

    let financial_values_redacted = matches!(kind.as_str(), "rate_confirmation" | "invoice_packet")
        && !new_load_can_view_financials(permissions);
    let restricted_values_redacted = new_load_trimmed_value(&draft.customer_contact).is_some()
        || new_load_trimmed_value(&draft.carrier_contact).is_some()
        || new_load_trimmed_value(&draft.driver_contact).is_some()
        || new_load_trimmed_value(&draft.internal_notes).is_some();
    let preview = NewLoadDocumentPreviewMetadata {
        document_kind: kind.clone(),
        label: new_load_document_label(&kind),
        preview_route: new_load_document_preview_route(&kind),
        state: "Draft preview".to_string(),
        source_signature: new_load_document_preview_source_signature(draft, &kind),
        financial_values_redacted,
        restricted_values_redacted,
        final_document_created: false,
        fields: new_load_document_preview_fields(draft, &kind, permissions),
    };
    draft
        .document_previews
        .retain(|existing| existing.document_kind != kind);
    draft.document_previews.push(preview.clone());
    Ok(preview)
}

fn new_load_generated_document_template_id(kind: &str) -> Option<String> {
    let kind = new_load_document_kind(kind)?;
    new_load_document_preview_template_available(&kind)
        .then(|| format!("new-load-{kind}-v1").replace('_', "-"))
}

fn new_load_generated_document_source_signature(draft: &NewLoadDraft, kind: &str) -> String {
    new_load_document_preview_source_signature(draft, kind)
        .replace("new-load-preview", "new-load-generated")
}

fn new_load_generated_document_metadata_value(
    draft: &NewLoadDraft,
    kind: &str,
    permissions: &[String],
    config: Option<&NewLoadRequirementConfig>,
) -> Option<serde_json::Value> {
    if !new_load_can_manage_documents(permissions) {
        return None;
    }
    let kind = new_load_document_kind(kind)?;
    let row = new_load_generated_document_rows(draft, config)
        .into_iter()
        .find(|row| row.kind == kind && row.state == "Ready")?;
    let template_id = new_load_generated_document_template_id(&kind)?;
    let mut document = serde_json::Map::new();
    document.insert(
        "document_kind".to_string(),
        serde_json::Value::String(kind.clone()),
    );
    document.insert("label".to_string(), serde_json::Value::String(row.label));
    document.insert(
        "template_id".to_string(),
        serde_json::Value::String(template_id),
    );
    document.insert(
        "version".to_string(),
        serde_json::Value::Number(serde_json::Number::from(1)),
    );
    document.insert(
        "state".to_string(),
        serde_json::Value::String("ready_to_generate".to_string()),
    );
    document.insert(
        "source_signature".to_string(),
        serde_json::Value::String(new_load_generated_document_source_signature(draft, &kind)),
    );
    document.insert(
        "generation_route".to_string(),
        serde_json::Value::String(NEW_LOAD_DOCUMENTS_ATTACH_CONTRACT.to_string()),
    );
    document.insert(
        "visibility_route".to_string(),
        serde_json::Value::String("/documents?entity_type=load&entity_id=:load_id".to_string()),
    );
    document.insert(
        "duplicate_policy".to_string(),
        serde_json::Value::String("new_version_requires_reason".to_string()),
    );
    if let Some(customer_id) = new_load_trimmed_value(&draft.customer_id) {
        document.insert(
            "customer_id".to_string(),
            serde_json::Value::String(customer_id.to_string()),
        );
    }
    if let Some(carrier_id) = new_load_trimmed_value(&draft.carrier_id) {
        document.insert(
            "carrier_id".to_string(),
            serde_json::Value::String(carrier_id.to_string()),
        );
    }
    Some(serde_json::Value::Object(document))
}

fn new_load_generated_document_metadata_values(
    draft: &NewLoadDraft,
    permissions: &[String],
    config: Option<&NewLoadRequirementConfig>,
) -> Vec<serde_json::Value> {
    new_load_generated_document_rows(draft, config)
        .into_iter()
        .filter_map(|row| {
            new_load_generated_document_metadata_value(draft, &row.kind, permissions, config)
        })
        .collect()
}

fn new_load_generated_document_library_records(
    load_id: &str,
    audit_reference: &str,
    draft: &NewLoadDraft,
    permissions: &[String],
    config: Option<&NewLoadRequirementConfig>,
) -> Result<Vec<NewLoadGeneratedDocumentLibraryRecord>, &'static str> {
    if !new_load_can_manage_documents(permissions) {
        return Err("document_generation_not_permitted");
    }
    let load_id = new_load_trimmed_value(load_id).ok_or("load_id_required")?;
    let audit_reference =
        new_load_trimmed_value(audit_reference).ok_or("audit_reference_required")?;
    Ok(new_load_generated_document_rows(draft, config)
        .into_iter()
        .filter(|row| row.state == "Ready")
        .filter_map(|row| {
            let template_id = new_load_generated_document_template_id(&row.kind)?;
            Some(NewLoadGeneratedDocumentLibraryRecord {
                load_id: load_id.to_string(),
                customer_id: new_load_trimmed_value(&draft.customer_id).map(str::to_string),
                carrier_id: new_load_trimmed_value(&draft.carrier_id).map(str::to_string),
                document_kind: row.kind.clone(),
                label: row.label,
                template_id,
                version: 1,
                state: "generated".to_string(),
                source_signature: new_load_generated_document_source_signature(draft, &row.kind),
                generation_route: NEW_LOAD_DOCUMENTS_ATTACH_CONTRACT.to_string(),
                documents_tab_route: format!("/documents?entity_type=load&entity_id={load_id}"),
                duplicate_policy: "new_version_requires_reason".to_string(),
                audit_reference: audit_reference.to_string(),
                created_at: browser_utc_now_rfc3339(),
            })
        })
        .collect())
}

fn new_load_generated_document_duplicate_decision(
    existing: &[NewLoadGeneratedDocumentLibraryRecord],
    kind: &str,
    reason: Option<&str>,
    permissions: &[String],
) -> Result<NewLoadGeneratedDocumentDuplicateDecision, &'static str> {
    if !new_load_can_manage_documents(permissions) {
        return Err("document_generation_not_permitted");
    }
    let kind = new_load_document_kind(kind).ok_or("document_type_invalid")?;
    let existing_versions = existing
        .iter()
        .filter(|record| record.document_kind == kind)
        .map(|record| record.version)
        .collect::<Vec<_>>();
    if existing_versions.is_empty() {
        return Ok(NewLoadGeneratedDocumentDuplicateDecision {
            document_kind: kind,
            next_version: 1,
            reason: String::new(),
        });
    }
    let reason = reason
        .and_then(new_load_trimmed_value)
        .ok_or("document_generation_reason_required")?;
    Ok(NewLoadGeneratedDocumentDuplicateDecision {
        document_kind: kind,
        next_version: existing_versions.into_iter().max().unwrap_or(0) + 1,
        reason: reason.to_string(),
    })
}

fn new_load_generated_documents_visible_for_load(
    records: &[NewLoadGeneratedDocumentLibraryRecord],
    load_id: &str,
) -> bool {
    let Some(load_id) = new_load_trimmed_value(load_id) else {
        return false;
    };
    records.iter().any(|record| record.load_id == load_id)
}

fn new_load_safe_filename_slug(value: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = false;
    for ch in value.trim().to_ascii_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch);
            last_dash = false;
        } else if !last_dash {
            slug.push('-');
            last_dash = true;
        }
    }
    let slug = slug.trim_matches('-').to_string();
    if slug.is_empty() {
        "document".to_string()
    } else {
        slug
    }
}

fn new_load_export_timestamp_slug(value: &str) -> String {
    let slug = new_load_safe_filename_slug(value);
    if slug == "document" {
        "timestamp-pending".to_string()
    } else {
        slug
    }
}

fn new_load_generated_document_export_formats(kind: &str) -> Vec<&'static str> {
    match new_load_document_kind(kind).as_deref() {
        Some("bol" | "rate_confirmation" | "customer_confirmation" | "pod") => vec!["pdf", "docx"],
        Some("invoice_packet") => vec!["pdf", "xlsx"],
        Some(_) => vec!["pdf"],
        None => Vec::new(),
    }
}

fn new_load_generated_document_export_content_type(format: &str) -> Option<&'static str> {
    match format.trim().to_ascii_lowercase().as_str() {
        "pdf" => Some("application/pdf"),
        "docx" => Some("application/vnd.openxmlformats-officedocument.wordprocessingml.document"),
        "xlsx" => Some("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
        _ => None,
    }
}

fn new_load_generated_document_export_extension(format: &str) -> Option<&'static str> {
    match format.trim().to_ascii_lowercase().as_str() {
        "pdf" => Some("pdf"),
        "docx" => Some("docx"),
        "xlsx" => Some("xlsx"),
        _ => None,
    }
}

fn new_load_can_export_generated_documents(permissions: &[String]) -> bool {
    new_load_can_manage_documents(permissions) && has_load_permission(permissions, "loads.export")
}

fn new_load_generated_document_export_is_redacted(
    record: &NewLoadGeneratedDocumentLibraryRecord,
    permissions: &[String],
) -> bool {
    matches!(
        record.document_kind.as_str(),
        "rate_confirmation" | "invoice_packet"
    ) && !new_load_can_view_financials(permissions)
}

fn new_load_generated_document_export_filename(
    draft: &NewLoadDraft,
    record: &NewLoadGeneratedDocumentLibraryRecord,
    format: &str,
) -> Result<String, &'static str> {
    let extension = new_load_generated_document_export_extension(format)
        .ok_or("document_export_format_unsupported")?;
    let load = new_load_trimmed_value(&draft.load_number)
        .map(new_load_safe_filename_slug)
        .unwrap_or_else(|| new_load_safe_filename_slug(&record.load_id));
    let customer = new_load_trimmed_value(&draft.customer)
        .map(new_load_safe_filename_slug)
        .unwrap_or_else(|| "customer".to_string());
    let kind = new_load_safe_filename_slug(&record.document_kind);
    let timestamp = new_load_export_timestamp_slug(&record.created_at);
    Ok(format!(
        "{load}_{customer}_{kind}_v{}_{timestamp}.{extension}",
        record.version
    ))
}

fn new_load_generated_document_packet_export_filename(
    draft: &NewLoadDraft,
    record: &NewLoadGeneratedDocumentLibraryRecord,
    format: &str,
) -> Result<String, &'static str> {
    let extension = new_load_generated_document_export_extension(format)
        .ok_or("document_export_format_unsupported")?;
    let load = new_load_trimmed_value(&draft.load_number)
        .map(new_load_safe_filename_slug)
        .unwrap_or_else(|| new_load_safe_filename_slug(&record.load_id));
    let customer = new_load_trimmed_value(&draft.customer)
        .map(new_load_safe_filename_slug)
        .unwrap_or_else(|| "customer".to_string());
    let timestamp = new_load_export_timestamp_slug(&record.created_at);
    Ok(format!(
        "{load}_{customer}_generated-documents_packet_{timestamp}.{extension}"
    ))
}

fn new_load_generated_document_export_action(
    records: &[NewLoadGeneratedDocumentLibraryRecord],
    kind: &str,
    format: &str,
    draft: &NewLoadDraft,
    permissions: &[String],
) -> Result<NewLoadGeneratedDocumentExportAction, &'static str> {
    if !new_load_can_export_generated_documents(permissions) {
        return Err("document_export_not_permitted");
    }
    let kind = new_load_document_kind(kind).ok_or("document_type_invalid")?;
    let format = format.trim().to_ascii_lowercase();
    if !new_load_generated_document_export_formats(&kind).contains(&format.as_str()) {
        return Err("document_export_format_unsupported");
    }
    let content_type = new_load_generated_document_export_content_type(&format)
        .ok_or("document_export_format_unsupported")?;
    let record = records
        .iter()
        .find(|record| record.document_kind == kind)
        .ok_or("document_export_not_ready")?;
    let filename = new_load_generated_document_export_filename(draft, record, &format)?;
    Ok(NewLoadGeneratedDocumentExportAction {
        document_kind: kind,
        label: record.label.clone(),
        format: format.clone(),
        method: "POST",
        route: format!(
            "/api/loadboard/loads/{}/documents/{}/export?format={}",
            record.load_id, record.document_kind, format
        ),
        content_disposition: format!("attachment; filename=\"{filename}\""),
        filename,
        content_type: content_type.to_string(),
        redacted: new_load_generated_document_export_is_redacted(record, permissions),
        enabled: true,
        state: "Ready".to_string(),
    })
}

fn new_load_generated_document_packet_export_action(
    records: &[NewLoadGeneratedDocumentLibraryRecord],
    format: &str,
    draft: &NewLoadDraft,
    permissions: &[String],
) -> Result<NewLoadGeneratedDocumentPacketExportAction, &'static str> {
    if !new_load_can_export_generated_documents(permissions) {
        return Err("document_export_not_permitted");
    }
    let format = format.trim().to_ascii_lowercase();
    if format != "pdf" {
        return Err("document_export_format_unsupported");
    }
    let content_type = new_load_generated_document_export_content_type(&format)
        .ok_or("document_export_format_unsupported")?;
    let Some(first) = records.first() else {
        return Err("document_export_not_ready");
    };
    let filename = new_load_generated_document_packet_export_filename(draft, first, &format)?;
    Ok(NewLoadGeneratedDocumentPacketExportAction {
        format: format.clone(),
        method: "POST",
        route: format!(
            "/api/loadboard/loads/{}/documents/export-packet?format={}",
            first.load_id, format
        ),
        content_disposition: format!("attachment; filename=\"{filename}\""),
        filename,
        content_type: content_type.to_string(),
        redacted: records
            .iter()
            .any(|record| new_load_generated_document_export_is_redacted(record, permissions)),
        enabled: true,
        state: "Ready".to_string(),
        document_count: records.len(),
    })
}

fn new_load_generated_document_packet_export_empty_state(
    records: &[NewLoadGeneratedDocumentLibraryRecord],
    format: &str,
    draft: &NewLoadDraft,
    permissions: &[String],
) -> NewLoadGeneratedDocumentPacketExportAction {
    match new_load_generated_document_packet_export_action(records, format, draft, permissions) {
        Ok(action) => action,
        Err("document_export_not_ready") => NewLoadGeneratedDocumentPacketExportAction {
            format: format.trim().to_ascii_lowercase(),
            method: "POST",
            state: "No generated documents ready".to_string(),
            enabled: false,
            ..Default::default()
        },
        Err("document_export_not_permitted") => NewLoadGeneratedDocumentPacketExportAction {
            format: format.trim().to_ascii_lowercase(),
            method: "POST",
            state: "Not permitted".to_string(),
            enabled: false,
            ..Default::default()
        },
        Err(_) => NewLoadGeneratedDocumentPacketExportAction {
            format: format.trim().to_ascii_lowercase(),
            method: "POST",
            state: "Format not available".to_string(),
            enabled: false,
            ..Default::default()
        },
    }
}

fn new_load_generated_document_audit_actions() -> Vec<&'static str> {
    vec![
        "preview",
        "generate",
        "regenerate",
        "export",
        "send",
        "discard",
        "template_missing",
    ]
}

fn new_load_generated_document_audit_action(action: &str) -> Option<&'static str> {
    let action = action.trim();
    new_load_generated_document_audit_actions()
        .into_iter()
        .find(|candidate| *candidate == action)
}

fn new_load_generated_document_audit_route(
    action: &str,
    record: Option<&NewLoadGeneratedDocumentLibraryRecord>,
    kind: &str,
) -> String {
    match (action, record) {
        ("generate", Some(record)) => format!("/api/loadboard/loads/{}/documents", record.load_id),
        ("regenerate", Some(record)) => {
            format!(
                "/api/loadboard/loads/{}/documents/{}",
                record.load_id, record.document_kind
            )
        }
        ("export", Some(record)) => {
            format!(
                "/api/loadboard/loads/{}/documents/{}/export",
                record.load_id, record.document_kind
            )
        }
        ("send", Some(record)) => {
            format!(
                "/api/loadboard/loads/{}/documents/{}/send",
                record.load_id, record.document_kind
            )
        }
        _ => {
            let _ = kind;
            "/loads/new#generated-documents".to_string()
        }
    }
}

fn new_load_generated_document_changed_source_fields(
    draft: &NewLoadDraft,
    kind: &str,
) -> Vec<String> {
    let mut fields = Vec::new();
    if new_load_trimmed_value(&draft.load_number).is_some() {
        fields.push("load_number");
    }
    if new_load_trimmed_value(&draft.customer).is_some()
        || new_load_trimmed_value(&draft.customer_id).is_some()
    {
        fields.push("customer");
    }
    if new_load_trimmed_value(&draft.po_number).is_some()
        || new_load_trimmed_value(&draft.bol_number).is_some()
        || new_load_trimmed_value(&draft.pro_number).is_some()
        || new_load_trimmed_value(&draft.pickup_number).is_some()
        || new_load_trimmed_value(&draft.delivery_number).is_some()
        || new_load_trimmed_value(&draft.custom_references).is_some()
    {
        fields.push("references");
    }
    if new_load_trimmed_value(&draft.origin).is_some()
        || new_load_trimmed_value(&draft.destination).is_some()
        || new_load_trimmed_value(&draft.pickup_window).is_some()
        || new_load_trimmed_value(&draft.delivery_window).is_some()
    {
        fields.push("lane");
    }
    if new_load_trimmed_value(&draft.equipment_type).is_some() {
        fields.push("equipment");
    }
    if new_load_trimmed_value(&draft.carrier).is_some()
        || new_load_trimmed_value(&draft.carrier_id).is_some()
        || new_load_trimmed_value(&draft.carrier_assignment_state).is_some()
    {
        fields.push("carrier_assignment");
    }
    if new_load_trimmed_value(&draft.required_documents).is_some() {
        fields.push("required_documents");
    }
    if matches!(kind, "rate_confirmation" | "invoice_packet")
        && (new_load_trimmed_value(&draft.customer_rate).is_some()
            || new_load_trimmed_value(&draft.carrier_cost).is_some())
    {
        fields.push("financial_fields");
    }
    fields.sort_unstable();
    fields.dedup();
    fields.into_iter().map(str::to_string).collect()
}

fn new_load_generated_document_audit_event(
    action: &str,
    draft: &NewLoadDraft,
    record: Option<&NewLoadGeneratedDocumentLibraryRecord>,
    kind: &str,
    actor: &str,
    company: &str,
    reason: Option<&str>,
    correlation_id: &str,
    permissions: &[String],
) -> Result<NewLoadGeneratedDocumentAuditEvent, &'static str> {
    let action =
        new_load_generated_document_audit_action(action).ok_or("document_audit_action_invalid")?;
    let kind = new_load_document_kind(kind).ok_or("document_type_invalid")?;
    let actor = new_load_trimmed_value(actor).ok_or("document_audit_actor_required")?;
    let company = new_load_trimmed_value(company).ok_or("document_audit_company_required")?;
    let correlation_id =
        new_load_trimmed_value(correlation_id).ok_or("document_audit_correlation_required")?;
    if matches!(action, "export") {
        if !new_load_can_export_generated_documents(permissions) {
            return Err("document_audit_not_permitted");
        }
    } else if !new_load_can_manage_documents(permissions) {
        return Err("document_audit_not_permitted");
    }
    let record = record.filter(|record| record.document_kind == kind);
    let template_id = record
        .map(|record| record.template_id.clone())
        .or_else(|| new_load_generated_document_template_id(&kind));
    Ok(NewLoadGeneratedDocumentAuditEvent {
        action: action.to_string(),
        actor: actor.to_string(),
        company: company.to_string(),
        route: new_load_generated_document_audit_route(action, record, &kind),
        load_draft_id: new_load_trimmed_value(&draft.load_number)
            .map(new_load_safe_filename_slug)
            .map(|slug| format!("draft-{slug}")),
        load_id: record.map(|record| record.load_id.clone()),
        document_kind: kind.clone(),
        label: new_load_document_label(&kind),
        template_id,
        version: record.map(|record| record.version),
        changed_source_fields: new_load_generated_document_changed_source_fields(draft, &kind),
        reason: reason.and_then(new_load_trimmed_value).map(str::to_string),
        timestamp: browser_utc_now_rfc3339(),
        correlation_id: correlation_id.to_string(),
        audit_reference: record.map(|record| record.audit_reference.clone()),
        redaction_policy: "metadata_only_no_document_body_no_sensitive_values".to_string(),
    })
}

fn new_load_generated_document_history(
    events: &[NewLoadGeneratedDocumentAuditEvent],
    permissions: &[String],
) -> Result<Vec<NewLoadGeneratedDocumentHistoryItem>, &'static str> {
    if !new_load_can_manage_documents(permissions) {
        return Err("document_history_not_permitted");
    }
    Ok(events
        .iter()
        .map(|event| NewLoadGeneratedDocumentHistoryItem {
            action: event.action.clone(),
            label: event.label.clone(),
            route: event.route.clone(),
            load_draft_id: event.load_draft_id.clone(),
            load_id: event.load_id.clone(),
            document_kind: event.document_kind.clone(),
            template_id: event.template_id.clone(),
            version: event.version,
            reason: event.reason.clone(),
            timestamp: event.timestamp.clone(),
            correlation_id: event.correlation_id.clone(),
            audit_reference: event.audit_reference.clone(),
        })
        .collect())
}

fn new_load_document_errors(draft: &NewLoadDraft) -> Vec<&'static str> {
    let mut errors = Vec::new();
    if !new_load_invalid_document_tokens(draft).is_empty() {
        errors.push("invalid_required_document_type");
    }
    errors
}

fn new_load_document_dispatch_blockers(draft: &NewLoadDraft) -> Vec<String> {
    new_load_document_errors(draft)
        .into_iter()
        .map(|error| match error {
            _ => "Document readiness blocked",
        })
        .map(str::to_string)
        .collect()
}

fn new_load_document_payload(
    draft: &NewLoadDraft,
    config: Option<&NewLoadRequirementConfig>,
) -> Vec<(String, String)> {
    vec![
        (
            "required_documents".to_string(),
            new_load_document_requirements(draft, config).join(","),
        ),
        ("document_readiness".to_string(), "pending".to_string()),
        (
            "document_route".to_string(),
            "GET /api/loadboard/loads/:id/documents".to_string(),
        ),
    ]
}

fn new_load_document_requirements_plan() -> NewLoadDocumentRequirementsPlan {
    NewLoadDocumentRequirementsPlan {
        route: NEW_LOAD_REQUIREMENTS_ROUTE.to_string(),
        contract: NEW_LOAD_REQUIREMENTS_CONTRACT,
    }
}

fn new_load_document_post_create_routes() -> Vec<&'static str> {
    vec![
        NEW_LOAD_DOCUMENTS_READ_CONTRACT,
        NEW_LOAD_DOCUMENTS_ATTACH_CONTRACT,
        NEW_LOAD_DOCUMENTS_PATCH_CONTRACT,
        NEW_LOAD_DOCUMENTS_DELETE_CONTRACT,
    ]
}

fn new_load_issue(
    section: &'static str,
    field: &'static str,
    code: &'static str,
    severity: &'static str,
) -> NewLoadReviewItem {
    NewLoadReviewItem {
        section,
        field,
        code,
        severity,
    }
}

fn new_load_map_error(
    section: &'static str,
    code: &'static str,
) -> (&'static str, &'static str, &'static str) {
    let field = match code {
        "source_record_required" | "duplicate_tender_source" => "source_record_id",
        "load_number_required" => "load_number",
        "customer_required" | "customer_load_creation_blocked" => "customer",
        "reference_required" | "missing_required_reference" => "references",
        "contact_required" => "customer_contact",
        "origin_required" => "origin",
        "destination_required" => "destination",
        "pickup_at_required" => "pickup_window",
        "delivery_at_required" | "delivery_before_pickup" => "delivery_window",
        "invalid_timezone" => "facility_timezone",
        "invalid_appointment_state" => "appointment_state",
        "stop_location_required"
        | "stop_type_invalid"
        | "stop_window_invalid"
        | "stop_timezone_invalid"
        | "stop_appointment_state_invalid" => "additional_stops",
        "equipment_type_required" => "equipment_type",
        "length_ft_invalid" => "equipment_length_ft",
        "weight_lbs_invalid" => "weight_lbs",
        "temperature_invalid"
        | "temperature_range_invalid"
        | "temperature_unit_required"
        | "temperature_unit_invalid"
        | "temperature_set_point_required"
        | "temperature_set_point_out_of_range" => "temperature_range",
        "hazmat_un_number_required" | "hazmat_un_number_invalid" => "hazmat_un_number",
        "hazmat_class_required" | "hazmat_class_invalid" => "hazmat_class",
        "hazmat_packing_group_required" | "hazmat_packing_group_invalid" => "hazmat_packing_group",
        "hazmat_quantity_required" => "hazmat_quantity",
        "hazmat_emergency_contact_required" => "hazmat_emergency_contact",
        "customer_rate_required" | "customer_rate_invalid" => "customer_rate",
        "carrier_cost_required" | "carrier_cost_invalid" => "carrier_cost",
        "fuel_surcharge_invalid" => "fuel_surcharge",
        "detention_expectation_invalid" => "detention_expectation",
        "layover_expectation_invalid" => "layover_expectation",
        "lumper_expectation_invalid" => "lumper_expectation",
        "tolls_expectation_invalid" => "tolls_expectation",
        "other_accessorial_expectation_invalid" => "other_accessorial_expectation",
        "currency_invalid" => "currency",
        "carrier_required" => "carrier",
        "carrier_equipment_mismatch" => "carrier_equipment",
        "carrier_compliance_failed" | "carrier_compliance_missing" => "carrier_compliance_state",
        _ => "form",
    };
    let section = match code {
        "customer_required" | "customer_load_creation_blocked" => "Customer",
        "missing_required_reference" => "Identity",
        _ => section,
    };
    (section, field, code)
}

fn new_load_push_errors(
    issues: &mut Vec<NewLoadReviewItem>,
    section: &'static str,
    errors: Vec<&'static str>,
) {
    issues.extend(errors.into_iter().map(|code| {
        let (section, field, code) = new_load_map_error(section, code);
        new_load_issue(section, field, code, "blocker")
    }));
}

fn new_load_validation_blockers(
    draft: &NewLoadDraft,
    permissions: &[String],
) -> Vec<NewLoadReviewItem> {
    let mut issues = Vec::new();
    let policy = new_load_permission_policy(permissions);
    if !policy.can_create_load {
        issues.push(new_load_issue(
            "Permissions",
            "create",
            "loads_permission_forbidden",
            "blocker",
        ));
    }
    new_load_push_errors(&mut issues, "Intake", new_load_intake_errors(draft));
    new_load_push_errors(&mut issues, "Identity", new_load_identity_errors(draft));
    new_load_push_errors(
        &mut issues,
        "Identity",
        new_load_reference_rule_errors(draft, &draft.customer_required_reference_types),
    );
    if draft.customer_load_creation_blocked {
        issues.push(new_load_issue(
            "Customer",
            "customer",
            "customer_load_creation_blocked",
            "blocker",
        ));
    }
    new_load_push_errors(&mut issues, "Lane", new_load_lane_errors(draft));
    new_load_push_errors(&mut issues, "Equipment", new_load_equipment_errors(draft));
    new_load_push_errors(
        &mut issues,
        "Carrier",
        new_load_carrier_assignment_errors(draft),
    );
    if policy.can_manage_documents {
        new_load_push_errors(&mut issues, "Documents", new_load_document_errors(draft));
    }
    if policy.can_view_accounting {
        new_load_push_errors(&mut issues, "Financials", new_load_financial_errors(draft));
    }
    issues.sort_by(|left, right| {
        left.section
            .cmp(right.section)
            .then(left.field.cmp(right.field))
            .then(left.code.cmp(right.code))
    });
    issues.dedup();
    issues
}

fn new_load_validation_warnings(draft: &NewLoadDraft) -> Vec<NewLoadReviewItem> {
    let mut warnings = Vec::new();
    if new_load_trimmed_value(&draft.pickup_window).is_none() {
        warnings.push(new_load_issue(
            "Lane",
            "pickup_window",
            "pickup_window_missing",
            "warning",
        ));
    }
    if new_load_trimmed_value(&draft.delivery_window).is_none() {
        warnings.push(new_load_issue(
            "Lane",
            "delivery_window",
            "delivery_window_missing",
            "warning",
        ));
    }
    if !draft.customer_setup_warnings.is_empty() {
        warnings.push(new_load_issue(
            "Customer",
            "customer",
            "customer_setup_warning",
            "warning",
        ));
    }
    if new_load_carrier_assignment_state(&draft.carrier_assignment_state) == "unassigned" {
        warnings.push(new_load_issue(
            "Carrier",
            "carrier_assignment_state",
            "carrier_unassigned",
            "warning",
        ));
    }
    if new_load_trimmed_value(&draft.required_documents).is_none() {
        warnings.push(new_load_issue(
            "Documents",
            "required_documents",
            "default_document_set",
            "warning",
        ));
    }
    warnings
}

fn new_load_review_items(draft: &NewLoadDraft, permissions: &[String]) -> Vec<NewLoadReviewItem> {
    let mut issues = new_load_validation_blockers(draft, permissions);
    issues.extend(new_load_validation_warnings(draft));
    issues
}

fn new_load_review_status_label(draft: &NewLoadDraft, permissions: &[String]) -> String {
    let blockers = new_load_validation_blockers(draft, permissions).len();
    let warnings = new_load_validation_warnings(draft).len();
    match (blockers, warnings) {
        (0, 0) => "Ready to create".to_string(),
        (0, 1) => "Ready with 1 note".to_string(),
        (0, notes) => format!("Ready with {notes} notes"),
        (1, 0) => "Needs 1 item".to_string(),
        (1, 1) => "Needs 1 item | 1 note".to_string(),
        (1, notes) => format!("Needs 1 item | {notes} notes"),
        (items, 0) => format!("Needs {items} items"),
        (items, 1) => format!("Needs {items} items | 1 note"),
        (items, notes) => format!("Needs {items} items | {notes} notes"),
    }
}

fn new_load_review_issue_label(code: &str) -> &'static str {
    match code {
        "source_record_required" => "Choose the tender or template to use.",
        "duplicate_tender_source" => "This tender already created a load.",
        "load_number_required" => "Enter a load number.",
        "customer_required" => "Enter a customer.",
        "reference_required" => "Add at least one customer reference.",
        "missing_required_reference" => "Add the customer-required reference values.",
        "customer_load_creation_blocked" => "Customer setup blocks new load creation.",
        "customer_setup_warning" => "Review customer setup before creating.",
        "contact_required" => "Add a customer, carrier, billing, or driver contact.",
        "origin_required" => "Enter an origin.",
        "destination_required" => "Enter a destination.",
        "pickup_at_required" => "Choose a pickup time.",
        "delivery_at_required" => "Choose a delivery time.",
        "delivery_before_pickup" => "Delivery must be after pickup.",
        "invalid_timezone" => "Choose a valid facility time zone.",
        "invalid_appointment_state" => "Choose a valid appointment status.",
        "stop_location_required" => "Add a location for each stop.",
        "stop_type_invalid" => "Choose a valid stop type.",
        "stop_window_invalid" => "Fix the stop appointment window.",
        "stop_timezone_invalid" => "Choose a valid stop time zone.",
        "stop_appointment_state_invalid" => "Choose a valid stop appointment status.",
        "equipment_type_required" => "Add equipment type.",
        "length_ft_invalid" => "Enter a valid trailer length.",
        "weight_lbs_invalid" => "Enter a valid weight.",
        "temperature_invalid" => "Enter valid temperature values.",
        "temperature_range_invalid" => "Temperature minimum must be below maximum.",
        "temperature_unit_required" => "Choose Fahrenheit or Celsius.",
        "temperature_unit_invalid" => "Use Fahrenheit or Celsius.",
        "temperature_set_point_required" => "Enter the reefer set point.",
        "temperature_set_point_out_of_range" => "Reefer set point must be inside the range.",
        "hazmat_un_number_required" => "Enter the hazmat UN number.",
        "hazmat_un_number_invalid" => "Use a valid hazmat UN number.",
        "hazmat_class_required" => "Enter the hazmat class.",
        "hazmat_class_invalid" => "Use a valid hazmat class.",
        "hazmat_packing_group_required" => "Choose the hazmat packing group.",
        "hazmat_packing_group_invalid" => "Use hazmat packing group I, II, or III.",
        "hazmat_quantity_required" => "Enter the hazmat quantity.",
        "hazmat_emergency_contact_required" => "Enter the hazmat emergency contact.",
        "customer_rate_required" => "Enter the customer rate.",
        "customer_rate_invalid" => "Enter a valid customer rate.",
        "carrier_cost_required" => "Enter the carrier cost.",
        "carrier_cost_invalid" => "Enter a valid carrier cost.",
        "fuel_surcharge_invalid" => "Enter a valid fuel surcharge.",
        "detention_expectation_invalid" => "Enter valid detention expectation.",
        "layover_expectation_invalid" => "Enter valid layover expectation.",
        "lumper_expectation_invalid" => "Enter valid lumper expectation.",
        "tolls_expectation_invalid" => "Enter valid toll expectation.",
        "other_accessorial_expectation_invalid" => "Enter valid other accessorial expectation.",
        "currency_invalid" => "Use a valid currency code.",
        "carrier_required" => "Assign a carrier before marking dispatch ready.",
        "carrier_equipment_mismatch" => "Carrier equipment does not match this load.",
        "carrier_compliance_failed" => "Carrier compliance must be cleared.",
        "carrier_compliance_missing" => "Carrier compliance is missing.",
        "invalid_required_document_type" => "Remove unsupported document types.",
        "loads_permission_forbidden" => "Your account cannot create loads.",
        "pickup_window_missing" => "Pickup time can be added before create.",
        "delivery_window_missing" => "Delivery time can be added before create.",
        "carrier_unassigned" => "Carrier can be assigned later.",
        "default_document_set" => "Default documents will be required.",
        _ => "Review this field.",
    }
}

fn new_load_review_issue_area(item: &NewLoadReviewItem) -> String {
    let field = match item.field {
        "source_record_id" => "Source",
        "load_number" => "Load number",
        "customer" => "Customer",
        "references" => "References",
        "customer_contact" => "Contact",
        "origin" => "Origin",
        "destination" => "Destination",
        "pickup_window" => "Pickup",
        "delivery_window" => "Delivery",
        "facility_timezone" => "Facility time zone",
        "appointment_state" => "Appointment",
        "additional_stops" => "Additional stops",
        "equipment_type" => "Equipment",
        "equipment_length_ft" => "Trailer length",
        "weight_lbs" => "Weight",
        "temperature_range" => "Temperature",
        "hazmat_un_number" => "Hazmat UN number",
        "hazmat_class" => "Hazmat class",
        "hazmat_packing_group" => "Hazmat packing group",
        "hazmat_quantity" => "Hazmat quantity",
        "hazmat_emergency_contact" => "Hazmat emergency contact",
        "customer_rate" => "Customer rate",
        "carrier_cost" => "Carrier cost",
        "fuel_surcharge" => "Fuel surcharge",
        "detention_expectation" => "Detention",
        "layover_expectation" => "Layover",
        "lumper_expectation" => "Lumper",
        "tolls_expectation" => "Tolls",
        "other_accessorial_expectation" => "Other accessorials",
        "currency" => "Currency",
        "carrier" => "Carrier",
        "carrier_equipment" => "Carrier equipment",
        "carrier_compliance_state" => "Carrier compliance",
        "required_documents" => "Documents",
        "create" => "Permission",
        _ => "Form",
    };
    format!("{} - {}", item.section, field)
}

fn new_load_review_issue_severity_label(severity: &str) -> &'static str {
    match severity {
        "blocker" => "Required",
        "warning" => "Note",
        _ => "Review",
    }
}

fn new_load_issue_list_is_operator_facing(items: &[NewLoadReviewItem]) -> bool {
    items.iter().all(|item| {
        !new_load_review_issue_label(item.code).contains('_')
            && !new_load_review_issue_area(item).contains('_')
            && !new_load_review_issue_severity_label(item.severity).contains('_')
    })
}

fn new_load_push_review_row(
    rows: &mut Vec<NewLoadReviewDiffRow>,
    section: &'static str,
    label: &'static str,
    value: Option<String>,
) {
    if let Some(value) = value.map(|value| value.trim().to_string()) {
        if !value.is_empty() {
            rows.push(NewLoadReviewDiffRow {
                section,
                label,
                value,
            });
        }
    }
}

fn new_load_review_join(
    values: impl IntoIterator<Item = String>,
    separator: &str,
) -> Option<String> {
    let values = values
        .into_iter()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>();
    (!values.is_empty()).then(|| values.join(separator))
}

fn new_load_review_lane_value(draft: &NewLoadDraft) -> Option<String> {
    let origin = new_load_trimmed_value(&draft.origin)?;
    let destination = new_load_trimmed_value(&draft.destination)?;
    Some(format!("{origin} -> {destination}"))
}

fn new_load_review_diff_rows(
    draft: &NewLoadDraft,
    permissions: &[String],
    document_config: Option<&NewLoadRequirementConfig>,
) -> Vec<NewLoadReviewDiffRow> {
    let mut rows = Vec::new();

    new_load_push_review_row(
        &mut rows,
        "Identity",
        "Load",
        new_load_trimmed_value(&draft.load_number).map(str::to_string),
    );
    new_load_push_review_row(
        &mut rows,
        "Identity",
        "References",
        new_load_review_join(new_load_reference_values(draft), ", "),
    );
    new_load_push_review_row(
        &mut rows,
        "Customer",
        "Customer",
        new_load_trimmed_value(&draft.customer).map(str::to_string),
    );
    new_load_push_review_row(
        &mut rows,
        "Customer",
        "Contact",
        new_load_trimmed_value(&draft.customer_contact).map(str::to_string),
    );
    new_load_push_review_row(&mut rows, "Lane", "Lane", new_load_review_lane_value(draft));
    new_load_push_review_row(
        &mut rows,
        "Lane",
        "Pickup",
        new_load_trimmed_value(&draft.pickup_window).map(str::to_string),
    );
    new_load_push_review_row(
        &mut rows,
        "Lane",
        "Delivery",
        new_load_trimmed_value(&draft.delivery_window).map(str::to_string),
    );
    new_load_push_review_row(
        &mut rows,
        "Stops",
        "Additional",
        (!draft.additional_stops.is_empty()).then(|| draft.additional_stops.len().to_string()),
    );
    new_load_push_review_row(
        &mut rows,
        "Equipment",
        "Equipment",
        new_load_trimmed_value(&draft.equipment_type).map(str::to_string),
    );
    new_load_push_review_row(
        &mut rows,
        "Equipment",
        "Weight",
        new_load_trimmed_value(if draft.weight_lbs.trim().is_empty() {
            &draft.weight
        } else {
            &draft.weight_lbs
        })
        .map(|value| format!("{value} lbs")),
    );

    if new_load_can_view_financials(permissions) {
        new_load_push_review_row(
            &mut rows,
            "Financials",
            "Customer rate",
            new_load_trimmed_value(&draft.customer_rate).map(str::to_string),
        );
        new_load_push_review_row(
            &mut rows,
            "Financials",
            "Carrier cost",
            new_load_trimmed_value(&draft.carrier_cost).map(str::to_string),
        );
        new_load_push_review_row(
            &mut rows,
            "Financials",
            "Margin",
            Some(new_load_margin_preview_label(draft, permissions)),
        );
    }

    new_load_push_review_row(
        &mut rows,
        "Carrier",
        "Carrier",
        new_load_trimmed_value(&draft.carrier).map(str::to_string),
    );
    new_load_push_review_row(
        &mut rows,
        "Carrier",
        "Assignment",
        Some(new_load_carrier_assignment_state(&draft.carrier_assignment_state).to_string()),
    );

    if new_load_can_manage_documents(permissions) {
        new_load_push_review_row(
            &mut rows,
            "Documents",
            "Required",
            new_load_review_join(
                new_load_document_requirements(draft, document_config)
                    .into_iter()
                    .map(|kind| new_load_document_label(&kind)),
                ", ",
            ),
        );
    }

    rows
}

fn new_load_validation_blocker_codes(draft: &NewLoadDraft, permissions: &[String]) -> Vec<String> {
    new_load_validation_blockers(draft, permissions)
        .into_iter()
        .map(|issue| issue.code.to_string())
        .collect()
}

fn new_load_validation_warning_codes(draft: &NewLoadDraft, _permissions: &[String]) -> Vec<String> {
    new_load_validation_warnings(draft)
        .into_iter()
        .map(|issue| issue.code.to_string())
        .collect()
}

fn new_load_field_error_code(
    draft: &NewLoadDraft,
    permissions: &[String],
    field: &str,
) -> Option<&'static str> {
    new_load_validation_blockers(draft, permissions)
        .into_iter()
        .find(|issue| issue.field == field)
        .map(|issue| issue.code)
}

fn new_load_required_field_order() -> Vec<&'static str> {
    vec![
        "source_record_id",
        "load_number",
        "customer",
        "customer_contact",
        "references",
        "origin",
        "destination",
        "pickup_window",
        "delivery_window",
        "equipment_type",
        "customer_rate",
        "carrier_cost",
        "additional_stops",
    ]
}

fn new_load_first_invalid_field(
    draft: &NewLoadDraft,
    permissions: &[String],
) -> Option<&'static str> {
    let blockers = new_load_validation_blockers(draft, permissions);
    new_load_required_field_order()
        .into_iter()
        .find(|field| blockers.iter().any(|issue| issue.field == *field))
}

fn new_load_field_slug(field: &str) -> String {
    field.trim().replace('_', "-")
}

fn new_load_field_dom_id(field: &str) -> String {
    format!("new-load-field-{}", new_load_field_slug(field))
}

fn new_load_field_error_id(field: &str) -> String {
    format!("new-load-error-{}", new_load_field_slug(field))
}

fn new_load_field_aria_invalid(
    draft: &NewLoadDraft,
    permissions: &[String],
    field: &str,
) -> &'static str {
    if new_load_field_error_code(draft, permissions, field).is_some() {
        "true"
    } else {
        "false"
    }
}

fn new_load_field_describedby(
    draft: &NewLoadDraft,
    permissions: &[String],
    field: &str,
) -> Option<String> {
    new_load_field_error_code(draft, permissions, field)
        .is_some()
        .then(|| new_load_field_error_id(field))
}

fn new_load_reference_control_label(action: &str) -> &'static str {
    match action {
        "edit_custom" => "Add or edit custom references",
        "summary" => "Reference summary",
        _ => "References",
    }
}

fn new_load_stop_action_label(action: &str, stop_id: &str) -> String {
    match action {
        "remove" if !stop_id.trim().is_empty() => format!("Remove stop {}", stop_id.trim()),
        "remove" => "Remove stop".to_string(),
        "up" if !stop_id.trim().is_empty() => format!("Move stop {} up", stop_id.trim()),
        "up" => "Move stop up".to_string(),
        "down" if !stop_id.trim().is_empty() => format!("Move stop {} down", stop_id.trim()),
        "down" => "Move stop down".to_string(),
        _ => "Add stop".to_string(),
    }
}

#[cfg(target_arch = "wasm32")]
fn focus_new_load_first_invalid(draft: &NewLoadDraft, permissions: &[String]) {
    let Some(field) = new_load_first_invalid_field(draft, permissions) else {
        return;
    };
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    if let Some(element) = document.get_element_by_id(&new_load_field_dom_id(field)) {
        let _ = element
            .dyn_into::<web_sys::HtmlElement>()
            .map(|element| element.focus());
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn focus_new_load_first_invalid(_draft: &NewLoadDraft, _permissions: &[String]) {}

fn new_load_submit_disabled(draft: &NewLoadDraft, permissions: &[String]) -> bool {
    !new_load_validation_blockers(draft, permissions).is_empty()
}

fn new_load_issue_belongs_to_section(item: &NewLoadReviewItem, section_id: &str) -> bool {
    match section_id {
        "intake" => item.section == "Intake",
        "identity" => {
            item.section == "Identity"
                && !matches!(
                    item.field,
                    "customer" | "customer_contact" | "billing_contact"
                )
        }
        "customer" => {
            item.section == "Customer"
                || matches!(
                    item.field,
                    "customer" | "customer_contact" | "billing_contact"
                )
        }
        "lane" => matches!(item.section, "Lane") && !matches!(item.field, "additional_stops"),
        "stops" => item.field == "additional_stops",
        "equipment" => item.section == "Equipment",
        "financials" => item.section == "Financials",
        "carrier" => item.section == "Carrier",
        "documents" => item.section == "Documents",
        "review" | "submit" => true,
        _ => item.section.eq_ignore_ascii_case(section_id),
    }
}

fn new_load_section_blocker_count(
    draft: &NewLoadDraft,
    permissions: &[String],
    section_id: &str,
) -> usize {
    new_load_validation_blockers(draft, permissions)
        .into_iter()
        .filter(|item| new_load_issue_belongs_to_section(item, section_id))
        .count()
}

fn new_load_section_has_visible_blockers(
    draft: &NewLoadDraft,
    permissions: &[String],
    section_id: &str,
) -> bool {
    new_load_section_blocker_count(draft, permissions, section_id) > 0
}

fn new_load_section_summary_state(
    draft: &NewLoadDraft,
    permissions: &[String],
    section_id: &str,
) -> String {
    let blockers = new_load_section_blocker_count(draft, permissions, section_id);
    match blockers {
        0 => "Ready".to_string(),
        1 => "1 blocker".to_string(),
        count => format!("{count} blockers"),
    }
}

fn new_load_panel_classes(
    draft: &NewLoadDraft,
    permissions: &[String],
    section_id: &str,
) -> &'static str {
    if new_load_section_has_visible_blockers(draft, permissions, section_id) {
        "new-load-panel new-load-section-blocked"
    } else {
        "new-load-panel"
    }
}

fn new_load_payload_insert_string(
    payload: &mut serde_json::Map<String, serde_json::Value>,
    key: &str,
    value: &str,
) {
    if let Some(value) = new_load_trimmed_value(value) {
        payload.insert(
            key.to_string(),
            serde_json::Value::String(value.to_string()),
        );
    }
}

fn new_load_payload_insert_i32(
    payload: &mut serde_json::Map<String, serde_json::Value>,
    key: &str,
    value: &str,
) {
    if let Ok(parsed) = value.trim().parse::<i32>() {
        payload.insert(
            key.to_string(),
            serde_json::Value::Number(serde_json::Number::from(parsed)),
        );
    }
}

fn new_load_reference_values(draft: &NewLoadDraft) -> Vec<String> {
    let mut references = Vec::new();
    for (label, value) in [
        ("PO", draft.po_number.as_str()),
        ("BOL", draft.bol_number.as_str()),
        ("PRO", draft.pro_number.as_str()),
        ("PU", draft.pickup_number.as_str()),
        ("DEL", draft.delivery_number.as_str()),
    ] {
        if let Some(value) = new_load_trimmed_value(value) {
            references.push(format!("{label} {value}"));
        }
    }
    references.extend(
        new_load_custom_reference_values(&draft.custom_references)
            .into_iter()
            .map(str::to_string),
    );
    references
}

fn new_load_create_payload(
    draft: &NewLoadDraft,
    permissions: &[String],
    document_config: Option<&NewLoadRequirementConfig>,
) -> Result<serde_json::Value, &'static str> {
    if new_load_submit_disabled(draft, permissions) {
        return Err("new_load_blocked");
    }

    let mut payload = serde_json::Map::new();
    payload.insert(
        "load_number".to_string(),
        serde_json::Value::String(
            new_load_trimmed_value(&draft.load_number)
                .unwrap_or_default()
                .to_string(),
        ),
    );
    payload.insert(
        "status".to_string(),
        serde_json::Value::String("entered".to_string()),
    );
    if let Some(customer_id) = new_load_trimmed_value(&draft.customer_id) {
        payload.insert(
            "customer_id".to_string(),
            serde_json::Value::String(customer_id.to_string()),
        );
    }
    if let Some(origin_location_id) = new_load_trimmed_value(&draft.origin_location_id) {
        payload.insert(
            "origin_location_id".to_string(),
            serde_json::Value::String(origin_location_id.to_string()),
        );
    }
    if let Some(destination_location_id) = new_load_trimmed_value(&draft.destination_location_id) {
        payload.insert(
            "destination_location_id".to_string(),
            serde_json::Value::String(destination_location_id.to_string()),
        );
    }

    for (key, value) in [
        ("customer", draft.customer.as_str()),
        ("customer_contact", draft.customer_contact.as_str()),
        ("billing_contact", draft.billing_contact.as_str()),
        ("origin", draft.origin.as_str()),
        ("destination", draft.destination.as_str()),
        ("pickup_at", draft.pickup_window.as_str()),
        ("delivery_at", draft.delivery_window.as_str()),
        ("facility_timezone", draft.facility_timezone.as_str()),
        ("appointment_state", draft.appointment_state.as_str()),
        ("facility_notes", draft.facility_notes.as_str()),
        ("source_mode", new_load_intake_mode(&draft.intake_mode)),
        ("source_label", draft.source_record_label.as_str()),
        ("equipment_type", draft.equipment_type.as_str()),
        ("temperature_unit", draft.temperature_unit.as_str()),
        ("hazmat_un_number", draft.hazmat_un_number.as_str()),
        ("hazmat_class", draft.hazmat_class.as_str()),
        ("hazmat_packing_group", draft.hazmat_packing_group.as_str()),
        ("hazmat_quantity", draft.hazmat_quantity.as_str()),
        (
            "hazmat_emergency_contact",
            draft.hazmat_emergency_contact.as_str(),
        ),
        ("special_requirements", draft.special_handling.as_str()),
        ("carrier", draft.carrier.as_str()),
        ("driver_contact", draft.driver_contact.as_str()),
        ("carrier_contact", draft.carrier_contact.as_str()),
        ("carrier_equipment", draft.carrier_equipment.as_str()),
        (
            "carrier_compliance_state",
            draft.carrier_compliance_state.as_str(),
        ),
        (
            "carrier_assignment_state",
            new_load_carrier_assignment_state(&draft.carrier_assignment_state),
        ),
    ] {
        new_load_payload_insert_string(&mut payload, key, value);
    }

    new_load_payload_insert_i32(&mut payload, "length_ft", &draft.equipment_length_ft);
    let weight = if draft.weight_lbs.trim().is_empty() {
        draft.weight.as_str()
    } else {
        draft.weight_lbs.as_str()
    };
    new_load_payload_insert_i32(&mut payload, "weight_lbs", weight);
    new_load_payload_insert_i32(
        &mut payload,
        "temperature_set_point",
        &draft.temperature_set_point,
    );
    new_load_payload_insert_i32(&mut payload, "temperature_min", &draft.temperature_min);
    new_load_payload_insert_i32(&mut payload, "temperature_max", &draft.temperature_max);

    if draft.reefer_required {
        payload.insert("reefer_required".to_string(), serde_json::Value::Bool(true));
    }
    if draft.team_required {
        payload.insert("team_required".to_string(), serde_json::Value::Bool(true));
    }
    if draft.hazmat_required {
        payload.insert("hazmat_required".to_string(), serde_json::Value::Bool(true));
    }
    if draft.source_already_created {
        payload.insert(
            "source_already_created".to_string(),
            serde_json::Value::Bool(true),
        );
    }

    let references = new_load_reference_values(draft);
    if !references.is_empty() {
        payload.insert(
            "references".to_string(),
            serde_json::Value::Array(
                references
                    .into_iter()
                    .map(serde_json::Value::String)
                    .collect(),
            ),
        );
    }
    if new_load_can_manage_documents(permissions)
        || has_load_permission(permissions, "loads.accounting")
    {
        payload.insert(
            "required_documents".to_string(),
            serde_json::Value::Array(
                new_load_document_requirements(draft, document_config)
                    .into_iter()
                    .map(serde_json::Value::String)
                    .collect(),
            ),
        );
        let generated_documents =
            new_load_generated_document_metadata_values(draft, permissions, document_config);
        if !generated_documents.is_empty() {
            payload.insert(
                "generated_documents".to_string(),
                serde_json::Value::Array(generated_documents),
            );
        }
    }

    for (key, value) in new_load_financial_payload(draft, permissions) {
        payload.insert(key, serde_json::Value::String(value));
    }

    Ok(serde_json::Value::Object(payload))
}

fn new_load_customer_lookup_plan(query: &str) -> NewLoadCustomerLookupPlan {
    let query = query.trim();
    if query.chars().count() < 2 {
        return NewLoadCustomerLookupPlan {
            route: format!("{NEW_LOAD_CUSTOMERS_ROUTE}?q=&limit=8"),
            state: "empty",
        };
    }
    NewLoadCustomerLookupPlan {
        route: format!(
            "{NEW_LOAD_CUSTOMERS_ROUTE}?q={}&limit=8",
            urlencoding::encode(query)
        ),
        state: "ready",
    }
}

fn new_load_apply_customer_selection(
    draft: &mut NewLoadDraft,
    customer: &NewLoadCustomerLookupRecord,
) {
    draft.customer_id = customer.id.trim().to_string();
    draft.customer = customer.name.trim().to_string();
    draft.customer_load_creation_blocked = new_load_customer_blocks_creation(customer);
    draft.customer_setup_reason = new_load_customer_setup_reason(customer).unwrap_or_default();
    draft.customer_setup_blockers = new_load_customer_setup_codes(customer, true);
    draft.customer_setup_warnings = new_load_customer_setup_codes(customer, false);
    if draft.customer_contact.trim().is_empty() {
        if let Some(email) = customer.email.as_deref().and_then(new_load_trimmed_value) {
            draft.customer_contact = email.to_string();
        }
    }
    if let Some(defaults) = customer.load_defaults.as_ref() {
        draft.customer_required_reference_types = defaults.reference_requirements.clone();
        new_load_apply_customer_defaults(draft, defaults);
    } else {
        draft.customer_required_reference_types.clear();
    }
}

fn new_load_customer_blocks_creation(customer: &NewLoadCustomerLookupRecord) -> bool {
    customer.load_creation_blocked
        || customer.status.trim().eq_ignore_ascii_case("blocked")
        || new_load_customer_setup_codes(customer, true)
            .iter()
            .any(|code| code != "customer_credit_hold_warning")
}

fn new_load_customer_setup_reason(customer: &NewLoadCustomerLookupRecord) -> Option<String> {
    customer
        .status_reason
        .clone()
        .or_else(|| customer.credit_hold_reason.clone())
        .or_else(|| {
            customer
                .setup_blockers
                .iter()
                .chain(customer.data_quality_issues.iter())
                .find_map(|issue| issue.label.clone())
        })
}

fn new_load_customer_setup_codes(
    customer: &NewLoadCustomerLookupRecord,
    blockers: bool,
) -> Vec<String> {
    let mut codes = Vec::new();
    if blockers
        && (customer.load_creation_blocked || customer.status.eq_ignore_ascii_case("blocked"))
    {
        codes.push("customer_load_creation_blocked".to_string());
    }
    if !blockers
        && (customer.status.eq_ignore_ascii_case("credit_hold")
            || customer.credit_status.as_deref().is_some_and(|value| {
                value.eq_ignore_ascii_case("credit_hold") || value.eq_ignore_ascii_case("hold")
            }))
    {
        codes.push("customer_credit_hold_warning".to_string());
    }

    for issue in customer
        .setup_blockers
        .iter()
        .chain(customer.data_quality_issues.iter())
    {
        let blocks = issue.blocks_production
            || issue
                .severity
                .as_deref()
                .is_some_and(|severity| severity.eq_ignore_ascii_case("high"));
        if blocks != blockers {
            continue;
        }
        let code = issue
            .code
            .as_deref()
            .or(issue.key.as_deref())
            .unwrap_or("customer_setup_review_required")
            .trim();
        if !code.is_empty() && !codes.iter().any(|existing| existing == code) {
            codes.push(code.to_string());
        }
    }
    codes
}

fn new_load_apply_customer_defaults(draft: &mut NewLoadDraft, defaults: &NewLoadCustomerDefaults) {
    if let Some(mode) = defaults
        .default_mode
        .as_deref()
        .and_then(new_load_trimmed_value)
    {
        if draft.intake_mode.trim().is_empty() {
            draft.intake_mode = mode.to_string();
        }
    }
    if let Some(equipment) = defaults
        .default_equipment_type
        .as_deref()
        .and_then(new_load_trimmed_value)
    {
        if draft.equipment_type.trim().is_empty() {
            draft.equipment_type = equipment.to_string();
        }
    }
    if let Some(min) = defaults
        .temperature_min_f
        .as_deref()
        .and_then(new_load_trimmed_value)
    {
        if draft.temperature_min.trim().is_empty() {
            draft.temperature_min = min.to_string();
        }
        draft.reefer_required = true;
        if draft.temperature_unit.trim().is_empty() {
            draft.temperature_unit = "F".to_string();
        }
    }
    if let Some(max) = defaults
        .temperature_max_f
        .as_deref()
        .and_then(new_load_trimmed_value)
    {
        if draft.temperature_max.trim().is_empty() {
            draft.temperature_max = max.to_string();
        }
        draft.reefer_required = true;
        if draft.temperature_unit.trim().is_empty() {
            draft.temperature_unit = "F".to_string();
        }
    }
    if !defaults.reference_requirements.is_empty() && draft.custom_references.trim().is_empty() {
        draft.custom_references = defaults.reference_requirements.join(", ");
    }
    let default_handling = new_load_customer_default_handling(defaults);
    if !default_handling.is_empty() && draft.special_handling.trim().is_empty() {
        draft.special_handling = default_handling;
    }
}

fn new_load_customer_default_handling(defaults: &NewLoadCustomerDefaults) -> String {
    [
        ("Commodity", defaults.default_commodity.as_deref()),
        ("Insurance", defaults.insurance_requirements.as_deref()),
        ("Instructions", defaults.special_instructions.as_deref()),
    ]
    .into_iter()
    .filter_map(|(label, value)| {
        value
            .and_then(new_load_trimmed_value)
            .map(|value| format!("{label}: {value}"))
    })
    .collect::<Vec<_>>()
    .join("\n")
}

fn new_load_location_lookup_plan(query: &str) -> NewLoadLocationLookupPlan {
    let query = query.trim();
    if query.chars().count() < 2 {
        return NewLoadLocationLookupPlan {
            route: format!("{NEW_LOAD_LOCATIONS_ROUTE}?q=&limit=8"),
            state: "empty",
        };
    }
    NewLoadLocationLookupPlan {
        route: format!(
            "{NEW_LOAD_LOCATIONS_ROUTE}?q={}&limit=8",
            urlencoding::encode(query)
        ),
        state: "ready",
    }
}

fn new_load_place_autocomplete_route(query: &str) -> Option<String> {
    let query = query.trim();
    if query.chars().count() < 2 {
        return None;
    }
    Some(format!(
        "{NEW_LOAD_PLACE_AUTOCOMPLETE_ROUTE}?input={}&limit=5",
        urlencoding::encode(query)
    ))
}

fn new_load_place_suggestion_to_location(
    suggestion: &NewLoadPlaceSuggestion,
) -> NewLoadLocationLookupRecord {
    NewLoadLocationLookupRecord {
        id: String::new(),
        name: suggestion.description.trim().to_string(),
        city: None,
        state: None,
        postal_code: None,
        country: "US".to_string(),
    }
}

async fn new_load_google_location_suggestions(query: &str) -> Vec<NewLoadLocationLookupRecord> {
    let Some(route) = new_load_place_autocomplete_route(query) else {
        return Vec::new();
    };
    let Ok(response) = Request::get(&route).send().await else {
        return Vec::new();
    };
    if !response.ok() {
        return Vec::new();
    }
    response
        .json::<NewLoadPlaceAutocompleteResponse>()
        .await
        .ok()
        .map(|body| {
            body.suggestions
                .iter()
                .map(new_load_place_suggestion_to_location)
                .filter(|record| !record.name.trim().is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn new_load_merge_location_suggestions(
    mut local: Vec<NewLoadLocationLookupRecord>,
    google: Vec<NewLoadLocationLookupRecord>,
) -> Vec<NewLoadLocationLookupRecord> {
    for suggestion in google {
        let label = new_load_location_label(&suggestion).to_ascii_lowercase();
        if !local
            .iter()
            .any(|record| new_load_location_label(record).to_ascii_lowercase() == label)
        {
            local.push(suggestion);
        }
    }
    local
}

fn new_load_location_label(location: &NewLoadLocationLookupRecord) -> String {
    let mut parts = vec![location.name.trim().to_string()];
    if let Some(city) = location.city.as_deref().and_then(new_load_trimmed_value) {
        parts.push(city.to_string());
    }
    if let Some(state) = location.state.as_deref().and_then(new_load_trimmed_value) {
        parts.push(state.to_string());
    }
    parts.retain(|part| !part.trim().is_empty());
    parts.join(", ")
}

fn new_load_carrier_lookup_plan(query: &str) -> NewLoadCarrierLookupPlan {
    let query = query.trim();
    if query.chars().count() < 2 {
        return NewLoadCarrierLookupPlan {
            route: format!("{NEW_LOAD_CARRIERS_ROUTE}?q=&limit=8"),
            state: "empty",
        };
    }
    NewLoadCarrierLookupPlan {
        route: format!(
            "{NEW_LOAD_CARRIERS_ROUTE}?q={}&limit=8",
            urlencoding::encode(query)
        ),
        state: "ready",
    }
}

fn new_load_apply_carrier_selection(
    draft: &mut NewLoadDraft,
    carrier: &NewLoadCarrierLookupRecord,
) {
    draft.carrier_id = carrier.id.trim().to_string();
    draft.carrier = carrier.name.trim().to_string();
    if let Some(contact) = carrier
        .email
        .as_deref()
        .or(carrier.phone.as_deref())
        .and_then(new_load_trimmed_value)
    {
        draft.carrier_contact = contact.to_string();
    }
    if draft.carrier_equipment.trim().is_empty() {
        draft.carrier_equipment = draft.equipment_type.trim().to_string();
    }
    if let Some(compliance) = carrier
        .compliance_state
        .as_deref()
        .or_else(
            || match carrier.status.trim().to_ascii_lowercase().as_str() {
                "active" => Some("eligible"),
                "inactive" | "blocked" | "failed" => Some("failed"),
                _ => None,
            },
        )
        .and_then(new_load_carrier_compliance_state)
    {
        draft.carrier_compliance_state = compliance.to_string();
    }
}

fn new_load_apply_location_selection(
    draft: &mut NewLoadDraft,
    target: &str,
    location: &NewLoadLocationLookupRecord,
) {
    let id = location.id.trim().to_string();
    let label = new_load_location_label(location);
    match target {
        "origin" => {
            draft.origin_location_id = id;
            draft.origin = label;
        }
        "destination" => {
            draft.destination_location_id = id;
            draft.destination = label;
        }
        value if value.starts_with("stop:") => {
            let stop_id = value.trim_start_matches("stop:");
            if let Some(stop) = draft
                .additional_stops
                .iter_mut()
                .find(|stop| stop.id == stop_id)
            {
                stop.location_id = id;
                stop.location = label;
            }
        }
        _ => {}
    }
}

fn new_load_idempotency_key(draft: &NewLoadDraft) -> String {
    if let Some(existing) = new_load_trimmed_value(&draft.create_idempotency_key) {
        return existing.to_string();
    }

    let load_number = new_load_trimmed_value(&draft.load_number).unwrap_or("new-load");
    format!(
        "new-load:{}:{}",
        load_number
            .chars()
            .map(|ch| if ch.is_ascii_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                '-'
            })
            .collect::<String>()
            .trim_matches('-'),
        js_timestamp_millis()
    )
}

fn new_load_ensure_idempotency_key(draft: &mut NewLoadDraft) -> String {
    let key = new_load_idempotency_key(draft);
    if draft.create_idempotency_key.trim().is_empty() {
        draft.create_idempotency_key = key.clone();
    }
    key
}

fn new_load_duplicate_submit_state(
    submitting: bool,
    current_in_flight_key: Option<&str>,
    next_key: &str,
) -> &'static str {
    if submitting && current_in_flight_key == Some(next_key) {
        "in_flight"
    } else {
        "ready"
    }
}

#[cfg(target_arch = "wasm32")]
fn js_timestamp_millis() -> i64 {
    js_sys::Date::now() as i64
}

#[cfg(not(target_arch = "wasm32"))]
fn js_timestamp_millis() -> i64 {
    0
}

fn new_load_create_submission_plan(
    draft: &NewLoadDraft,
    permissions: &[String],
    idempotency_key: String,
) -> Result<NewLoadSubmissionPlan, &'static str> {
    new_load_create_submission_plan_with_documents(draft, permissions, idempotency_key, None)
}

fn new_load_create_submission_plan_with_documents(
    draft: &NewLoadDraft,
    permissions: &[String],
    idempotency_key: String,
    document_config: Option<&NewLoadRequirementConfig>,
) -> Result<NewLoadSubmissionPlan, &'static str> {
    if let Some(code) = new_load_permission_policy(permissions).create_denial_code {
        return Err(code);
    }
    let blockers = new_load_validation_blockers(draft, permissions);
    if blockers
        .iter()
        .any(|blocker| blocker.code == "customer_load_creation_blocked")
    {
        return Err("customer_load_creation_blocked");
    }
    if !blockers.is_empty() {
        return Err("new_load_blocked");
    }

    Ok(NewLoadSubmissionPlan {
        route: NEW_LOAD_CREATE_ROUTE.to_string(),
        method: "POST",
        csrf_header: ("x-sabertms-csrf", "loads.v1"),
        idempotency_header: ("idempotency-key", idempotency_key),
        body: new_load_create_payload(draft, permissions, document_config)?,
    })
}

fn new_load_import_validation_plan(rows: Vec<serde_json::Value>) -> NewLoadValidationPlan {
    NewLoadValidationPlan {
        route: NEW_LOAD_IMPORT_VALIDATE_ROUTE.to_string(),
        method: "POST",
        csrf_header: ("x-sabertms-csrf", LOADS_CONTRACT_VERSION),
        body: serde_json::json!({ "rows": rows }),
    }
}

fn new_load_validation_only_row(
    draft: &NewLoadDraft,
    permissions: &[String],
    document_config: Option<&NewLoadRequirementConfig>,
) -> serde_json::Value {
    let mut row = serde_json::Map::new();
    row.insert(
        "row_number".to_string(),
        serde_json::Value::Number(serde_json::Number::from(1)),
    );

    for (key, value) in [
        ("load_number", draft.load_number.as_str()),
        ("customer", draft.customer.as_str()),
        ("origin", draft.origin.as_str()),
        ("destination", draft.destination.as_str()),
        ("pickup_at", draft.pickup_window.as_str()),
        ("delivery_at", draft.delivery_window.as_str()),
        ("equipment_type", draft.equipment_type.as_str()),
    ] {
        new_load_payload_insert_string(&mut row, key, value);
    }

    let references = new_load_reference_values(draft);
    if !references.is_empty() {
        row.insert(
            "references".to_string(),
            serde_json::Value::Array(
                references
                    .into_iter()
                    .map(serde_json::Value::String)
                    .collect(),
            ),
        );
    }

    if let Some(rate) = new_load_trimmed_value(&draft.customer_rate) {
        if new_load_can_view_financials(permissions) {
            row.insert(
                "rate".to_string(),
                serde_json::Value::String(rate.to_string()),
            );
        }
    }

    if new_load_can_manage_documents(permissions)
        || has_load_permission(permissions, "loads.accounting")
    {
        row.insert(
            "required_documents".to_string(),
            serde_json::Value::Array(
                new_load_document_requirements(draft, document_config)
                    .into_iter()
                    .map(serde_json::Value::String)
                    .collect(),
            ),
        );
    }

    serde_json::Value::Object(row)
}

fn new_load_validation_only_plan(
    draft: &NewLoadDraft,
    permissions: &[String],
    document_config: Option<&NewLoadRequirementConfig>,
) -> Result<NewLoadValidationPlan, &'static str> {
    if let Some(code) = new_load_permission_policy(permissions).create_denial_code {
        return Err(code);
    }

    Ok(new_load_import_validation_plan(vec![
        new_load_validation_only_row(draft, permissions, document_config),
    ]))
}

fn new_load_validation_machine_codes(value: &serde_json::Value, key: &str) -> Vec<String> {
    value
        .get(key)
        .and_then(|value| value.as_array())
        .into_iter()
        .flatten()
        .filter_map(|item| {
            item.get("code")
                .or_else(|| item.get("error"))
                .or_else(|| item.get("field"))
                .and_then(|value| value.as_str())
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
        })
        .collect()
}

fn new_load_validation_only_outcome(
    draft: &NewLoadDraft,
    status: u16,
    value: Option<&serde_json::Value>,
) -> NewLoadValidationOnlyOutcome {
    let mut machine_codes = value
        .map(|value| {
            let mut codes = new_load_validation_machine_codes(value, "errors");
            codes.extend(new_load_validation_machine_codes(value, "warnings"));
            codes
        })
        .unwrap_or_default();
    machine_codes.sort();
    machine_codes.dedup();

    let valid = status < 400
        && value
            .and_then(|value| value.get("valid"))
            .and_then(|value| value.as_bool())
            .unwrap_or(machine_codes.is_empty());
    let (status_label, message) = if status >= 400 {
        (
            if status == 429 {
                "rate_limited"
            } else {
                "error"
            },
            new_load_failure_message(status, value),
        )
    } else if valid && machine_codes.is_empty() {
        ("validated", "Validated".to_string())
    } else {
        (
            "validation_failed",
            if machine_codes.is_empty() {
                "validation_failed".to_string()
            } else {
                machine_codes.join(", ")
            },
        )
    };

    NewLoadValidationOnlyOutcome {
        next_draft: draft.clone(),
        submit_state: NewLoadSubmitState {
            status: status_label,
            message,
            route_target: None,
        },
        route_target: None,
        machine_codes,
        creates_backend_row: false,
        clears_draft: false,
    }
}

fn new_load_validation_transport_failure_outcome(
    draft: &NewLoadDraft,
) -> NewLoadValidationOnlyOutcome {
    NewLoadValidationOnlyOutcome {
        next_draft: draft.clone(),
        submit_state: NewLoadSubmitState {
            status: "offline",
            message: "offline".to_string(),
            route_target: None,
        },
        route_target: None,
        machine_codes: Vec::new(),
        creates_backend_row: false,
        clears_draft: false,
    }
}

fn new_load_lookup_degraded_state(section: &str, route: &str) -> NewLoadLookupDegradedState {
    let status = match section.trim() {
        "customers" | "locations" | "carriers" | "templates" | "tenders" => "offline",
        _ => "degraded",
    };
    NewLoadLookupDegradedState {
        status,
        route: route.trim().to_string(),
        record_count: 0,
        preserve_draft: true,
        creates_backend_row: false,
    }
}

fn new_load_backend_submission_trusted(submit_state: Option<&NewLoadSubmitState>) -> bool {
    !matches!(
        submit_state.map(|state| state.status),
        Some("offline" | "submitting" | "validating" | "rate_limited")
    )
}

fn new_load_success_route_target(value: &serde_json::Value) -> Option<String> {
    let id = value
        .get("id")
        .or_else(|| value.get("load_id"))
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    Some(format!("/loads/{id}"))
}

fn new_load_success_load_id(value: &serde_json::Value) -> Option<String> {
    value
        .get("id")
        .or_else(|| value.get("load_id"))
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn new_load_success_load_number(value: &serde_json::Value, draft: &NewLoadDraft) -> String {
    value
        .get("load_number")
        .or_else(|| value.get("number"))
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .or_else(|| new_load_trimmed_value(&draft.load_number))
        .unwrap_or("load")
        .to_string()
}

fn new_load_create_success_plan(
    storage_key: &str,
    draft: &NewLoadDraft,
    value: &serde_json::Value,
) -> Option<NewLoadCreateSuccessPlan> {
    let created_load_id = new_load_success_load_id(value)?;
    let route_target = new_load_success_route_target(value)?;
    let created_load_number = new_load_success_load_number(value, draft);
    Some(NewLoadCreateSuccessPlan {
        remove_storage_key: storage_key.to_string(),
        next_draft: new_load_clear_draft_after_create(draft),
        submit_state: NewLoadSubmitState {
            status: "created",
            message: format!("Created {created_load_number}"),
            route_target: Some(route_target.clone()),
        },
        route_target,
        created_load_id,
        created_load_number,
    })
}

fn new_load_failure_message(status: u16, value: Option<&serde_json::Value>) -> String {
    let code = value
        .and_then(|value| value.get("error"))
        .or_else(|| value.and_then(|value| value.get("code")))
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("load_create_failed");
    let retry_after = new_load_retry_after_seconds(value)
        .map(|seconds| format!(" retry_after={seconds}s"))
        .unwrap_or_default();
    format!("{status} {code}{retry_after}")
}

fn new_load_retry_after_seconds(value: Option<&serde_json::Value>) -> Option<u64> {
    value
        .and_then(|value| {
            value
                .get("retry_after_seconds")
                .or_else(|| value.get("retry_after"))
                .or_else(|| value.get("retryAfter"))
        })
        .and_then(|value| {
            value.as_u64().or_else(|| {
                value
                    .as_str()
                    .and_then(|value| value.trim().parse::<u64>().ok())
            })
        })
        .filter(|seconds| (1..=3600).contains(seconds))
}

fn new_load_failure_retryable(status: u16, value: Option<&serde_json::Value>) -> bool {
    value
        .and_then(|value| value.get("retryable"))
        .and_then(|value| value.as_bool())
        .unwrap_or_else(|| matches!(status, 408 | 429 | 500..=599))
}

fn new_load_create_failure_plan(
    draft: &NewLoadDraft,
    status: u16,
    value: Option<&serde_json::Value>,
) -> NewLoadCreateFailurePlan {
    NewLoadCreateFailurePlan {
        next_draft: draft.clone(),
        submit_state: NewLoadSubmitState {
            status: if status == 429 {
                "rate_limited"
            } else {
                "error"
            },
            message: new_load_failure_message(status, value),
            route_target: None,
        },
        route_target: None,
        retryable: new_load_failure_retryable(status, value),
        clears_draft: false,
    }
}

fn new_load_transport_failure_plan(draft: &NewLoadDraft) -> NewLoadCreateFailurePlan {
    NewLoadCreateFailurePlan {
        next_draft: draft.clone(),
        submit_state: NewLoadSubmitState {
            status: "offline",
            message: "offline".to_string(),
            route_target: None,
        },
        route_target: None,
        retryable: true,
        clears_draft: false,
    }
}

fn new_load_draft_scope_label(user_email: Option<&str>) -> String {
    format!("session:{}", load_storage_user(user_email))
}

fn new_load_draft_is_empty(draft: &NewLoadDraft) -> bool {
    draft == &NewLoadDraft::default()
}

fn new_load_draft_is_dirty(draft: &NewLoadDraft) -> bool {
    !new_load_draft_is_empty(draft)
}

fn new_load_submit_state_clears_navigation_guard(
    submit_state: Option<&NewLoadSubmitState>,
) -> bool {
    matches!(
        submit_state.map(|state| state.status),
        Some("created" | "discarded")
    )
}

fn new_load_target_stays_inside_workspace(target: &str) -> bool {
    let target = target.trim();
    target.is_empty() || target.starts_with('#') || target == NEW_LOAD_BROWSER_ROUTE
}

fn new_load_should_confirm_navigation(
    draft: &NewLoadDraft,
    submit_state: Option<&NewLoadSubmitState>,
    target: &str,
) -> bool {
    new_load_draft_is_dirty(draft)
        && !new_load_submit_state_clears_navigation_guard(submit_state)
        && !new_load_target_stays_inside_workspace(target)
}

fn new_load_navigation_discard_result(
    _draft: &NewLoadDraft,
    target: &str,
) -> (NewLoadDraft, String) {
    (
        NewLoadDraft::default(),
        target
            .trim()
            .is_empty()
            .then_some("/loads")
            .unwrap_or(target)
            .to_string(),
    )
}

fn new_load_draft_has_backend_identity(_draft: &NewLoadDraft) -> bool {
    false
}

fn new_load_draft_renders_as_load_row(draft: &NewLoadDraft) -> bool {
    new_load_draft_has_backend_identity(draft)
}

fn new_load_clear_draft_after_create(_draft: &NewLoadDraft) -> NewLoadDraft {
    NewLoadDraft::default()
}

fn new_load_discard_draft(_draft: &NewLoadDraft) -> NewLoadDraft {
    NewLoadDraft::default()
}

fn new_load_discard_plan(storage_key: &str, draft: &NewLoadDraft) -> NewLoadDiscardPlan {
    NewLoadDiscardPlan {
        remove_storage_key: storage_key.to_string(),
        next_draft: new_load_discard_draft(draft),
        submit_state: NewLoadSubmitState {
            status: "discarded",
            message: "Discarded".to_string(),
            route_target: None,
        },
        creates_backend_row: false,
    }
}

fn new_load_recover_draft_from_session(raw: &str) -> Option<NewLoadDraft> {
    decode_new_load_draft(raw).filter(new_load_draft_is_dirty)
}

fn new_load_draft_state_label(
    draft: &NewLoadDraft,
    submit_state: Option<&NewLoadSubmitState>,
) -> &'static str {
    match submit_state.map(|state| state.status) {
        Some("created") => "Created database load",
        Some("discarded") => "Discarded",
        _ if !new_load_draft_renders_as_load_row(draft) => "Unsent local draft",
        _ => "Backend load",
    }
}

fn new_load_next_stop_id(stops: &[NewLoadStopDraft]) -> String {
    let next = stops
        .iter()
        .filter_map(|stop| stop.id.strip_prefix("stop-")?.parse::<usize>().ok())
        .max()
        .unwrap_or(0)
        + 1;
    format!("stop-{next}")
}

fn new_load_blank_stop(id: String) -> NewLoadStopDraft {
    NewLoadStopDraft {
        id,
        stop_type: "stopoff".to_string(),
        ..Default::default()
    }
}

fn new_load_add_stop(stops: &mut Vec<NewLoadStopDraft>) -> String {
    let id = new_load_next_stop_id(stops);
    stops.push(new_load_blank_stop(id.clone()));
    id
}

fn new_load_remove_stop(stops: &mut Vec<NewLoadStopDraft>, stop_id: &str) {
    let stop_id = stop_id.trim();
    stops.retain(|stop| stop.id != stop_id);
}

fn new_load_move_stop(stops: &mut [NewLoadStopDraft], stop_id: &str, direction: isize) -> bool {
    let stop_id = stop_id.trim();
    if stop_id.is_empty() || direction == 0 {
        return false;
    }

    let Some(index) = stops.iter().position(|stop| stop.id == stop_id) else {
        return false;
    };
    let target = index as isize + direction;
    if target < 0 || target >= stops.len() as isize {
        return false;
    }

    stops.swap(index, target as usize);
    true
}

#[component]
pub fn LoadsPage() -> impl IntoView {
    let navigate = use_navigate();
    let query_map = use_query_map();
    let loads = create_rw_signal(Vec::<LoadRecord>::new());
    let next_cursor = create_rw_signal(None::<usize>);
    let current_cursor = create_rw_signal(0_usize);
    let current_limit = create_rw_signal(25_usize);
    let selected_load_id = create_rw_signal(None::<String>);
    let loading = create_rw_signal(true);
    let error = create_rw_signal(None::<LoadErrorState>);
    let loads_request_completed = create_rw_signal(false);
    let stale_load_sections = create_rw_signal(Vec::<String>::new());
    let stloads_sync_loading = create_rw_signal(false);
    let user_permissions = create_rw_signal(Vec::<String>::new());
    let command_filters = create_rw_signal(LoadCommandFilters::default());
    let loads_table_scroll_top = create_rw_signal(0.0_f64);
    let initial_preferences_key = load_preferences_storage_key(None);
    let initial_preferences = read_load_preferences(&initial_preferences_key);
    let preferences_key = create_rw_signal(initial_preferences_key);
    let saved_views_key = create_rw_signal(load_saved_views_storage_key(None));
    let selected_view_key = create_rw_signal(load_selected_view_storage_key(None));
    let custom_saved_views = create_rw_signal(
        initial_preferences
            .as_ref()
            .map(|preferences| preferences.saved_views.clone())
            .unwrap_or_else(|| read_custom_load_saved_views(&saved_views_key.get_untracked())),
    );
    let selected_saved_view = create_rw_signal(
        initial_preferences
            .as_ref()
            .and_then(|preferences| preferences.selected_view.clone())
            .or_else(|| read_selected_load_saved_view(&selected_view_key.get_untracked())),
    );
    let saved_view_name = create_rw_signal(String::new());
    let load_request_token = create_rw_signal(0_u64);
    let navigation_token = create_rw_signal(0_u64);
    let column_key = create_rw_signal(load_column_storage_key(None));
    let columns = create_rw_signal(
        initial_preferences
            .as_ref()
            .map(|preferences| LoadColumnState::from_storage(&preferences.columns))
            .unwrap_or_else(|| {
                LoadColumnState::from_optional_storage(
                    read_load_columns(&column_key.get_untracked()).as_deref(),
                )
            }),
    );
    let density_key = create_rw_signal(load_density_storage_key(None));
    let density = create_rw_signal(
        initial_preferences
            .as_ref()
            .map(|preferences| LoadDensity::from_storage(Some(&preferences.density)))
            .unwrap_or_else(|| {
                LoadDensity::from_storage(
                    read_load_density(&density_key.get_untracked()).as_deref(),
                )
            }),
    );
    let sort_key = create_rw_signal(load_sort_storage_key(None));
    let inspector_width = create_rw_signal(
        initial_preferences
            .as_ref()
            .map(|preferences| preferences.inspector_width_px)
            .unwrap_or(LOADS_INSPECTOR_WIDTH_DEFAULT),
    );
    let timeline_filter = create_rw_signal(
        initial_preferences
            .as_ref()
            .map(|preferences| normalize_load_timeline_filter(Some(&preferences.timeline_filter)))
            .unwrap_or_else(|| "all".to_string()),
    );
    let display_timezone = create_rw_signal(initial_preferences.as_ref().and_then(|preferences| {
        normalize_load_display_timezone(preferences.display_timezone.as_deref())
    }));

    let restore_navigate = navigate.clone();
    spawn_local(async move {
        let Ok(response) = Request::get(LOADS_SESSION_ROUTE).send().await else {
            return;
        };
        if !response.ok() {
            return;
        }
        let Ok(session) = response.json::<LoadsSessionResponse>().await else {
            return;
        };
        if !session.authenticated {
            return;
        }
        if let Some(user) = session.user {
            let user_column_key = load_column_storage_key(Some(&user.email));
            let restored_columns = LoadColumnState::from_optional_storage(
                read_load_columns(&user_column_key).as_deref(),
            );
            let user_density_key = load_density_storage_key(Some(&user.email));
            let restored_density =
                LoadDensity::from_storage(read_load_density(&user_density_key).as_deref());
            column_key.set(user_column_key.clone());
            columns.set(restored_columns);
            density_key.set(user_density_key.clone());
            density.set(restored_density);
            let user_sort_key = load_sort_storage_key(Some(&user.email));
            let restored_sort = read_load_sort(&user_sort_key);
            if !query_map
                .get_untracked()
                .to_query_string()
                .contains("sort=")
            {
                command_filters.update(|filters| {
                    filters.sort = restored_sort.unwrap_or_default();
                });
            }
            sort_key.set(user_sort_key.clone());
            let user_saved_views_key = load_saved_views_storage_key(Some(&user.email));
            let user_selected_view_key = load_selected_view_storage_key(Some(&user.email));
            custom_saved_views.set(read_custom_load_saved_views(&user_saved_views_key));
            selected_saved_view.set(read_selected_load_saved_view(&user_selected_view_key));
            saved_views_key.set(user_saved_views_key.clone());
            selected_view_key.set(user_selected_view_key.clone());
            let user_preferences_key = load_preferences_storage_key(Some(&user.email));
            let backend_preferences = match Request::get(LOADS_PREFERENCES_ROUTE).send().await {
                Ok(response) if response.ok() => response
                    .json::<LoadPreferencesResponse>()
                    .await
                    .ok()
                    .map(|response| response.preferences),
                _ => None,
            };
            let restored_preferences = load_restore_preferences(
                backend_preferences,
                read_load_preferences(&user_preferences_key),
            );
            if restored_preferences.source != LoadPreferenceSource::Default {
                let preferences = restored_preferences.preferences;
                let restored_columns = LoadColumnState::from_storage(&preferences.columns);
                let restored_density = LoadDensity::from_storage(Some(&preferences.density));
                write_load_columns(&user_column_key, &restored_columns);
                write_load_density(&user_density_key, restored_density);
                write_load_sort(&user_sort_key, &preferences.sort);
                write_custom_load_saved_views(&user_saved_views_key, &preferences.saved_views);
                write_selected_load_saved_view(
                    &user_selected_view_key,
                    preferences.selected_view.as_deref(),
                );
                columns.set(restored_columns);
                density.set(restored_density);
                custom_saved_views.set(preferences.saved_views.clone());
                selected_saved_view.set(preferences.selected_view.clone());
                inspector_width.set(preferences.inspector_width_px);
                timeline_filter.set(preferences.timeline_filter.clone());
                display_timezone.set(preferences.display_timezone.clone());
                if query_map
                    .get_untracked()
                    .to_query_string()
                    .trim()
                    .is_empty()
                    && load_preferences_has_operator_filters(&preferences)
                {
                    command_filters.set(preferences.filters.clone());
                    restore_navigate(&loads_search_url(&preferences.filters), Default::default());
                }
            }
            preferences_key.set(user_preferences_key);
            user_permissions.set(user.permissions);
        }
    });

    create_effect(move |_| {
        let payload = load_preferences_payload(
            &columns.get(),
            density.get(),
            selected_saved_view.get().as_deref(),
            &command_filters.get(),
            inspector_width.get(),
            &timeline_filter.get(),
            display_timezone.get().as_deref(),
            &custom_saved_views.get(),
        );
        write_load_preferences(&preferences_key.get(), &payload);
    });

    let load_loads = move |filters: LoadCommandFilters| {
        load_request_token.update(|token| *token += 1);
        let request_token = load_request_token.get_untracked();
        if !should_request_loads(&filters) {
            loads.set(Vec::new());
            next_cursor.set(None);
            current_cursor.set(0);
            current_limit.set(25);
            loading.set(false);
            error.set(None);
            loads_request_completed.set(false);
            stale_load_sections.set(Vec::new());
            stloads_sync_loading.set(false);
            return;
        }

        loading.set(true);
        error.set(None);
        let url = loads_data_url(&filters);

        spawn_local(async move {
            match Request::get(&url).send().await {
                Ok(response) if response.ok() => match response.json::<LoadsListResponse>().await {
                    Ok(page) => {
                        if load_request_token.get_untracked() == request_token {
                            let outcome =
                                load_refresh_success(command_filters.get_untracked(), page);
                            current_limit.set(outcome.limit);
                            current_cursor.set(outcome.cursor);
                            next_cursor.set(outcome.next_cursor);
                            selected_load_id.set(outcome.selected_id.clone());
                            stloads_sync_loading.set(load_has_stloads_sync_loading(&outcome.loads));
                            if command_filters.get_untracked() != outcome.filters {
                                command_filters.set(outcome.filters.clone());
                            }
                            stale_load_sections.set(outcome.stale_sections);
                            loads.set(outcome.loads);
                            loads_request_completed.set(true);
                        }
                    }
                    Err(_) => {
                        if load_request_token.get_untracked() == request_token {
                            let outcome = load_refresh_failure(
                                loads.get_untracked(),
                                command_filters.get_untracked(),
                                LoadErrorKind::PartialFailure,
                            );
                            selected_load_id.set(outcome.selected_id.clone());
                            stale_load_sections.set(outcome.stale_sections);
                            stloads_sync_loading.set(load_has_stloads_sync_loading(&outcome.loads));
                            error.set(
                                outcome
                                    .error_kind
                                    .map(|kind| load_error_state(kind, !outcome.loads.is_empty())),
                            );
                            loads_request_completed.set(!outcome.loads.is_empty());
                        }
                    }
                },
                Ok(response) => {
                    if load_request_token.get_untracked() == request_token {
                        let error_kind = load_error_kind_from_status(response.status());
                        let outcome = load_refresh_failure(
                            loads.get_untracked(),
                            command_filters.get_untracked(),
                            error_kind,
                        );
                        selected_load_id.set(outcome.selected_id.clone());
                        stale_load_sections.set(outcome.stale_sections);
                        stloads_sync_loading.set(load_has_stloads_sync_loading(&outcome.loads));
                        error.set(
                            outcome
                                .error_kind
                                .map(|kind| load_error_state(kind, !outcome.loads.is_empty())),
                        );
                        loads_request_completed.set(!outcome.loads.is_empty());
                    }
                }
                Err(err) => {
                    if load_request_token.get_untracked() == request_token {
                        let outcome = load_refresh_failure(
                            loads.get_untracked(),
                            command_filters.get_untracked(),
                            load_error_kind_from_transport(&err.to_string()),
                        );
                        selected_load_id.set(outcome.selected_id.clone());
                        stale_load_sections.set(outcome.stale_sections);
                        stloads_sync_loading.set(load_has_stloads_sync_loading(&outcome.loads));
                        error.set(
                            outcome
                                .error_kind
                                .map(|kind| load_error_state(kind, !outcome.loads.is_empty())),
                        );
                        loads_request_completed.set(!outcome.loads.is_empty());
                    }
                }
            }

            if load_request_token.get_untracked() == request_token {
                loading.set(false);
            }
        });
    };

    let load_loads_for_query = load_loads.clone();
    create_effect(move |_| {
        let filters = load_filters_from_query_string(&query_map.get().to_query_string());
        if command_filters.get_untracked() != filters {
            command_filters.set(filters.clone());
        }
        selected_load_id.set(load_selected_id_option(&filters.selected_id));
        let matching_view = all_load_saved_filters(&custom_saved_views.get_untracked())
            .into_iter()
            .find(|view| view.filters == filters)
            .map(|view| view.id);
        if selected_saved_view.get_untracked() != matching_view {
            selected_saved_view.set(matching_view.clone());
            write_selected_load_saved_view(
                &selected_view_key.get_untracked(),
                matching_view.as_deref(),
            );
        }
        load_loads_for_query(filters);
    });

    let schedule_load_navigation: Rc<dyn Fn(LoadCommandFilters)> = {
        let navigate = navigate.clone();
        Rc::new(move |filters: LoadCommandFilters| {
            navigation_token.update(|token| *token += 1);
            let request_token = navigation_token.get_untracked();
            let url = loads_search_url(&filters);
            let navigate = navigate.clone();
            Timeout::new(350, move || {
                if navigation_token.get_untracked() == request_token {
                    navigate(&url, Default::default());
                }
            })
            .forget();
        })
    };
    let schedule_query_navigation = schedule_load_navigation.clone();
    let schedule_status_navigation = schedule_load_navigation.clone();
    let schedule_date_navigation = schedule_load_navigation.clone();
    let schedule_sort_navigation = schedule_load_navigation.clone();
    let schedule_customer_navigation = schedule_load_navigation.clone();
    let schedule_carrier_navigation = schedule_load_navigation.clone();
    let schedule_reference_navigation = schedule_load_navigation.clone();
    let apply_advanced_filters = schedule_load_navigation.clone();
    let apply_page_size_navigation = schedule_load_navigation.clone();
    let clear_chip_navigation = schedule_load_navigation.clone();

    let navigate_for_keyboard = navigate.clone();
    let navigate_for_rows = navigate.clone();
    let retry_loads = load_loads.clone();
    let reset_preferences_navigation = navigate.clone();

    view! {
        <section
            class="loads-page feature-page"
            tabindex="0"
            on:keydown=move |event| {
                let editing = event_target_is_editable(&event);
                let key = event.key();
                if !should_handle_load_shortcut(&key, editing) {
                    return;
                }

                match key.as_str() {
                    "ArrowDown" | "ArrowUp" => {
                        event.prevent_default();
                        let delta = if key == "ArrowDown" { 1 } else { -1 };
                        if let Some(next_id) = move_load_selection(
                            &loads.get_untracked(),
                            selected_load_id.get_untracked().as_deref().unwrap_or(""),
                            delta,
                        ) {
                            let mut next = command_filters.get_untracked();
                            select_load(&mut next, &next_id);
                            command_filters.set(next.clone());
                            selected_load_id.set(Some(next_id));
                            navigate_for_keyboard(&loads_search_url(&next), Default::default());
                        }
                    }
                    "Enter" => {
                        event.prevent_default();
                        let mut next = command_filters.get_untracked();
                        if next.selected_id.trim().is_empty() {
                            if let Some(next_id) = selected_load_id
                                .get_untracked()
                                .or_else(|| loads.get_untracked().first().map(|load| load.id.clone()))
                            {
                                select_load(&mut next, &next_id);
                                selected_load_id.set(Some(next_id));
                            }
                        }
                        if !next.selected_id.trim().is_empty() {
                            open_load_inspector(&mut next);
                            command_filters.set(next.clone());
                            navigate_for_keyboard(&loads_search_url(&next), Default::default());
                        }
                    }
                    "Escape" => {
                        let mut next = command_filters.get_untracked();
                        if load_inspector_is_open(&next) {
                            close_load_inspector(&mut next);
                            command_filters.set(next.clone());
                            navigate_for_keyboard(&loads_search_url(&next), Default::default());
                        }
                    }
                    _ => {}
                }
            }
        >
            <header class="feature-header loads-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>"Loads"</h1>
                </div>
            </header>

            <div
                class=move || loads_workspace_class(&command_filters.get())
                style=move || format!("--loads-inspector-width: {}px;", inspector_width.get())
            >
            <section class="loads-work-area" aria-label="Loads workspace">
                <div class="loads-grid-header">
                    <div>
                        <p class="eyebrow">"Load Console"</p>
                        <h2>"Production Loads"</h2>
                    </div>
                    <div class="loads-grid-tools">
                        <div class="loads-density-toggle" aria-label="Load table density">
                            {LoadDensity::options().into_iter().map(|option| {
                                view! {
                                    <button
                                        type="button"
                                        class:active=move || density.get() == option
                                        aria-pressed=move || (density.get() == option).to_string()
                                        on:click=move |_| {
                                            density.set(option);
                                            write_load_density(&density_key.get_untracked(), option);
                                        }
                                    >
                                        {option.label()}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                        <details class="loads-column-menu">
                            <summary>"Columns"</summary>
                            <div class="loads-column-panel">
                                {LOAD_COLUMNS.iter().copied().map(|column| {
                                    view! {
                                        <button
                                            type="button"
                                            class:active-column=move || columns.get().is_visible(column.id)
                                            disabled=column.required
                                            on:click=move |_| {
                                                if column.required {
                                                    return;
                                                }
                                                let mut next = columns.get_untracked();
                                                next.toggle(column.id);
                                                write_load_columns(&column_key.get_untracked(), &next);
                                                columns.set(next);
                                            }
                                        >
                                            <span>{column.label}</span>
                                            <small>{move || if column.required { "Required".to_string() } else if columns.get().is_visible(column.id) { "Shown".to_string() } else { "Hidden".to_string() }}</small>
                                        </button>
                                    }
                                }).collect_view()}
                                <button
                                    class="loads-column-reset"
                                    type="button"
                                    on:click=move |_| {
                                        let next = LoadColumnState::default();
                                        write_load_columns(&column_key.get_untracked(), &next);
                                        columns.set(next);
                                    }
                                >
                                    "Reset"
                                </button>
                            </div>
                        </details>
                        <div class="loads-inspector-width-toggle" aria-label="Inspector width">
                            {LOADS_INSPECTOR_WIDTH_OPTIONS.iter().copied().map(|(width, label)| {
                                view! {
                                    <button
                                        type="button"
                                        class:active=move || inspector_width.get() == width
                                        aria-pressed=move || (inspector_width.get() == width).to_string()
                                        on:click=move |_| {
                                            inspector_width.set(width);
                                        }
                                    >
                                        {label}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                        <button
                            class="loads-preferences-reset"
                            type="button"
                            on:click=move |_| {
                                let defaults = load_default_preferences();
                                let default_columns = LoadColumnState::from_storage(&defaults.columns);
                                let default_density = LoadDensity::from_storage(Some(&defaults.density));
                                write_load_columns(&column_key.get_untracked(), &default_columns);
                                write_load_density(&density_key.get_untracked(), default_density);
                                write_load_sort(&sort_key.get_untracked(), &defaults.sort);
                                write_custom_load_saved_views(&saved_views_key.get_untracked(), &[]);
                                write_selected_load_saved_view(&selected_view_key.get_untracked(), None);
                                write_load_preferences(&preferences_key.get_untracked(), &defaults);
                                columns.set(default_columns);
                                density.set(default_density);
                                custom_saved_views.set(Vec::new());
                                selected_saved_view.set(None);
                                inspector_width.set(defaults.inspector_width_px);
                                timeline_filter.set(defaults.timeline_filter.clone());
                                command_filters.set(defaults.filters);
                                reset_preferences_navigation("/loads", Default::default());
                            }
                        >
                            "Reset"
                        </button>
                        <span>{move || {
                            if loading.get() {
                                let current_loads = loads.get();
                                let current_filters = command_filters.get();
                                load_loading_label(load_loading_kind(
                                    &current_filters,
                                    !current_loads.is_empty(),
                                    selected_load_record(&current_loads, &current_filters).is_some(),
                                    stloads_sync_loading.get(),
                                )).to_string()
                            } else {
                                "Live".to_string()
                            }
                        }}</span>
                    </div>
                </div>

                <div class="loads-command-bar" aria-label="Loads commands">
                    <div class="loads-command-filters">
                        <input
                            type="search"
                            aria-label="Search loads"
                            placeholder="Load, customer, location"
                            disabled=move || !loads_command_permissions(&user_permissions.get()).can_filter
                            prop:value=move || command_filters.get().query
                            on:input=move |event| {
                                let mut next = command_filters.get_untracked();
                                next.query = event_target_value(&event);
                                reset_load_cursor(&mut next);
                                command_filters.set(next.clone());
                                schedule_query_navigation(next);
                            }
                        />
                        <select
                            aria-label="Status"
                            disabled=move || !loads_command_permissions(&user_permissions.get()).can_filter
                            prop:value=move || command_filters.get().status
                            on:change=move |event| {
                                let mut next = command_filters.get_untracked();
                                next.status = event_target_value(&event);
                                reset_load_cursor(&mut next);
                                command_filters.set(next.clone());
                                schedule_status_navigation(next);
                            }
                        >
                            {LOADS_STATUS_FILTERS.iter().map(|(value, label)| view! {
                                <option value=*value>{*label}</option>
                            }).collect_view()}
                        </select>
                        <select
                            aria-label="Date range"
                            disabled=move || !loads_command_permissions(&user_permissions.get()).can_filter
                            prop:value=move || command_filters.get().date_range
                            on:change=move |event| {
                                let mut next = command_filters.get_untracked();
                                next.date_range = event_target_value(&event);
                                reset_load_cursor(&mut next);
                                command_filters.set(next.clone());
                                schedule_date_navigation(next);
                            }
                        >
                            {LOADS_DATE_RANGE_FILTERS.iter().map(|(value, label)| view! {
                                <option value=*value>{*label}</option>
                            }).collect_view()}
                        </select>
                        <select
                            aria-label="Sort loads"
                            disabled=move || !loads_command_permissions(&user_permissions.get()).can_filter
                            prop:value=move || load_sort_select_value(&command_filters.get().sort)
                            on:change=move |event| {
                                let mut next = command_filters.get_untracked();
                                next.sort = normalize_load_sort(Some(&event_target_value(&event)));
                                reset_load_cursor(&mut next);
                                write_load_sort(&sort_key.get_untracked(), &next.sort);
                                command_filters.set(next.clone());
                                schedule_sort_navigation(next);
                            }
                        >
                            {LOADS_SORT_OPTIONS.iter().map(|(value, label)| view! {
                                <option value=*value>{*label}</option>
                            }).collect_view()}
                        </select>
                        <input
                            type="search"
                            aria-label="Customer"
                            placeholder="Customer"
                            disabled=move || !loads_command_permissions(&user_permissions.get()).can_filter
                            prop:value=move || command_filters.get().customer
                            on:input=move |event| {
                                let mut next = command_filters.get_untracked();
                                next.customer = event_target_value(&event);
                                reset_load_cursor(&mut next);
                                command_filters.set(next.clone());
                                schedule_customer_navigation(next);
                            }
                        />
                        <input
                            type="search"
                            aria-label="Carrier"
                            placeholder="Carrier"
                            disabled=move || !loads_command_permissions(&user_permissions.get()).can_filter
                            prop:value=move || command_filters.get().carrier
                            on:input=move |event| {
                                let mut next = command_filters.get_untracked();
                                next.carrier = event_target_value(&event);
                                reset_load_cursor(&mut next);
                                command_filters.set(next.clone());
                                schedule_carrier_navigation(next);
                            }
                        />
                        <input
                            type="search"
                            aria-label="Reference"
                            placeholder="Reference"
                            disabled=move || !loads_command_permissions(&user_permissions.get()).can_filter
                            prop:value=move || command_filters.get().reference
                            on:input=move |event| {
                                let mut next = command_filters.get_untracked();
                                next.reference = event_target_value(&event);
                                reset_load_cursor(&mut next);
                                command_filters.set(next.clone());
                                schedule_reference_navigation(next);
                            }
                        />
                    </div>
                    <div class="loads-command-actions">
                        <button
                            type="button"
                            disabled=move || loading.get() || !loads_command_permissions(&user_permissions.get()).can_refresh
                            title=move || load_command_disabled_reason("refresh", &user_permissions.get())
                            on:click=move |_| load_loads(command_filters.get_untracked())
                        >
                            {move || if loading.get() { "Loading" } else { "Refresh" }}
                        </button>
                        <a
                            class:disabled-action=move || !loads_command_permissions(&user_permissions.get()).can_export
                            aria-disabled=move || (!loads_command_permissions(&user_permissions.get()).can_export).to_string()
                            title=move || load_command_disabled_reason("export", &user_permissions.get())
                            href=move || if loads_command_permissions(&user_permissions.get()).can_export {
                                loads_export_url(&command_filters.get())
                            } else {
                                "#".to_string()
                            }
                        >
                            "Export"
                        </a>
                        {move || if loads_command_permissions(&user_permissions.get()).can_create_load {
                            view! {
                                <a class="primary-action" href="/loads/new">"New Load"</a>
                            }.into_view()
                        } else {
                            ().into_view()
                        }}
                    </div>
                </div>

                <details class="loads-advanced-filter-panel">
                    <summary>"Filters"</summary>
                    <div class="loads-advanced-filter-grid">
                        <input aria-label="Owner" placeholder="Owner" prop:value=move || command_filters.get().owner on:input=move |event| {
                            let mut next = command_filters.get_untracked();
                            next.owner = event_target_value(&event);
                            command_filters.set(next);
                        }/>
                        <input aria-label="Origin" placeholder="Origin" prop:value=move || command_filters.get().origin on:input=move |event| {
                            let mut next = command_filters.get_untracked();
                            next.origin = event_target_value(&event);
                            command_filters.set(next);
                        }/>
                        <input aria-label="Destination" placeholder="Destination" prop:value=move || command_filters.get().destination on:input=move |event| {
                            let mut next = command_filters.get_untracked();
                            next.destination = event_target_value(&event);
                            command_filters.set(next);
                        }/>
                        <input type="date" aria-label="Pickup from" prop:value=move || command_filters.get().pickup_from on:input=move |event| {
                            let mut next = command_filters.get_untracked();
                            next.pickup_from = event_target_value(&event);
                            command_filters.set(next);
                        }/>
                        <input type="date" aria-label="Pickup to" prop:value=move || command_filters.get().pickup_to on:input=move |event| {
                            let mut next = command_filters.get_untracked();
                            next.pickup_to = event_target_value(&event);
                            command_filters.set(next);
                        }/>
                        <input type="date" aria-label="Delivery from" prop:value=move || command_filters.get().delivery_from on:input=move |event| {
                            let mut next = command_filters.get_untracked();
                            next.delivery_from = event_target_value(&event);
                            command_filters.set(next);
                        }/>
                        <input type="date" aria-label="Delivery to" prop:value=move || command_filters.get().delivery_to on:input=move |event| {
                            let mut next = command_filters.get_untracked();
                            next.delivery_to = event_target_value(&event);
                            command_filters.set(next);
                        }/>
                        <select aria-label="Document state" prop:value=move || command_filters.get().document_state on:change=move |event| {
                            let mut next = command_filters.get_untracked();
                            next.document_state = event_target_value(&event);
                            command_filters.set(next);
                        }>
                            <option value="">"Docs"</option>
                            <option value="ready">"Ready"</option>
                            <option value="missing">"Missing"</option>
                        </select>
                        <select aria-label="Tracking state" prop:value=move || command_filters.get().tracking_state on:change=move |event| {
                            let mut next = command_filters.get_untracked();
                            next.tracking_state = event_target_value(&event);
                            command_filters.set(next);
                        }>
                            <option value="">"Tracking"</option>
                            <option value="current">"Current"</option>
                            <option value="stale">"Stale"</option>
                            <option value="missing">"Missing"</option>
                        </select>
                        <select
                            aria-label="Accounting state"
                            disabled=move || !has_load_permission(&user_permissions.get(), "search.accounting")
                            prop:value=move || command_filters.get().accounting_state
                            on:change=move |event| {
                                let mut next = command_filters.get_untracked();
                                next.accounting_state = event_target_value(&event);
                                command_filters.set(next);
                            }
                        >
                            <option value="">"Acct"</option>
                            <option value="clear">"Clear"</option>
                            <option value="hold">"Hold"</option>
                            <option value="review">"Review"</option>
                        </select>
                        <select aria-label="STLoads state" prop:value=move || command_filters.get().stloads_state on:change=move |event| {
                            let mut next = command_filters.get_untracked();
                            next.stloads_state = event_target_value(&event);
                            command_filters.set(next);
                        }>
                            <option value="">"Board"</option>
                            <option value="internal">"Internal"</option>
                            <option value="queued">"Queued"</option>
                            <option value="posted">"Posted"</option>
                            <option value="failed">"Failed"</option>
                        </select>
                        <button type="button" on:click=move |_| apply_advanced_filters(command_filters.get_untracked())>"Apply"</button>
                        <select aria-label="Page size" prop:value=move || load_limit_select_value(&command_filters.get().limit) on:change=move |event| {
                            let mut next = command_filters.get_untracked();
                            next.limit = normalize_load_limit(Some(&event_target_value(&event)));
                            reset_load_cursor(&mut next);
                            command_filters.set(next.clone());
                            apply_page_size_navigation(next);
                        }>
                            {LOADS_LIMIT_OPTIONS.iter().map(|(value, label)| view! {
                                <option value=*value>{*label}</option>
                            }).collect_view()}
                        </select>
                    </div>
                </details>

                <div class="loads-filter-chip-row" aria-label="Active load filters">
                    {move || {
                        active_load_filter_chips(&command_filters.get(), &user_permissions.get())
                            .into_iter()
                            .map(|chip| {
                                let chip_id = chip.id;
                                let chip_label = chip.label;
                                let chip_value = chip.value;
                                let clear_navigation = clear_chip_navigation.clone();
                                view! {
                                    <button type="button" on:click=move |_| {
                                        let mut next = command_filters.get_untracked();
                                        clear_load_filter(&mut next, chip_id);
                                        command_filters.set(next.clone());
                                        clear_navigation(next);
                                    }>
                                        <span>{chip_label}</span>
                                        <strong>{chip_value}</strong>
                                    </button>
                                }
                            })
                            .collect_view()
                    }}
                </div>

                <div class="loads-saved-filter-bar" aria-label="Load saved filters">
                    <div class="loads-saved-filter-list">
                        {move || all_load_saved_filters(&custom_saved_views.get()).into_iter().map(|view_record| {
                            let view_id = view_record.id.clone();
                            let view_id_for_class = view_id.clone();
                            let view_id_for_click = view_id.clone();
                            let view_label = view_record.label.clone();
                            let view_filters = view_record.filters.clone();
                            let navigate = navigate.clone();
                            view! {
                                <button
                                    type="button"
                                    class:active=move || selected_saved_view.get().as_deref() == Some(view_id_for_class.as_str())
                                    on:click=move |_| {
                                        selected_saved_view.set(Some(view_id_for_click.clone()));
                                        write_selected_load_saved_view(&selected_view_key.get_untracked(), Some(&view_id_for_click));
                                        navigate(&loads_search_url(&view_filters), Default::default());
                                    }
                                >
                                    {view_label}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                    <form
                        class="loads-save-filter"
                        on:submit=move |event| {
                            event.prevent_default();
                            if saved_view_name.get_untracked().trim().is_empty() {
                                return;
                            }
                            let view_record = custom_load_saved_view(&saved_view_name.get_untracked(), &command_filters.get_untracked());
                            custom_saved_views.update(|views| {
                                views.retain(|view| !view.label.eq_ignore_ascii_case(&view_record.label));
                                views.push(view_record.clone());
                            });
                            let stored = custom_saved_views.get_untracked();
                            write_custom_load_saved_views(&saved_views_key.get_untracked(), &stored);
                            selected_saved_view.set(Some(view_record.id.clone()));
                            write_selected_load_saved_view(&selected_view_key.get_untracked(), Some(&view_record.id));
                            saved_view_name.set(String::new());
                        }
                    >
                        <input
                            type="text"
                            aria-label="Saved filter name"
                            placeholder="View name"
                            prop:value=move || saved_view_name.get()
                            on:input=move |event| saved_view_name.set(event_target_value(&event))
                        />
                        <button type="submit">"Save"</button>
                    </form>
                </div>

                {move || error.get().map(|state| {
                    let retry_loads = retry_loads.clone();
                    view! {
                    <div class="loads-error" role="alert" data-error-kind=format!("{:?}", state.kind)>
                        <strong>{state.message}</strong>
                        <span>{state.detail}</span>
                        {if state.retryable {
                            view! {
                                <button
                                    type="button"
                                    on:click=move |_| retry_loads(command_filters.get())
                                >
                                    {state.retry_label}
                                </button>
                            }.into_view()
                        } else {
                            view! {}.into_view()
                        }}
                    </div>
                    }
                })}
                {move || load_refresh_stale_message(&stale_load_sections.get()).map(|message| view! {
                    <div class="loads-stale-state" role="status">{message}</div>
                })}

                <div
                    class=move || format!(
                        "{} {}{}",
                        LOADS_TABLE_CLASSES.join(" "),
                        density.get().class_name(),
                        if load_refresh_section_is_stale(&stale_load_sections.get(), "table") { " loads-section-stale" } else { "" }
                    )
                    tabindex="0"
                    on:scroll=move |event| {
                        if let Some(element) = event
                            .target()
                            .and_then(|target| target.dyn_into::<web_sys::HtmlElement>().ok())
                        {
                            loads_table_scroll_top.set(element.scroll_top() as f64);
                        }
                    }
                >
                    <table aria-label="Loads table">
                        <thead>
                            <tr>
                                {move || columns.get().visible_columns_for_permissions(&user_permissions.get()).into_iter().map(|column| {
                                    view! { <th scope="col">{column.label}</th> }
                                }).collect_view()}
                            </tr>
                        </thead>
                        <tbody>
                            {move || {
                                if loading.get() && loads.get().is_empty() {
                                    let current_filters = command_filters.get();
                                    let loading_kind = load_loading_kind(
                                        &current_filters,
                                        false,
                                        false,
                                        stloads_sync_loading.get(),
                                    );
                                    view! {
                                        <tr>
                                            <td
                                                class=load_loading_table_class()
                                                aria-label=load_loading_aria_label(loading_kind).to_string()
                                                colspan=move || columns.get().visible_columns_for_permissions(&user_permissions.get()).len().to_string()
                                            >
                                                <span>{load_loading_label(loading_kind)}</span>
                                            </td>
                                        </tr>
                                    }
                                    .into_view()
                                } else if loads.get().is_empty() && error.get().is_none() {
                                    let empty_state = load_table_empty_state(
                                        &command_filters.get(),
                                        loads_request_completed.get(),
                                        &user_permissions.get(),
                                    );
                                    view! {
                                        <tr>
                                            <td
                                                class=format!("loads-table-state loads-empty-state loads-empty-{}", empty_state.kind)
                                                colspan=move || columns.get().visible_columns_for_permissions(&user_permissions.get()).len().to_string()
                                            >
                                                <strong>{empty_state.title}</strong>
                                                <span>{empty_state.detail}</span>
                                                {empty_state.action_href.map(|href| view! {
                                                    <a href=href>{empty_state.action_label.unwrap_or("Open")}</a>
                                                })}
                                            </td>
                                        </tr>
                                    }
                                    .into_view()
                                } else {
                                    let visible_columns = columns.get().visible_columns_for_permissions(&user_permissions.get());
                                    let col_count = visible_columns.len().to_string();
                                    let current_loads = loads.get();
                                    let virtual_window = load_virtual_table_window(
                                        current_loads.len(),
                                        loads_table_scroll_top.get(),
                                        density.get(),
                                    );
                                    let top_spacer = (virtual_window.before_px > 0).then(|| {
                                        view! {
                                            <tr class="loads-virtual-spacer" aria-hidden="true">
                                                <td colspan=col_count.clone() style=format!("height: {}px", virtual_window.before_px)></td>
                                            </tr>
                                        }
                                    });
                                    let bottom_spacer = (virtual_window.after_px > 0).then(|| {
                                        view! {
                                            <tr class="loads-virtual-spacer" aria-hidden="true">
                                                <td colspan=col_count.clone() style=format!("height: {}px", virtual_window.after_px)></td>
                                            </tr>
                                        }
                                    });
                                    loads
                                        .with(|rows| {
                                            let mut rendered = Vec::new();
                                            if let Some(spacer) = top_spacer {
                                                rendered.push(spacer.into_view());
                                            }
                                            rendered.extend(
                                                rows
                                                    .iter()
                                                    .skip(virtual_window.start)
                                                    .take(virtual_window.rendered_rows())
                                                    .cloned()
                                                    .map(|load| {
                                                        let row_load = load.clone();
                                                        let row_id = load.id.clone();
                                                        let row_id_for_selected = row_id.clone();
                                                        let row_id_for_click = row_id.clone();
                                                        let row_navigate = navigate_for_rows.clone();
                                                        view! {
                                                        <tr
                                                            class=move || selectable_load_row_class(&row_load, selected_load_id.get().as_deref().unwrap_or(""))
                                                            tabindex="0"
                                                            aria-selected=move || (selected_load_id.get().as_deref() == Some(row_id_for_selected.as_str())).to_string()
                                                            aria-label=load_row_aria_label(&load)
                                                            on:click=move |_| {
                                                                let mut next = command_filters.get_untracked();
                                                                select_load(&mut next, &row_id_for_click);
                                                                command_filters.set(next.clone());
                                                                selected_load_id.set(Some(row_id_for_click.clone()));
                                                                row_navigate(&loads_search_url(&next), Default::default());
                                                            }
                                                        >
                                                            {visible_columns.iter().copied().map(|column| {
                                                                let user_timezone = display_timezone.get();
                                                                view! { <td>{load_cell(&load, column, user_timezone.as_deref())}</td> }
                                                            }).collect_view()}
                                                        </tr>
                                                        }
                                                        .into_view()
                                                    }),
                                            );
                                            if let Some(spacer) = bottom_spacer {
                                                rendered.push(spacer.into_view());
                                            }
                                            rendered
                                        })
                                        .into_iter()
                                        .collect_view()
                                        .into_view()
                                }
                            }}
                        </tbody>
                    </table>
                </div>
                <div class="loads-pagination-bar" aria-label="Loads pagination">
                    <span>{move || format!("Rows {}-{}", if loads.get().is_empty() { 0 } else { current_cursor.get() + 1 }, current_cursor.get() + loads.get().len())}</span>
                    <div>
                        <a
                            class:disabled-action=move || current_cursor.get() == 0 || loading.get()
                            aria-disabled=move || (current_cursor.get() == 0 || loading.get()).to_string()
                            aria-label=move || if loading.get() && !command_filters.get().cursor.trim().is_empty() { "Page loading".to_string() } else { "Previous loads page".to_string() }
                            href=move || if current_cursor.get() == 0 { "#".to_string() } else { loads_previous_page_url(&command_filters.get()) }
                        >
                            "Prev"
                        </a>
                        <a
                            class:disabled-action=move || next_cursor.get().is_none() || loading.get()
                            aria-disabled=move || (next_cursor.get().is_none() || loading.get()).to_string()
                            aria-label=move || if loading.get() && !command_filters.get().cursor.trim().is_empty() { "Page loading".to_string() } else { "Next loads page".to_string() }
                            href=move || next_cursor.get().map(|cursor| loads_next_page_url(&command_filters.get(), Some(cursor))).unwrap_or_else(|| "#".to_string())
                        >
                            "Next"
                        </a>
                    </div>
                </div>
            </section>
            <aside
                class=move || if load_refresh_section_is_stale(&stale_load_sections.get(), "inspector") {
                    if load_inspector_is_open(&command_filters.get()) {
                        "loads-inspector-drawer inspector-open loads-section-stale"
                    } else {
                        "loads-inspector-drawer loads-section-stale"
                    }
                } else if load_inspector_is_open(&command_filters.get()) {
                    "loads-inspector-drawer inspector-open"
                } else {
                    "loads-inspector-drawer"
                }
                aria-label="Load inspector"
            >
                {move || {
                    let filters = command_filters.get();
                    let rows = loads.get();
                    match selected_load_record(&rows, &filters) {
                        Some(load) => load_inspector_view(
                            load,
                            &user_permissions.get(),
                            &timeline_filter.get(),
                            display_timezone.get().as_deref(),
                            timeline_filter.write_only(),
                        ).into_view(),
                        None if loading.get() && load_inspector_is_open(&filters) => view! {
                            <div class="loads-inspector-empty loads-loading-state" aria-label=load_loading_aria_label(LoadLoadingKind::Inspector)>
                                <span>{load_loading_label(LoadLoadingKind::Inspector)}</span>
                            </div>
                        }
                        .into_view(),
                        None => view! {
                            <div class="loads-inspector-empty">
                                <span>{load_inspector_empty_message(&filters)}</span>
                            </div>
                        }
                        .into_view(),
                    }
                }}
            </aside>
            </div>
        </section>
    }
}

fn loads_workspace_class(filters: &LoadCommandFilters) -> &'static str {
    if load_inspector_is_open(filters) {
        "loads-workspace-grid inspector-open"
    } else {
        "loads-workspace-grid inspector-closed"
    }
}

fn selected_load_record<'a>(
    loads: &'a [LoadRecord],
    filters: &LoadCommandFilters,
) -> Option<&'a LoadRecord> {
    if !load_inspector_is_open(filters) {
        return None;
    }

    let selected_id = filters.selected_id.trim();
    loads.iter().find(|load| load.id == selected_id)
}

fn load_inspector_section_titles() -> Vec<&'static str> {
    vec![
        "Summary",
        "Service",
        "Alerts",
        "Notifications",
        "Customer Tender",
        "Templates",
        "Exceptions",
        "Appointments",
        "Stops",
        "Contacts",
        "Carrier",
        "Rate Confirmation",
        "Tracking",
        "Documents",
        "Attachments",
        "Claims",
        "Messages",
        "Notes",
        "Tasks",
        "Data Quality",
        "Profitability",
        "Accounting",
        "STLoads",
        "Audit",
    ]
}

fn load_inspector_empty_message(filters: &LoadCommandFilters) -> String {
    if load_inspector_is_open(filters) {
        "No selection".to_string()
    } else {
        "No selection".to_string()
    }
}

fn load_inspector_view(
    load: &LoadRecord,
    permissions: &[String],
    timeline_filter: &str,
    user_display_timezone: Option<&str>,
    set_timeline_filter: WriteSignal<String>,
) -> View {
    let timeline_filter = normalize_load_timeline_filter(Some(timeline_filter));
    view! {
        <div class="loads-inspector-shell">
            <header class="loads-inspector-header">
                <div>
                    <span>{load.status.clone()}</span>
                    <h2>{load.load_number.clone()}</h2>
                </div>
                <a href=format!("/loads/{}", load.id)>"Open"</a>
            </header>
            {load_action_strip(load_action_buttons(load, permissions))}
            <div class="loads-inspector-body">
                {load_inspector_section("Summary", load_summary_items(load, permissions, user_display_timezone))}
                {load_inspector_section("Service", load_service_level_items(load, permissions))}
                {load_inspector_section("Alerts", load_operational_alert_items(load, permissions))}
                {load_inspector_section("Notifications", load_notification_items(load, permissions))}
                {load_inspector_section("Customer Tender", load_customer_tender_items(load, permissions))}
                {load_inspector_section("Templates", load_template_items(load, permissions))}
                {load_inspector_section("Exceptions", load_exception_items(load, permissions))}
                {load_inspector_section("Appointments", load_appointment_items(load, permissions))}
                {load_inspector_section("Stops", load_stop_items(load))}
                {load_inspector_section("Contacts", load_contact_items(load, permissions))}
                {load_inspector_section("Carrier", load_carrier_items(load, permissions))}
                {load_inspector_section("Rate Confirmation", load_rate_confirmation_items(load, permissions))}
                {load_inspector_section("Tracking", load_tracking_items(load))}
                {load_inspector_section("Documents", load_document_items(load, permissions))}
                {load_inspector_section("Attachments", load_attachment_items(load, permissions))}
                {load_inspector_section("Claims", load_claim_items(load, permissions))}
                {load_inspector_section("Messages", load_message_items(load, permissions))}
                {load_inspector_section("Notes", load_note_items(load, permissions))}
                {load_inspector_section("Tasks", load_task_items(load, permissions))}
                {load_inspector_section("Data Quality", load_data_quality_items(load))}
                {if has_load_permission(permissions, "search.accounting") {
                    view! {
                        <>
                            {load_inspector_section("Profitability", load_profitability_items(load, permissions))}
                            {load_inspector_section("Accounting", load_accounting_items(load, permissions))}
                        </>
                    }.into_view()
                } else {
                    view! {}.into_view()
                }}
                {load_inspector_section("STLoads", load_stloads_items(load, permissions))}
                {load_audit_section(load, &timeline_filter, set_timeline_filter)}
            </div>
        </div>
    }
    .into_view()
}

fn load_action_strip(actions: Vec<LoadActionButton>) -> View {
    view! {
        <div class="loads-inspector-actions" aria-label="Load actions">
            {actions.into_iter().map(|action| {
                let label = action.label;
                let reason = action.disabled_reason.clone();
                let title = if action.enabled {
                    format!("{} {}", action.method, action.route)
                } else {
                    reason.clone()
                };
                view! {
                    <a
                        href=if action.enabled { action.route.clone() } else { "#".to_string() }
                        class="loads-action-button"
                        class:disabled-action=!action.enabled
                        aria-disabled=(!action.enabled).to_string()
                        aria-label=load_action_aria_label(&action)
                        data-method=action.method
                        data-idempotency-key=action.idempotency_key.clone()
                        data-expected-updated-at=action.expected_updated_at.clone()
                        data-audit-operation=action.audit_operation
                        title=title
                    >
                        {label}
                    </a>
                }
            }).collect_view()}
        </div>
    }
    .into_view()
}

fn load_inspector_section(title: &'static str, items: Vec<(String, String)>) -> View {
    view! {
        <section class="loads-inspector-section">
            <h3>{title}</h3>
            <dl>
                {items.into_iter().map(|(label, value)| view! {
                    <div>
                        <dt>{label}</dt>
                        <dd>{value}</dd>
                    </div>
                }).collect_view()}
            </dl>
        </section>
    }
    .into_view()
}

fn load_audit_section(
    load: &LoadRecord,
    timeline_filter: &str,
    set_timeline_filter: WriteSignal<String>,
) -> View {
    let selected_filter = normalize_load_timeline_filter(Some(timeline_filter));
    let items = load_audit_items_for_filter(load, &selected_filter);
    view! {
        <section class="loads-inspector-section loads-audit-section">
            <div class="loads-section-heading-row">
                <h3>"Audit"</h3>
                <div class="loads-timeline-filter" aria-label="Timeline filter">
                    {LOAD_TIMELINE_FILTERS.iter().copied().map(|(value, label)| {
                        let value_string = value.to_string();
                        let is_active = selected_filter == value;
                        view! {
                            <button
                                type="button"
                                class:active=is_active
                                aria-pressed=is_active.to_string()
                                on:click=move |_| set_timeline_filter.set(value_string.clone())
                            >
                                {label}
                            </button>
                        }
                    }).collect_view()}
                </div>
            </div>
            <dl>
                {items.into_iter().map(|(label, value)| view! {
                    <div>
                        <dt>{label}</dt>
                        <dd>{value}</dd>
                    </div>
                }).collect_view()}
            </dl>
        </section>
    }
    .into_view()
}

fn load_detail_data_route(load_id: &str) -> Option<String> {
    let load_id = load_id.trim();
    if load_id.is_empty() || load_id == "Unknown" {
        return None;
    }

    Some(format!(
        "/api/loadboard/loads/{}",
        urlencoding::encode(load_id)
    ))
}

fn load_detail_section_titles() -> Vec<&'static str> {
    vec![
        "Overview",
        "Stops",
        "Carrier",
        "Tracking",
        "Documents",
        "Financials",
        "Exceptions",
        "Audit",
        "Messages",
        "Activity",
    ]
}

fn load_detail_sections(
    load: &LoadRecord,
    permissions: &[String],
    user_display_timezone: Option<&str>,
) -> Vec<LoadDetailSection> {
    vec![
        load_detail_section(
            "overview",
            "Overview",
            load_summary_items(load, permissions, user_display_timezone),
        ),
        load_detail_section("stops", "Stops", load_stop_items(load)),
        load_detail_section("carrier", "Carrier", load_carrier_items(load, permissions)),
        load_detail_section("tracking", "Tracking", load_tracking_items(load)),
        load_detail_section(
            "documents",
            "Documents",
            load_document_items(load, permissions),
        ),
        load_detail_financial_section(load, permissions),
        load_detail_section(
            "exceptions",
            "Exceptions",
            load_exception_items(load, permissions),
        ),
        load_detail_section("audit", "Audit", load_audit_items(load)),
        load_detail_section(
            "messages",
            "Messages",
            load_message_items(load, permissions),
        ),
        load_detail_section(
            "activity",
            "Activity",
            load_detail_activity_items(load, permissions),
        ),
    ]
}

fn load_detail_section(
    id: &'static str,
    title: &'static str,
    items: Vec<(String, String)>,
) -> LoadDetailSection {
    LoadDetailSection {
        id,
        title,
        state: load_detail_section_state(&items),
        items,
    }
}

fn load_detail_financial_section(load: &LoadRecord, permissions: &[String]) -> LoadDetailSection {
    if !has_load_permission(permissions, "search.accounting") {
        return LoadDetailSection {
            id: "financials",
            title: "Financials",
            state: "restricted",
            items: vec![
                ("Access".to_string(), "Restricted".to_string()),
                (
                    "State".to_string(),
                    "Accounting permission required".to_string(),
                ),
            ],
        };
    }

    let mut items = load_profitability_items(load, permissions);
    items.extend(load_accounting_items(load, permissions));
    items.extend(load_accessorial_items(load, permissions));
    load_detail_section("financials", "Financials", items)
}

fn load_detail_activity_items(load: &LoadRecord, permissions: &[String]) -> Vec<(String, String)> {
    let mut items = vec![
        ("Updated".to_string(), compact_timestamp(&load.updated_at)),
        (
            "Lifecycle".to_string(),
            load_lifecycle_row_summary(load).phase,
        ),
    ];
    items.extend(load_note_items(load, permissions));
    items.extend(load_task_items(load, permissions));
    items.extend(load_stloads_items(load, permissions));
    items
}

fn load_detail_section_state(items: &[(String, String)]) -> &'static str {
    if items.is_empty() {
        return "empty";
    }

    if items.iter().any(|(_, value)| {
        text_has_any(
            Some(value),
            &[
                "not permitted",
                "restricted",
                "permission required",
                "access is restricted",
            ],
        )
    }) {
        return "restricted";
    }

    if items.iter().any(|(_, value)| {
        let value = value.trim();
        value == "#"
            || value.eq_ignore_ascii_case("stale selection")
            || value.eq_ignore_ascii_case("missing linked record")
    }) {
        return "stale-selection";
    }

    if items.iter().all(|(_, value)| {
        let value = value.trim();
        value.is_empty()
            || value == "-"
            || value.eq_ignore_ascii_case("none")
            || value.starts_with("No ")
    }) {
        return "empty";
    }

    "ready"
}

fn load_detail_linked_section_state(route_target: Option<&str>) -> &'static str {
    match route_target
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some("#") => "stale-selection",
        Some(value) if value.starts_with("/loads/") || value.starts_with("/tracking") => "ready",
        Some(_) => "degraded",
        None => "empty",
    }
}

fn load_detail_error_from_status(status: u16) -> LoadDetailErrorState {
    match status {
        0 => load_detail_error_state(LoadDetailErrorKind::Offline),
        401 | 403 => load_detail_error_state(LoadDetailErrorKind::Forbidden),
        404 => load_detail_error_state(LoadDetailErrorKind::NotFound),
        409 | 410 => load_detail_error_state(LoadDetailErrorKind::StaleSelection),
        _ => load_detail_error_state(LoadDetailErrorKind::Degraded),
    }
}

fn load_detail_error_state(kind: LoadDetailErrorKind) -> LoadDetailErrorState {
    let (title, message, action_label, action_href, retryable) = match kind {
        LoadDetailErrorKind::MissingSelection => (
            "Load not selected",
            "Choose a load from the Loads workspace.",
            "Open Loads",
            "/loads",
            false,
        ),
        LoadDetailErrorKind::Forbidden => (
            "Access restricted",
            "This load is outside your current access.",
            "Open Loads",
            "/loads",
            false,
        ),
        LoadDetailErrorKind::NotFound => (
            "Load not found",
            "The selected load is no longer available.",
            "Open Loads",
            "/loads",
            false,
        ),
        LoadDetailErrorKind::StaleSelection => (
            "Selection changed",
            "Refresh the Loads workspace before continuing.",
            "Open Loads",
            "/loads",
            true,
        ),
        LoadDetailErrorKind::Degraded => (
            "Load detail unavailable",
            "Some load detail sections could not be refreshed.",
            "Retry",
            "#retry",
            true,
        ),
        LoadDetailErrorKind::Offline => (
            "Connection unavailable",
            "Reconnect and retry this load.",
            "Retry",
            "#retry",
            true,
        ),
    };

    LoadDetailErrorState {
        kind,
        title,
        message,
        action_label,
        action_href,
        retryable,
    }
}

fn load_detail_section_view(section: LoadDetailSection) -> View {
    view! {
        <section class="loads-inspector-section load-detail-section" data-section=section.id data-state=section.state>
            <div class="loads-section-heading-row">
                <h3>{section.title}</h3>
                <span>{title_case_token(section.state)}</span>
            </div>
            <dl>
                {section.items.into_iter().map(|(label, value)| view! {
                    <div>
                        <dt>{label}</dt>
                        <dd>{value}</dd>
                    </div>
                }).collect_view()}
            </dl>
        </section>
    }
    .into_view()
}

fn load_detail_error_view(error: LoadDetailErrorState) -> View {
    view! {
        <section class="work-area detail-shell">
            <div class="detail-placeholder" data-state=format!("{:?}", error.kind)>
                <p class="eyebrow">"Load Detail"</p>
                <h2>{error.title}</h2>
                <p>{error.message}</p>
                <a href=error.action_href>{error.action_label}</a>
            </div>
        </section>
    }
    .into_view()
}

fn load_detail_loaded_view(load: LoadRecord, permissions: Vec<String>) -> View {
    let sections = load_detail_sections(&load, &permissions, None);
    view! {
        <>
            <nav class="detail-subnav" aria-label="Load sections">
                {sections.iter().map(|section| view! {
                    <a href=format!("#{}", section.id)>{section.title}</a>
                }).collect_view()}
            </nav>

            <section class="work-area detail-shell">
                <div class="grid-header">
                    <h2>{load.load_number.clone()}</h2>
                    <div class="grid-tools">
                        <a href="/loads">"Loads"</a>
                        <a href=load_status_mutation_route(&load)>"Update status"</a>
                    </div>
                </div>
                {load_action_strip(load_action_buttons(&load, &permissions))}
                <div class="loads-inspector-body load-detail-body">
                    {sections.into_iter().map(load_detail_section_view).collect_view()}
                </div>
            </section>
        </>
    }
    .into_view()
}

fn load_action_buttons(load: &LoadRecord, permissions: &[String]) -> Vec<LoadActionButton> {
    let policy = load_permission_policy(Some(load), permissions);
    vec![
        load_action_button(
            load,
            "Assign carrier",
            "/api/dashboard/actions/assign".to_string(),
            "POST",
            "loads.assign_carrier",
            policy.can_assign_carrier,
            load_mutation_disabled_reason(load, permissions),
        ),
        load_action_button(
            load,
            "Update status",
            load_status_mutation_route(load),
            "PATCH",
            "loads.update_status",
            policy.can_update_load && load_mutation_disabled_reason(load, permissions).is_empty(),
            load_mutation_disabled_reason(load, permissions),
        ),
        load_action_button(
            load,
            "Create task",
            "/api/dashboard/actions/create-task".to_string(),
            "POST",
            "loads.create_task",
            has_load_permission(permissions, "search.read"),
            if has_load_permission(permissions, "search.read") {
                String::new()
            } else {
                "Not permitted".to_string()
            },
        ),
        load_action_button(
            load,
            "Upload docs",
            format!("/loads/{}/documents/attach", urlencoding::encode(&load.id)),
            "GET",
            "loads.upload_documents",
            policy.can_upload_documents,
            load_upload_documents_disabled_reason(load, permissions),
        ),
        load_action_button(
            load,
            "Push STLoads",
            format!(
                "/api/loadboard/stloads/push?load_id={}",
                urlencoding::encode(&load.id)
            ),
            "POST",
            "loads.push_stloads",
            policy.can_push_stloads,
            load_push_stloads_disabled_reason(load, permissions),
        ),
        load_action_button(
            load,
            "Cancel",
            load_status_mutation_route(load),
            "PATCH",
            "loads.cancel",
            load_can_cancel_load(load, permissions),
            load_cancel_disabled_reason(load, permissions),
        ),
        load_action_button(
            load,
            "Hold",
            load_status_mutation_route(load),
            "PATCH",
            "loads.hold",
            load_can_hold_load(load, permissions),
            load_hold_disabled_reason(load, permissions),
        ),
        load_action_button(
            load,
            "Close",
            load_status_mutation_route(load),
            "PATCH",
            "loads.close",
            load_can_close_load(load, permissions),
            load_close_disabled_reason(load, permissions),
        ),
    ]
}

fn load_action_button(
    load: &LoadRecord,
    label: &'static str,
    route: String,
    method: &'static str,
    audit_operation: &'static str,
    enabled: bool,
    disabled_reason: String,
) -> LoadActionButton {
    LoadActionButton {
        label,
        route,
        method,
        enabled,
        disabled_reason,
        idempotency_key: load_action_idempotency_key(load, audit_operation),
        expected_updated_at: load.updated_at.clone(),
        audit_operation,
    }
}

fn load_bulk_actions(
    selected_load_ids: &[String],
    permissions: &[String],
) -> Vec<LoadActionButton> {
    let enabled = !selected_load_ids.is_empty() && has_load_permission(permissions, "search.loads");
    let export_enabled = !selected_load_ids.is_empty()
        && (has_load_permission(permissions, "search.export")
            || has_load_permission(permissions, "search.admin"));
    let disabled_reason = if selected_load_ids.is_empty() {
        "No loads selected".to_string()
    } else if !has_load_permission(permissions, "search.loads") {
        "Not permitted".to_string()
    } else {
        String::new()
    };
    let export_reason = if export_enabled {
        String::new()
    } else if selected_load_ids.is_empty() {
        "No loads selected".to_string()
    } else {
        "Not permitted".to_string()
    };
    let bulk_load = LoadRecord {
        contract_version: LOADS_CONTRACT_VERSION.to_string(),
        id: selected_load_ids.join(","),
        load_number: "bulk".to_string(),
        status: "bulk".to_string(),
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
        stops: Vec::new(),
        carrier_assignments: Vec::new(),
        tracking_events: Vec::new(),
        document_records: Vec::new(),
        attachment_records: Vec::new(),
        claim_records: Vec::new(),
        message_records: Vec::new(),
        note_records: Vec::new(),
        task_records: Vec::new(),
        accounting_records: Vec::new(),
        accessorial_records: Vec::new(),
        rate_confirmation_records: Vec::new(),
        exception_records: Vec::new(),
        appointment_records: Vec::new(),
        customer_tender_records: Vec::new(),
        load_template_records: Vec::new(),
        stloads_records: Vec::new(),
        audit_records: Vec::new(),
        updated_at: String::new(),
    };

    vec![
        load_action_button(
            &bulk_load,
            "Bulk status",
            "/api/loadboard/loads/bulk".to_string(),
            "POST",
            "loads.bulk_status",
            enabled,
            disabled_reason.clone(),
        ),
        load_action_button(
            &bulk_load,
            "Bulk assign",
            "/api/loadboard/loads/bulk".to_string(),
            "POST",
            "loads.bulk_assign",
            enabled,
            disabled_reason.clone(),
        ),
        load_action_button(
            &bulk_load,
            "Bulk export",
            "/api/loadboard/loads/bulk".to_string(),
            "POST",
            "loads.bulk_export",
            export_enabled,
            export_reason,
        ),
        load_action_button(
            &bulk_load,
            "Bulk STLoads",
            "/api/loadboard/loads/bulk".to_string(),
            "POST",
            "loads.bulk_stloads",
            enabled,
            disabled_reason,
        ),
    ]
}

fn load_bulk_result_message(outcome: &LoadBulkOutcome) -> String {
    let mut parts = Vec::new();
    if outcome.changed > 0 {
        parts.push(format!("{} changed", outcome.changed));
    }
    if outcome.failed > 0 {
        parts.push(format!("{} failed", outcome.failed));
    }
    if outcome.skipped > 0 {
        parts.push(format!("{} skipped", outcome.skipped));
    }
    if parts.is_empty() {
        "No changes".to_string()
    } else {
        parts.join(", ")
    }
}

fn load_action_idempotency_key(load: &LoadRecord, operation: &str) -> String {
    format!("{}:{}", load.id, operation.trim_start_matches("loads."))
}

fn load_status_mutation_route(load: &LoadRecord) -> String {
    format!(
        "/api/loadboard/loads/{}/status",
        urlencoding::encode(&load.id)
    )
}

fn load_lifecycle_row_summary(load: &LoadRecord) -> LoadLifecycleRowSummary {
    let phase = load_lifecycle_phase_label(&load.status);
    let next_action = load_lifecycle_next_actions(load)
        .into_iter()
        .next()
        .unwrap_or("No action");
    let target_status = load_lifecycle_action_target_status(next_action);
    let blockers = target_status
        .map(|target| load_lifecycle_required_field_blockers(load, target))
        .unwrap_or_default();
    let blocker_text = if blockers.is_empty() {
        "Clear".to_string()
    } else {
        blockers.join(", ")
    };
    let next_safe_action = if blockers.is_empty() {
        next_action.to_string()
    } else {
        format!("{next_action} blocked")
    };

    LoadLifecycleRowSummary {
        phase,
        next_safe_action,
        blockers: blocker_text,
        owner: required_text(load.owner.as_deref()),
        sla_state: load_lifecycle_sla_state(load),
        source_of_truth: load_lifecycle_source_of_truth(load),
    }
}

fn load_lifecycle_phase_label(status: &str) -> String {
    normalize_load_status(status)
        .map(|status| match status.as_str() {
            "quote" => "Quote".to_string(),
            "intake" => "Intake".to_string(),
            "entered" => "Created".to_string(),
            "tendered" => "Tendered".to_string(),
            "covered" => "Covered".to_string(),
            "dispatched" => "Dispatched".to_string(),
            "in_transit" => "In transit".to_string(),
            "delivered" => "Delivered".to_string(),
            "billed" => "Billed".to_string(),
            "closed" => "Closed".to_string(),
            "cancelled" => "Cancelled".to_string(),
            "on_hold" => "On hold".to_string(),
            _ => title_case_token(&status),
        })
        .unwrap_or_else(|| required_text(Some(status)))
}

fn load_lifecycle_action_target_status(action: &str) -> Option<&'static str> {
    match action.trim().to_ascii_lowercase().as_str() {
        "intake" => Some("intake"),
        "create" => Some("entered"),
        "tender" => Some("tendered"),
        "cover" => Some("covered"),
        "dispatch" => Some("dispatched"),
        "in transit" => Some("in_transit"),
        "deliver" => Some("delivered"),
        "bill" => Some("billed"),
        "close" => Some("closed"),
        "hold" => Some("on_hold"),
        "cancel" => Some("cancelled"),
        "resume" => Some("entered"),
        _ => None,
    }
}

fn load_lifecycle_sla_state(load: &LoadRecord) -> String {
    if is_terminal_load_status(&load.status) {
        return "Complete".to_string();
    }
    let next_action = load_lifecycle_next_actions(load)
        .into_iter()
        .next()
        .and_then(load_lifecycle_action_target_status);
    if next_action
        .map(|target| !load_lifecycle_required_field_blockers(load, target).is_empty())
        .unwrap_or(false)
    {
        return "At risk".to_string();
    }
    if text_has_any(
        load.exception_state.as_deref().or(Some(&load.status)),
        &["late", "overdue", "missed", "risk", "exception", "blocked"],
    ) {
        return "At risk".to_string();
    }
    "On track".to_string()
}

fn load_lifecycle_source_of_truth(load: &LoadRecord) -> String {
    if text_has_any(
        load.stloads_state.as_deref(),
        &["posted", "published", "synced", "accepted", "stloads"],
    ) || load.stloads_records.iter().any(|record| {
        text_has_any(
            record
                .push_status
                .as_deref()
                .or(record.publish_state.as_deref()),
            &["posted", "published", "synced", "accepted"],
        )
    }) {
        "STLoads".to_string()
    } else {
        "Saber TMS".to_string()
    }
}

fn load_row_aria_label(load: &LoadRecord) -> String {
    format!(
        "Load {} {} {} to {}",
        required_text(Some(&load.load_number)),
        required_text(Some(&load.status)),
        preferred_value(load.origin.as_deref(), load.origin_location_id.as_deref()),
        preferred_value(
            load.destination.as_deref(),
            load.destination_location_id.as_deref()
        )
    )
}

fn load_action_aria_label(action: &LoadActionButton) -> String {
    if action.enabled {
        action.label.to_string()
    } else if action.disabled_reason.trim().is_empty() {
        format!("{} unavailable", action.label)
    } else {
        format!("{} unavailable: {}", action.label, action.disabled_reason)
    }
}

fn load_can_mutate_load(load: &LoadRecord, permissions: &[String]) -> bool {
    has_load_permission(permissions, "search.loads") && !is_terminal_load_status(&load.status)
}

fn load_mutation_disabled_reason(load: &LoadRecord, permissions: &[String]) -> String {
    if !has_load_permission(permissions, "search.loads") {
        "Not permitted".to_string()
    } else if is_terminal_load_status(&load.status) {
        "Closed load".to_string()
    } else if load_can_transition_to(load, "dispatched") {
        load_lifecycle_required_field_blockers(load, "dispatched")
            .into_iter()
            .next()
            .unwrap_or("")
            .to_string()
    } else {
        String::new()
    }
}

fn load_can_upload_documents(load: &LoadRecord, permissions: &[String]) -> bool {
    has_load_permission(permissions, "search.documents") && load_documents_blocked(load)
}

fn load_upload_documents_disabled_reason(load: &LoadRecord, permissions: &[String]) -> String {
    if !has_load_permission(permissions, "search.documents") {
        "Not permitted".to_string()
    } else if !load_documents_blocked(load) {
        "Docs complete".to_string()
    } else {
        String::new()
    }
}

fn load_can_push_stloads_action(load: &LoadRecord, permissions: &[String]) -> bool {
    load_push_stloads_disabled_reason(load, permissions).is_empty()
}

fn load_push_stloads_disabled_reason(load: &LoadRecord, permissions: &[String]) -> String {
    if !has_load_permission(permissions, "search.loads") {
        return "Not permitted".to_string();
    }

    if !load_stloads_is_push_eligible(load) {
        return "Not eligible".to_string();
    }

    let state = load
        .stloads_records
        .first()
        .and_then(|record| record.push_status.as_deref())
        .or(load.stloads_state.as_deref());

    if text_has_any(state, &["posted", "published", "synced", "accepted"]) {
        "Already posted".to_string()
    } else if text_has_any(state, &["queued", "pending"]) {
        "Queued".to_string()
    } else if text_has_any(state, &["rate limit", "unavailable"]) {
        "Retry later".to_string()
    } else {
        String::new()
    }
}

fn load_can_hold_load(load: &LoadRecord, permissions: &[String]) -> bool {
    has_load_permission(permissions, "search.loads") && load_can_transition_to(load, "on_hold")
}

fn load_hold_disabled_reason(load: &LoadRecord, permissions: &[String]) -> String {
    if !has_load_permission(permissions, "search.loads") {
        "Not permitted".to_string()
    } else if !load_can_transition_to(load, "on_hold") {
        "Not allowed".to_string()
    } else {
        String::new()
    }
}

fn load_can_close_load(load: &LoadRecord, permissions: &[String]) -> bool {
    has_load_permission(permissions, "search.loads")
        && load_can_transition_to(load, "closed")
        && load_lifecycle_required_field_blockers(load, "closed").is_empty()
}

fn load_close_disabled_reason(load: &LoadRecord, permissions: &[String]) -> String {
    if !has_load_permission(permissions, "search.loads") {
        "Not permitted".to_string()
    } else if !load_lifecycle_required_field_blockers(load, "closed").is_empty() {
        "Missing docs".to_string()
    } else if !load_can_transition_to(load, "closed") {
        "Not ready".to_string()
    } else {
        String::new()
    }
}

fn load_can_cancel_load(load: &LoadRecord, permissions: &[String]) -> bool {
    has_load_permission(permissions, "search.loads") && load_can_transition_to(load, "cancelled")
}

fn load_cancel_disabled_reason(load: &LoadRecord, permissions: &[String]) -> String {
    if !has_load_permission(permissions, "search.loads") {
        "Not permitted".to_string()
    } else if is_terminal_load_status(&load.status) {
        "Closed load".to_string()
    } else if !load_can_transition_to(load, "cancelled") {
        "Not allowed".to_string()
    } else {
        String::new()
    }
}

fn load_can_transition_to(load: &LoadRecord, target_status: &str) -> bool {
    load_lifecycle_next_actions(load)
        .iter()
        .any(|action| normalize_load_status(action) == normalize_load_status(target_status))
}

fn load_lifecycle_required_field_blockers(
    load: &LoadRecord,
    target_status: &str,
) -> Vec<&'static str> {
    let mut blockers = Vec::new();
    let target = normalize_load_status(target_status);

    if matches!(
        target.as_deref(),
        Some("tendered" | "covered" | "dispatched" | "in_transit" | "delivered" | "closed")
    ) {
        if load
            .customer_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .is_none()
        {
            blockers.push("Missing customer");
        }
        if load
            .origin_location_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .is_none()
        {
            blockers.push("Missing origin");
        }
        if load
            .destination_location_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .is_none()
        {
            blockers.push("Missing destination");
        }
        if load
            .pickup_at
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .is_none()
        {
            blockers.push("Missing pickup");
        }
        if load
            .delivery_at
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .is_none()
        {
            blockers.push("Missing delivery");
        }
        if let (Some(pickup_at), Some(delivery_at)) = (&load.pickup_at, &load.delivery_at) {
            if delivery_at <= pickup_at {
                blockers.push("Invalid timing");
            }
        }
    }

    if matches!(
        target.as_deref(),
        Some("dispatched" | "in_transit" | "delivered" | "closed")
    ) && missing_text(load.carrier.as_deref())
    {
        blockers.push("Missing carrier");
    }

    if matches!(
        target.as_deref(),
        Some("dispatched" | "in_transit" | "delivered" | "closed")
    ) && load_carrier_compliance_blocks_dispatch(load)
    {
        blockers.push("Carrier compliance");
    }

    if matches!(
        target.as_deref(),
        Some("dispatched" | "in_transit" | "delivered" | "closed")
    ) && load_hazmat_compliance_blocks_lifecycle(load)
    {
        blockers.push("Hazmat compliance");
    }

    if target.as_deref() == Some("dispatched")
        && load
            .equipment_requirements
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .is_some()
        && load.carrier_eligible != Some(true)
    {
        blockers.push("Equipment mismatch");
    }

    if target.as_deref() == Some("closed")
        && (!load_missing_documents(load).is_empty() || load_documents_blocked(load))
    {
        blockers.push("Missing documents");
    }

    blockers
}

fn load_lifecycle_next_actions(load: &LoadRecord) -> Vec<&'static str> {
    match normalize_load_status(&load.status).as_deref() {
        Some("quote") => vec!["Intake", "Cancel"],
        Some("intake") => vec!["Create", "Hold", "Cancel"],
        Some("entered") => vec!["Tender", "Cover", "Hold", "Cancel"],
        Some("tendered") => vec!["Cover", "Hold", "Cancel"],
        Some("covered") => vec!["Dispatch", "Hold", "Cancel"],
        Some("dispatched") => vec!["In Transit", "Hold", "Cancel"],
        Some("in_transit") => vec!["Deliver", "Hold"],
        Some("delivered") => vec!["Bill"],
        Some("billed") => vec!["Close"],
        Some("on_hold") => vec!["Resume", "Cancel"],
        Some("closed") | Some("cancelled") => Vec::new(),
        _ => Vec::new(),
    }
}

fn normalize_load_status(status: &str) -> Option<String> {
    let normalized = status.trim().to_ascii_lowercase().replace([' ', '-'], "_");

    match normalized.as_str() {
        "quote" | "quoted" => Some("quote".to_string()),
        "intake" | "intaked" => Some("intake".to_string()),
        "entered" => Some("entered".to_string()),
        "created" | "create" => Some("entered".to_string()),
        "tendered" | "tender" => Some("tendered".to_string()),
        "covered" | "cover" => Some("covered".to_string()),
        "dispatched" | "dispatch" => Some("dispatched".to_string()),
        "in_transit" | "intransit" | "transit" => Some("in_transit".to_string()),
        "delivered" | "deliver" => Some("delivered".to_string()),
        "billed" | "bill" | "billing" => Some("billed".to_string()),
        "closed" | "close" => Some("closed".to_string()),
        "cancelled" | "canceled" | "cancel" => Some("cancelled".to_string()),
        "on_hold" | "hold" | "held" => Some("on_hold".to_string()),
        _ => None,
    }
}

fn load_apply_optimistic_status(
    mut loads: Vec<LoadRecord>,
    load_id: &str,
    action: &str,
    actor: &str,
) -> Vec<LoadRecord> {
    if let Some(load) = loads.iter_mut().find(|load| load.id == load_id) {
        load.status = load_optimistic_status_label(action);
        if !actor.trim().is_empty() {
            load.owner = Some(actor.trim().to_string());
        }
        load.audit_records.insert(
            0,
            LoadAuditRecord {
                id: Some(load_action_idempotency_key(load, action)),
                event_type: Some("user_action".to_string()),
                label: Some(load.status.clone()),
                occurred_at: Some(load.updated_at.clone()),
                actor: load.owner.clone(),
                source: Some("operator".to_string()),
                route_target: Some(load_audit_route(load)),
                summary: Some("Pending backend confirmation".to_string()),
            },
        );
    }
    loads
}

fn load_optimistic_status_label(action: &str) -> String {
    match action.trim().to_ascii_lowercase().as_str() {
        "cancel" | "cancelled" | "canceled" => "Cancel pending",
        "close" | "closed" => "Close pending",
        "hold" | "held" => "Hold pending",
        "assign" | "assign_carrier" => "Assignment pending",
        "dispatch" | "dispatched" => "Dispatch pending",
        _ => "Update pending",
    }
    .to_string()
}

fn load_reconcile_optimistic_load(
    mut loads: Vec<LoadRecord>,
    load_id: &str,
    backend_load: Option<LoadRecord>,
) -> Vec<LoadRecord> {
    if let Some(backend_load) = backend_load {
        if let Some(position) = loads.iter().position(|load| load.id == load_id) {
            loads[position] = backend_load;
        }
    }
    loads
}

fn load_apply_concurrency_conflict(
    mut loads: Vec<LoadRecord>,
    backend_load: &LoadRecord,
) -> Vec<LoadRecord> {
    if let Some(position) = loads.iter().position(|load| load.id == backend_load.id) {
        let mut restored = backend_load.clone();
        restored.audit_records.insert(
            0,
            LoadAuditRecord {
                id: Some(format!("{}:loads.concurrency_conflict", backend_load.id)),
                event_type: Some("conflict".to_string()),
                label: Some("Conflict".to_string()),
                occurred_at: Some(backend_load.updated_at.clone()),
                actor: backend_load.owner.clone(),
                source: Some("operator".to_string()),
                route_target: Some(load_audit_route(backend_load)),
                summary: Some("Updated by another user. Refresh.".to_string()),
            },
        );
        loads[position] = restored;
    }
    loads
}

fn load_apply_optimistic_task(
    mut loads: Vec<LoadRecord>,
    load_id: &str,
    title: &str,
    operation_key: &str,
) -> Vec<LoadRecord> {
    if let Some(load) = loads.iter_mut().find(|load| load.id == load_id) {
        let pending_id = load_optimistic_task_id(load_id, operation_key);
        load.task_records.insert(
            0,
            LoadTaskRecord {
                id: Some(pending_id),
                title: Some(title.trim().to_string()),
                status: Some("pending".to_string()),
                due_at: None,
                route_target: Some(format!("/tasks?entity_type=load&entity_id={}", load.id)),
                overdue: Some(false),
            },
        );
    }
    loads
}

fn load_optimistic_task_id(load_id: &str, operation_key: &str) -> String {
    format!(
        "optimistic:{}:{}",
        load_id.trim(),
        operation_key.trim().replace(' ', "_")
    )
}

fn load_reconcile_optimistic_task(
    mut loads: Vec<LoadRecord>,
    load_id: &str,
    optimistic_id: &str,
    backend_task: Option<LoadTaskRecord>,
) -> Vec<LoadRecord> {
    if let Some(load) = loads.iter_mut().find(|load| load.id == load_id) {
        load.task_records
            .retain(|task| task.id.as_deref() != Some(optimistic_id));
        if let Some(task) = backend_task {
            load.task_records.insert(0, task);
        }
    }
    loads
}

fn load_rollback_optimistic_load(
    mut loads: Vec<LoadRecord>,
    original: &LoadRecord,
) -> Vec<LoadRecord> {
    if let Some(position) = loads.iter().position(|load| load.id == original.id) {
        loads[position] = original.clone();
    }
    loads
}

fn load_optimistic_failure_message(_reason: &str) -> &'static str {
    "Action failed"
}

fn load_refresh_success(
    mut filters: LoadCommandFilters,
    page: LoadsListResponse,
) -> LoadRefreshOutcome {
    clear_missing_load_selection(&mut filters, &page.loads);
    let selected_id = load_selected_id_option(&filters.selected_id);
    let stale_sections = load_section_error_names(&page.section_errors);
    let has_partial_failure = !stale_sections.is_empty();

    LoadRefreshOutcome {
        loads: page.loads,
        filters,
        selected_id,
        stale_sections,
        message: has_partial_failure.then(|| "Partial failure".to_string()),
        error_kind: has_partial_failure.then_some(LoadErrorKind::PartialFailure),
        limit: page.limit,
        cursor: page.cursor,
        next_cursor: page.next_cursor,
    }
}

fn load_section_error_names(section_errors: &[LoadSectionError]) -> Vec<String> {
    section_errors
        .iter()
        .filter(|error| error.retryable)
        .filter_map(|error| normalize_load_section_error_name(&error.section))
        .collect()
}

fn normalize_load_section_error_name(section: &str) -> Option<String> {
    match section.trim().to_ascii_lowercase().as_str() {
        "summary" | "alerts" | "stops" | "carrier" | "tracking" | "documents" | "messages"
        | "tasks" | "accounting" | "stloads" | "audit" | "inspector" => {
            Some(section.trim().to_ascii_lowercase())
        }
        _ => None,
    }
}

fn load_refresh_failure(
    previous_loads: Vec<LoadRecord>,
    filters: LoadCommandFilters,
    error_kind: LoadErrorKind,
) -> LoadRefreshOutcome {
    let stale_sections = if error_kind == LoadErrorKind::StloadsUnavailable {
        vec!["stloads".to_string()]
    } else if previous_loads.is_empty() {
        Vec::new()
    } else if load_inspector_is_open(&filters) && !filters.selected_id.trim().is_empty() {
        vec!["table".to_string(), "inspector".to_string()]
    } else {
        vec!["table".to_string()]
    };
    let error_state = load_error_state(error_kind, !previous_loads.is_empty());
    let message = Some(error_state.message.to_string());

    LoadRefreshOutcome {
        loads: previous_loads,
        selected_id: load_selected_id_option(&filters.selected_id),
        filters,
        stale_sections,
        message,
        error_kind: Some(error_kind),
        limit: 25,
        cursor: 0,
        next_cursor: None,
    }
}

fn load_error_kind_from_status(status: u16) -> LoadErrorKind {
    match status {
        401 | 403 => LoadErrorKind::PermissionDenied,
        408 => LoadErrorKind::Offline,
        409 | 206 => LoadErrorKind::PartialFailure,
        423 | 424 => LoadErrorKind::StloadsUnavailable,
        429 => LoadErrorKind::RateLimited,
        _ => LoadErrorKind::BackendUnavailable,
    }
}

fn load_error_kind_from_transport(reason: &str) -> LoadErrorKind {
    let reason = reason.to_ascii_lowercase();
    if reason.contains("stloads") || reason.contains("loadboard") {
        LoadErrorKind::StloadsUnavailable
    } else if reason.contains("partial") {
        LoadErrorKind::PartialFailure
    } else if reason.contains("rate") || reason.contains("429") {
        LoadErrorKind::RateLimited
    } else if reason.contains("permission")
        || reason.contains("forbidden")
        || reason.contains("403")
    {
        LoadErrorKind::PermissionDenied
    } else if reason.contains("offline") || reason.contains("network") || reason.contains("fetch") {
        LoadErrorKind::Offline
    } else {
        LoadErrorKind::BackendUnavailable
    }
}

fn load_error_state(kind: LoadErrorKind, preserve_existing_data: bool) -> LoadErrorState {
    let (message, detail, retryable, retry_label) = match kind {
        LoadErrorKind::PermissionDenied => (
            "Permission denied",
            "Access is restricted.",
            false,
            "Check access",
        ),
        LoadErrorKind::Offline => ("Offline", "Connection unavailable.", true, "Retry loads"),
        LoadErrorKind::BackendUnavailable => (
            "Loads unavailable",
            "Service unavailable.",
            true,
            "Retry loads",
        ),
        LoadErrorKind::PartialFailure => (
            "Partial failure",
            "Some load data is stale.",
            true,
            "Retry section",
        ),
        LoadErrorKind::RateLimited => ("Rate limited", "Try again shortly.", true, "Retry later"),
        LoadErrorKind::StloadsUnavailable => (
            "STLoads unavailable",
            "Loadboard sync unavailable.",
            true,
            "Retry STLoads",
        ),
    };

    LoadErrorState {
        kind,
        message,
        detail,
        retryable,
        retry_label,
        preserve_existing_data,
    }
}

fn load_feature_degradation_policy(code: &str) -> LoadFeatureDegradationPolicy {
    match normalize_load_policy_token(code).as_str() {
        "accounting_unavailable" => LoadFeatureDegradationPolicy {
            message: "Accounting unavailable",
            sections: vec!["accounting"],
            retry_label: "Retry accounting",
            unaffected_workflows: vec![
                "loads",
                "status",
                "tracking",
                "documents",
                "stloads",
                "notes",
                "alerts",
            ],
            preserve_table: true,
            preserve_inspector: true,
        },
        "documents_unavailable" => LoadFeatureDegradationPolicy {
            message: "Documents unavailable",
            sections: vec!["documents", "attachments", "print"],
            retry_label: "Retry documents",
            unaffected_workflows: vec![
                "loads",
                "status",
                "tracking",
                "accounting",
                "stloads",
                "notes",
                "alerts",
            ],
            preserve_table: true,
            preserve_inspector: true,
        },
        "stloads_unavailable" => LoadFeatureDegradationPolicy {
            message: "STLoads unavailable",
            sections: vec!["stloads"],
            retry_label: "Retry STLoads",
            unaffected_workflows: vec![
                "loads",
                "status",
                "tracking",
                "documents",
                "accounting",
                "notes",
                "alerts",
            ],
            preserve_table: true,
            preserve_inspector: true,
        },
        _ => LoadFeatureDegradationPolicy {
            message: "Partial failure",
            sections: vec!["inspector"],
            retry_label: "Retry section",
            unaffected_workflows: vec!["loads"],
            preserve_table: true,
            preserve_inspector: true,
        },
    }
}

fn normalize_load_policy_token(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .replace(|ch: char| !ch.is_ascii_alphanumeric(), "_")
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

fn load_refresh_section_is_stale(sections: &[String], section: &str) -> bool {
    sections.iter().any(|value| value == section)
}

fn load_refresh_stale_message(sections: &[String]) -> Option<String> {
    if sections.is_empty() {
        None
    } else {
        Some("Stale".to_string())
    }
}

fn load_loading_kind(
    filters: &LoadCommandFilters,
    has_rows: bool,
    selected_load_available: bool,
    stloads_sync_loading: bool,
) -> LoadLoadingKind {
    if stloads_sync_loading {
        return LoadLoadingKind::StloadsSync;
    }

    if load_inspector_is_open(filters) && !selected_load_available {
        return LoadLoadingKind::Inspector;
    }

    if !filters.cursor.trim().is_empty() {
        return LoadLoadingKind::Pagination;
    }

    if has_rows {
        LoadLoadingKind::Refresh
    } else {
        LoadLoadingKind::Initial
    }
}

fn load_loading_label(kind: LoadLoadingKind) -> &'static str {
    match kind {
        LoadLoadingKind::Initial => "Loading",
        LoadLoadingKind::Refresh => "Refreshing",
        LoadLoadingKind::Pagination => "Paging",
        LoadLoadingKind::Inspector => "Loading",
        LoadLoadingKind::StloadsSync => "Syncing",
    }
}

fn load_loading_aria_label(kind: LoadLoadingKind) -> &'static str {
    match kind {
        LoadLoadingKind::Initial => "loads loading",
        LoadLoadingKind::Refresh => "loads refresh loading",
        LoadLoadingKind::Pagination => "loads page loading",
        LoadLoadingKind::Inspector => "load inspector loading",
        LoadLoadingKind::StloadsSync => "stloads sync loading",
    }
}

fn load_loading_table_class() -> &'static str {
    "loads-table-state loads-loading-state"
}

fn load_has_stloads_sync_loading(loads: &[LoadRecord]) -> bool {
    loads.iter().any(|load| {
        text_has_any(
            load.stloads_state.as_deref(),
            &["queued", "pending", "syncing", "in progress"],
        ) || load.stloads_records.iter().any(|record| {
            text_has_any(
                record.push_status.as_deref(),
                &["queued", "pending", "syncing", "in progress"],
            ) || text_has_any(
                record.publish_state.as_deref(),
                &["queued", "pending", "syncing", "in progress"],
            )
        })
    })
}

fn load_summary_items(
    load: &LoadRecord,
    permissions: &[String],
    user_display_timezone: Option<&str>,
) -> Vec<(String, String)> {
    load_summary_items_at(
        load,
        permissions,
        &browser_utc_now_rfc3339(),
        user_display_timezone,
    )
}

fn load_summary_items_at(
    load: &LoadRecord,
    permissions: &[String],
    now: &str,
    user_display_timezone: Option<&str>,
) -> Vec<(String, String)> {
    let eta = load_eta_risk(load, now);
    let lifecycle = load_lifecycle_row_summary(load);
    let mut items = vec![
        ("Load".to_string(), required_text(Some(&load.load_number))),
        ("Status".to_string(), required_text(Some(&load.status))),
        ("Lifecycle phase".to_string(), lifecycle.phase.clone()),
        (
            "Next safe action".to_string(),
            lifecycle.next_safe_action.clone(),
        ),
        ("Lifecycle blockers".to_string(), lifecycle.blockers.clone()),
        (
            "Cust".to_string(),
            required_text(load.customer.as_deref().or(load.customer_id.as_deref())),
        ),
        (
            "Orig".to_string(),
            required_text(
                load.origin
                    .as_deref()
                    .or(load.origin_location_id.as_deref()),
            ),
        ),
        (
            "Dest".to_string(),
            required_text(
                load.destination
                    .as_deref()
                    .or(load.destination_location_id.as_deref()),
            ),
        ),
        (
            "Pickup".to_string(),
            load.pickup_at
                .as_deref()
                .map(|timestamp| {
                    load_schedule_timestamp(load, "pickup", Some(timestamp), user_display_timezone)
                })
                .filter(|value| !value.trim().is_empty() && value != "-")
                .unwrap_or_else(missing_cell),
        ),
        (
            "Delivery".to_string(),
            load.delivery_at
                .as_deref()
                .map(|timestamp| {
                    load_schedule_timestamp(
                        load,
                        "delivery",
                        Some(timestamp),
                        user_display_timezone,
                    )
                })
                .filter(|value| !value.trim().is_empty() && value != "-")
                .unwrap_or_else(missing_cell),
        ),
        (
            "ETA".to_string(),
            format!("{} | {} | {}", eta.label, eta.reason, eta.route_target),
        ),
        (
            "Equip".to_string(),
            required_text(load.equipment_requirements.as_deref()),
        ),
        ("Hazmat".to_string(), load_hazmat_summary_state(load)),
        (
            "Refs".to_string(),
            required_text(load.references.as_deref()),
        ),
    ];

    if can_view_load_summary_field("owner", permissions) {
        items.push(("Owner".to_string(), lifecycle.owner.clone()));
    }

    items.push(("SLA".to_string(), lifecycle.sla_state));
    items.push(("Source of truth".to_string(), lifecycle.source_of_truth));
    items.push((
        "Updated".to_string(),
        required_text(Some(&compact_timestamp(&load.updated_at))),
    ));
    items
}

fn load_eta_risk(load: &LoadRecord, now: &str) -> LoadEtaRisk {
    let pickup_route = load_stop_route(load, "pickup");
    let delivery_route = load_stop_route(load, "delivery");

    if is_terminal_load_status(&load.status) {
        return LoadEtaRisk {
            state: LoadEtaRiskState::Complete,
            label: "Complete".to_string(),
            reason: "Terminal load".to_string(),
            route_target: format!("/loads/{}", load.id),
        };
    }

    let Some(now) = parse_tracking_timestamp(now) else {
        return LoadEtaRisk {
            state: LoadEtaRiskState::OnTime,
            label: "On time".to_string(),
            reason: "Schedule current".to_string(),
            route_target: format!("/loads/{}", load.id),
        };
    };

    let pickup_at = load.pickup_at.as_deref().and_then(parse_tracking_timestamp);
    let delivery_at = load
        .delivery_at
        .as_deref()
        .and_then(parse_tracking_timestamp);

    if pickup_at.is_none() || delivery_at.is_none() {
        return LoadEtaRisk {
            state: LoadEtaRiskState::MissingSchedule,
            label: "Schedule missing".to_string(),
            reason: "Pickup or delivery missing".to_string(),
            route_target: format!("/loads/{}", load.id),
        };
    }

    let pickup_at = pickup_at.unwrap();
    let delivery_at = delivery_at.unwrap();
    let pickup_done = load_pickup_is_done(load);
    let delivery_done = load_delivery_is_done(load);

    if !delivery_done && delivery_at <= now {
        return LoadEtaRisk {
            state: LoadEtaRiskState::DeliveryLate,
            label: "Late delivery".to_string(),
            reason: "Delivery past due".to_string(),
            route_target: delivery_route,
        };
    }

    if !pickup_done && pickup_at <= now {
        return LoadEtaRisk {
            state: LoadEtaRiskState::PickupLate,
            label: "Late pickup".to_string(),
            reason: "Pickup past due".to_string(),
            route_target: pickup_route,
        };
    }

    if !delivery_done && pickup_done && delivery_at - now <= Duration::hours(2) {
        return LoadEtaRisk {
            state: LoadEtaRiskState::DeliveryRisk,
            label: "Delivery risk".to_string(),
            reason: "Delivery inside 2h".to_string(),
            route_target: delivery_route,
        };
    }

    if !pickup_done && pickup_at - now <= Duration::hours(2) {
        return LoadEtaRisk {
            state: LoadEtaRiskState::PickupRisk,
            label: "Pickup risk".to_string(),
            reason: "Pickup inside 2h".to_string(),
            route_target: pickup_route,
        };
    }

    LoadEtaRisk {
        state: LoadEtaRiskState::OnTime,
        label: "On time".to_string(),
        reason: "Schedule current".to_string(),
        route_target: format!("/loads/{}", load.id),
    }
}

fn load_pickup_is_done(load: &LoadRecord) -> bool {
    text_has_any(
        Some(&load.status),
        &[
            "in_transit",
            "in-transit",
            "picked",
            "pickup complete",
            "delivered",
            "closed",
        ],
    )
}

fn load_delivery_is_done(load: &LoadRecord) -> bool {
    text_has_any(Some(&load.status), &["delivered", "closed"])
}

fn load_stop_items(load: &LoadRecord) -> Vec<(String, String)> {
    load_stop_rows(load)
        .into_iter()
        .map(|row| {
            (
                row.label,
                format!(
                    "{} | {} | {} | {}",
                    row.location, row.window, row.state, row.route_target
                ),
            )
        })
        .collect()
}

fn load_stop_rows(load: &LoadRecord) -> Vec<LoadStopInspectorRow> {
    let mut rows = vec![
        LoadStopInspectorRow {
            label: "Pickup".to_string(),
            location: required_text(
                load.origin
                    .as_deref()
                    .or(load.origin_location_id.as_deref()),
            ),
            window: load_stop_window(load.pickup_at.as_deref(), None),
            state: load_stop_state("pickup", load.pickup_at.as_deref(), Some(&load.status)),
            route_target: load_stop_route(load, "pickup"),
        },
        LoadStopInspectorRow {
            label: "Delivery".to_string(),
            location: required_text(
                load.destination
                    .as_deref()
                    .or(load.destination_location_id.as_deref()),
            ),
            window: load_stop_window(load.delivery_at.as_deref(), None),
            state: load_stop_state("delivery", load.delivery_at.as_deref(), Some(&load.status)),
            route_target: load_stop_route(load, "delivery"),
        },
    ];

    rows.extend(load.stops.iter().map(|stop| {
        let id = if stop.id.trim().is_empty() {
            stop.stop_type.trim()
        } else {
            stop.id.trim()
        };
        let label = stop
            .label
            .as_deref()
            .filter(|value| !value.trim().is_empty())
            .map(str::to_string)
            .or_else(|| stop.sequence.map(|sequence| format!("Stop {sequence}")))
            .unwrap_or_else(|| stop_type_label(&stop.stop_type).to_string());
        LoadStopInspectorRow {
            label,
            location: required_text(stop.location.as_deref().or(stop.address.as_deref())),
            window: load_stop_window(
                stop.appointment_start.as_deref(),
                stop.appointment_end.as_deref(),
            ),
            state: load_managed_stop_state(stop),
            route_target: stop
                .route_target
                .as_deref()
                .filter(|route| !route.trim().is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| load_stop_route(load, id)),
        }
    }));

    rows
}

fn load_managed_stop_state(stop: &LoadStopRecord) -> String {
    let lifecycle = load_stop_state(
        &stop.stop_type,
        stop.appointment_start.as_deref(),
        stop.status
            .as_deref()
            .or(stop.arrival_status.as_deref())
            .or(stop.departure_status.as_deref()),
    );
    if stop.arrival_status.is_none()
        && stop.departure_status.is_none()
        && stop.document_ids.is_empty()
    {
        return lifecycle;
    }
    let arrival = stop
        .arrival_status
        .as_deref()
        .map(title_case_token)
        .unwrap_or_else(|| "Pending".to_string());
    let departure = stop
        .departure_status
        .as_deref()
        .map(title_case_token)
        .unwrap_or_else(|| "Pending".to_string());
    let docs = if stop.document_ids.is_empty() {
        "No docs".to_string()
    } else {
        format!("{} docs", stop.document_ids.len())
    };

    format!("{lifecycle} | {arrival}/{departure} | {docs}")
}

fn load_stop_window(start: Option<&str>, end: Option<&str>) -> String {
    let Some(start) = start.filter(|value| !value.trim().is_empty()) else {
        return missing_cell();
    };
    let start = compact_timestamp(start);
    match end
        .filter(|value| !value.trim().is_empty())
        .map(compact_timestamp)
    {
        Some(end) => format!("{start} - {end}"),
        None => start,
    }
}

fn load_stop_state(stop_type: &str, appointment: Option<&str>, status: Option<&str>) -> String {
    if appointment
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .is_none()
    {
        return "Missing appt".to_string();
    }

    if text_has_any(status, &["late", "missed", "past due"]) {
        return "Late".to_string();
    }

    if text_has_any(status, &["done", "complete", "completed", "delivered"])
        || (stop_type.eq_ignore_ascii_case("pickup")
            && text_has_any(status, &["in-transit", "delivered"]))
    {
        return "Done".to_string();
    }

    "Scheduled".to_string()
}

fn load_stop_route(load: &LoadRecord, stop_id: &str) -> String {
    let stop_id = stop_id.trim();
    if stop_id.is_empty() {
        format!("/loads/{}/stops", load.id)
    } else {
        format!("/loads/{}/stops/{}", load.id, urlencoding::encode(stop_id))
    }
}

fn stop_type_label(stop_type: &str) -> &'static str {
    match stop_type.trim().to_ascii_lowercase().as_str() {
        "pickup" => "Pickup",
        "delivery" => "Delivery",
        _ => "Stop",
    }
}

fn load_contact_items(load: &LoadRecord, permissions: &[String]) -> Vec<(String, String)> {
    let customer_contact = load
        .customer_contact
        .clone()
        .unwrap_or_else(|| required_text(load.customer.as_deref()));
    let carrier_contact = load
        .carrier_contact
        .clone()
        .or_else(|| {
            load_primary_carrier_assignment(load).and_then(|assignment| assignment.contact.clone())
        })
        .or_else(|| load.driver_contact.clone())
        .unwrap_or_else(empty_cell);

    let mut items = vec![
        ("Customer".to_string(), customer_contact),
        ("Carrier".to_string(), carrier_contact),
        (
            "After hours".to_string(),
            load.after_hours_contact.clone().unwrap_or_else(empty_cell),
        ),
        (
            "History".to_string(),
            load.contact_history.clone().unwrap_or_else(empty_cell),
        ),
    ];

    let action = if has_load_permission(permissions, "search.loads") {
        format!("/loads/{}/contacts", urlencoding::encode(&load.id))
    } else {
        "Not permitted".to_string()
    };
    items.push(("Action".to_string(), action));
    items
}

fn load_carrier_items(load: &LoadRecord, permissions: &[String]) -> Vec<(String, String)> {
    let assignment = load_primary_carrier_assignment(load);
    let mut items = vec![
        (
            "Carrier".to_string(),
            required_text(
                assignment
                    .and_then(|assignment| assignment.carrier.as_deref())
                    .or(load.carrier.as_deref()),
            ),
        ),
        (
            "Contact".to_string(),
            load.carrier_contact
                .clone()
                .or_else(|| assignment.and_then(|assignment| assignment.contact.clone()))
                .or_else(|| load.driver_contact.clone())
                .unwrap_or_else(empty_cell),
        ),
        (
            "Dispatch".to_string(),
            assignment
                .and_then(|assignment| nonempty_owned(assignment.dispatch_contact.as_deref()))
                .unwrap_or_else(empty_cell),
        ),
        (
            "Equip".to_string(),
            assignment
                .and_then(|assignment| nonempty_owned(assignment.equipment.as_deref()))
                .unwrap_or_else(empty_cell),
        ),
    ];

    if has_load_permission(permissions, "search.accounting") {
        items.push((
            "Rate".to_string(),
            load.rate.clone().unwrap_or_else(empty_cell),
        ));
    }

    items.push(("Tender".to_string(), load_carrier_tender_state(load)));
    items.push((
        "Compliance".to_string(),
        load_carrier_compliance_warning(load),
    ));
    if let Some(value) = load_carrier_compliance_field(
        assignment.and_then(|assignment| assignment.insurance_state.as_deref()),
        &["expired", "cancelled", "invalid", "lapsed"],
    ) {
        items.push(("Insurance".to_string(), value));
    }
    if let Some(value) = load_carrier_compliance_field(
        assignment.and_then(|assignment| assignment.authority_state.as_deref()),
        &["inactive", "revoked", "out of service", "invalid"],
    ) {
        items.push(("Authority".to_string(), value));
    }
    if let Some(value) = load_carrier_compliance_field(
        assignment.and_then(|assignment| assignment.safety_state.as_deref()),
        &["unsatisfactory", "out of service", "blocked", "fail"],
    ) {
        items.push(("Safety".to_string(), value));
    }
    if let Some(reason) =
        assignment.and_then(|assignment| nonempty_owned(assignment.blocked_reason.as_deref()))
    {
        items.push(("Blocked".to_string(), format!("Blocked: {reason}")));
    }
    if let Some(blockers) = assignment
        .map(|assignment| assignment.eligibility_blockers.join(", "))
        .filter(|blockers| !blockers.trim().is_empty())
    {
        items.push(("Blockers".to_string(), blockers));
    }
    let override_state = load_carrier_compliance_override_state(load, permissions);
    if override_state != "Not needed" {
        items.push(("Override".to_string(), override_state));
    }
    items.push(("State".to_string(), load_carrier_assignment_state(load)));
    items.push((
        "Actions".to_string(),
        load_carrier_assignment_actions(load, permissions),
    ));
    items.push((
        "Audit".to_string(),
        load_carrier_assignment_audit_route(load),
    ));
    items
}

fn load_primary_carrier_assignment(load: &LoadRecord) -> Option<&LoadCarrierAssignmentRecord> {
    load.carrier_assignments.first()
}

fn load_carrier_assignment_state(load: &LoadRecord) -> String {
    if let Some(state) = load_primary_carrier_assignment(load)
        .and_then(|assignment| assignment.assignment_state.as_deref())
        .filter(|value| !value.trim().is_empty())
    {
        return title_case_token(state);
    }

    if let Some(tender_state) = load_primary_carrier_assignment(load)
        .and_then(|assignment| assignment.tender_state.as_deref())
        .filter(|value| !value.trim().is_empty())
    {
        return title_case_token(tender_state);
    }

    if missing_text(load.carrier.as_deref()) && !is_terminal_load_status(&load.status) {
        "Needs carrier".to_string()
    } else if missing_text(load.carrier.as_deref()) {
        "Unassigned".to_string()
    } else {
        "Assigned".to_string()
    }
}

fn load_carrier_table_cell(load: &LoadRecord) -> String {
    let carrier = load_primary_carrier_assignment(load)
        .and_then(|assignment| nonempty_owned(assignment.carrier.as_deref()))
        .or_else(|| nonempty_owned(load.carrier.as_deref()))
        .unwrap_or_else(empty_cell);
    let state = load_carrier_assignment_state(load);
    if carrier == "-" {
        state
    } else {
        format!("{carrier} | {state}")
    }
}

fn load_carrier_assignment_task_state(load: &LoadRecord) -> String {
    let Some(assignment) = load_primary_carrier_assignment(load) else {
        return "carrier_assignment_needed".to_string();
    };
    if load_carrier_compliance_blocks_dispatch(load) {
        "carrier_assignment_blocked".to_string()
    } else if text_has_any(assignment.assignment_state.as_deref(), &["assigned"]) {
        "carrier_assignment_ready".to_string()
    } else {
        "carrier_assignment_needed".to_string()
    }
}

fn load_carrier_assignment_search_text(load: &LoadRecord) -> String {
    let assignment = load_primary_carrier_assignment(load);
    [
        assignment.and_then(|assignment| assignment.carrier.as_deref()),
        assignment.and_then(|assignment| assignment.assignment_state.as_deref()),
        assignment.and_then(|assignment| assignment.eligibility.as_deref()),
        assignment.and_then(|assignment| assignment.blocked_reason.as_deref()),
        assignment.and_then(|assignment| assignment.dispatch_contact.as_deref()),
        load.carrier.as_deref(),
    ]
    .into_iter()
    .flatten()
    .filter(|value| !value.trim().is_empty())
    .collect::<Vec<_>>()
    .join(" | ")
}

fn load_carrier_assignment_dashboard_state(load: &LoadRecord) -> String {
    format!(
        "{} | {} | {}",
        load_carrier_assignment_state(load),
        load_carrier_compliance_warning(load),
        load_carrier_assignment_task_state(load)
    )
}

fn load_carrier_assignment_actions(load: &LoadRecord, permissions: &[String]) -> String {
    if !has_load_permission(permissions, "search.loads") {
        return "Not permitted".to_string();
    }

    let assigned = !missing_text(
        load_primary_carrier_assignment(load)
            .and_then(|assignment| assignment.carrier.as_deref())
            .or(load.carrier.as_deref()),
    );
    let tendered = text_has_any(Some(&load_carrier_tender_state(load)), &["tendered"]);
    let mut actions = if assigned {
        vec![
            format!(
                "Assign | {}",
                load_carrier_assignment_route_with_action(load, "assign")
            ),
            format!("Update | {}", load_carrier_assignment_route(load)),
            format!(
                "Reassign | {}",
                load_carrier_assignment_route_with_action(load, "reassign")
            ),
        ]
    } else {
        vec![format!(
            "Assign | {}",
            load_carrier_assignment_route_with_action(load, "assign")
        )]
    };

    if tendered {
        actions.push(format!(
            "Accept | {}",
            load_carrier_assignment_route_with_action(load, "accept")
        ));
        actions.push(format!(
            "Decline | {}",
            load_carrier_assignment_route_with_action(load, "decline")
        ));
    }

    actions.join(" | ")
}

fn load_carrier_assignment_route(load: &LoadRecord) -> String {
    format!("/loads/{}/carrier-assignment", load.id)
}

fn load_carrier_assignment_route_with_action(load: &LoadRecord, action: &str) -> String {
    format!(
        "{}?action={}",
        load_carrier_assignment_route(load),
        urlencoding::encode(action.trim())
    )
}

fn load_carrier_assignment_api_route(load: &LoadRecord) -> String {
    format!(
        "/api/loadboard/loads/{}/carrier-assignment",
        urlencoding::encode(&load.id)
    )
}

fn load_carrier_tender_state(load: &LoadRecord) -> String {
    load_primary_carrier_assignment(load)
        .and_then(|assignment| nonempty_owned(assignment.tender_state.as_deref()))
        .map(|value| title_case_token(&value))
        .unwrap_or_else(|| {
            if missing_text(load.carrier.as_deref()) {
                "Not tendered".to_string()
            } else {
                "Accepted".to_string()
            }
        })
}

fn load_carrier_compliance_warning(load: &LoadRecord) -> String {
    let state = load_primary_carrier_assignment(load)
        .and_then(|assignment| nonempty_owned(assignment.compliance_state.as_deref()))
        .unwrap_or_else(|| "Unknown".to_string());

    if text_has_any(
        Some(&state),
        &["clear", "ok", "valid", "approved", "eligible"],
    ) {
        "Clear".to_string()
    } else if state == "Unknown" || state == "-" {
        "Unknown".to_string()
    } else {
        format!("Warn: {state}")
    }
}

fn load_carrier_compliance_field(value: Option<&str>, blocking_terms: &[&str]) -> Option<String> {
    let value = nonempty_owned(value)?;
    if text_has_any(Some(&value), blocking_terms) {
        Some(format!("Block: {value}"))
    } else if text_has_any(Some(&value), &["clear", "ok", "valid", "approved"]) {
        Some("Clear".to_string())
    } else {
        Some(format!("Warn: {value}"))
    }
}

fn load_carrier_compliance_blocks_dispatch(load: &LoadRecord) -> bool {
    let Some(assignment) = load_primary_carrier_assignment(load) else {
        return false;
    };

    if nonempty_owned(assignment.override_reason.as_deref()).is_some() {
        return false;
    }

    nonempty_owned(assignment.blocked_reason.as_deref()).is_some()
        || text_has_any(
            assignment.compliance_state.as_deref(),
            &["blocked", "fail", "denied", "dnu"],
        )
        || text_has_any(
            assignment.insurance_state.as_deref(),
            &["expired", "cancelled", "invalid", "lapsed"],
        )
        || text_has_any(
            assignment.authority_state.as_deref(),
            &["inactive", "revoked", "out of service", "invalid"],
        )
        || text_has_any(
            assignment.safety_state.as_deref(),
            &["unsatisfactory", "out of service", "blocked", "fail"],
        )
}

fn load_hazmat_compliance_blocks_lifecycle(load: &LoadRecord) -> bool {
    if load.hazmat_required != Some(true) {
        return false;
    }
    if nonempty_owned(load.hazmat_override_reason.as_deref()).is_some() {
        return false;
    }

    !load_hazmat_compliance_complete(load) || load_hazmat_missing_documents(load)
}

fn load_hazmat_summary_state(load: &LoadRecord) -> String {
    if load.hazmat_required != Some(true) {
        return "-".to_string();
    }
    if let Some(reason) = nonempty_owned(load.hazmat_override_reason.as_deref()) {
        return format!("Override: {reason}");
    }
    if let Some(state) = nonempty_owned(load.hazmat_compliance_state.as_deref()) {
        if !text_has_any(Some(&state), &["ready", "clear", "complete", "approved"]) {
            return format!("Blocked: {state}");
        }
    }
    if load_hazmat_compliance_complete(load) && !load_hazmat_missing_documents(load) {
        return "Ready".to_string();
    }
    "Blocked".to_string()
}

fn load_hazmat_compliance_complete(load: &LoadRecord) -> bool {
    [
        load.hazmat_un_number.as_deref(),
        load.hazmat_class.as_deref(),
        load.hazmat_emergency_contact.as_deref(),
    ]
    .into_iter()
    .all(|value| value.map(str::trim).is_some_and(|value| !value.is_empty()))
}

fn load_hazmat_missing_documents(load: &LoadRecord) -> bool {
    let received = load_received_documents(load);
    !received
        .iter()
        .any(|label| label.to_ascii_lowercase().contains("hazmat"))
}

fn load_carrier_compliance_override_state(load: &LoadRecord, permissions: &[String]) -> String {
    if !has_load_permission(permissions, "search.loads") {
        return "Not permitted".to_string();
    }

    if let Some(reason) = load_primary_carrier_assignment(load)
        .and_then(|assignment| nonempty_owned(assignment.override_reason.as_deref()))
    {
        return format!(
            "Override: {reason} | {}",
            load_carrier_assignment_audit_route(load)
        );
    }

    if load_carrier_compliance_blocks_dispatch(load) {
        format!(
            "Reason required | {}",
            load_carrier_compliance_override_route(load)
        )
    } else {
        "Not needed".to_string()
    }
}

fn load_carrier_compliance_override_route(load: &LoadRecord) -> String {
    format!(
        "/loads/{}/carrier-compliance/override",
        urlencoding::encode(&load.id)
    )
}

fn load_carrier_compliance_override_api_route(load: &LoadRecord) -> String {
    format!(
        "/api/loadboard/loads/{}/carrier-compliance/override",
        urlencoding::encode(&load.id)
    )
}

fn load_carrier_assignment_audit_route(load: &LoadRecord) -> String {
    load_primary_carrier_assignment(load)
        .and_then(|assignment| nonempty_owned(assignment.audit_route.as_deref()))
        .unwrap_or_else(|| format!("/loads/{}/events?category=assignment", load.id))
}

fn load_customer_tender_items(load: &LoadRecord, permissions: &[String]) -> Vec<(String, String)> {
    if !has_load_permission(permissions, "search.loads") {
        return vec![("State".to_string(), "Not permitted".to_string())];
    }

    let tender = load.customer_tender_records.first();
    vec![
        (
            "State".to_string(),
            tender
                .and_then(|tender| nonempty_owned(tender.state.as_deref()))
                .map(|state| title_case_token(&state))
                .unwrap_or_else(|| "None".to_string()),
        ),
        (
            "Source".to_string(),
            tender
                .and_then(|tender| nonempty_owned(tender.source.as_deref()))
                .map(|source| title_case_token(&source))
                .unwrap_or_else(|| "Manual".to_string()),
        ),
        (
            "Customer".to_string(),
            tender
                .and_then(|tender| nonempty_owned(tender.customer.as_deref()))
                .or_else(|| nonempty_owned(load.customer.as_deref()))
                .unwrap_or_else(|| "Missing".to_string()),
        ),
        ("Lane".to_string(), load_customer_tender_lane(load, tender)),
        (
            "Pickup".to_string(),
            load_customer_tender_pickup(load, tender),
        ),
        (
            "Delivery".to_string(),
            load_customer_tender_delivery(load, tender),
        ),
        (
            "Rate".to_string(),
            tender
                .and_then(|tender| nonempty_owned(tender.rate.as_deref()))
                .or_else(|| nonempty_owned(load.rate.as_deref()))
                .unwrap_or_else(empty_cell),
        ),
        ("Refs".to_string(), load_customer_tender_references(tender)),
        ("Actions".to_string(), load_customer_tender_actions(tender)),
    ]
}

fn load_customer_tender_lane(
    load: &LoadRecord,
    tender: Option<&LoadCustomerTenderRecord>,
) -> String {
    let origin = tender
        .and_then(|tender| nonempty_owned(tender.origin.as_deref()))
        .or_else(|| nonempty_owned(load.origin.as_deref()))
        .unwrap_or_else(|| "Missing".to_string());
    let destination = tender
        .and_then(|tender| nonempty_owned(tender.destination.as_deref()))
        .or_else(|| nonempty_owned(load.destination.as_deref()))
        .unwrap_or_else(|| "Missing".to_string());
    format!("{origin} -> {destination}")
}

fn load_customer_tender_pickup(
    load: &LoadRecord,
    tender: Option<&LoadCustomerTenderRecord>,
) -> String {
    tender
        .and_then(|tender| tender.pickup_at.as_deref())
        .or(load.pickup_at.as_deref())
        .map(compact_timestamp)
        .unwrap_or_else(empty_cell)
}

fn load_customer_tender_delivery(
    load: &LoadRecord,
    tender: Option<&LoadCustomerTenderRecord>,
) -> String {
    tender
        .and_then(|tender| tender.delivery_at.as_deref())
        .or(load.delivery_at.as_deref())
        .map(compact_timestamp)
        .unwrap_or_else(empty_cell)
}

fn load_customer_tender_references(tender: Option<&LoadCustomerTenderRecord>) -> String {
    tender
        .and_then(|tender| tender.references.as_ref())
        .map(|references| {
            references
                .iter()
                .filter_map(|reference| nonempty_owned(Some(reference)))
                .collect::<Vec<_>>()
                .join(", ")
        })
        .filter(|references| !references.trim().is_empty())
        .unwrap_or_else(empty_cell)
}

fn load_customer_tender_actions(tender: Option<&LoadCustomerTenderRecord>) -> String {
    let Some(tender) = tender else {
        return "Create | /api/loadboard/loads/tenders".to_string();
    };
    let id = tender.id.as_deref().unwrap_or(":tender_id");
    let detail = tender
        .route_target
        .as_deref()
        .unwrap_or("/loads/tenders/:tender_id");
    format!(
        "Open | {detail} | Accept | /api/loadboard/loads/tenders/{}/accept | Reject | /api/loadboard/loads/tenders/{}/reject",
        urlencoding::encode(id),
        urlencoding::encode(id)
    )
}

fn load_template_items(load: &LoadRecord, permissions: &[String]) -> Vec<(String, String)> {
    if !has_load_permission(permissions, "search.loads") {
        return vec![("Template".to_string(), "Not permitted".to_string())];
    }

    let template = load.load_template_records.first();
    vec![
        (
            "Template".to_string(),
            template
                .and_then(|template| nonempty_owned(template.name.as_deref()))
                .unwrap_or_else(|| "None".to_string()),
        ),
        (
            "Customer".to_string(),
            template
                .and_then(|template| nonempty_owned(template.customer.as_deref()))
                .or_else(|| nonempty_owned(load.customer.as_deref()))
                .unwrap_or_else(empty_cell),
        ),
        ("Lane".to_string(), load_template_lane(load, template)),
        (
            "Equipment".to_string(),
            template
                .and_then(|template| nonempty_owned(template.equipment.as_deref()))
                .unwrap_or_else(empty_cell),
        ),
        (
            "Refs".to_string(),
            template
                .and_then(|template| template.references.as_ref())
                .map(|references| references.join(", "))
                .filter(|references| !references.trim().is_empty())
                .unwrap_or_else(empty_cell),
        ),
        (
            "Recurring".to_string(),
            template
                .and_then(|template| nonempty_owned(template.recurrence.as_deref()))
                .map(|recurrence| title_case_token(&recurrence))
                .unwrap_or_else(empty_cell),
        ),
        ("Actions".to_string(), load_template_actions(template)),
    ]
}

fn load_template_lane(load: &LoadRecord, template: Option<&LoadTemplateRecord>) -> String {
    let origin = template
        .and_then(|template| nonempty_owned(template.origin.as_deref()))
        .or_else(|| nonempty_owned(load.origin.as_deref()))
        .unwrap_or_else(|| "Missing".to_string());
    let destination = template
        .and_then(|template| nonempty_owned(template.destination.as_deref()))
        .or_else(|| nonempty_owned(load.destination.as_deref()))
        .unwrap_or_else(|| "Missing".to_string());
    format!("{origin} -> {destination}")
}

fn load_template_actions(template: Option<&LoadTemplateRecord>) -> String {
    let Some(template) = template else {
        return "Create | /api/loadboard/loads/templates".to_string();
    };
    let id = template.id.as_deref().unwrap_or(":template_id");
    let detail = template
        .route_target
        .as_deref()
        .unwrap_or("/loads/templates/:template_id");
    format!(
        "Open | {detail} | Create Load | /api/loadboard/loads/templates/{}/create-load | Recurrences | /api/loadboard/loads/templates/{}/recurrences",
        urlencoding::encode(id),
        urlencoding::encode(id)
    )
}

fn load_rate_confirmation_items(
    load: &LoadRecord,
    permissions: &[String],
) -> Vec<(String, String)> {
    if !has_load_permission(permissions, "search.documents") {
        return vec![("State".to_string(), "Not permitted".to_string())];
    }

    let record = load.rate_confirmation_records.first();
    vec![
        (
            "State".to_string(),
            load_rate_confirmation_state(load, record),
        ),
        (
            "Carrier".to_string(),
            record
                .and_then(|record| nonempty_owned(record.carrier.as_deref()))
                .or_else(|| nonempty_owned(load.carrier.as_deref()))
                .unwrap_or_else(|| "Missing".to_string()),
        ),
        (
            "Rate".to_string(),
            record
                .and_then(|record| nonempty_owned(record.rate.as_deref()))
                .or_else(|| nonempty_owned(load.rate.as_deref()))
                .unwrap_or_else(|| "Missing".to_string()),
        ),
        (
            "Sent".to_string(),
            record
                .and_then(|record| nonempty_owned(record.sent_to.as_deref()))
                .unwrap_or_else(empty_cell),
        ),
        (
            "Accepted".to_string(),
            record
                .and_then(|record| nonempty_owned(record.accepted_by.as_deref()))
                .unwrap_or_else(|| {
                    if load_rate_confirmation_is_accepted(load, record) {
                        "Accepted".to_string()
                    } else {
                        "No".to_string()
                    }
                }),
        ),
        (
            "Document".to_string(),
            load_rate_confirmation_document_route(load, record),
        ),
        (
            "Dispatch".to_string(),
            load_rate_confirmation_dispatch_state(load, record),
        ),
        (
            "Version".to_string(),
            load_rate_confirmation_version_summary(record),
        ),
        ("Actions".to_string(), load_rate_confirmation_actions(load)),
    ]
}

fn load_rate_confirmation_state(
    load: &LoadRecord,
    record: Option<&LoadRateConfirmationRecord>,
) -> String {
    record
        .and_then(|record| nonempty_owned(record.state.as_deref()))
        .map(|value| title_case_token(&value))
        .unwrap_or_else(|| {
            if load_rate_confirmation_is_accepted(load, record) {
                "Accepted".to_string()
            } else if text_has_any(load.documents.as_deref(), &["rate confirmation"]) {
                "Received".to_string()
            } else {
                "Not generated".to_string()
            }
        })
}

fn load_rate_confirmation_is_accepted(
    load: &LoadRecord,
    record: Option<&LoadRateConfirmationRecord>,
) -> bool {
    record
        .and_then(|record| record.state.as_deref())
        .is_some_and(|state| text_has_any(Some(state), &["accepted", "signed"]))
        || load.document_records.iter().any(|document| {
            text_has_any(
                document.kind.as_deref().or(document.label.as_deref()),
                &["rate"],
            ) && text_has_any(
                document.state.as_deref(),
                &["accepted", "signed", "ready", "complete"],
            )
        })
}

fn load_rate_confirmation_document_route(
    load: &LoadRecord,
    record: Option<&LoadRateConfirmationRecord>,
) -> String {
    record
        .and_then(|record| nonempty_owned(record.document_route.as_deref()))
        .or_else(|| {
            record
                .and_then(|record| record.document_id.as_deref())
                .map(|id| format!("/documents/{}", urlencoding::encode(id)))
        })
        .or_else(|| {
            load.document_records.iter().find_map(|document| {
                if text_has_any(
                    document.kind.as_deref().or(document.label.as_deref()),
                    &["rate"],
                ) {
                    document.route_target.clone()
                } else {
                    None
                }
            })
        })
        .unwrap_or_else(|| format!("/loads/{}/documents/attach?type=rate_confirmation", load.id))
}

fn load_rate_confirmation_dispatch_state(
    load: &LoadRecord,
    record: Option<&LoadRateConfirmationRecord>,
) -> String {
    if record
        .and_then(|record| record.dispatch_blocked)
        .unwrap_or(false)
        && !load_rate_confirmation_is_accepted(load, record)
    {
        "Blocked".to_string()
    } else {
        "Clear".to_string()
    }
}

fn load_rate_confirmation_actions(load: &LoadRecord) -> String {
    [
        format!(
            "Preview | /api/loadboard/loads/{}/rate-confirmation/preview",
            load.id
        ),
        format!(
            "Generate | /api/loadboard/loads/{}/rate-confirmation",
            load.id
        ),
        format!(
            "Send | /api/loadboard/loads/{}/rate-confirmation/send",
            load.id
        ),
        format!(
            "Resend | /api/loadboard/loads/{}/rate-confirmation/resend",
            load.id
        ),
        format!(
            "Revise | /api/loadboard/loads/{}/rate-confirmation/revisions",
            load.id
        ),
        format!(
            "Void | /api/loadboard/loads/{}/rate-confirmation/void",
            load.id
        ),
        format!(
            "Accept | /api/loadboard/loads/{}/rate-confirmation/acceptance",
            load.id
        ),
        format!(
            "Reject | /api/loadboard/loads/{}/rate-confirmation/rejection",
            load.id
        ),
    ]
    .join(" | ")
}

fn load_rate_confirmation_version_summary(record: Option<&LoadRateConfirmationRecord>) -> String {
    let Some(record) = record else {
        return "No versions".to_string();
    };
    if let Some(version) = record.version {
        let state = record
            .state
            .as_deref()
            .map(str::trim)
            .filter(|state| !state.is_empty())
            .unwrap_or("unknown");
        return format!("v{version} | {state}");
    }
    record
        .version_history
        .last()
        .and_then(|version| {
            Some(format!(
                "v{} | {}",
                version.version?,
                version.state.as_deref().unwrap_or("unknown")
            ))
        })
        .unwrap_or_else(|| "No versions".to_string())
}

fn load_exception_table_state(load: &LoadRecord) -> String {
    let severity = load
        .exception_severity
        .as_deref()
        .or_else(|| {
            load.exception_records
                .first()
                .and_then(|record| record.severity.as_deref())
        })
        .map(title_case_token)
        .unwrap_or_else(|| "None".to_string());
    let state = load
        .exception_state
        .as_deref()
        .or_else(|| {
            load.exception_records
                .first()
                .and_then(|record| record.state.as_deref())
        })
        .unwrap_or("none")
        .trim()
        .to_ascii_lowercase();

    format!("{severity} {state}")
}

fn load_exception_items(load: &LoadRecord, permissions: &[String]) -> Vec<(String, String)> {
    if !has_load_permission(permissions, "search.loads") {
        return vec![("State".to_string(), "Not permitted".to_string())];
    }

    let exception = load.exception_records.first();
    vec![
        (
            "State".to_string(),
            exception
                .and_then(|record| nonempty_owned(record.state.as_deref()))
                .or_else(|| nonempty_owned(load.exception_state.as_deref()))
                .map(|state| title_case_token(&state))
                .unwrap_or_else(|| "None".to_string()),
        ),
        (
            "Severity".to_string(),
            exception
                .and_then(|record| nonempty_owned(record.severity.as_deref()))
                .or_else(|| nonempty_owned(load.exception_severity.as_deref()))
                .map(|severity| title_case_token(&severity))
                .unwrap_or_else(empty_cell),
        ),
        (
            "Reason".to_string(),
            exception
                .and_then(|record| nonempty_owned(record.reason_label.as_deref()))
                .or_else(|| {
                    exception.and_then(|record| {
                        nonempty_owned(record.reason_code.as_deref())
                            .map(|reason| title_case_token(&reason))
                    })
                })
                .unwrap_or_else(empty_cell),
        ),
        (
            "Owner".to_string(),
            exception
                .and_then(|record| nonempty_owned(record.owner.as_deref()))
                .or_else(|| nonempty_owned(load.owner.as_deref()))
                .unwrap_or_else(empty_cell),
        ),
        (
            "Due".to_string(),
            exception
                .and_then(|record| record.due_at.as_deref())
                .map(compact_timestamp)
                .unwrap_or_else(empty_cell),
        ),
        (
            "Root cause".to_string(),
            exception
                .and_then(|record| nonempty_owned(record.root_cause.as_deref()))
                .unwrap_or_else(empty_cell),
        ),
        (
            "Blocker".to_string(),
            exception
                .and_then(|record| nonempty_owned(record.blocking_state.as_deref()))
                .unwrap_or_else(empty_cell),
        ),
        (
            "Next".to_string(),
            exception
                .and_then(|record| nonempty_owned(record.next_action.as_deref()))
                .unwrap_or_else(empty_cell),
        ),
        (
            "SLA".to_string(),
            exception
                .and_then(|record| record.sla_at.as_deref())
                .map(compact_timestamp)
                .unwrap_or_else(empty_cell),
        ),
        (
            "Audit".to_string(),
            exception
                .and_then(|record| nonempty_owned(record.audit_reference.as_deref()))
                .unwrap_or_else(empty_cell),
        ),
        (
            "Resolution".to_string(),
            exception
                .and_then(|record| nonempty_owned(record.resolution_note.as_deref()))
                .unwrap_or_else(empty_cell),
        ),
        (
            "Actions".to_string(),
            load_exception_actions(load, exception),
        ),
    ]
}

fn load_exception_actions(load: &LoadRecord, exception: Option<&LoadExceptionRecord>) -> String {
    let base = format!(
        "/api/loadboard/loads/{}/exceptions",
        urlencoding::encode(&load.id)
    );
    let id = exception
        .and_then(|record| record.id.as_deref())
        .unwrap_or(":exception_id");
    let detail = exception
        .and_then(|record| record.route_target.as_deref())
        .unwrap_or("/loads/:load_id/exceptions/:exception_id");
    format!(
        "Open | {detail} | PATCH {}/{} | Resolve | {}/{}/resolve | Escalate | {}/{}/escalate",
        base,
        urlencoding::encode(id),
        base,
        urlencoding::encode(id),
        base,
        urlencoding::encode(id)
    )
}

fn load_exception_dashboard_state(load: &LoadRecord) -> String {
    let exception = load.exception_records.first();
    let severity = exception
        .and_then(|record| nonempty_owned(record.severity.as_deref()))
        .or_else(|| nonempty_owned(load.exception_severity.as_deref()))
        .map(|value| title_case_token(&value))
        .unwrap_or_else(|| "None".to_string());
    let state = exception
        .and_then(|record| nonempty_owned(record.state.as_deref()))
        .or_else(|| nonempty_owned(load.exception_state.as_deref()))
        .unwrap_or_else(|| "none".to_string());
    let blocker = exception
        .and_then(|record| nonempty_owned(record.blocking_state.as_deref()))
        .unwrap_or_else(|| "clear".to_string());

    format!("{severity} | {state} | {blocker}")
}

fn load_exception_search_text(load: &LoadRecord) -> String {
    load.exception_records
        .iter()
        .flat_map(|record| {
            [
                record.reason_code.as_deref(),
                record.reason_label.as_deref(),
                record.owner.as_deref(),
                record.severity.as_deref(),
                record.state.as_deref(),
                record.root_cause.as_deref(),
                record.blocking_state.as_deref(),
                record.next_action.as_deref(),
                record.audit_reference.as_deref(),
            ]
        })
        .flatten()
        .chain(load.exception_state.as_deref())
        .chain(load.exception_severity.as_deref())
        .filter(|value| !value.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn load_exception_task_state(load: &LoadRecord) -> String {
    let exception = load.exception_records.first();
    if exception
        .and_then(|record| record.blocking_state.as_deref())
        .map(|value| !value.trim().is_empty())
        .unwrap_or(false)
    {
        "exception_blocked".to_string()
    } else if exception
        .and_then(|record| record.state.as_deref())
        .is_some_and(|state| state == "escalated")
    {
        "exception_escalated".to_string()
    } else if exception
        .and_then(|record| record.state.as_deref())
        .is_some_and(|state| state == "resolved")
    {
        "exception_resolved".to_string()
    } else {
        "exception_open".to_string()
    }
}

fn load_appointment_table_state(load: &LoadRecord) -> String {
    let state = load
        .appointment_records
        .first()
        .and_then(|record| nonempty_owned(record.state.as_deref()))
        .or_else(|| nonempty_owned(load.appointment_state.as_deref()))
        .map(|state| title_case_token(&state))
        .unwrap_or_else(|| "Missing".to_string());
    let timezone = load
        .appointment_records
        .first()
        .and_then(|record| nonempty_owned(record.facility_timezone.as_deref()))
        .or_else(|| nonempty_owned(load.appointment_timezone.as_deref()));

    if state == "Missing" {
        state
    } else if let Some(timezone) = timezone {
        format!("{state} {timezone}")
    } else {
        state
    }
}

fn load_appointment_items(load: &LoadRecord, permissions: &[String]) -> Vec<(String, String)> {
    if !has_load_permission(permissions, "search.loads") {
        return vec![("State".to_string(), "Not permitted".to_string())];
    }

    let appointment = load.appointment_records.first();
    vec![
        (
            "State".to_string(),
            appointment
                .and_then(|record| nonempty_owned(record.state.as_deref()))
                .or_else(|| nonempty_owned(load.appointment_state.as_deref()))
                .map(|state| title_case_token(&state))
                .unwrap_or_else(|| "Missing".to_string()),
        ),
        (
            "Stop".to_string(),
            appointment
                .and_then(|record| nonempty_owned(record.stop_type.as_deref()))
                .map(|stop| title_case_token(&stop))
                .unwrap_or_else(empty_cell),
        ),
        (
            "Requested".to_string(),
            load_appointment_window(
                appointment.and_then(|record| record.requested_start_at.as_deref()),
                appointment.and_then(|record| record.requested_end_at.as_deref()),
            ),
        ),
        (
            "Confirmed".to_string(),
            load_appointment_window(
                appointment.and_then(|record| record.confirmed_start_at.as_deref()),
                appointment.and_then(|record| record.confirmed_end_at.as_deref()),
            ),
        ),
        (
            "Timezone".to_string(),
            appointment
                .and_then(|record| nonempty_owned(record.facility_timezone.as_deref()))
                .or_else(|| nonempty_owned(load.appointment_timezone.as_deref()))
                .unwrap_or_else(empty_cell),
        ),
        (
            "Actions".to_string(),
            load_appointment_actions(load, appointment),
        ),
    ]
}

fn load_appointment_window(start: Option<&str>, end: Option<&str>) -> String {
    match (start, end) {
        (Some(start), Some(end)) => {
            format!("{} - {}", compact_timestamp(start), compact_timestamp(end))
        }
        (Some(start), None) => compact_timestamp(start),
        (None, Some(end)) => compact_timestamp(end),
        (None, None) => empty_cell(),
    }
}

fn load_appointment_actions(
    load: &LoadRecord,
    appointment: Option<&LoadAppointmentRecord>,
) -> String {
    let base = format!(
        "/api/loadboard/loads/{}/appointments",
        urlencoding::encode(&load.id)
    );
    let id = appointment
        .and_then(|record| record.id.as_deref())
        .unwrap_or(":appointment_id");
    let detail = appointment
        .and_then(|record| record.route_target.as_deref())
        .unwrap_or("/loads/:load_id/appointments/:appointment_id");
    format!(
        "Open | {detail} | Request | {base} | Confirm | {}/{}/confirm",
        base,
        urlencoding::encode(id)
    )
}

fn load_tracking_items(load: &LoadRecord) -> Vec<(String, String)> {
    let latest = latest_tracking_event(load);
    vec![
        (
            "Latest".to_string(),
            load_latest_tracking_label(load, latest),
        ),
        ("Next".to_string(), load_next_tracking_update(load, latest)),
        ("Progress".to_string(), load_tracking_progress(load, latest)),
        ("State".to_string(), load_tracking_state(load, latest)),
        ("Stops".to_string(), load_stop_tracking_readiness(load)),
        ("Timeline".to_string(), load_tracking_route(load, latest)),
    ]
}

fn load_stop_tracking_readiness(load: &LoadRecord) -> String {
    if load.stops.is_empty() {
        return "No managed stops".to_string();
    }
    load.stops
        .iter()
        .map(|stop| {
            format!(
                "{} {}",
                stop.sequence.unwrap_or_default(),
                load_managed_stop_state(stop)
            )
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

fn latest_tracking_event(load: &LoadRecord) -> Option<&LoadTrackingEvent> {
    load.tracking_events.first()
}

fn load_latest_tracking_label(load: &LoadRecord, event: Option<&LoadTrackingEvent>) -> String {
    if let Some(event) = event {
        let label = required_text(event.label.as_deref().or(event.status.as_deref()));
        let occurred = event
            .occurred_at
            .as_deref()
            .map(compact_timestamp)
            .unwrap_or_else(empty_cell);
        let location = event.location.clone().unwrap_or_else(empty_cell);
        return format!("{label} | {occurred} | {location}");
    }

    if text_has_any(
        load.tracking.as_deref(),
        &["fail", "error", "token", "exception"],
    ) {
        "No tracking".to_string()
    } else {
        load.tracking
            .clone()
            .unwrap_or_else(|| "No tracking".to_string())
    }
}

fn load_next_tracking_update(load: &LoadRecord, event: Option<&LoadTrackingEvent>) -> String {
    let freshness = load_tracking_freshness_now(load, event);
    if freshness.state != LoadTrackingFreshnessState::Current || freshness.next_update != "-" {
        return freshness.next_update;
    }

    if let Some(next) = event
        .and_then(|event| event.next_expected_at.as_deref())
        .map(compact_timestamp)
    {
        return next;
    }

    if load_tracking_has_gap(load, event) {
        "Carrier update needed".to_string()
    } else {
        empty_cell()
    }
}

fn load_tracking_progress(load: &LoadRecord, event: Option<&LoadTrackingEvent>) -> String {
    if let Some(event) = event {
        if text_has_any(
            event.label.as_deref().or(event.status.as_deref()),
            &["pickup", "picked"],
        ) {
            return "Pickup complete".to_string();
        }
    }

    let delivered = load.delivery_at.as_deref().is_some()
        && text_has_any(Some(&load.status), &["delivered", "closed"]);
    if delivered {
        "Delivered".to_string()
    } else if load.pickup_at.is_some() && text_has_any(Some(&load.status), &["covered", "entered"])
    {
        "Pickup scheduled".to_string()
    } else if load.pickup_at.is_some() {
        "Pickup complete".to_string()
    } else {
        "Pending pickup".to_string()
    }
}

fn load_tracking_state(load: &LoadRecord, event: Option<&LoadTrackingEvent>) -> String {
    if load_tracking_text_has_provider_gap(load, event) {
        "Tracking gap".to_string()
    } else {
        load_tracking_freshness_now(load, event).label
    }
}

fn load_tracking_has_gap(load: &LoadRecord, event: Option<&LoadTrackingEvent>) -> bool {
    load_tracking_freshness_now(load, event).state != LoadTrackingFreshnessState::Current
        || text_has_any(
            load.tracking
                .as_deref()
                .or(event.and_then(|event| event.status.as_deref())),
            &[
                "gap", "stale", "missing", "needed", "fail", "error", "offline",
            ],
        )
}

fn load_tracking_freshness_now(
    load: &LoadRecord,
    event: Option<&LoadTrackingEvent>,
) -> LoadTrackingFreshness {
    load_tracking_freshness(load, event, &browser_utc_now_rfc3339())
}

fn load_tracking_freshness(
    load: &LoadRecord,
    event: Option<&LoadTrackingEvent>,
    now: &str,
) -> LoadTrackingFreshness {
    let default_next = event
        .and_then(|event| event.next_expected_at.as_deref())
        .map(compact_timestamp)
        .unwrap_or_else(empty_cell);

    if load_tracking_text_has_state(load, event, &["missing"]) {
        return LoadTrackingFreshness {
            state: LoadTrackingFreshnessState::Missing,
            label: "Tracking missing".to_string(),
            next_update: "Now".to_string(),
        };
    }

    if load_tracking_text_has_state(load, event, &["stale"])
        || load_tracking_text_has_provider_gap(load, event)
    {
        return LoadTrackingFreshness {
            state: LoadTrackingFreshnessState::Stale,
            label: "Tracking stale".to_string(),
            next_update: default_next_for_gap(default_next),
        };
    }

    let Some(now) = parse_tracking_timestamp(now) else {
        return LoadTrackingFreshness {
            state: LoadTrackingFreshnessState::Current,
            label: "Current".to_string(),
            next_update: default_next,
        };
    };

    if event.is_none() && load_requires_tracking(load) {
        return LoadTrackingFreshness {
            state: LoadTrackingFreshnessState::Missing,
            label: "Tracking missing".to_string(),
            next_update: "Now".to_string(),
        };
    }

    if let Some(next_expected) = event
        .and_then(|event| event.next_expected_at.as_deref())
        .and_then(parse_tracking_timestamp)
    {
        if next_expected < now {
            return LoadTrackingFreshness {
                state: LoadTrackingFreshnessState::Stale,
                label: "Tracking stale".to_string(),
                next_update: compact_timestamp(&next_expected.to_rfc3339()),
            };
        }
    }

    if let Some(last_seen) = event
        .and_then(|event| event.occurred_at.as_deref())
        .and_then(parse_tracking_timestamp)
    {
        if now.signed_duration_since(last_seen) > load_tracking_stale_threshold(load) {
            return LoadTrackingFreshness {
                state: LoadTrackingFreshnessState::Stale,
                label: "Tracking stale".to_string(),
                next_update: default_next_for_gap(default_next),
            };
        }
    }

    LoadTrackingFreshness {
        state: LoadTrackingFreshnessState::Current,
        label: "Current".to_string(),
        next_update: default_next,
    }
}

fn load_tracking_text_has_provider_gap(
    load: &LoadRecord,
    event: Option<&LoadTrackingEvent>,
) -> bool {
    load_tracking_text_has_state(load, event, &["gap", "needed", "fail", "error", "offline"])
}

fn load_tracking_text_has_state(
    load: &LoadRecord,
    event: Option<&LoadTrackingEvent>,
    needles: &[&str],
) -> bool {
    text_has_any(
        load.tracking
            .as_deref()
            .or(event.and_then(|event| event.status.as_deref())),
        needles,
    )
}

fn load_requires_tracking(load: &LoadRecord) -> bool {
    load.pickup_at.is_some()
        && !text_has_any(
            Some(&load.status),
            &["entered", "cancelled", "delivered", "closed"],
        )
}

fn load_tracking_stale_threshold(load: &LoadRecord) -> Duration {
    if text_has_any(Some(&load.status), &["in_transit", "dispatched"]) {
        Duration::hours(4)
    } else {
        Duration::hours(6)
    }
}

fn parse_tracking_timestamp(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|value| value.with_timezone(&Utc))
}

fn default_next_for_gap(value: String) -> String {
    if value == "-" {
        "Carrier update needed".to_string()
    } else {
        value
    }
}

fn load_tracking_route(load: &LoadRecord, event: Option<&LoadTrackingEvent>) -> String {
    let mut route = format!("/tracking?load_id={}", urlencoding::encode(&load.id));
    if let Some(event) = event {
        if !event.id.trim().is_empty() {
            route.push_str("&event_id=");
            route.push_str(&urlencoding::encode(event.id.trim()));
        }
        if let Some(status) = event
            .status
            .as_deref()
            .filter(|value| !value.trim().is_empty())
        {
            route.push_str("&indicator=");
            route.push_str(&urlencoding::encode(status.trim()));
        }
    } else if load_tracking_text_has_provider_gap(load, event) {
        route.push_str("&indicator=tracking_gap");
    } else {
        match load_tracking_freshness_now(load, event).state {
            LoadTrackingFreshnessState::Stale => route.push_str("&indicator=tracking_stale"),
            LoadTrackingFreshnessState::Missing => route.push_str("&indicator=tracking_missing"),
            LoadTrackingFreshnessState::Current => {}
        }
    }
    route
}

fn load_document_items(load: &LoadRecord, permissions: &[String]) -> Vec<(String, String)> {
    let required = load_required_documents(load);
    let received = load_received_documents(load);
    let missing = load_missing_documents(load);
    let blocked = !missing.is_empty() || load_documents_blocked(load);
    let records = load_document_records_route(load);
    let action = load_document_action(load, permissions, blocked);
    let blockers = load_document_blockers(load, &missing);
    let print_outputs = load_print_output_actions(load, permissions)
        .into_iter()
        .map(|(label, route)| format!("{label} {route}"))
        .collect::<Vec<_>>();

    vec![
        ("Required".to_string(), join_or_dash(&required)),
        ("Received".to_string(), join_or_value(&received, "None")),
        ("Missing".to_string(), join_or_value(&missing, "None")),
        (
            "Readiness".to_string(),
            if blocked { "Blocked" } else { "Ready" }.to_string(),
        ),
        ("Action".to_string(), action),
        ("Records".to_string(), records),
        ("Stops".to_string(), load_stop_document_summary(load)),
        (
            "Print".to_string(),
            join_or_value(&print_outputs, "Not permitted"),
        ),
        ("Blockers".to_string(), join_or_value(&blockers, "None")),
    ]
}

fn load_stop_document_summary(load: &LoadRecord) -> String {
    if load.stops.is_empty() {
        return "No stop documents".to_string();
    }
    load.stops
        .iter()
        .map(|stop| {
            format!(
                "{}:{}",
                stop.sequence.unwrap_or_default(),
                stop.document_ids.len()
            )
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

fn load_print_output_actions(load: &LoadRecord, permissions: &[String]) -> Vec<(String, String)> {
    const LOAD_PRINT_OUTPUT_ACTION_ROUTE_TEMPLATE: &str = "/loads/:load_id/print-outputs";
    let _route_template = LOAD_PRINT_OUTPUT_ACTION_ROUTE_TEMPLATE;
    if !has_load_permission(permissions, "search.documents") {
        return Vec::new();
    }

    [
        ("Load sheet", "load_sheet"),
        ("Rate confirmation", "rate_confirmation"),
        ("BOL packet", "bol_packet"),
        ("POD packet", "pod_packet"),
    ]
    .into_iter()
    .map(|(label, output_type)| {
        (
            label.to_string(),
            format!(
                "/loads/{}/print-outputs?output_type={}",
                urlencoding::encode(&load.id),
                output_type
            ),
        )
    })
    .collect()
}

fn load_required_documents(load: &LoadRecord) -> Vec<String> {
    let mut required = Vec::new();
    for record in &load.document_records {
        if let Some(label) = load_document_label(record) {
            push_unique(&mut required, label);
        }
    }

    if required.is_empty() {
        for label in ["BOL", "POD", "Rate confirmation"] {
            push_unique(&mut required, label.to_string());
        }
    }

    if load.hazmat_required == Some(true) {
        push_unique(&mut required, "Hazmat certification".to_string());
    }

    required
}

fn load_received_documents(load: &LoadRecord) -> Vec<String> {
    let mut received = Vec::new();
    for record in &load.document_records {
        if document_state_is_received(record.state.as_deref()) {
            if let Some(label) = load_document_label(record) {
                push_unique(&mut received, label);
            }
        }
    }

    if received.is_empty() && text_has_any(load.documents.as_deref(), &["ready", "complete"]) {
        received.push("Documents ready".to_string());
    }

    received
}

fn load_missing_documents(load: &LoadRecord) -> Vec<String> {
    let mut missing = Vec::new();
    for record in &load.document_records {
        if document_state_is_blocking(record.state.as_deref()) {
            if let Some(label) = load_document_label(record) {
                push_unique(&mut missing, label);
            }
        }
    }

    if missing.is_empty() {
        let document_text = load.documents.as_deref();
        for (needle, label) in [
            ("pod", "POD"),
            ("bol", "BOL"),
            ("rate", "Rate confirmation"),
            ("tender", "Tender"),
            ("invoice", "Invoice"),
        ] {
            if text_has_any(document_text, &["missing"]) && text_has_any(document_text, &[needle]) {
                push_unique(&mut missing, label.to_string());
            }
        }
    }

    missing
}

fn load_documents_blocked(load: &LoadRecord) -> bool {
    text_has_any(
        load.documents.as_deref(),
        &["missing", "blocked", "hold", "needed", "pending"],
    )
}

fn load_document_action(load: &LoadRecord, permissions: &[String], blocked: bool) -> String {
    if !has_load_permission(permissions, "search.documents") {
        return "Not permitted".to_string();
    }

    if blocked {
        format!("/loads/{}/documents/attach", urlencoding::encode(&load.id))
    } else {
        "Complete".to_string()
    }
}

fn load_document_records_route(load: &LoadRecord) -> String {
    let mut routes = Vec::new();
    for record in &load.document_records {
        if let Some(route) = record
            .route_target
            .as_deref()
            .filter(|route| !route.trim().is_empty())
        {
            push_unique(&mut routes, route.trim().to_string());
        } else if let Some(id) = record.id.as_deref().filter(|id| !id.trim().is_empty()) {
            push_unique(
                &mut routes,
                format!("/documents/{}", urlencoding::encode(id.trim())),
            );
        }
    }

    join_or_value(
        &routes,
        &format!("/loads/{}/documents", urlencoding::encode(&load.id)),
    )
}

fn load_document_blockers(load: &LoadRecord, missing: &[String]) -> Vec<String> {
    let mut blockers = Vec::new();
    for record in &load.document_records {
        if !document_state_is_blocking(record.state.as_deref()) {
            continue;
        }
        if let Some(blocker) = record.blocker.as_deref() {
            push_unique(&mut blockers, title_case_token(blocker));
        }
    }

    for label in missing {
        let normalized = label.to_ascii_lowercase();
        if normalized.contains("rate") || normalized.contains("tender") {
            push_unique(&mut blockers, "Dispatch".to_string());
        }
        if normalized.contains("bol") {
            push_unique(&mut blockers, "Delivery".to_string());
        }
        if normalized.contains("pod") || normalized.contains("invoice") {
            push_unique(&mut blockers, "Billing".to_string());
        }
    }

    if blockers.is_empty() && load_documents_blocked(load) {
        blockers.push("Review".to_string());
    }

    blockers
}

fn load_document_label(record: &LoadDocumentRecord) -> Option<String> {
    record
        .label
        .as_deref()
        .or(record.kind.as_deref())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
}

fn document_state_is_received(state: Option<&str>) -> bool {
    text_has_any(
        state,
        &["ready", "received", "uploaded", "attached", "complete"],
    )
}

fn document_state_is_blocking(state: Option<&str>) -> bool {
    text_has_any(state, &["missing", "pending", "needed", "blocked", "hold"])
}

fn title_case_token(value: &str) -> String {
    let mut chars = value.trim().chars();
    let Some(first) = chars.next() else {
        return "Review".to_string();
    };
    format!(
        "{}{}",
        first.to_uppercase().collect::<String>(),
        chars.as_str().to_ascii_lowercase()
    )
}

fn push_unique(values: &mut Vec<String>, value: String) {
    if !values
        .iter()
        .any(|existing| existing.eq_ignore_ascii_case(&value))
    {
        values.push(value);
    }
}

fn join_or_dash(values: &[String]) -> String {
    join_or_value(values, "-")
}

fn join_or_value(values: &[String], fallback: &str) -> String {
    if values.is_empty() {
        fallback.to_string()
    } else {
        values.join(", ")
    }
}

fn load_attachment_items(load: &LoadRecord, permissions: &[String]) -> Vec<(String, String)> {
    let can_view = has_load_permission(permissions, "search.documents");
    let latest = load_latest_attachment(load, can_view);

    vec![
        (
            "Photos".to_string(),
            load_attachment_count(load, &["photo", "pod_image"]).to_string(),
        ),
        (
            "Receipts".to_string(),
            load_attachment_count(load, &["receipt"]).to_string(),
        ),
        (
            "Claims".to_string(),
            load_attachment_count(load, &["claim_file"]).to_string(),
        ),
        (
            "Latest".to_string(),
            latest
                .map(load_attachment_summary)
                .unwrap_or_else(|| "No attachments".to_string()),
        ),
        (
            "Upload".to_string(),
            if can_view {
                format!("/loads/{}/attachments", urlencoding::encode(&load.id))
            } else {
                "Not permitted".to_string()
            },
        ),
        (
            "Records".to_string(),
            latest
                .and_then(|attachment| nonempty_owned(attachment.route_target.as_deref()))
                .or_else(|| {
                    latest.and_then(|attachment| {
                        attachment.id.as_deref().and_then(|id| {
                            (!id.trim().is_empty()).then(|| {
                                format!(
                                    "/loads/{}/attachments/{}",
                                    urlencoding::encode(&load.id),
                                    urlencoding::encode(id.trim())
                                )
                            })
                        })
                    })
                })
                .unwrap_or_else(|| format!("/loads/{}/attachments", urlencoding::encode(&load.id))),
        ),
        (
            "Timeline".to_string(),
            latest
                .and_then(|attachment| nonempty_owned(attachment.event_route.as_deref()))
                .unwrap_or_else(|| {
                    format!(
                        "/loads/{}/events?category=document",
                        urlencoding::encode(&load.id)
                    )
                }),
        ),
    ]
}

fn load_attachment_count(load: &LoadRecord, categories: &[&str]) -> usize {
    load.attachment_records
        .iter()
        .filter(|attachment| {
            let category = attachment.category.as_deref().unwrap_or("other");
            categories
                .iter()
                .any(|expected| category.eq_ignore_ascii_case(expected))
        })
        .count()
}

fn load_latest_attachment(
    load: &LoadRecord,
    can_view_sensitive: bool,
) -> Option<&LoadAttachmentRecord> {
    load.attachment_records
        .iter()
        .filter(|attachment| can_view_sensitive || attachment.sensitive != Some(true))
        .max_by_key(|attachment| {
            attachment
                .created_at
                .as_deref()
                .unwrap_or_default()
                .to_string()
        })
}

fn load_attachment_summary(attachment: &LoadAttachmentRecord) -> String {
    let category = attachment
        .category
        .as_deref()
        .map(load_attachment_category_label)
        .unwrap_or_else(|| "Attachment".to_string());
    let file = attachment
        .file_name
        .as_deref()
        .filter(|file| !file.trim().is_empty())
        .unwrap_or("-");
    let size = attachment
        .size_bytes
        .map(load_attachment_size_label)
        .unwrap_or_else(empty_cell);
    let kind = attachment
        .content_type
        .as_deref()
        .filter(|kind| !kind.trim().is_empty())
        .unwrap_or("-");

    format!("{category} - {file} - {size} - {kind}")
}

fn load_attachment_category_label(category: &str) -> String {
    match category {
        "photo" => "Photo".to_string(),
        "pod_image" => "POD image".to_string(),
        "receipt" => "Receipt".to_string(),
        "claim_file" => "Claim".to_string(),
        _ => "Attachment".to_string(),
    }
}

fn load_attachment_size_label(size_bytes: i64) -> String {
    if size_bytes >= 1024 * 1024 {
        format!("{:.1} MB", size_bytes as f64 / 1024.0 / 1024.0)
    } else if size_bytes >= 1024 {
        format!("{:.1} KB", size_bytes as f64 / 1024.0)
    } else {
        format!("{size_bytes} B")
    }
}

fn load_claim_items(load: &LoadRecord, permissions: &[String]) -> Vec<(String, String)> {
    let can_update = has_load_permission(permissions, "search.loads");
    let latest = load_latest_claim(load);
    let open_count = load
        .claim_records
        .iter()
        .filter(|claim| {
            !matches!(
                claim.state.as_deref().unwrap_or("opened"),
                "resolved" | "closed"
            )
        })
        .count();
    let hold_count = load
        .claim_records
        .iter()
        .filter(|claim| claim.accounting_hold == Some(true))
        .count();

    vec![
        ("Open".to_string(), open_count.to_string()),
        (
            "Damage".to_string(),
            load_claim_count(load, &["damage"]).to_string(),
        ),
        (
            "Short/Over".to_string(),
            load_claim_count(load, &["shortage", "overage"]).to_string(),
        ),
        (
            "Refusal".to_string(),
            load_claim_count(load, &["refusal"]).to_string(),
        ),
        (
            "Hold".to_string(),
            if hold_count == 0 {
                "Clear".to_string()
            } else {
                hold_count.to_string()
            },
        ),
        (
            "Latest".to_string(),
            latest
                .map(load_claim_summary)
                .unwrap_or_else(|| "No claims".to_string()),
        ),
        (
            "Action".to_string(),
            if can_update {
                format!("/loads/{}/claims", urlencoding::encode(&load.id))
            } else {
                "Not permitted".to_string()
            },
        ),
        (
            "Records".to_string(),
            latest
                .map(load_claim_route)
                .unwrap_or_else(|| format!("/loads/{}/claims", urlencoding::encode(&load.id))),
        ),
        (
            "Evidence".to_string(),
            latest
                .and_then(|claim| {
                    nonempty_owned(claim.document_route.as_deref())
                        .or_else(|| nonempty_owned(claim.attachment_route.as_deref()))
                })
                .unwrap_or_else(|| format!("/loads/{}/attachments", urlencoding::encode(&load.id))),
        ),
        (
            "Accounting".to_string(),
            latest
                .and_then(|claim| nonempty_owned(claim.accounting_route.as_deref()))
                .unwrap_or_else(|| format!("/loads/{}/accounting", urlencoding::encode(&load.id))),
        ),
        (
            "Timeline".to_string(),
            latest
                .and_then(|claim| nonempty_owned(claim.event_route.as_deref()))
                .unwrap_or_else(|| {
                    format!(
                        "/loads/{}/events?category=document",
                        urlencoding::encode(&load.id)
                    )
                }),
        ),
    ]
}

fn load_claim_count(load: &LoadRecord, kinds: &[&str]) -> usize {
    load.claim_records
        .iter()
        .filter(|claim| {
            let kind = claim.kind.as_deref().unwrap_or("damage");
            kinds
                .iter()
                .any(|expected| kind.eq_ignore_ascii_case(expected))
        })
        .count()
}

fn load_latest_claim(load: &LoadRecord) -> Option<&LoadClaimRecord> {
    load.claim_records
        .iter()
        .max_by_key(|claim| claim.created_at.as_deref().unwrap_or_default().to_string())
}

fn load_claim_summary(claim: &LoadClaimRecord) -> String {
    let label = claim
        .label
        .as_deref()
        .filter(|value| !value.trim().is_empty())
        .map(str::to_string)
        .or_else(|| claim.kind.as_deref().map(load_claim_kind_label))
        .unwrap_or_else(|| "Claim".to_string());
    let state = claim
        .state
        .as_deref()
        .map(title_case_token)
        .unwrap_or_else(|| "Opened".to_string());
    let description = claim
        .description
        .as_deref()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("-");
    let contacts = [
        claim.customer_contact.as_deref(),
        claim.carrier_contact.as_deref(),
    ]
    .into_iter()
    .flatten()
    .filter(|value| !value.trim().is_empty())
    .collect::<Vec<_>>()
    .join(" / ");
    let contact_label = if contacts.is_empty() {
        "-".to_string()
    } else {
        contacts
    };
    let evidence_count = claim.document_ids.len() + claim.photo_attachment_ids.len();
    let evidence = if evidence_count == 0 {
        "-".to_string()
    } else {
        format!("{evidence_count} evidence")
    };

    format!("{label} - {state} - {description} - {contact_label} - {evidence}")
}

fn load_claim_kind_label(kind: &str) -> String {
    match kind {
        "shortage" => "Shortage".to_string(),
        "overage" => "Overage".to_string(),
        "damage" => "Damage".to_string(),
        "refusal" => "Refusal".to_string(),
        _ => "Claim".to_string(),
    }
}

fn load_claim_route(claim: &LoadClaimRecord) -> String {
    nonempty_owned(claim.route_target.as_deref())
        .or_else(|| claim.id.as_ref().map(|id| format!("#claim-{id}")))
        .unwrap_or_else(|| "#".to_string())
}

fn load_message_items(load: &LoadRecord, permissions: &[String]) -> Vec<(String, String)> {
    if !has_load_permission(permissions, "search.documents") {
        return vec![
            ("Recent".to_string(), "0".to_string()),
            ("Unread".to_string(), "0".to_string()),
            (
                "Latest".to_string(),
                if load.message_records.is_empty() {
                    "No messages"
                } else {
                    "Not permitted"
                }
                .to_string(),
            ),
            ("Route".to_string(), "Not permitted".to_string()),
        ];
    }

    let unread = load
        .message_records
        .iter()
        .filter(|message| load_message_is_unread(message))
        .count();
    let latest = load_latest_message(load);

    vec![
        ("Recent".to_string(), load.message_records.len().to_string()),
        ("Unread".to_string(), unread.to_string()),
        (
            "Latest".to_string(),
            latest
                .map(load_message_summary)
                .unwrap_or_else(|| "No messages".to_string()),
        ),
        (
            "Route".to_string(),
            latest
                .map(load_message_route)
                .unwrap_or_else(|| format!("/loads/{}/messages", urlencoding::encode(&load.id))),
        ),
    ]
}

fn load_latest_message(load: &LoadRecord) -> Option<&LoadMessageRecord> {
    load.message_records.iter().max_by_key(|message| {
        message
            .created_at
            .as_deref()
            .unwrap_or_default()
            .to_string()
    })
}

fn load_message_is_unread(message: &LoadMessageRecord) -> bool {
    text_has_any(message.status.as_deref(), &["unread", "new", "open"])
}

fn load_message_summary(message: &LoadMessageRecord) -> String {
    let _content_present =
        message.subject.as_deref().is_some() || message.body.as_deref().is_some();
    let channel = message
        .channel
        .as_deref()
        .map(title_case_token)
        .unwrap_or_else(|| "Message".to_string());
    let timestamp = message
        .created_at
        .as_deref()
        .map(compact_timestamp)
        .unwrap_or_else(empty_cell);
    let state = if load_message_is_unread(message) {
        "Unread"
    } else {
        "Read"
    };

    format!("{channel} - {state} - {timestamp}")
}

fn load_message_route(message: &LoadMessageRecord) -> String {
    if let Some(route) = message
        .route_target
        .as_deref()
        .filter(|route| !route.trim().is_empty())
    {
        return route.trim().to_string();
    }

    if let Some(id) = message.id.as_deref().filter(|id| !id.trim().is_empty()) {
        return format!("/messages/{}", urlencoding::encode(id.trim()));
    }

    "/messages".to_string()
}

fn load_note_items(load: &LoadRecord, permissions: &[String]) -> Vec<(String, String)> {
    let internal = load_note_count(load, "internal");
    let customer = load_note_count(load, "customer");
    let carrier = load_note_count(load, "carrier");
    let latest_external = load_latest_external_note(load);
    let latest_visibility_route = latest_external
        .and_then(|note| nonempty_owned(note.visibility_route.as_deref()))
        .or_else(|| {
            load.note_records
                .iter()
                .find_map(|note| nonempty_owned(note.visibility_route.as_deref()))
        })
        .unwrap_or_else(|| format!("/loads/{}/notes", urlencoding::encode(&load.id)));

    vec![
        ("Internal".to_string(), internal.to_string()),
        ("Customer".to_string(), customer.to_string()),
        ("Carrier".to_string(), carrier.to_string()),
        (
            "Latest".to_string(),
            latest_external
                .map(load_note_external_summary)
                .unwrap_or_else(|| {
                    if load.note_records.is_empty() {
                        "No notes".to_string()
                    } else {
                        "Internal notes present".to_string()
                    }
                }),
        ),
        (
            "Action".to_string(),
            if has_load_permission(permissions, "search.loads") {
                format!("/loads/{}/notes", urlencoding::encode(&load.id))
            } else {
                "Not permitted".to_string()
            },
        ),
        ("Records".to_string(), load_note_records_route(load)),
        ("Visibility".to_string(), latest_visibility_route),
    ]
}

fn load_note_count(load: &LoadRecord, visibility: &str) -> usize {
    load.note_records
        .iter()
        .filter(|note| {
            note.visibility
                .as_deref()
                .unwrap_or("internal")
                .eq_ignore_ascii_case(visibility)
        })
        .count()
}

fn load_latest_external_note(load: &LoadRecord) -> Option<&LoadNoteRecord> {
    load.note_records
        .iter()
        .filter(|note| {
            !note
                .visibility
                .as_deref()
                .unwrap_or("internal")
                .eq_ignore_ascii_case("internal")
        })
        .max_by_key(|note| note.created_at.as_deref().unwrap_or_default().to_string())
}

fn load_note_external_summary(note: &LoadNoteRecord) -> String {
    let visibility = note
        .visibility
        .as_deref()
        .map(title_case_token)
        .unwrap_or_else(|| "Note".to_string());
    let body = note
        .body
        .as_deref()
        .filter(|body| !body.trim().is_empty())
        .unwrap_or("No body")
        .trim();
    let timestamp = note
        .created_at
        .as_deref()
        .map(compact_timestamp)
        .unwrap_or_else(empty_cell);
    let actor = note
        .actor
        .as_deref()
        .filter(|actor| !actor.trim().is_empty())
        .unwrap_or("-");

    format!("{visibility} - {body} - {timestamp} - {actor}")
}

fn load_note_records_route(load: &LoadRecord) -> String {
    load.note_records
        .iter()
        .find_map(|note| {
            nonempty_owned(note.route_target.as_deref()).or_else(|| {
                note.id.as_deref().and_then(|id| {
                    (!id.trim().is_empty()).then(|| {
                        format!(
                            "/loads/{}/notes/{}",
                            urlencoding::encode(&load.id),
                            urlencoding::encode(id.trim())
                        )
                    })
                })
            })
        })
        .unwrap_or_else(|| format!("/loads/{}/notes", urlencoding::encode(&load.id)))
}

fn load_task_items(load: &LoadRecord, permissions: &[String]) -> Vec<(String, String)> {
    let open_tasks = load
        .task_records
        .iter()
        .filter(|task| load_task_is_open(task))
        .count();
    let overdue_tasks = load
        .task_records
        .iter()
        .filter(|task| load_task_is_overdue(task))
        .count();
    let next_task = load_next_task(load);

    vec![
        ("Open".to_string(), open_tasks.to_string()),
        ("Overdue".to_string(), overdue_tasks.to_string()),
        (
            "Next".to_string(),
            next_task
                .map(load_task_summary)
                .unwrap_or_else(|| "No tasks".to_string()),
        ),
        (
            "Create".to_string(),
            load_create_task_route(load, permissions),
        ),
        ("Records".to_string(), load_task_records_route(load)),
    ]
}

fn load_task_is_open(task: &LoadTaskRecord) -> bool {
    !text_has_any(
        task.status.as_deref(),
        &["done", "closed", "complete", "cancelled", "canceled"],
    )
}

fn load_task_is_overdue(task: &LoadTaskRecord) -> bool {
    task.overdue.unwrap_or(false) || text_has_any(task.status.as_deref(), &["overdue"])
}

fn load_next_task(load: &LoadRecord) -> Option<&LoadTaskRecord> {
    load.task_records
        .iter()
        .filter(|task| load_task_is_open(task))
        .min_by_key(|task| task.due_at.as_deref().unwrap_or("9999").to_string())
}

fn load_task_summary(task: &LoadTaskRecord) -> String {
    let title = task
        .title
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("Task");
    let state = if load_task_is_overdue(task) {
        "Overdue"
    } else {
        "Open"
    };
    let due = task
        .due_at
        .as_deref()
        .map(compact_timestamp)
        .unwrap_or_else(empty_cell);

    format!("{title} - {state} - {due}")
}

fn load_create_task_route(load: &LoadRecord, permissions: &[String]) -> String {
    if !has_load_permission(permissions, "search.read") {
        return "Not permitted".to_string();
    }

    format!(
        "/tasks?entity_type=load&entity_id={}&title=Follow%20up",
        urlencoding::encode(&load.id)
    )
}

fn load_task_records_route(load: &LoadRecord) -> String {
    let mut routes = Vec::new();
    for task in &load.task_records {
        if let Some(route) = task
            .route_target
            .as_deref()
            .filter(|route| !route.trim().is_empty())
        {
            push_unique(&mut routes, route.trim().to_string());
        } else if let Some(id) = task.id.as_deref().filter(|id| !id.trim().is_empty()) {
            push_unique(
                &mut routes,
                format!("/tasks/{}", urlencoding::encode(id.trim())),
            );
        }
    }

    join_or_value(
        &routes,
        &format!("/loads/{}/tasks", urlencoding::encode(&load.id)),
    )
}

fn load_data_quality_items(load: &LoadRecord) -> Vec<(String, String)> {
    let issues = load_data_quality_issues(load);
    let state = nonempty_owned(load.data_quality_state.as_deref()).unwrap_or_else(|| {
        if issues.is_empty() {
            "clear".to_string()
        } else {
            "issue".to_string()
        }
    });
    vec![
        (
            "State".to_string(),
            if state.eq_ignore_ascii_case("clear") && issues.is_empty() {
                "Clear".to_string()
            } else {
                format!(
                    "{} issue{}",
                    issues.len(),
                    if issues.len() == 1 { "" } else { "s" }
                )
            },
        ),
        ("Issues".to_string(), join_or_value(&issues, "None")),
        (
            "Route".to_string(),
            format!(
                "/loads/{}?section=data-quality",
                urlencoding::encode(&load.id)
            ),
        ),
    ]
}

fn load_data_quality_issues(load: &LoadRecord) -> Vec<String> {
    if let Some(raw) = nonempty_owned(load.data_quality_issues.as_deref()) {
        let issues = raw
            .split(',')
            .map(load_data_quality_issue_label)
            .filter(|value| !value.trim().is_empty())
            .collect::<Vec<_>>();
        if !issues.is_empty() {
            return issues;
        }
    }

    let mut issues = Vec::new();
    if nonempty_owned(load.origin.as_deref()).is_none()
        || nonempty_owned(load.destination.as_deref()).is_none()
    {
        issues.push("Missing lane data".to_string());
    }
    if nonempty_owned(load.customer_contact.as_deref()).is_none()
        && nonempty_owned(load.carrier_contact.as_deref()).is_none()
        && nonempty_owned(load.driver_contact.as_deref()).is_none()
    {
        issues.push("Missing contact".to_string());
    }
    if text_has_any(
        load.appointment_state.as_deref(),
        &["missing", "changed", "invalid"],
    ) {
        issues.push("Invalid appointment".to_string());
    }
    if nonempty_owned(load.rate.as_deref())
        .or_else(|| nonempty_owned(load.revenue.as_deref()))
        .is_none()
    {
        issues.push("Missing rate".to_string());
    }
    if load.carrier_eligible == Some(false)
        || nonempty_owned(load.carrier_eligibility_reason.as_deref()).is_some()
    {
        issues.push("Stale carrier compliance".to_string());
    }
    if load_documents_blocked(load) || load_missing_documents(load).len() > 0 {
        issues.push("Missing documents".to_string());
    }
    if nonempty_owned(load.references.as_deref()).is_none() {
        issues.push("Missing references".to_string());
    }
    issues
}

fn load_data_quality_issue_label(value: &str) -> String {
    match value.trim().to_ascii_lowercase().as_str() {
        "missing_lane_data" | "missing lane data" => "Missing lane data".to_string(),
        "missing_contact" | "missing contact" => "Missing contact".to_string(),
        "invalid_appointment" | "invalid appointment" => "Invalid appointment".to_string(),
        "missing_rate" | "missing rate" => "Missing rate".to_string(),
        "stale_carrier_compliance" | "stale carrier compliance" => {
            "Stale carrier compliance".to_string()
        }
        "missing_documents" | "missing documents" => "Missing documents".to_string(),
        "missing_references" | "missing references" => "Missing references".to_string(),
        other => title_case_token(&other.replace(['_', '-'], " ")),
    }
}

fn load_profitability_items(load: &LoadRecord, permissions: &[String]) -> Vec<(String, String)> {
    if !has_load_permission(permissions, "search.accounting") {
        return vec![("State".to_string(), "Not permitted".to_string())];
    }

    vec![
        ("Revenue".to_string(), load_profitability_revenue(load)),
        ("Cost".to_string(), load_profitability_cost(load)),
        ("Margin".to_string(), load_accounting_margin(load)),
        (
            "Accessorials".to_string(),
            load_accounting_accessorials(load),
        ),
        (
            "Projected Profit".to_string(),
            load_profitability_projected(load),
        ),
        ("Actual Profit".to_string(), load_profitability_actual(load)),
        ("Margin Risk".to_string(), load_profitability_risk(load)),
        (
            "Route".to_string(),
            format!("/loads/{}/accounting", urlencoding::encode(&load.id)),
        ),
    ]
}

fn load_profitability_revenue(load: &LoadRecord) -> String {
    nonempty_owned(load.revenue.as_deref())
        .or_else(|| nonempty_owned(load.rate.as_deref()))
        .unwrap_or_else(|| "Missing".to_string())
}

fn load_profitability_cost(load: &LoadRecord) -> String {
    nonempty_owned(load.cost.as_deref()).unwrap_or_else(|| load_accounting_cost(load))
}

fn load_profitability_projected(load: &LoadRecord) -> String {
    nonempty_owned(load.projected_profit.as_deref())
        .or_else(|| nonempty_owned(load.margin.as_deref()))
        .unwrap_or_else(|| "Missing".to_string())
}

fn load_profitability_actual(load: &LoadRecord) -> String {
    nonempty_owned(load.actual_profit.as_deref())
        .or_else(|| nonempty_owned(load.margin.as_deref()))
        .unwrap_or_else(|| "Missing".to_string())
}

fn load_profitability_risk(load: &LoadRecord) -> String {
    let Some(raw) = nonempty_owned(load.margin_risk.as_deref()) else {
        if text_has_any(load.margin.as_deref(), &["negative", "hold", "review"]) {
            return "Review".to_string();
        }
        return "Unknown".to_string();
    };

    match raw.trim().to_ascii_lowercase().as_str() {
        "clear" | "ok" | "none" => "Clear".to_string(),
        "low_margin" | "low-margin" | "low margin" => "Low margin".to_string(),
        "negative_margin" | "negative-margin" | "negative margin" => "Negative margin".to_string(),
        "missing_cost" | "missing-cost" | "missing cost" => "Missing cost".to_string(),
        "missing_rate" | "missing-rate" | "missing rate" => "Missing rate".to_string(),
        "review" | "hold" => title_case_token(&raw),
        _ => title_case_token(&raw.replace(['_', '-'], " ")),
    }
}

fn load_accounting_items(load: &LoadRecord, permissions: &[String]) -> Vec<(String, String)> {
    if !has_load_permission(permissions, "search.accounting") {
        return vec![("State".to_string(), "Not permitted".to_string())];
    }

    let readiness = load_accounting_readiness(load);

    vec![
        ("Rate".to_string(), load_accounting_rate(load)),
        ("Cost".to_string(), load_accounting_cost(load)),
        ("Margin".to_string(), load_accounting_margin(load)),
        (
            "Accessorials".to_string(),
            load_accounting_accessorials(load),
        ),
        ("Billing".to_string(), load_accounting_billing_state(load)),
        (
            "Invoice".to_string(),
            load_accounting_invoice_readiness(load),
        ),
        ("Holds".to_string(), load_accounting_holds(load)),
        ("Ready".to_string(), readiness.state.clone()),
        (
            "Action".to_string(),
            load_accounting_billing_action(load, &readiness),
        ),
        ("Records".to_string(), load_accounting_records_route(load)),
    ]
}

fn load_primary_accounting_record(load: &LoadRecord) -> Option<&LoadAccountingRecord> {
    load.accounting_records.first()
}

fn load_accounting_rate(load: &LoadRecord) -> String {
    load_primary_accounting_record(load)
        .and_then(|record| nonempty_owned(record.rate.as_deref()))
        .or_else(|| nonempty_owned(load.rate.as_deref()))
        .unwrap_or_else(|| "Missing".to_string())
}

fn load_accounting_cost(load: &LoadRecord) -> String {
    load_primary_accounting_record(load)
        .and_then(|record| nonempty_owned(record.cost.as_deref()))
        .unwrap_or_else(|| "Missing".to_string())
}

fn load_accounting_margin(load: &LoadRecord) -> String {
    load_primary_accounting_record(load)
        .and_then(|record| nonempty_owned(record.margin.as_deref()))
        .or_else(|| nonempty_owned(load.margin.as_deref()))
        .unwrap_or_else(|| "Missing".to_string())
}

fn load_accounting_accessorials(load: &LoadRecord) -> String {
    let accessorials = load
        .accounting_records
        .iter()
        .filter_map(|record| nonempty_owned(record.accessorials.as_deref()))
        .collect::<Vec<_>>()
        .join(", ");

    if !accessorials.trim().is_empty() {
        accessorials
    } else if let Some(value) = nonempty_owned(load.accessorials.as_deref()) {
        value
    } else {
        "None".to_string()
    }
}

fn load_accessorial_items(load: &LoadRecord, permissions: &[String]) -> Vec<(String, String)> {
    if !has_load_permission(permissions, "search.accounting") {
        return vec![("State".to_string(), "Restricted".to_string())];
    }

    let open = load
        .accessorial_records
        .iter()
        .filter(|record| {
            !matches!(
                record.status.as_deref().unwrap_or_default(),
                "billed" | "rejected"
            )
        })
        .map(load_accessorial_label)
        .collect::<Vec<_>>()
        .join(", ");
    let billed = load
        .accessorial_records
        .iter()
        .filter(|record| record.status.as_deref() == Some("billed"))
        .map(load_accessorial_label)
        .collect::<Vec<_>>()
        .join(", ");
    let routes = load
        .accessorial_records
        .iter()
        .filter_map(|record| {
            nonempty_owned(record.route_target.as_deref()).or_else(|| {
                record
                    .id
                    .as_deref()
                    .map(|id| format!("/loads/{}/accessorials/{}", load.id, id))
            })
        })
        .collect::<Vec<_>>()
        .join(", ");

    vec![
        (
            "State".to_string(),
            nonempty_owned(load.accessorial_state.as_deref()).unwrap_or_else(|| "None".to_string()),
        ),
        (
            "Open".to_string(),
            if open.is_empty() {
                "None".to_string()
            } else {
                open
            },
        ),
        (
            "Billed".to_string(),
            if billed.is_empty() {
                "None".to_string()
            } else {
                billed
            },
        ),
        (
            "Routes".to_string(),
            if routes.is_empty() {
                load_accessorial_action_route(load)
            } else {
                routes
            },
        ),
        (
            "Evidence".to_string(),
            load_accessorial_evidence_summary(load),
        ),
        (
            "Visibility".to_string(),
            load_accessorial_visibility_summary(load),
        ),
        (
            "Actions".to_string(),
            load_accessorial_workflow_actions(load),
        ),
    ]
}

fn load_accessorial_label(record: &LoadAccessorialRecord) -> String {
    [
        record.label.as_deref().or(record.kind.as_deref()),
        record.status.as_deref(),
        record.amount.as_deref(),
        record.billing_state.as_deref(),
        record.margin_impact.as_deref(),
        record.note.as_deref(),
    ]
    .into_iter()
    .flatten()
    .filter(|value| !value.trim().is_empty())
    .collect::<Vec<_>>()
    .join(" ")
}

fn load_accessorial_action_route(load: &LoadRecord) -> String {
    format!("/api/loadboard/loads/{}/accessorials", load.id)
}

fn load_accessorial_evidence_summary(load: &LoadRecord) -> String {
    let evidence = load
        .accessorial_records
        .iter()
        .map(|record| {
            [
                record.reason_code.as_deref(),
                record.stop_id.as_deref(),
                record.timeline_evidence.as_deref(),
                record.audit_reference.as_deref(),
            ]
            .into_iter()
            .flatten()
            .chain(record.document_ids.iter().map(String::as_str))
            .filter(|value| !value.trim().is_empty())
            .collect::<Vec<_>>()
            .join(" ")
        })
        .filter(|value| !value.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" | ");

    if evidence.is_empty() {
        "Missing".to_string()
    } else {
        evidence
    }
}

fn load_accessorial_visibility_summary(load: &LoadRecord) -> String {
    let customer_visible = load
        .accessorial_records
        .iter()
        .filter(|record| record.customer_visible.unwrap_or(false))
        .count();
    let carrier_visible = load
        .accessorial_records
        .iter()
        .filter(|record| record.carrier_visible.unwrap_or(false))
        .count();

    format!("Customer visible {customer_visible} | Carrier visible {carrier_visible}")
}

fn load_accessorial_workflow_actions(load: &LoadRecord) -> String {
    let base = load_accessorial_action_route(load);
    let record_routes = load
        .accessorial_records
        .iter()
        .filter_map(|record| record.id.as_deref())
        .flat_map(|id| {
            [
                format!("{base}/{id}/approve"),
                format!("{base}/{id}/reject"),
                format!("{base}/{id}/billing-handoff"),
            ]
        })
        .collect::<Vec<_>>();

    if record_routes.is_empty() {
        base
    } else {
        record_routes.join(", ")
    }
}

fn load_accounting_billing_state(load: &LoadRecord) -> String {
    load_primary_accounting_record(load)
        .and_then(|record| nonempty_owned(record.billing_state.as_deref()))
        .or_else(|| {
            if text_has_any(load.rate.as_deref(), &["hold", "review"])
                || text_has_any(load.margin.as_deref(), &["hold", "review", "negative"])
            {
                Some("Needs review".to_string())
            } else {
                None
            }
        })
        .unwrap_or_else(|| "Needs review".to_string())
}

fn load_accounting_invoice_readiness(load: &LoadRecord) -> String {
    load_primary_accounting_record(load)
        .and_then(|record| nonempty_owned(record.invoice_readiness.as_deref()))
        .unwrap_or_else(|| {
            if text_has_any(load.documents.as_deref(), &["ready", "complete"]) {
                "Ready".to_string()
            } else {
                "Not ready".to_string()
            }
        })
}

fn load_accounting_holds(load: &LoadRecord) -> String {
    let mut holds = Vec::new();
    for record in &load.accounting_records {
        if let Some(hold) = nonempty_owned(record.hold.as_deref()) {
            push_unique(&mut holds, hold);
        }
    }

    if holds.is_empty() {
        if text_has_any(load.rate.as_deref(), &["hold", "review"]) {
            push_unique(&mut holds, "Rate review".to_string());
        }
        if text_has_any(load.margin.as_deref(), &["hold", "review", "negative"]) {
            push_unique(&mut holds, "Margin review".to_string());
        }
    }

    join_or_value(&holds, "None")
}

fn load_accounting_readiness(load: &LoadRecord) -> LoadAccountingReadiness {
    let mut blockers = Vec::new();

    if load_accounting_rate(load) == "Missing" {
        blockers.push("Missing rate".to_string());
    }
    if load_accounting_cost(load) == "Missing" {
        blockers.push("Missing cost".to_string());
    }
    if load_accounting_margin(load) == "Missing" {
        blockers.push("Missing margin".to_string());
    }

    let billing_state = load_accounting_billing_state(load);
    if text_has_any(Some(&billing_state), &["hold", "blocked", "not ready"]) {
        blockers.push("Billing hold".to_string());
    }

    let invoice = load_accounting_invoice_readiness(load);
    if !load_accounting_invoice_is_ready(&invoice) {
        blockers.push("Invoice not ready".to_string());
    }
    if text_has_any(
        load.accessorial_state.as_deref(),
        &["requested", "approved", "review", "pending"],
    ) || load.accessorial_records.iter().any(|record| {
        matches!(
            record.status.as_deref(),
            Some("requested") | Some("approved") | Some("pending")
        )
    }) {
        blockers.push("Accessorial review".to_string());
    }

    LoadAccountingReadiness {
        state: if blockers.is_empty() {
            "Ready".to_string()
        } else {
            "Blocked".to_string()
        },
        blockers,
    }
}

fn load_accounting_invoice_is_ready(value: &str) -> bool {
    let normalized = value.trim().to_ascii_lowercase();
    !normalized.is_empty()
        && !text_has_any(
            Some(&normalized),
            &["not ready", "needs", "missing", "hold"],
        )
        && text_has_any(Some(&normalized), &["ready", "sent", "billed"])
}

fn load_accounting_billing_action(
    load: &LoadRecord,
    readiness: &LoadAccountingReadiness,
) -> String {
    if !readiness.blockers.is_empty() {
        return format!("Blocked: {}", readiness.blockers.join(", "));
    }

    format!("Bill | /loads/{}/accounting", urlencoding::encode(&load.id))
}

fn load_accounting_records_route(load: &LoadRecord) -> String {
    let mut routes = Vec::new();
    for record in &load.accounting_records {
        if let Some(route) = record
            .invoice_route
            .as_deref()
            .filter(|route| !route.trim().is_empty())
        {
            push_unique(&mut routes, route.trim().to_string());
        } else if let Some(id) = record
            .invoice_id
            .as_deref()
            .filter(|id| !id.trim().is_empty())
        {
            push_unique(
                &mut routes,
                format!("/accounting/invoices/{}", urlencoding::encode(id.trim())),
            );
        }
    }

    join_or_value(
        &routes,
        &format!("/loads/{}/accounting", urlencoding::encode(&load.id)),
    )
}

fn nonempty_owned(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty() && *value != "-")
        .map(ToString::to_string)
}

fn load_stloads_items(load: &LoadRecord, permissions: &[String]) -> Vec<(String, String)> {
    vec![
        ("Publish".to_string(), load_stloads_publish_state(load)),
        ("Last Push".to_string(), load_stloads_last_push(load)),
        ("Response".to_string(), load_stloads_response(load)),
        ("Sync".to_string(), load_stloads_sync_state(load)),
        ("Remote".to_string(), load_stloads_remote_record(load)),
        (
            "Last Sync".to_string(),
            load_stloads_last_successful_sync(load),
        ),
        ("Last Fail".to_string(), load_stloads_last_failure(load)),
        (
            "Error Queue".to_string(),
            load_stloads_sync_error_queue_state(load),
        ),
        ("Errors".to_string(), load_stloads_sync_error_list(load)),
        (
            "Retry".to_string(),
            load_stloads_sync_error_retry_action(load, permissions),
        ),
        (
            "Resolve".to_string(),
            load_stloads_sync_error_resolve_action(load, permissions),
        ),
        ("Portal".to_string(), load_stloads_portal_route(load)),
        ("Recon".to_string(), load_stloads_reconciliation_route(load)),
        (
            "Withdraw".to_string(),
            load_stloads_withdraw_action(load, permissions),
        ),
        (
            "Republish".to_string(),
            load_stloads_republish_action(load, permissions),
        ),
        ("Action".to_string(), load_stloads_action(load, permissions)),
    ]
}

fn load_primary_stloads_record(load: &LoadRecord) -> Option<&LoadStloadsRecord> {
    load.stloads_records.first()
}

fn load_stloads_publish_state(load: &LoadRecord) -> String {
    load_stloads_reconciliation_state(load)
}

fn load_stloads_reconciliation_state(load: &LoadRecord) -> String {
    let raw = load_primary_stloads_record(load)
        .and_then(|record| nonempty_owned(record.publish_state.as_deref()))
        .or_else(|| nonempty_owned(load.stloads_state.as_deref()))
        .unwrap_or_else(|| "Internal".to_string());

    if text_has_any(Some(&raw), &["rate limit"]) {
        "Rate limited".to_string()
    } else if text_has_any(Some(&raw), &["partial"]) {
        "Partial failure".to_string()
    } else if text_has_any(Some(&raw), &["withdrawn"]) {
        "Withdrawn".to_string()
    } else if text_has_any(Some(&raw), &["republished", "re-published"]) {
        "Republished".to_string()
    } else if text_has_any(Some(&raw), &["accepted"]) {
        "Accepted".to_string()
    } else if text_has_any(Some(&raw), &["posted", "published"]) {
        "Posted".to_string()
    } else if text_has_any(Some(&raw), &["synced", "synchronized"]) {
        "Synced".to_string()
    } else if text_has_any(Some(&raw), &["fail", "error", "rejected"]) {
        "Failed".to_string()
    } else if text_has_any(Some(&raw), &["push", "pushed", "queued", "pending"]) {
        "Pushed".to_string()
    } else {
        title_case_token(&raw)
    }
}

fn load_stloads_last_push(load: &LoadRecord) -> String {
    load_primary_stloads_record(load)
        .and_then(|record| record.last_push_at.as_deref())
        .map(compact_timestamp)
        .unwrap_or_else(empty_cell)
}

fn load_stloads_response(load: &LoadRecord) -> String {
    load_primary_stloads_record(load)
        .and_then(|record| nonempty_owned(record.last_response.as_deref()))
        .unwrap_or_else(|| {
            if text_has_any(load.stloads_state.as_deref(), &["partial"]) {
                "Partial failure".to_string()
            } else if text_has_any(load.stloads_state.as_deref(), &["rate limit"]) {
                "Rate limited".to_string()
            } else if text_has_any(
                load.stloads_state.as_deref(),
                &["fail", "error", "rejected"],
            ) {
                "Failed".to_string()
            } else {
                "No response".to_string()
            }
        })
}

fn load_stloads_sync_state(load: &LoadRecord) -> String {
    if let Some(error) = load_primary_stloads_record(load)
        .and_then(|record| nonempty_owned(record.sync_error.as_deref()))
    {
        return if text_has_any(Some(&error), &["rate limit"]) {
            "Rate limited".to_string()
        } else {
            "Sync issue".to_string()
        };
    }

    if text_has_any(
        load.stloads_state.as_deref(),
        &[
            "fail",
            "error",
            "partial",
            "rate limit",
            "rejected",
            "unavailable",
        ],
    ) {
        "Sync issue".to_string()
    } else {
        "Synced".to_string()
    }
}

fn load_stloads_remote_record(load: &LoadRecord) -> String {
    load_primary_stloads_record(load)
        .and_then(|record| nonempty_owned(record.remote_record_id.as_deref()))
        .unwrap_or_else(|| "Missing".to_string())
}

fn load_stloads_last_successful_sync(load: &LoadRecord) -> String {
    load_primary_stloads_record(load)
        .and_then(|record| record.last_successful_sync_at.as_deref())
        .map(compact_timestamp)
        .unwrap_or_else(empty_cell)
}

fn load_stloads_last_failure(load: &LoadRecord) -> String {
    let Some(record) = load_primary_stloads_record(load) else {
        return empty_cell();
    };

    match (
        record.last_failure_at.as_deref().map(compact_timestamp),
        nonempty_owned(record.last_failure.as_deref()),
    ) {
        (Some(when), Some(reason)) => format!("{when} | {reason}"),
        (Some(when), None) => when,
        (None, Some(reason)) => reason,
        (None, None) => empty_cell(),
    }
}

fn load_stloads_sync_error_rows(load: &LoadRecord) -> Vec<LoadStloadsSyncErrorRow> {
    let mut rows = load
        .stloads_records
        .iter()
        .enumerate()
        .filter_map(|(index, record)| {
            let issue = nonempty_owned(record.sync_error.as_deref())
                .or_else(|| nonempty_owned(record.last_failure.as_deref()))
                .or_else(|| {
                    let state = [
                        record.publish_state.as_deref(),
                        record.push_status.as_deref(),
                        record.last_response.as_deref(),
                    ]
                    .into_iter()
                    .flatten()
                    .find(|value| {
                        text_has_any(
                            Some(value),
                            &[
                                "fail",
                                "error",
                                "reject",
                                "rate limit",
                                "partial",
                                "unavailable",
                            ],
                        )
                    })?;
                    Some(title_case_token(state))
                })?;

            Some(LoadStloadsSyncErrorRow {
                error_id: nonempty_owned(record.remote_record_id.as_deref())
                    .unwrap_or_else(|| format!("{}-{}", load.id, index + 1)),
                retryable: load_stloads_sync_error_is_retryable(record, &issue),
                issue,
            })
        })
        .collect::<Vec<_>>();

    if rows.is_empty()
        && text_has_any(
            load.stloads_state.as_deref(),
            &[
                "fail",
                "error",
                "reject",
                "rate limit",
                "partial",
                "unavailable",
            ],
        )
    {
        let issue = load_stloads_response(load);
        rows.push(LoadStloadsSyncErrorRow {
            error_id: format!("{}-stloads", load.id),
            retryable: !text_has_any(Some(&issue), &["validation", "missing", "reject"]),
            issue,
        });
    }

    rows
}

fn load_stloads_sync_error_is_retryable(record: &LoadStloadsRecord, issue: &str) -> bool {
    let state = [
        record.publish_state.as_deref(),
        record.push_status.as_deref(),
        record.last_response.as_deref(),
        Some(issue),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");

    text_has_any(
        Some(&state),
        &["timeout", "rate limit", "partial", "unavailable", "failed"],
    ) && !text_has_any(Some(&state), &["validation", "missing", "rejected"])
}

fn load_stloads_sync_error_queue_state(load: &LoadRecord) -> String {
    match load_stloads_sync_error_rows(load).len() {
        0 => "Clear".to_string(),
        1 => "1 open".to_string(),
        count => format!("{count} open"),
    }
}

fn load_stloads_sync_error_list(load: &LoadRecord) -> String {
    let rows = load_stloads_sync_error_rows(load);
    if rows.is_empty() {
        return "No sync errors".to_string();
    }

    rows.iter()
        .map(|row| {
            format!(
                "{} {} {}",
                row.error_id,
                if row.retryable {
                    "Retryable"
                } else {
                    "Non-retryable"
                },
                row.issue
            )
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

fn load_stloads_sync_error_retry_action(load: &LoadRecord, permissions: &[String]) -> String {
    load_stloads_sync_error_action(load, permissions, "retry", true)
}

fn load_stloads_sync_error_resolve_action(load: &LoadRecord, permissions: &[String]) -> String {
    load_stloads_sync_error_action(load, permissions, "resolve", false)
}

fn load_stloads_sync_error_action(
    load: &LoadRecord,
    permissions: &[String],
    operation: &str,
    retryable: bool,
) -> String {
    let rows = load_stloads_sync_error_rows(load)
        .into_iter()
        .filter(|row| row.retryable == retryable)
        .collect::<Vec<_>>();

    if rows.is_empty() {
        return "No action".to_string();
    }

    if !has_load_permission(permissions, "search.loads") {
        return "Not permitted".to_string();
    }

    rows.iter()
        .map(|row| {
            format!(
                "POST {} | idempotency {} | audit {}",
                load_stloads_sync_error_route(load, operation, &row.error_id),
                load_stloads_sync_error_idempotency_key(load, operation, &row.error_id),
                load_stloads_sync_error_audit_operation(operation)
            )
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

fn load_stloads_sync_error_route(load: &LoadRecord, operation: &str, error_id: &str) -> String {
    format!(
        "/api/loadboard/stloads/errors/{}?load_id={}&error_id={}",
        urlencoding::encode(operation.trim()),
        urlencoding::encode(&load.id),
        urlencoding::encode(error_id)
    )
}

fn load_stloads_sync_error_idempotency_key(
    load: &LoadRecord,
    operation: &str,
    error_id: &str,
) -> String {
    format!("{}:stloads_{}:{}", load.id, operation.trim(), error_id)
}

fn load_stloads_sync_error_audit_operation(operation: &str) -> String {
    format!("loads.stloads_{}", operation.trim())
}

fn load_stloads_portal_route(load: &LoadRecord) -> String {
    load_primary_stloads_record(load)
        .and_then(|record| nonempty_owned(record.remote_route.as_deref()))
        .or_else(|| {
            load_primary_stloads_record(load)
                .and_then(|record| nonempty_owned(record.portal_route.as_deref()))
        })
        .unwrap_or_else(|| "/load-boards/stloads".to_string())
}

fn load_stloads_reconciliation_route(load: &LoadRecord) -> String {
    format!(
        "/loads/{}/stloads/reconciliation",
        urlencoding::encode(&load.id)
    )
}

fn load_stloads_reconciliation_api_route(load: &LoadRecord) -> String {
    format!(
        "/api/loadboard/loads/{}/stloads/reconciliation",
        urlencoding::encode(&load.id)
    )
}

fn load_stloads_withdraw_action(load: &LoadRecord, permissions: &[String]) -> String {
    load_stloads_outbound_action(load, permissions, "withdraw")
}

fn load_stloads_republish_action(load: &LoadRecord, permissions: &[String]) -> String {
    load_stloads_outbound_action(load, permissions, "republish")
}

fn load_stloads_outbound_action(
    load: &LoadRecord,
    permissions: &[String],
    operation: &str,
) -> String {
    if !has_load_permission(permissions, "search.loads") {
        return "Not permitted".to_string();
    }

    let eligible = match operation {
        "withdraw" => load_stloads_can_withdraw(load),
        "republish" => load_stloads_can_republish(load),
        _ => false,
    };

    if !eligible {
        return "Not eligible".to_string();
    }

    format!(
        "POST {} | idempotency {} | audit {}",
        load_stloads_outbound_route(load, operation),
        load_stloads_outbound_idempotency_key(load, operation),
        load_stloads_outbound_audit_operation(operation)
    )
}

fn load_stloads_can_withdraw(load: &LoadRecord) -> bool {
    if is_terminal_load_status(&load.status) || load_stloads_remote_record(load) == "Missing" {
        return false;
    }

    let state = load_stloads_reconciliation_state(load);
    text_has_any(
        Some(&state),
        &["accepted", "posted", "synced", "republished"],
    )
}

fn load_stloads_can_republish(load: &LoadRecord) -> bool {
    if is_terminal_load_status(&load.status) {
        return false;
    }

    let state = load_stloads_reconciliation_state(load);
    text_has_any(
        Some(&state),
        &["withdrawn", "failed", "partial failure", "rate limited"],
    )
}

fn load_stloads_outbound_route(load: &LoadRecord, operation: &str) -> String {
    format!(
        "/api/loadboard/stloads/{}?load_id={}",
        urlencoding::encode(operation.trim()),
        urlencoding::encode(&load.id)
    )
}

fn load_stloads_outbound_idempotency_key(load: &LoadRecord, operation: &str) -> String {
    format!("{}:stloads_{}", load.id, operation.trim())
}

fn load_stloads_outbound_audit_operation(operation: &str) -> String {
    format!("loads.stloads_{}", operation.trim())
}

fn load_stloads_action(load: &LoadRecord, permissions: &[String]) -> String {
    if !has_load_permission(permissions, "search.loads") {
        return "Not permitted".to_string();
    }

    if !load_stloads_is_push_eligible(load) {
        return "Not eligible".to_string();
    }

    let state = load
        .stloads_records
        .first()
        .and_then(|record| record.push_status.as_deref())
        .or(load.stloads_state.as_deref());

    if text_has_any(state, &["posted", "published", "synced", "accepted"]) {
        "Already posted".to_string()
    } else if text_has_any(state, &["queued", "pending"]) {
        "Queued".to_string()
    } else if text_has_any(state, &["rate limit", "unavailable"]) {
        "Retry later".to_string()
    } else if text_has_any(state, &["partial", "fail", "error", "rejected"]) {
        format!(
            "/api/loadboard/stloads/push?load_id={}",
            urlencoding::encode(&load.id)
        )
    } else {
        format!(
            "/api/loadboard/stloads/push?load_id={}",
            urlencoding::encode(&load.id)
        )
    }
}

fn load_stloads_is_push_eligible(load: &LoadRecord) -> bool {
    !is_terminal_load_status(&load.status)
        && !text_has_any(Some(&load.status), &["delivered", "billed"])
        && !text_has_any(
            load.stloads_state.as_deref(),
            &["closed", "cancelled", "canceled", "withdrawn"],
        )
}

fn load_audit_items(load: &LoadRecord) -> Vec<(String, String)> {
    load_audit_items_for_filter(load, "all")
}

fn load_audit_items_for_filter(load: &LoadRecord, timeline_filter: &str) -> Vec<(String, String)> {
    let rows = load_audit_rows_for_filter(load, timeline_filter);
    if rows.is_empty() {
        return vec![
            ("Latest".to_string(), compact_timestamp(&load.updated_at)),
            ("Timeline".to_string(), "No audit events".to_string()),
            ("Route".to_string(), load_audit_route(load)),
        ];
    }

    let latest = rows
        .first()
        .map(|row| format!("{} {}", row.when, row.label))
        .unwrap_or_else(|| compact_timestamp(&load.updated_at));
    let timeline = rows
        .iter()
        .take(8)
        .map(load_audit_row_summary)
        .collect::<Vec<_>>()
        .join(" | ");

    vec![
        ("Latest".to_string(), latest),
        ("Count".to_string(), rows.len().to_string()),
        ("Timeline".to_string(), timeline),
        ("Route".to_string(), load_audit_route(load)),
    ]
}

fn load_audit_rows(load: &LoadRecord) -> Vec<LoadAuditRow> {
    load_audit_rows_for_filter(load, "all")
}

fn load_audit_rows_for_filter(load: &LoadRecord, timeline_filter: &str) -> Vec<LoadAuditRow> {
    let timeline_filter = normalize_load_timeline_filter(Some(timeline_filter));
    let mut records = load.audit_records.clone();
    records.sort_by(|left, right| {
        right
            .occurred_at
            .as_deref()
            .unwrap_or("")
            .cmp(left.occurred_at.as_deref().unwrap_or(""))
    });

    records
        .iter()
        .filter(|record| {
            timeline_filter == "all"
                || load_audit_family_filter(record.event_type.as_deref()) == timeline_filter
        })
        .map(|record| LoadAuditRow {
            when: compact_timestamp(
                record
                    .occurred_at
                    .as_deref()
                    .filter(|value| !value.trim().is_empty())
                    .unwrap_or(&load.updated_at),
            ),
            label: load_audit_family_label(record.event_type.as_deref()),
            detail: load_audit_detail(record),
            actor: load_audit_meta(record.actor.as_deref()),
            source: record
                .source
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(|| "System".to_string()),
            route_target: record
                .route_target
                .as_deref()
                .filter(|value| !value.trim().is_empty())
                .map(str::to_string)
                .or_else(|| {
                    record
                        .id
                        .as_deref()
                        .filter(|id| !id.trim().is_empty())
                        .map(|id| format!("{}/{}", load_audit_route(load), id))
                })
                .unwrap_or_else(|| load_audit_route(load)),
        })
        .collect()
}

fn load_audit_family_filter(event_type: Option<&str>) -> &'static str {
    match load_audit_family_label(event_type).as_str() {
        "Status" => "status",
        "Assignment" => "assignment",
        "Document" => "document",
        "Tracking" => "tracking",
        "Accounting" => "accounting",
        "STLoads" => "stloads",
        "Action" => "user_action",
        _ => "user_action",
    }
}

fn load_audit_row_summary(row: &LoadAuditRow) -> String {
    format!(
        "{} {}: {} by {} via {} -> {}",
        row.when, row.label, row.detail, row.actor, row.source, row.route_target
    )
}

fn load_audit_family_label(event_type: Option<&str>) -> String {
    let normalized = event_type.unwrap_or("").trim().to_ascii_lowercase();
    if normalized.contains("status") {
        "Status"
    } else if normalized.contains("assignment") || normalized.contains("carrier") {
        "Assignment"
    } else if normalized.contains("document") {
        "Document"
    } else if normalized.contains("tracking") {
        "Tracking"
    } else if normalized.contains("accounting")
        || normalized.contains("billing")
        || normalized.contains("invoice")
    {
        "Accounting"
    } else if normalized.contains("stloads") || normalized.contains("loadboard") {
        "STLoads"
    } else if normalized.contains("user") || normalized.contains("action") {
        "Action"
    } else {
        "Event"
    }
    .to_string()
}

fn load_audit_detail(record: &LoadAuditRecord) -> String {
    let label = record.label.as_deref().unwrap_or("");
    let summary = record.summary.as_deref().unwrap_or("");
    if load_audit_is_sensitive(label) || load_audit_is_sensitive(summary) {
        return "Sensitive update".to_string();
    }

    let detail = [label, summary]
        .iter()
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>()
        .join(": ");

    if detail.is_empty() {
        "Recorded".to_string()
    } else {
        detail
    }
}

fn load_audit_meta(value: Option<&str>) -> String {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| "System".to_string())
}

fn load_audit_is_sensitive(value: &str) -> bool {
    text_has_any(
        Some(value),
        &[
            "password",
            "secret",
            "token",
            "bearer",
            "cookie",
            "credential",
            "apikey",
            "api key",
            "authorization",
        ],
    )
}

fn load_audit_route(load: &LoadRecord) -> String {
    format!("/loads/{}/audit", load.id)
}

impl Default for LoadColumnState {
    fn default() -> Self {
        Self {
            visible_columns: LOAD_COLUMNS.iter().map(|column| column.id).collect(),
        }
    }
}

impl LoadColumnState {
    fn from_optional_storage(raw: Option<&str>) -> Self {
        let Some(raw) = raw else {
            return Self::default();
        };
        Self::from_storage(raw)
    }

    fn from_storage(raw: &str) -> Self {
        let mut visible_columns = Vec::<&'static str>::new();
        for column in LOAD_COLUMNS.iter().filter(|column| column.required) {
            visible_columns.push(column.id);
        }

        for id in raw.split(',').map(str::trim).filter(|id| !id.is_empty()) {
            if let Some(column) = LOAD_COLUMNS.iter().find(|column| column.id == id) {
                if !visible_columns.contains(&column.id) {
                    visible_columns.push(column.id);
                }
            }
        }

        Self { visible_columns }
    }

    fn visible_columns_for_permissions(&self, permissions: &[String]) -> Vec<LoadColumn> {
        self.visible_columns
            .iter()
            .filter_map(|id| LOAD_COLUMNS.iter().find(|column| column.id == *id))
            .copied()
            .filter(|column| {
                column
                    .permission
                    .map(|permission| has_load_permission(permissions, permission))
                    .unwrap_or(true)
            })
            .collect()
    }

    fn is_visible(&self, id: &str) -> bool {
        self.visible_columns.contains(&id)
    }

    fn toggle(&mut self, id: &'static str) {
        let Some(column) = LOAD_COLUMNS.iter().find(|column| column.id == id) else {
            return;
        };

        if column.required {
            return;
        }

        if let Some(index) = self
            .visible_columns
            .iter()
            .position(|visible| visible == &id)
        {
            self.visible_columns.remove(index);
        } else {
            self.visible_columns.push(id);
        }
    }

    fn storage_value(&self) -> String {
        self.visible_columns.join(",")
    }
}

impl LoadDensity {
    fn options() -> [Self; 3] {
        [Self::Compact, Self::Standard, Self::Expanded]
    }

    fn from_storage(raw: Option<&str>) -> Self {
        match raw.unwrap_or_default().trim().to_ascii_lowercase().as_str() {
            "compact" => Self::Compact,
            "expanded" => Self::Expanded,
            _ => Self::Standard,
        }
    }

    fn storage_value(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Standard => "standard",
            Self::Expanded => "expanded",
        }
    }

    fn class_name(self) -> &'static str {
        match self {
            Self::Compact => "loads-density-compact",
            Self::Standard => "loads-density-standard",
            Self::Expanded => "loads-density-expanded",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Standard => "Standard",
            Self::Expanded => "Expanded",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LoadVirtualWindow {
    start: usize,
    end: usize,
    before_px: usize,
    after_px: usize,
    row_height_px: usize,
}

impl LoadVirtualWindow {
    fn rendered_rows(self) -> usize {
        self.end.saturating_sub(self.start)
    }
}

fn load_virtual_row_height_px(density: LoadDensity) -> usize {
    match density {
        LoadDensity::Compact => 30,
        LoadDensity::Standard => 36,
        LoadDensity::Expanded => 44,
    }
}

fn load_virtual_table_window(
    row_count: usize,
    scroll_top: f64,
    density: LoadDensity,
) -> LoadVirtualWindow {
    let row_height_px = load_virtual_row_height_px(density);
    if row_count <= LOADS_VIRTUAL_MIN_ROWS {
        return LoadVirtualWindow {
            start: 0,
            end: row_count,
            before_px: 0,
            after_px: 0,
            row_height_px,
        };
    }

    let visible_rows = LOADS_VIRTUAL_VIEWPORT_ROWS + (LOADS_VIRTUAL_OVERSCAN_ROWS * 2);
    let max_start = row_count.saturating_sub(visible_rows);
    let first_visible = (scroll_top.max(0.0) as usize) / row_height_px;
    let start = first_visible
        .saturating_sub(LOADS_VIRTUAL_OVERSCAN_ROWS)
        .min(max_start);
    let end = (start + visible_rows).min(row_count);

    LoadVirtualWindow {
        start,
        end,
        before_px: start * row_height_px,
        after_px: row_count.saturating_sub(end) * row_height_px,
        row_height_px,
    }
}

fn visible_load_columns(permissions: &[String]) -> Vec<LoadColumn> {
    LoadColumnState::default().visible_columns_for_permissions(permissions)
}

fn has_load_permission(permissions: &[String], required: &str) -> bool {
    let has_exact = permissions
        .iter()
        .any(|permission| permission.eq_ignore_ascii_case(required));
    if has_exact
        || permissions
            .iter()
            .any(|permission| permission.eq_ignore_ascii_case("loads.admin"))
        || permissions
            .iter()
            .any(|permission| permission.eq_ignore_ascii_case("search.admin"))
    {
        return true;
    }

    let aliases: &[&str] = match required {
        "search.loads" => &[
            "loads.read",
            "loads.create",
            "loads.update",
            "loads.assign_carrier",
            "loads.stloads",
        ],
        "search.export" => &["loads.export"],
        "search.accounting" => &["loads.accounting"],
        "search.documents" => &["loads.documents"],
        "search.read" => &["loads.read"],
        "loads.read" => &["search.loads", "search.read"],
        "loads.create" | "loads.update" | "loads.assign_carrier" | "loads.stloads" => {
            &["search.loads"]
        }
        "loads.export" => &["search.export"],
        "loads.accounting" => &["search.accounting"],
        "loads.documents" => &["search.documents"],
        _ => &[],
    };

    aliases.iter().any(|alias| {
        permissions
            .iter()
            .any(|permission| permission.eq_ignore_ascii_case(alias))
    })
}

fn loads_command_permissions(permissions: &[String]) -> LoadCommandPermissions {
    let can_filter = has_load_permission(permissions, "loads.read");
    let can_export = has_load_permission(permissions, "loads.export");
    let can_create_load = has_load_permission(permissions, "loads.create");

    LoadCommandPermissions {
        can_filter,
        can_refresh: can_filter,
        can_export,
        can_create_load,
    }
}

fn load_permission_policy(
    load: Option<&LoadRecord>,
    permissions: &[String],
) -> LoadPermissionPolicy {
    let can_read_loads = has_load_permission(permissions, "loads.read");
    let can_create_load = has_load_permission(permissions, "loads.create");
    let can_export = has_load_permission(permissions, "loads.export");
    let can_view_accounting = has_load_permission(permissions, "loads.accounting");
    let can_upload_documents_permission = has_load_permission(permissions, "loads.documents");
    let terminal_load = load
        .map(|load| is_terminal_load_status(&load.status))
        .unwrap_or(false);

    let can_update_load = load
        .map(|load| load_can_mutate_load(load, permissions))
        .unwrap_or(false);
    let can_upload_documents = load
        .map(|load| load_can_upload_documents(load, permissions))
        .unwrap_or(false);
    let can_push_stloads = load
        .map(|load| load_can_push_stloads_action(load, permissions))
        .unwrap_or(false);

    let mut hidden_fields = Vec::new();
    if !can_view_accounting {
        hidden_fields.push("accounting");
    }
    if !can_read_loads {
        hidden_fields.push("owner");
        hidden_fields.push("stloads");
    }
    if !can_upload_documents_permission {
        hidden_fields.push("documents");
        hidden_fields.push("messages");
    }

    LoadPermissionPolicy {
        can_create_load,
        can_update_load,
        can_export,
        can_view_accounting,
        can_upload_documents,
        can_assign_carrier: can_update_load,
        can_push_stloads,
        hidden_fields,
        terminal_load,
    }
}

fn load_permission_denial_reason(action: &str, policy: &LoadPermissionPolicy) -> &'static str {
    match action {
        "create_load" if !policy.can_create_load => "Not permitted",
        "update_load" | "assign_carrier" if policy.terminal_load => "Closed load",
        "update_load" if !policy.can_update_load => "Not permitted",
        "assign_carrier" if !policy.can_assign_carrier => "Not permitted",
        "export" if !policy.can_export => "Not permitted",
        "accounting" if !policy.can_view_accounting => "Not permitted",
        "upload_documents" if !policy.can_upload_documents => "Not permitted",
        "push_stloads" if !policy.can_push_stloads => "Not permitted",
        _ => "",
    }
}

fn load_command_disabled_reason(command: &str, permissions: &[String]) -> &'static str {
    let policy = load_permission_policy(None, permissions);
    match command {
        "filter" | "refresh" if !loads_command_permissions(permissions).can_filter => {
            "Not permitted"
        }
        "export" => load_permission_denial_reason("export", &policy),
        "new_load" => load_permission_denial_reason("create_load", &policy),
        _ => "",
    }
}

fn loads_export_url(filters: &LoadCommandFilters) -> String {
    filtered_loads_url(LOADS_EXPORT_ROUTE, filters)
}

fn normalize_load_sort(value: Option<&str>) -> String {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return String::new();
    };

    if LOADS_SORT_OPTIONS
        .iter()
        .any(|(sort_value, _)| sort_value.eq_ignore_ascii_case(value))
    {
        value.to_ascii_lowercase()
    } else {
        "updated_desc".to_string()
    }
}

fn load_sort_select_value(value: &str) -> String {
    let normalized = normalize_load_sort(Some(value));
    if normalized.is_empty() {
        "updated_desc".to_string()
    } else {
        normalized
    }
}

fn load_sort_label(value: &str) -> Option<&'static str> {
    LOADS_SORT_OPTIONS
        .iter()
        .find(|(sort_value, _)| *sort_value == value)
        .map(|(_, label)| *label)
}

fn normalize_load_limit(value: Option<&str>) -> String {
    let parsed = value
        .map(str::trim)
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(25)
        .clamp(1, 100);
    parsed.to_string()
}

fn load_limit_select_value(value: &str) -> String {
    let normalized = normalize_load_limit(Some(value));
    if LOADS_LIMIT_OPTIONS
        .iter()
        .any(|(limit, _)| *limit == normalized)
    {
        normalized
    } else {
        "25".to_string()
    }
}

fn normalize_load_cursor(value: Option<&str>) -> String {
    value
        .map(str::trim)
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|value| *value > 0)
        .map(|value| value.min(5000).to_string())
        .unwrap_or_default()
}

fn reset_load_cursor(filters: &mut LoadCommandFilters) {
    filters.cursor.clear();
}

fn loads_next_page_url(filters: &LoadCommandFilters, cursor: Option<usize>) -> String {
    let mut next = filters.clone();
    next.limit = normalize_load_limit(Some(&next.limit));
    next.cursor = cursor.map(|value| value.to_string()).unwrap_or_default();
    loads_search_url(&next)
}

fn loads_previous_page_url(filters: &LoadCommandFilters) -> String {
    let limit = normalize_load_limit(Some(&filters.limit))
        .parse::<usize>()
        .unwrap_or(25);
    let cursor = normalize_load_cursor(Some(&filters.cursor))
        .parse::<usize>()
        .unwrap_or(0);
    let mut previous = filters.clone();
    previous.limit = limit.to_string();
    previous.cursor = cursor.saturating_sub(limit).to_string();
    if previous.cursor == "0" {
        previous.cursor.clear();
    }
    loads_search_url(&previous)
}

fn load_selected_id_option(load_id: &str) -> Option<String> {
    let load_id = load_id.trim();
    if load_id.is_empty() {
        None
    } else {
        Some(load_id.to_string())
    }
}

fn select_load(filters: &mut LoadCommandFilters, load_id: &str) {
    filters.selected_id = load_id.trim().to_string();
}

fn open_load_inspector(filters: &mut LoadCommandFilters) {
    if filters.selected_id.trim().is_empty() {
        return;
    }

    filters.inspector = "open".to_string();
}

fn close_load_inspector(filters: &mut LoadCommandFilters) {
    filters.inspector.clear();
}

fn load_inspector_is_open(filters: &LoadCommandFilters) -> bool {
    filters.inspector == "open" && !filters.selected_id.trim().is_empty()
}

fn clear_missing_load_selection(filters: &mut LoadCommandFilters, loads: &[LoadRecord]) {
    if filters.selected_id.trim().is_empty() {
        return;
    }

    if !loads.iter().any(|load| load.id == filters.selected_id) {
        filters.selected_id.clear();
        filters.inspector.clear();
    }
}

fn selected_load_index(loads: &[LoadRecord], selected_id: &str) -> Option<usize> {
    loads.iter().position(|load| load.id == selected_id)
}

fn move_load_selection(loads: &[LoadRecord], selected_id: &str, delta: isize) -> Option<String> {
    if loads.is_empty() {
        return None;
    }

    let Some(current) = selected_load_index(loads, selected_id) else {
        return loads.first().map(|load| load.id.clone());
    };
    let next = (current as isize + delta).clamp(0, loads.len().saturating_sub(1) as isize);
    loads.get(next as usize).map(|load| load.id.clone())
}

fn should_handle_load_shortcut(key: &str, editing: bool) -> bool {
    match key {
        "Escape" => true,
        "ArrowDown" | "ArrowUp" | "Enter" => !editing,
        _ => false,
    }
}

fn event_target_is_editable(event: &ev::KeyboardEvent) -> bool {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
        .map(|element| {
            let tag = element.tag_name().to_ascii_lowercase();
            matches!(tag.as_str(), "input" | "textarea" | "select")
                || element.has_attribute("contenteditable")
        })
        .unwrap_or(false)
}

fn push_load_export_param(params: &mut Vec<String>, key: &str, value: &str) {
    let value = value.trim();
    if value.is_empty() {
        return;
    }

    params.push(format!("{key}={}", urlencoding::encode(value)));
}

fn loads_data_url(filters: &LoadCommandFilters) -> String {
    filtered_loads_url(LOADS_DATA_ROUTE, filters)
}

fn loads_search_url(filters: &LoadCommandFilters) -> String {
    filtered_loads_url("/loads", filters)
}

fn filtered_loads_url(route: &str, filters: &LoadCommandFilters) -> String {
    let mut params = Vec::<String>::new();
    push_load_export_param(&mut params, "q", &filters.query);
    push_load_export_param(&mut params, "status", &filters.status);
    push_load_export_param(&mut params, "date_range", &filters.date_range);
    push_load_export_param(&mut params, "sort", &filters.sort);
    let limit = normalize_load_limit(Some(&filters.limit));
    if limit != "25" || !filters.cursor.trim().is_empty() {
        push_load_export_param(&mut params, "limit", &limit);
    }
    push_load_export_param(
        &mut params,
        "cursor",
        &normalize_load_cursor(Some(&filters.cursor)),
    );
    push_load_export_param(&mut params, "selected_id", &filters.selected_id);
    if route == "/loads" && load_inspector_is_open(filters) {
        push_load_export_param(&mut params, "inspector", "open");
    }
    push_load_export_param(&mut params, "customer", &filters.customer);
    push_load_export_param(&mut params, "carrier", &filters.carrier);
    push_load_export_param(&mut params, "reference", &filters.reference);
    push_load_export_param(&mut params, "owner", &filters.owner);
    push_load_export_param(&mut params, "origin", &filters.origin);
    push_load_export_param(&mut params, "destination", &filters.destination);
    push_load_export_param(&mut params, "pickup_from", &filters.pickup_from);
    push_load_export_param(&mut params, "pickup_to", &filters.pickup_to);
    push_load_export_param(&mut params, "delivery_from", &filters.delivery_from);
    push_load_export_param(&mut params, "delivery_to", &filters.delivery_to);
    push_load_export_param(&mut params, "document_state", &filters.document_state);
    push_load_export_param(&mut params, "tracking_state", &filters.tracking_state);
    push_load_export_param(&mut params, "accounting_state", &filters.accounting_state);
    push_load_export_param(&mut params, "stloads_state", &filters.stloads_state);

    if params.is_empty() {
        route.to_string()
    } else {
        format!("{}?{}", route, params.join("&"))
    }
}

fn should_request_loads(filters: &LoadCommandFilters) -> bool {
    filters.query.trim().chars().count() >= 2
        || !filters.status.trim().is_empty()
        || !filters.date_range.trim().is_empty()
        || !filters.customer.trim().is_empty()
        || !filters.carrier.trim().is_empty()
        || !filters.reference.trim().is_empty()
        || !filters.owner.trim().is_empty()
        || !filters.origin.trim().is_empty()
        || !filters.destination.trim().is_empty()
        || !filters.pickup_from.trim().is_empty()
        || !filters.pickup_to.trim().is_empty()
        || !filters.delivery_from.trim().is_empty()
        || !filters.delivery_to.trim().is_empty()
        || !filters.document_state.trim().is_empty()
        || !filters.tracking_state.trim().is_empty()
        || !filters.accounting_state.trim().is_empty()
        || !filters.stloads_state.trim().is_empty()
}

fn load_table_empty_state(
    filters: &LoadCommandFilters,
    request_completed: bool,
    permissions: &[String],
) -> LoadEmptyState {
    let has_filters = !active_load_filter_chips(filters, permissions).is_empty();
    if request_completed && has_filters {
        LoadEmptyState {
            kind: "no-results",
            title: "No results",
            detail: "No loads match these filters",
            action_label: Some("Clear filters"),
            action_href: Some(load_clear_filters_url(filters)),
        }
    } else if request_completed {
        LoadEmptyState {
            kind: "empty",
            title: "No loads",
            detail: "No load records returned",
            action_label: None,
            action_href: None,
        }
    } else {
        LoadEmptyState {
            kind: "ready",
            title: "Ready",
            detail: "Search or filter loads",
            action_label: None,
            action_href: None,
        }
    }
}

fn load_clear_filters_url(_filters: &LoadCommandFilters) -> String {
    "/loads".to_string()
}

fn load_filters_from_query_string(query: &str) -> LoadCommandFilters {
    let mut filters = LoadCommandFilters::default();
    let query = query.trim().trim_start_matches('?');
    for pair in query.split('&').filter(|pair| !pair.trim().is_empty()) {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        let value = urlencoding::decode(value)
            .map(|value| value.into_owned())
            .unwrap_or_else(|_| value.to_string());
        match key {
            "q" => filters.query = value,
            "status" => filters.status = value,
            "date_range" => filters.date_range = value,
            "sort" => filters.sort = normalize_load_sort(Some(&value)),
            "limit" => filters.limit = normalize_load_limit(Some(&value)),
            "cursor" => filters.cursor = normalize_load_cursor(Some(&value)),
            "selected_id" => filters.selected_id = value,
            "inspector" if value == "open" => filters.inspector = value,
            "customer" => filters.customer = value,
            "carrier" => filters.carrier = value,
            "reference" => filters.reference = value,
            "owner" => filters.owner = value,
            "origin" => filters.origin = value,
            "destination" => filters.destination = value,
            "pickup_from" => filters.pickup_from = value,
            "pickup_to" => filters.pickup_to = value,
            "delivery_from" => filters.delivery_from = value,
            "delivery_to" => filters.delivery_to = value,
            "document_state" => filters.document_state = value,
            "tracking_state" => filters.tracking_state = value,
            "accounting_state" => filters.accounting_state = value,
            "stloads_state" => filters.stloads_state = value,
            _ => {}
        }
    }

    filters
}

fn active_load_filter_chips(
    filters: &LoadCommandFilters,
    permissions: &[String],
) -> Vec<LoadFilterChip> {
    let mut chips = Vec::new();
    push_load_filter_chip(&mut chips, "q", "Search", &filters.query);
    push_load_filter_chip(&mut chips, "status", "Status", &filters.status);
    push_load_filter_chip(&mut chips, "date_range", "Dates", &filters.date_range);
    if !filters.sort.trim().is_empty() {
        push_load_filter_chip(
            &mut chips,
            "sort",
            "Sort",
            load_sort_label(&filters.sort).unwrap_or(filters.sort.as_str()),
        );
    }
    push_load_filter_chip(&mut chips, "customer", "Customer", &filters.customer);
    push_load_filter_chip(&mut chips, "carrier", "Carrier", &filters.carrier);
    push_load_filter_chip(&mut chips, "reference", "Ref", &filters.reference);
    push_load_filter_chip(&mut chips, "owner", "Owner", &filters.owner);
    push_load_filter_chip(&mut chips, "origin", "Origin", &filters.origin);
    push_load_filter_chip(&mut chips, "destination", "Dest", &filters.destination);
    push_load_filter_chip(
        &mut chips,
        "pickup_from",
        "Pickup From",
        &filters.pickup_from,
    );
    push_load_filter_chip(&mut chips, "pickup_to", "Pickup To", &filters.pickup_to);
    push_load_filter_chip(
        &mut chips,
        "delivery_from",
        "Delivery From",
        &filters.delivery_from,
    );
    push_load_filter_chip(
        &mut chips,
        "delivery_to",
        "Delivery To",
        &filters.delivery_to,
    );
    push_load_filter_chip(
        &mut chips,
        "document_state",
        "Docs",
        &filters.document_state,
    );
    push_load_filter_chip(
        &mut chips,
        "tracking_state",
        "Track",
        &filters.tracking_state,
    );
    if has_load_permission(permissions, "search.accounting") {
        push_load_filter_chip(
            &mut chips,
            "accounting_state",
            "Acct",
            &filters.accounting_state,
        );
    }
    push_load_filter_chip(&mut chips, "stloads_state", "Board", &filters.stloads_state);
    chips
}

fn push_load_filter_chip(
    chips: &mut Vec<LoadFilterChip>,
    id: &'static str,
    label: &'static str,
    value: &str,
) {
    let value = value.trim();
    if !value.is_empty() {
        chips.push(LoadFilterChip {
            id,
            label,
            value: value.to_string(),
        });
    }
}

fn clear_load_filter(filters: &mut LoadCommandFilters, id: &str) {
    match id {
        "q" => filters.query.clear(),
        "status" => filters.status.clear(),
        "date_range" => filters.date_range.clear(),
        "sort" => filters.sort.clear(),
        "limit" => filters.limit.clear(),
        "cursor" => filters.cursor.clear(),
        "selected_id" => filters.selected_id.clear(),
        "inspector" => filters.inspector.clear(),
        "customer" => filters.customer.clear(),
        "carrier" => filters.carrier.clear(),
        "reference" => filters.reference.clear(),
        "owner" => filters.owner.clear(),
        "origin" => filters.origin.clear(),
        "destination" => filters.destination.clear(),
        "pickup_from" => filters.pickup_from.clear(),
        "pickup_to" => filters.pickup_to.clear(),
        "delivery_from" => filters.delivery_from.clear(),
        "delivery_to" => filters.delivery_to.clear(),
        "document_state" => filters.document_state.clear(),
        "tracking_state" => filters.tracking_state.clear(),
        "accounting_state" => filters.accounting_state.clear(),
        "stloads_state" => filters.stloads_state.clear(),
        _ => {}
    }
}

fn builtin_load_saved_filters() -> Vec<LoadSavedFilter> {
    vec![
        builtin_load_saved_filter("active", "Active", "", "", "", "", ""),
        builtin_load_saved_filter("uncovered", "Uncovered", "", "entered", "", "", ""),
        builtin_load_saved_filter("covered", "Covered", "", "covered", "", "", ""),
        builtin_load_saved_filter("in-transit", "In Transit", "", "in-transit", "", "", ""),
        builtin_load_saved_filter("delivered", "Delivered", "", "delivered", "", "", ""),
        builtin_load_saved_filter("exceptions", "Exceptions", "exception", "", "", "", ""),
        builtin_load_saved_filter("needs-docs", "Needs Docs", "missing docs", "", "", "", ""),
        builtin_load_saved_filter(
            "needs-billing",
            "Needs Billing",
            "billing hold",
            "",
            "",
            "",
            "",
        ),
        builtin_load_saved_filter("stloads-posted", "STLoads Posted", "posted", "", "", "", ""),
    ]
}

fn builtin_load_saved_filter(
    id: &str,
    label: &str,
    query: &str,
    status: &str,
    date_range: &str,
    customer: &str,
    carrier: &str,
) -> LoadSavedFilter {
    LoadSavedFilter {
        id: id.to_string(),
        label: label.to_string(),
        filters: LoadCommandFilters {
            query: query.to_string(),
            status: status.to_string(),
            date_range: date_range.to_string(),
            customer: customer.to_string(),
            carrier: carrier.to_string(),
            ..Default::default()
        },
        builtin: true,
    }
}

fn all_load_saved_filters(custom: &[LoadSavedFilter]) -> Vec<LoadSavedFilter> {
    let mut views = builtin_load_saved_filters();
    views.extend(custom.iter().filter(|view| !view.builtin).cloned());
    views
}

fn custom_load_saved_view(name: &str, filters: &LoadCommandFilters) -> LoadSavedFilter {
    let label = name.trim();
    let id = format!(
        "custom-{}",
        label
            .to_ascii_lowercase()
            .chars()
            .map(|character| if character.is_ascii_alphanumeric() {
                character
            } else {
                '-'
            })
            .collect::<String>()
            .split('-')
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("-")
    );

    LoadSavedFilter {
        id,
        label: label.to_string(),
        filters: filters.clone(),
        builtin: false,
    }
}

fn encode_custom_load_saved_views(views: &[LoadSavedFilter]) -> String {
    serde_json::to_string(views).unwrap_or_else(|_| "[]".to_string())
}

fn decode_custom_load_saved_views(raw: &str) -> Vec<LoadSavedFilter> {
    serde_json::from_str::<Vec<LoadSavedFilter>>(raw)
        .unwrap_or_default()
        .into_iter()
        .filter(|view| !view.builtin && !view.label.trim().is_empty())
        .collect()
}

fn load_default_preferences() -> LoadPreferences {
    LoadPreferences {
        columns: LoadColumnState::default().storage_value(),
        density: LoadDensity::Standard.storage_value().to_string(),
        selected_view: None,
        sort: "updated_desc".to_string(),
        filters: LoadCommandFilters::default(),
        inspector_width_px: LOADS_INSPECTOR_WIDTH_DEFAULT,
        timeline_filter: "all".to_string(),
        display_timezone: None,
        saved_views: Vec::new(),
    }
}

fn load_preferences_payload(
    columns: &LoadColumnState,
    density: LoadDensity,
    selected_view: Option<&str>,
    filters: &LoadCommandFilters,
    inspector_width_px: u16,
    timeline_filter: &str,
    display_timezone: Option<&str>,
    saved_views: &[LoadSavedFilter],
) -> LoadPreferences {
    let mut filters = filters.clone();
    filters.sort = normalize_load_sort(Some(&filters.sort));

    LoadPreferences {
        columns: columns.storage_value(),
        density: density.storage_value().to_string(),
        selected_view: selected_view
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string),
        sort: normalize_load_sort(Some(&filters.sort)),
        filters,
        inspector_width_px: normalize_load_inspector_width(inspector_width_px),
        timeline_filter: normalize_load_timeline_filter(Some(timeline_filter)),
        display_timezone: normalize_load_display_timezone(display_timezone),
        saved_views: saved_views
            .iter()
            .filter(|view| !view.builtin && !view.label.trim().is_empty())
            .cloned()
            .collect(),
    }
}

fn load_restore_preferences(
    backend: Option<LoadPreferences>,
    local: Option<LoadPreferences>,
) -> LoadPreferenceRestore {
    if let Some(preferences) = backend {
        return LoadPreferenceRestore {
            source: LoadPreferenceSource::Backend,
            preferences: normalize_load_preferences(preferences),
        };
    }

    if let Some(preferences) = local {
        return LoadPreferenceRestore {
            source: LoadPreferenceSource::Local,
            preferences: normalize_load_preferences(preferences),
        };
    }

    LoadPreferenceRestore {
        source: LoadPreferenceSource::Default,
        preferences: load_default_preferences(),
    }
}

fn normalize_load_preferences(mut preferences: LoadPreferences) -> LoadPreferences {
    preferences.columns = LoadColumnState::from_storage(&preferences.columns).storage_value();
    preferences.density = LoadDensity::from_storage(Some(&preferences.density))
        .storage_value()
        .to_string();
    preferences.sort = normalize_load_sort(Some(&preferences.sort));
    preferences.filters.sort = normalize_load_sort(Some(&preferences.filters.sort));
    preferences.inspector_width_px = normalize_load_inspector_width(preferences.inspector_width_px);
    preferences.timeline_filter =
        normalize_load_timeline_filter(Some(&preferences.timeline_filter));
    preferences.display_timezone =
        normalize_load_display_timezone(preferences.display_timezone.as_deref());
    preferences.saved_views = preferences
        .saved_views
        .into_iter()
        .filter(|view| !view.builtin && !view.label.trim().is_empty())
        .collect();
    preferences
}

fn normalize_load_inspector_width(width: u16) -> u16 {
    width.clamp(LOADS_INSPECTOR_WIDTH_MIN, LOADS_INSPECTOR_WIDTH_MAX)
}

fn normalize_load_timeline_filter(value: Option<&str>) -> String {
    match value.map(str::trim).map(str::to_ascii_lowercase).as_deref() {
        Some("status") => "status",
        Some("assignment") | Some("assign") | Some("carrier") => "assignment",
        Some("document") | Some("documents") | Some("docs") => "document",
        Some("tracking") | Some("track") => "tracking",
        Some("accounting") | Some("acct") | Some("billing") => "accounting",
        Some("stloads") | Some("loadboard") | Some("board") => "stloads",
        Some("user_action") | Some("action") | Some("user") => "user_action",
        _ => "all",
    }
    .to_string()
}

fn encode_load_preferences(preferences: &LoadPreferences) -> String {
    serde_json::to_string(preferences).unwrap_or_else(|_| "{}".to_string())
}

fn decode_load_preferences(raw: &str) -> Option<LoadPreferences> {
    serde_json::from_str::<LoadPreferences>(raw)
        .ok()
        .map(normalize_load_preferences)
}

fn load_preferences_has_operator_filters(preferences: &LoadPreferences) -> bool {
    preferences.filters != LoadCommandFilters::default()
        || preferences.sort != normalize_load_sort(None)
        || preferences.selected_view.is_some()
}

fn load_saved_views_storage_key(user_email: Option<&str>) -> String {
    format!(
        "sabertms-loads-saved-views-{}",
        load_storage_user(user_email)
    )
}

fn load_selected_view_storage_key(user_email: Option<&str>) -> String {
    format!(
        "sabertms-loads-selected-view-{}",
        load_storage_user(user_email)
    )
}

fn load_preferences_storage_key(user_email: Option<&str>) -> String {
    format!(
        "sabertms-loads-preferences-{}",
        load_storage_user(user_email)
    )
}

fn load_storage_user(user_email: Option<&str>) -> String {
    user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "workspace".to_string())
}

#[cfg(target_arch = "wasm32")]
fn read_load_preferences(key: &str) -> Option<LoadPreferences> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
        .and_then(|raw| decode_load_preferences(&raw))
}

#[cfg(not(target_arch = "wasm32"))]
fn read_load_preferences(_key: &str) -> Option<LoadPreferences> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_load_preferences(key: &str, preferences: &LoadPreferences) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, &encode_load_preferences(preferences));
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_load_preferences(_key: &str, preferences: &LoadPreferences) {
    let _ = encode_load_preferences(preferences);
}

#[cfg(target_arch = "wasm32")]
fn read_custom_load_saved_views(key: &str) -> Vec<LoadSavedFilter> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
        .map(|raw| decode_custom_load_saved_views(&raw))
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
fn read_custom_load_saved_views(_key: &str) -> Vec<LoadSavedFilter> {
    Vec::new()
}

#[cfg(target_arch = "wasm32")]
fn write_custom_load_saved_views(key: &str, views: &[LoadSavedFilter]) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, &encode_custom_load_saved_views(views));
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_custom_load_saved_views(_key: &str, views: &[LoadSavedFilter]) {
    let _ = encode_custom_load_saved_views(views);
}

#[cfg(target_arch = "wasm32")]
fn read_selected_load_saved_view(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
        .filter(|value| !value.trim().is_empty())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_selected_load_saved_view(_key: &str) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_selected_load_saved_view(key: &str, view_id: Option<&str>) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        if let Some(view_id) = view_id.filter(|value| !value.trim().is_empty()) {
            let _ = storage.set_item(key, view_id);
        } else {
            let _ = storage.remove_item(key);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_selected_load_saved_view(_key: &str, view_id: Option<&str>) {
    let _ = view_id;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadSeverity {
    Late,
    AtRisk,
    MissingCarrier,
    MissingDocuments,
    TrackingGap,
    BillingHold,
    StloadsSyncFailure,
}

impl LoadSeverity {
    fn class_name(self) -> &'static str {
        match self {
            Self::Late => "loads-severity-late",
            Self::AtRisk => "loads-severity-at-risk",
            Self::MissingCarrier => "loads-severity-missing-carrier",
            Self::MissingDocuments => "loads-severity-missing-documents",
            Self::TrackingGap => "loads-severity-tracking-gap",
            Self::BillingHold => "loads-severity-billing-hold",
            Self::StloadsSyncFailure => "loads-severity-stloads-sync-failure",
        }
    }
}

fn load_row_class(load: &LoadRecord) -> String {
    let mut classes = vec!["loads-row".to_string()];
    classes.extend(
        load_severities(load)
            .into_iter()
            .map(|severity| severity.class_name().to_string()),
    );
    classes.join(" ")
}

fn selectable_load_row_class(load: &LoadRecord, selected_id: &str) -> String {
    let mut class_name = load_row_class(load);
    if !selected_id.trim().is_empty() && load.id == selected_id {
        class_name.push_str(" loads-row-selected");
    }
    class_name
}

fn load_severities(load: &LoadRecord) -> Vec<LoadSeverity> {
    load_severities_at(load, &browser_utc_now_rfc3339())
}

fn load_severities_at(load: &LoadRecord, now: &str) -> Vec<LoadSeverity> {
    let mut severities = Vec::new();

    if text_has_any(Some(&load.status), &["late", "missed", "past due"]) {
        push_load_severity(&mut severities, LoadSeverity::Late);
    }

    if text_has_any(Some(&load.status), &["risk", "watch", "exception"]) {
        push_load_severity(&mut severities, LoadSeverity::AtRisk);
    }

    match load_eta_risk(load, now).state {
        LoadEtaRiskState::PickupLate | LoadEtaRiskState::DeliveryLate => {
            push_load_severity(&mut severities, LoadSeverity::Late)
        }
        LoadEtaRiskState::PickupRisk | LoadEtaRiskState::DeliveryRisk => {
            push_load_severity(&mut severities, LoadSeverity::AtRisk)
        }
        _ => {}
    }

    if missing_text(load.carrier.as_deref())
        && !is_terminal_load_status(&load.status)
        && !text_has_any(Some(&load.status), &["delivered", "billed"])
    {
        push_load_severity(&mut severities, LoadSeverity::MissingCarrier);
    }

    if text_has_any(
        load.documents.as_deref(),
        &["missing", "needed", "required", "hold"],
    ) {
        push_load_severity(&mut severities, LoadSeverity::MissingDocuments);
    }

    if text_has_any(
        load.tracking.as_deref(),
        &["gap", "stale", "missing", "needed", "offline"],
    ) {
        push_load_severity(&mut severities, LoadSeverity::TrackingGap);
    }

    if text_has_any(Some(&load.status), &["billing hold"])
        || text_has_any(load.rate.as_deref(), &["hold", "review"])
        || text_has_any(load.margin.as_deref(), &["hold", "review", "negative"])
    {
        push_load_severity(&mut severities, LoadSeverity::BillingHold);
    }

    if text_has_any(
        load.stloads_state.as_deref(),
        &["fail", "error", "rejected", "sync failed"],
    ) {
        push_load_severity(&mut severities, LoadSeverity::StloadsSyncFailure);
    }

    severities
}

fn load_operational_alert_items(
    load: &LoadRecord,
    permissions: &[String],
) -> Vec<(String, String)> {
    load_operational_alert_items_at(load, &browser_utc_now_rfc3339(), permissions)
}

fn load_operational_alert_items_at(
    load: &LoadRecord,
    now: &str,
    permissions: &[String],
) -> Vec<(String, String)> {
    let alerts = load_operational_alerts_at(load, now, permissions);
    if alerts.is_empty() {
        return vec![
            ("Count".to_string(), "Clear".to_string()),
            ("Alerts".to_string(), "No alerts".to_string()),
            ("Actions".to_string(), "No action".to_string()),
        ];
    }

    let count = match alerts.len() {
        1 => "1 open".to_string(),
        count => format!("{count} open"),
    };
    let summary = alerts
        .iter()
        .map(|alert| format!("{} -> {}", alert.label, alert.route_target))
        .collect::<Vec<_>>()
        .join(" | ");
    let acknowledgements = load_alert_acknowledgement_history(load);
    let actions = load_alert_acknowledgement_actions(load, &alerts, permissions);

    let mut items = vec![
        ("Count".to_string(), count),
        ("Alerts".to_string(), summary),
    ];
    if !acknowledgements.is_empty() {
        items.push(("Acknowledged".to_string(), acknowledgements));
    }
    items.push(("Actions".to_string(), actions));
    items
}

fn load_service_level_items(load: &LoadRecord, permissions: &[String]) -> Vec<(String, String)> {
    let state = load_service_level_state(load, permissions);
    vec![
        ("Pickup".to_string(), state.on_time_pickup),
        ("Delivery".to_string(), state.on_time_delivery),
        ("Exceptions".to_string(), state.exception_rate),
        ("Customer".to_string(), state.customer_service_state),
        (
            "Analytics".to_string(),
            "/api/loadboard/loads/service-level".to_string(),
        ),
    ]
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadServiceLevelState {
    on_time_pickup: String,
    on_time_delivery: String,
    exception_rate: String,
    customer_service_state: String,
}

fn load_service_level_state(load: &LoadRecord, permissions: &[String]) -> LoadServiceLevelState {
    let on_time_pickup =
        if text_has_any(load.tracking.as_deref(), &["late pickup", "missed pickup"]) {
            "At risk".to_string()
        } else if load.pickup_at.is_some() {
            "On time".to_string()
        } else {
            "Missing".to_string()
        };

    let on_time_delivery = if text_has_any(
        load.tracking.as_deref(),
        &["late delivery", "missed delivery"],
    ) {
        "At risk".to_string()
    } else if load.delivery_at.is_some() {
        "On time".to_string()
    } else {
        "Missing".to_string()
    };

    let exception_active = text_has_any(
        load.exception_state.as_deref(),
        &["open", "escalated", "critical", "high"],
    );
    let exception_rate = if exception_active {
        "Open".to_string()
    } else {
        "Clear".to_string()
    };

    let customer_service_state = if exception_active
        || text_has_any(
            load.tracking.as_deref(),
            &["late", "missed", "stale", "gap"],
        ) {
        "Service risk".to_string()
    } else if missing_text(load.customer.as_deref())
        && has_load_permission(permissions, "search.loads")
    {
        "Customer missing".to_string()
    } else {
        "On track".to_string()
    };

    LoadServiceLevelState {
        on_time_pickup,
        on_time_delivery,
        exception_rate,
        customer_service_state,
    }
}

fn load_operational_alerts_at(
    load: &LoadRecord,
    now: &str,
    permissions: &[String],
) -> Vec<LoadOperationalAlert> {
    let mut alerts = Vec::new();
    let eta = load_eta_risk(load, now);
    match eta.state {
        LoadEtaRiskState::PickupLate => alerts.push(LoadOperationalAlert {
            kind: LoadOperationalAlertKind::LatePickup,
            label: "Late pickup".to_string(),
            detail: eta.reason,
            route_target: eta.route_target,
        }),
        LoadEtaRiskState::DeliveryLate => alerts.push(LoadOperationalAlert {
            kind: LoadOperationalAlertKind::LateDelivery,
            label: "Late delivery".to_string(),
            detail: eta.reason,
            route_target: eta.route_target,
        }),
        _ => {}
    }

    if missing_text(load.carrier.as_deref()) && !is_terminal_load_status(&load.status) {
        alerts.push(LoadOperationalAlert {
            kind: LoadOperationalAlertKind::MissingCarrier,
            label: "Missing carrier".to_string(),
            detail: "Carrier needed".to_string(),
            route_target: format!("/loads/{}/carrier", urlencoding::encode(&load.id)),
        });
    }

    if text_has_any(
        load.documents.as_deref(),
        &["missing", "needed", "required", "hold"],
    ) {
        alerts.push(LoadOperationalAlert {
            kind: LoadOperationalAlertKind::MissingDocuments,
            label: "Missing docs".to_string(),
            detail: required_text(load.documents.as_deref()),
            route_target: load_document_records_route(load),
        });
    }

    if text_has_any(
        load.tracking.as_deref(),
        &["gap", "stale", "missing", "needed", "offline"],
    ) {
        alerts.push(LoadOperationalAlert {
            kind: LoadOperationalAlertKind::StaleTracking,
            label: "Stale tracking".to_string(),
            detail: required_text(load.tracking.as_deref()),
            route_target: format!("/loads/{}/tracking", urlencoding::encode(&load.id)),
        });
    }

    if text_has_any(
        load.stloads_state.as_deref(),
        &["fail", "error", "rejected", "sync failed"],
    ) || load_stloads_sync_error_rows(load)
        .iter()
        .any(|row| !row.issue.trim().is_empty())
    {
        alerts.push(LoadOperationalAlert {
            kind: LoadOperationalAlertKind::FailedStloads,
            label: "STLoads failed".to_string(),
            detail: required_text(load.stloads_state.as_deref()),
            route_target: load_stloads_reconciliation_route(load),
        });
    }

    if can_view_load_summary_field("accounting", permissions)
        && (text_has_any(Some(&load.status), &["billing hold"])
            || text_has_any(load.rate.as_deref(), &["hold", "review"])
            || text_has_any(load.margin.as_deref(), &["hold", "review", "negative"]))
    {
        alerts.push(LoadOperationalAlert {
            kind: LoadOperationalAlertKind::BillingHold,
            label: "Billing hold".to_string(),
            detail: load
                .accounting_records
                .first()
                .and_then(|record| record.hold.as_deref())
                .map(|value| required_text(Some(value)))
                .unwrap_or_else(|| {
                    if text_has_any(load.margin.as_deref(), &["hold", "review", "negative"]) {
                        required_text(load.margin.as_deref())
                    } else if text_has_any(load.rate.as_deref(), &["hold", "review"]) {
                        required_text(load.rate.as_deref())
                    } else {
                        "Billing hold".to_string()
                    }
                }),
            route_target: load_accounting_records_route(load),
        });
    }

    alerts
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadNotificationRow {
    kind: &'static str,
    title: String,
    route_target: String,
    severity: &'static str,
    email_ready: bool,
    sms_ready: bool,
    quiet_hours_suppressed: bool,
}

fn load_notification_items(load: &LoadRecord, permissions: &[String]) -> Vec<(String, String)> {
    let rows = load_notification_rows(load, permissions);
    if rows.is_empty() {
        return vec![
            ("Unread".to_string(), "Clear".to_string()),
            ("Latest".to_string(), "No notifications".to_string()),
            (
                "Preferences".to_string(),
                "/api/loadboard/loads/notifications/preferences".to_string(),
            ),
        ];
    }

    let latest = rows.first().expect("notification row");
    let quiet = rows.iter().filter(|row| row.quiet_hours_suppressed).count();
    let channels = rows
        .iter()
        .flat_map(notification_channel_ready)
        .collect::<Vec<_>>()
        .join(", ");

    vec![
        ("Unread".to_string(), rows.len().to_string()),
        (
            "Latest".to_string(),
            format!(
                "{} - {} - {}",
                latest.title, latest.severity, latest.route_target
            ),
        ),
        (
            "Kinds".to_string(),
            rows.iter()
                .map(|row| row.kind)
                .collect::<Vec<_>>()
                .join(", "),
        ),
        (
            "Channels".to_string(),
            if channels.is_empty() {
                "in_app".to_string()
            } else {
                channels
            },
        ),
        (
            "Quiet".to_string(),
            if quiet == 0 {
                "Open".to_string()
            } else {
                quiet.to_string()
            },
        ),
        (
            "Feed".to_string(),
            "/api/loadboard/loads/notifications?unread_only=true".to_string(),
        ),
        (
            "Preferences".to_string(),
            "/api/loadboard/loads/notifications/preferences".to_string(),
        ),
    ]
}

fn load_notification_rows(load: &LoadRecord, permissions: &[String]) -> Vec<LoadNotificationRow> {
    let mut rows = Vec::new();
    if !missing_text(load.carrier.as_deref()) {
        rows.push(LoadNotificationRow {
            kind: "assigned_load_changed",
            title: "Assignment changed".to_string(),
            route_target: format!("/loads/{}/carrier", urlencoding::encode(&load.id)),
            severity: "low",
            email_ready: true,
            sms_ready: false,
            quiet_hours_suppressed: false,
        });
    }
    for alert in load_operational_alerts_at(load, &browser_utc_now_rfc3339(), permissions) {
        let (kind, title, severity, sms_ready) = match alert.kind {
            LoadOperationalAlertKind::MissingDocuments => {
                ("missing_documents", "Missing docs", "high", true)
            }
            LoadOperationalAlertKind::StaleTracking => {
                ("stale_tracking", "Stale tracking", "medium", true)
            }
            LoadOperationalAlertKind::FailedStloads => {
                ("stloads_failure", "STLoads failed", "high", true)
            }
            LoadOperationalAlertKind::BillingHold
            | LoadOperationalAlertKind::LatePickup
            | LoadOperationalAlertKind::LateDelivery
            | LoadOperationalAlertKind::MissingCarrier => {
                ("exception_open", "Exception open", "medium", true)
            }
        };
        rows.push(LoadNotificationRow {
            kind,
            title: title.to_string(),
            route_target: alert.route_target,
            severity,
            email_ready: true,
            sms_ready,
            quiet_hours_suppressed: false,
        });
    }
    rows
}

fn notification_channel_ready(row: &LoadNotificationRow) -> Vec<String> {
    let mut channels = vec!["in_app".to_string()];
    if row.email_ready {
        channels.push("email".to_string());
    }
    if row.sms_ready {
        channels.push("sms".to_string());
    }
    channels
}

fn load_alert_acknowledgement_history(load: &LoadRecord) -> String {
    load.audit_records
        .iter()
        .filter(|record| {
            record
                .event_type
                .as_deref()
                .map(|event_type| event_type == "load_alert_acknowledged")
                .unwrap_or(false)
        })
        .map(|record| {
            record
                .summary
                .as_deref()
                .map(|value| required_text(Some(value)))
                .unwrap_or_else(|| "Alert acknowledged".to_string())
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

fn load_alert_acknowledgement_actions(
    load: &LoadRecord,
    alerts: &[LoadOperationalAlert],
    permissions: &[String],
) -> String {
    if alerts.is_empty() {
        return "No action".to_string();
    }

    if !has_load_permission(permissions, "search.loads") {
        return "Not permitted".to_string();
    }

    alerts
        .iter()
        .map(|alert| {
            format!(
                "POST {} | idempotency {} | audit {}",
                load_alert_acknowledgement_route(load, alert.kind),
                load_alert_acknowledgement_idempotency_key(load, alert.kind),
                load_alert_acknowledgement_audit_operation()
            )
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

fn load_alert_acknowledgement_route(load: &LoadRecord, kind: LoadOperationalAlertKind) -> String {
    format!(
        "/api/loadboard/loads/{}/alerts/{}/acknowledgements",
        urlencoding::encode(&load.id),
        kind.as_str()
    )
}

fn load_alert_acknowledgement_idempotency_key(
    load: &LoadRecord,
    kind: LoadOperationalAlertKind,
) -> String {
    format!("{}:alert_acknowledge:{}", load.id, kind.as_str())
}

fn load_alert_acknowledgement_audit_operation() -> &'static str {
    "loads.alert_acknowledge"
}

fn push_load_severity(severities: &mut Vec<LoadSeverity>, severity: LoadSeverity) {
    if !severities.contains(&severity) {
        severities.push(severity);
    }
}

fn text_has_any(value: Option<&str>, needles: &[&str]) -> bool {
    let Some(value) = value else {
        return false;
    };
    let value = value.trim().to_ascii_lowercase();
    !value.is_empty() && needles.iter().any(|needle| value.contains(needle))
}

fn missing_text(value: Option<&str>) -> bool {
    value
        .map(str::trim)
        .map(|value| value.is_empty() || value == "-")
        .unwrap_or(true)
}

fn is_terminal_load_status(status: &str) -> bool {
    text_has_any(Some(status), &["closed", "cancelled", "canceled", "void"])
}

fn load_cell(load: &LoadRecord, column: LoadColumn, user_display_timezone: Option<&str>) -> View {
    match column.id {
        "load" => view! { <a href=format!("/loads/{}", load.id)>{load.load_number.clone()}</a> }
            .into_view(),
        "status" => text_cell(&load.status),
        "lifecycle" => text_cell(&load_lifecycle_table_cell(load)),
        "customer" => text_cell(&preferred_value(
            load.customer.as_deref(),
            load.customer_id.as_deref(),
        )),
        "origin" => text_cell(&preferred_value(
            load.origin.as_deref(),
            load.origin_location_id.as_deref(),
        )),
        "destination" => text_cell(&preferred_value(
            load.destination.as_deref(),
            load.destination_location_id.as_deref(),
        )),
        "pickup" => text_cell(&load_schedule_timestamp(
            load,
            "pickup",
            load.pickup_at.as_deref(),
            user_display_timezone,
        )),
        "delivery" => text_cell(&load_schedule_timestamp(
            load,
            "delivery",
            load.delivery_at.as_deref(),
            user_display_timezone,
        )),
        "carrier" => text_cell(&load_carrier_table_cell(load)),
        "equipment" => text_cell(&load.equipment_requirements.as_deref().unwrap_or("-")),
        "driver" => text_cell(&load.driver_contact.as_deref().unwrap_or("-")),
        "references" => text_cell(&load.references.as_deref().unwrap_or("-")),
        "rate" => text_cell(&load.rate.as_deref().unwrap_or("-")),
        "margin" => text_cell(&load.margin.as_deref().unwrap_or("-")),
        "documents" => text_cell(&load.documents.as_deref().unwrap_or("-")),
        "tracking" => text_cell(&load.tracking.as_deref().unwrap_or("-")),
        "stloads" => text_cell(&load.stloads_state.as_deref().unwrap_or("-")),
        "updated" => text_cell(&compact_timestamp(&load.updated_at)),
        "owner" => text_cell(&load.owner.as_deref().unwrap_or("-")),
        _ => text_cell("-"),
    }
}

fn load_lifecycle_table_cell(load: &LoadRecord) -> String {
    let summary = load_lifecycle_row_summary(load);
    format!(
        "{} | {} | {} | {} | {} | {}",
        summary.phase,
        summary.next_safe_action,
        summary.blockers,
        summary.owner,
        summary.sla_state,
        summary.source_of_truth
    )
}

fn text_cell(value: &str) -> View {
    view! { <span>{value.to_string()}</span> }.into_view()
}

fn preferred_value(primary: Option<&str>, fallback: Option<&str>) -> String {
    primary
        .filter(|value| !value.trim().is_empty())
        .or(fallback)
        .unwrap_or("-")
        .to_string()
}

fn required_text(value: Option<&str>) -> String {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty() && *value != "-")
        .map(str::to_string)
        .unwrap_or_else(missing_cell)
}

fn missing_cell() -> String {
    "Missing".to_string()
}

fn empty_cell() -> String {
    "-".to_string()
}

fn can_view_load_summary_field(field: &str, permissions: &[String]) -> bool {
    match field {
        "owner" => has_load_permission(permissions, "search.loads"),
        "accounting" => has_load_permission(permissions, "search.accounting"),
        _ => true,
    }
}

fn compact_timestamp(value: &str) -> String {
    value
        .split_once('T')
        .map(|(date, time)| format!("{} {}", date, time.chars().take(5).collect::<String>()))
        .unwrap_or_else(|| value.to_string())
}

fn load_schedule_timestamp(
    load: &LoadRecord,
    stop_type: &str,
    timestamp: Option<&str>,
    user_display_timezone: Option<&str>,
) -> String {
    let Some(timestamp) = timestamp.map(str::trim).filter(|value| !value.is_empty()) else {
        return empty_cell();
    };
    let Some(timezone) = load_stop_timezone(load, stop_type, user_display_timezone) else {
        return compact_timestamp(timestamp);
    };
    display_timestamp_in_timezone(timestamp, &timezone)
}

fn load_stop_timezone(
    load: &LoadRecord,
    stop_type: &str,
    user_display_timezone: Option<&str>,
) -> Option<String> {
    let stop_type = stop_type.trim().to_ascii_lowercase();
    load.appointment_records
        .iter()
        .find(|record| {
            record
                .stop_type
                .as_deref()
                .map(str::trim)
                .map(str::to_ascii_lowercase)
                .as_deref()
                == Some(stop_type.as_str())
        })
        .and_then(|record| normalize_load_display_timezone(record.facility_timezone.as_deref()))
        .or_else(|| normalize_load_display_timezone(load.appointment_timezone.as_deref()))
        .or_else(|| normalize_load_display_timezone(user_display_timezone))
}

fn display_timestamp_in_timezone(timestamp: &str, timezone: &str) -> String {
    let Ok(parsed) = DateTime::parse_from_rfc3339(timestamp) else {
        return compact_timestamp(timestamp);
    };
    let Some(timezone) = normalize_load_display_timezone(Some(timezone)) else {
        return compact_timestamp(timestamp);
    };
    let Ok(timezone) = timezone.parse::<Tz>() else {
        return compact_timestamp(timestamp);
    };
    parsed
        .with_timezone(&timezone)
        .format("%Y-%m-%d %H:%M %Z")
        .to_string()
}

fn normalize_load_display_timezone(value: Option<&str>) -> Option<String> {
    let value = value.map(str::trim).filter(|value| !value.is_empty())?;
    value.parse::<Tz>().ok()?;
    Some(value.to_string())
}

fn load_column_storage_key(user_email: Option<&str>) -> String {
    let user = user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "workspace".to_string());

    format!("sabertms-loads-columns-{user}")
}

fn load_density_storage_key(user_email: Option<&str>) -> String {
    let user = user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "workspace".to_string());

    format!("sabertms-loads-density-{user}")
}

fn load_sort_storage_key(user_email: Option<&str>) -> String {
    let user = user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "workspace".to_string());

    format!("sabertms-loads-sort-{user}")
}

fn new_load_draft_storage_key(user_email: Option<&str>) -> String {
    format!("sabertms-new-load-draft-{}", load_storage_user(user_email))
}

fn encode_new_load_draft(draft: &NewLoadDraft) -> String {
    serde_json::to_string(draft).unwrap_or_else(|_| "{}".to_string())
}

#[allow(dead_code)]
fn decode_new_load_draft(raw: &str) -> Option<NewLoadDraft> {
    serde_json::from_str::<NewLoadDraft>(raw).ok()
}

#[cfg(target_arch = "wasm32")]
fn read_new_load_draft(key: &str) -> Option<NewLoadDraft> {
    web_sys::window()
        .and_then(|window| window.session_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
        .and_then(|raw| decode_new_load_draft(&raw))
}

#[cfg(not(target_arch = "wasm32"))]
fn read_new_load_draft(_key: &str) -> Option<NewLoadDraft> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_new_load_draft(key: &str, draft: &NewLoadDraft) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.session_storage().ok().flatten())
    {
        if new_load_draft_is_empty(draft) {
            let _ = storage.remove_item(key);
        } else {
            let _ = storage.set_item(key, &encode_new_load_draft(draft));
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_new_load_draft(_key: &str, draft: &NewLoadDraft) {
    if !new_load_draft_is_empty(draft) {
        let _ = encode_new_load_draft(draft);
    }
}

#[cfg(target_arch = "wasm32")]
fn remove_new_load_draft(key: &str) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.session_storage().ok().flatten())
    {
        let _ = storage.remove_item(key);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn remove_new_load_draft(_key: &str) {}

#[cfg(target_arch = "wasm32")]
fn confirm_new_load_discard_for_navigation() -> bool {
    web_sys::window()
        .and_then(|window| {
            window
                .confirm_with_message("Discard unsaved New Load draft?")
                .ok()
        })
        .unwrap_or(false)
}

#[cfg(not(target_arch = "wasm32"))]
fn confirm_new_load_discard_for_navigation() -> bool {
    true
}

#[cfg(target_arch = "wasm32")]
fn install_new_load_beforeunload_guard(
    draft: RwSignal<NewLoadDraft>,
    submit_state: RwSignal<NewLoadSubmitState>,
) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let callback = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::BeforeUnloadEvent)>::wrap(
        Box::new(move |event: web_sys::BeforeUnloadEvent| {
            let current = draft.get_untracked();
            let state = submit_state.get_untracked();
            if new_load_should_confirm_navigation(&current, Some(&state), "/browser-close") {
                event.prevent_default();
                event.set_return_value("Discard unsaved New Load draft?");
            }
        }),
    );
    if window
        .add_event_listener_with_callback("beforeunload", callback.as_ref().unchecked_ref())
        .is_err()
    {
        return;
    }
    on_cleanup(move || {
        let _ = window
            .remove_event_listener_with_callback("beforeunload", callback.as_ref().unchecked_ref());
        drop(callback);
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn install_new_load_beforeunload_guard(
    _draft: RwSignal<NewLoadDraft>,
    _submit_state: RwSignal<NewLoadSubmitState>,
) {
}

#[cfg(target_arch = "wasm32")]
fn read_load_columns(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_load_columns(_key: &str) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_load_columns(key: &str, state: &LoadColumnState) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, &state.storage_value());
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_load_columns(_key: &str, state: &LoadColumnState) {
    let _ = state.storage_value();
}

#[cfg(target_arch = "wasm32")]
fn read_load_density(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_load_density(_key: &str) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_load_density(key: &str, density: LoadDensity) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, density.storage_value());
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_load_density(_key: &str, density: LoadDensity) {
    let _ = density.storage_value();
}

#[cfg(target_arch = "wasm32")]
fn read_load_sort(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
        .map(|value| normalize_load_sort(Some(&value)))
        .filter(|value| !value.is_empty())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_load_sort(_key: &str) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_load_sort(key: &str, sort: &str) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let sort = normalize_load_sort(Some(sort));
        if sort.is_empty() {
            let _ = storage.remove_item(key);
        } else {
            let _ = storage.set_item(key, &sort);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_load_sort(_key: &str, sort: &str) {
    let _ = normalize_load_sort(Some(sort));
}

fn event_target_checked(event: &ev::Event) -> bool {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
        .is_some_and(|input| input.checked())
}

#[component]
pub fn NewLoadPage() -> impl IntoView {
    let draft_key = create_rw_signal(new_load_draft_storage_key(None));
    let draft =
        create_rw_signal(read_new_load_draft(&draft_key.get_untracked()).unwrap_or_default());
    let save_state = create_rw_signal("Draft held in this session".to_string());
    let submit_state = create_rw_signal(NewLoadSubmitState {
        status: "idle",
        message: "Ready".to_string(),
        route_target: None,
    });
    let submitting = create_rw_signal(false);
    let in_flight_idempotency_key = create_rw_signal(None::<String>);
    let session_ready = create_rw_signal(false);
    let user_permissions = create_rw_signal(Vec::<String>::new());
    let customer_lookup_state = create_rw_signal(NewLoadCustomerLookupState::default());
    let location_lookup_state = create_rw_signal(NewLoadLocationLookupState::default());
    let carrier_lookup_state = create_rw_signal(NewLoadCarrierLookupState::default());
    let template_records = create_rw_signal(Vec::<LoadTemplateRecord>::new());
    let template_state = create_rw_signal("idle".to_string());
    let tender_records = create_rw_signal(Vec::<LoadCustomerTenderRecord>::new());
    let tender_state = create_rw_signal("idle".to_string());
    let document_requirement_config = create_rw_signal(None::<NewLoadRequirementConfig>);
    let navigate = use_navigate();
    install_new_load_beforeunload_guard(draft, submit_state);
    let new_load_correlation_id = create_rw_signal(new_load_observability_correlation_id(None));
    emit_new_load_client_observability_event(&new_load_client_observability_event(
        "new_load.open",
        &new_load_correlation_id.get_untracked(),
        NEW_LOAD_BROWSER_ROUTE,
        &draft.get_untracked(),
        &user_permissions.get_untracked(),
        "open",
        false,
    ));

    spawn_local(async move {
        let Ok(response) = Request::get(LOADS_SESSION_ROUTE).send().await else {
            return;
        };
        if !response.ok() {
            return;
        }
        let Ok(session) = response.json::<LoadsSessionResponse>().await else {
            return;
        };
        let Some(user) = session.user else {
            let _ = session_ready.try_set(true);
            return;
        };

        let _ = user_permissions.try_set(user.permissions.clone());
        if let Ok(plan) = new_load_template_list_plan(&user.permissions) {
            let _ = template_state.try_set("loading".to_string());
            match Request::get(&plan.route).send().await {
                Ok(response) if response.ok() => {
                    match response.json::<NewLoadTemplateListResponse>().await {
                        Ok(body) => {
                            let state = if body.templates.is_empty() {
                                "empty"
                            } else {
                                "ready"
                            };
                            let _ = template_records.try_set(body.templates);
                            let _ = template_state.try_set(state.to_string());
                        }
                        Err(_) => {
                            let _ = template_state.try_set("error".to_string());
                        }
                    }
                }
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    let _ = template_state.try_set("unauthorized".to_string());
                }
                _ => {
                    let _ = template_state.try_set("offline".to_string());
                }
            }
        } else {
            let _ = template_state.try_set("unauthorized".to_string());
        }
        if let Ok(plan) = new_load_tender_list_plan(&user.permissions) {
            let _ = tender_state.try_set("loading".to_string());
            match Request::get(&plan.route).send().await {
                Ok(response) if response.ok() => {
                    match response.json::<NewLoadTenderListResponse>().await {
                        Ok(body) => {
                            let state = if body.tenders.is_empty() {
                                "empty"
                            } else {
                                "ready"
                            };
                            let _ = tender_records.try_set(body.tenders);
                            let _ = tender_state.try_set(state.to_string());
                        }
                        Err(_) => {
                            let _ = tender_state.try_set("error".to_string());
                        }
                    }
                }
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    let _ = tender_state.try_set("unauthorized".to_string());
                }
                _ => {
                    let _ = tender_state.try_set("offline".to_string());
                }
            }
        } else {
            let _ = tender_state.try_set("unauthorized".to_string());
        }
        let user_key = new_load_draft_storage_key(Some(&user.email));
        if let Some(restored) = read_new_load_draft(&user_key) {
            emit_new_load_client_observability_event(&new_load_client_observability_event(
                "new_load.recover_draft",
                &new_load_correlation_id.get_untracked(),
                NEW_LOAD_BROWSER_ROUTE,
                &restored,
                &user.permissions,
                "recovered",
                false,
            ));
            let _ = draft.try_set(restored);
        } else {
            write_new_load_draft(&user_key, &draft.get_untracked());
        }
        let _ = draft_key.try_set(user_key);
        let _ = session_ready.try_set(true);
    });

    spawn_local(async move {
        let plan = new_load_document_requirements_plan();
        let Ok(response) = Request::get(&plan.route).send().await else {
            return;
        };
        if !response.ok() {
            return;
        }
        if let Ok(config) = response.json::<NewLoadRequirementConfig>().await {
            let _ = document_requirement_config.try_set(Some(config));
        }
    });

    create_effect(move |_| {
        write_new_load_draft(&draft_key.get(), &draft.get());
        let current_submit_state = submit_state.get();
        save_state
            .set(new_load_draft_state_label(&draft.get(), Some(&current_submit_state)).to_string());
    });

    let run_customer_lookup = move |query: String| {
        let plan = new_load_customer_lookup_plan(&query);
        if plan.state == "empty" {
            customer_lookup_state.set(NewLoadCustomerLookupState {
                status: "empty",
                query,
                customers: Vec::new(),
            });
            return;
        }

        customer_lookup_state.set(NewLoadCustomerLookupState {
            status: "loading",
            query: query.clone(),
            customers: Vec::new(),
        });
        spawn_local(async move {
            let response = Request::get(&plan.route).send().await;
            match response {
                Ok(response) if response.ok() => {
                    let body = response.json::<NewLoadCustomerLookupResponse>().await;
                    match body {
                        Ok(body) if body.customers.is_empty() => {
                            let _ = customer_lookup_state.try_set(NewLoadCustomerLookupState {
                                status: "none",
                                query,
                                customers: Vec::new(),
                            });
                        }
                        Ok(body) => {
                            let _ = customer_lookup_state.try_set(NewLoadCustomerLookupState {
                                status: "ready",
                                query,
                                customers: body.customers,
                            });
                        }
                        Err(_) => {
                            let _ = customer_lookup_state.try_set(NewLoadCustomerLookupState {
                                status: "offline",
                                query,
                                customers: Vec::new(),
                            });
                        }
                    }
                }
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    let _ = customer_lookup_state.try_set(NewLoadCustomerLookupState {
                        status: "unauthorized",
                        query,
                        customers: Vec::new(),
                    });
                }
                _ => {
                    let _ = customer_lookup_state.try_set(NewLoadCustomerLookupState {
                        status: "offline",
                        query,
                        customers: Vec::new(),
                    });
                }
            }
        });
    };

    let run_location_lookup = Rc::new(move |target: String, query: String| {
        let plan = new_load_location_lookup_plan(&query);
        if plan.state == "empty" {
            location_lookup_state.set(NewLoadLocationLookupState {
                status: "empty",
                target,
                query,
                locations: Vec::new(),
            });
            return;
        }
        location_lookup_state.set(NewLoadLocationLookupState {
            status: "loading",
            target: target.clone(),
            query: query.clone(),
            locations: Vec::new(),
        });
        spawn_local(async move {
            let response = Request::get(&plan.route).send().await;
            match response {
                Ok(response) if response.ok() => {
                    let body = response.json::<NewLoadLocationLookupResponse>().await;
                    match body {
                        Ok(body) => {
                            let google = new_load_google_location_suggestions(&query).await;
                            let locations =
                                new_load_merge_location_suggestions(body.locations, google);
                            if locations.is_empty() {
                                let _ = location_lookup_state.try_set(NewLoadLocationLookupState {
                                    status: "none",
                                    target,
                                    query,
                                    locations: Vec::new(),
                                });
                            } else {
                                let _ = location_lookup_state.try_set(NewLoadLocationLookupState {
                                    status: "ready",
                                    target,
                                    query,
                                    locations,
                                });
                            }
                        }
                        Err(_) => {
                            let google = new_load_google_location_suggestions(&query).await;
                            if google.is_empty() {
                                let _ = location_lookup_state.try_set(NewLoadLocationLookupState {
                                    status: "offline",
                                    target,
                                    query,
                                    locations: Vec::new(),
                                });
                            } else {
                                let _ = location_lookup_state.try_set(NewLoadLocationLookupState {
                                    status: "ready",
                                    target,
                                    query,
                                    locations: google,
                                });
                            }
                        }
                    }
                }
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    let _ = location_lookup_state.try_set(NewLoadLocationLookupState {
                        status: "unauthorized",
                        target,
                        query,
                        locations: Vec::new(),
                    });
                }
                _ => {
                    let google = new_load_google_location_suggestions(&query).await;
                    if google.is_empty() {
                        let _ = location_lookup_state.try_set(NewLoadLocationLookupState {
                            status: "offline",
                            target,
                            query,
                            locations: Vec::new(),
                        });
                    } else {
                        let _ = location_lookup_state.try_set(NewLoadLocationLookupState {
                            status: "ready",
                            target,
                            query,
                            locations: google,
                        });
                    }
                }
            }
        });
    });

    let run_carrier_lookup = move |query: String| {
        let plan = new_load_carrier_lookup_plan(&query);
        if plan.state == "empty" {
            carrier_lookup_state.set(NewLoadCarrierLookupState {
                status: "empty",
                query,
                carriers: Vec::new(),
            });
            return;
        }

        carrier_lookup_state.set(NewLoadCarrierLookupState {
            status: "loading",
            query: query.clone(),
            carriers: Vec::new(),
        });
        spawn_local(async move {
            let response = Request::get(&plan.route).send().await;
            match response {
                Ok(response) if response.ok() => {
                    let body = response.json::<NewLoadCarrierLookupResponse>().await;
                    match body {
                        Ok(body) if body.carriers.is_empty() => {
                            let _ = carrier_lookup_state.try_set(NewLoadCarrierLookupState {
                                status: "none",
                                query,
                                carriers: Vec::new(),
                            });
                        }
                        Ok(body) => {
                            let _ = carrier_lookup_state.try_set(NewLoadCarrierLookupState {
                                status: "ready",
                                query,
                                carriers: body.carriers,
                            });
                        }
                        Err(_) => {
                            let _ = carrier_lookup_state.try_set(NewLoadCarrierLookupState {
                                status: "offline",
                                query,
                                carriers: Vec::new(),
                            });
                        }
                    }
                }
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    let _ = carrier_lookup_state.try_set(NewLoadCarrierLookupState {
                        status: "unauthorized",
                        query,
                        carriers: Vec::new(),
                    });
                }
                _ => {
                    let _ = carrier_lookup_state.try_set(NewLoadCarrierLookupState {
                        status: "offline",
                        query,
                        carriers: Vec::new(),
                    });
                }
            }
        });
    };

    let field_count = move || {
        let draft = draft.get();
        let primary_count = [
            draft.intake_mode.as_str(),
            draft.source_record_id.as_str(),
            draft.source_record_label.as_str(),
            draft.load_number.as_str(),
            draft.customer.as_str(),
            draft.customer_contact.as_str(),
            draft.billing_contact.as_str(),
            draft.po_number.as_str(),
            draft.bol_number.as_str(),
            draft.pro_number.as_str(),
            draft.pickup_number.as_str(),
            draft.delivery_number.as_str(),
            draft.custom_references.as_str(),
            draft.origin.as_str(),
            draft.destination.as_str(),
            draft.pickup_window.as_str(),
            draft.delivery_window.as_str(),
            draft.facility_timezone.as_str(),
            draft.appointment_state.as_str(),
            draft.facility_notes.as_str(),
            draft.equipment_type.as_str(),
            draft.equipment_length_ft.as_str(),
            draft.weight_lbs.as_str(),
            draft.weight.as_str(),
            draft.temperature_set_point.as_str(),
            draft.temperature_min.as_str(),
            draft.temperature_max.as_str(),
            draft.temperature_unit.as_str(),
            draft.temperature_range.as_str(),
            draft.hazmat_un_number.as_str(),
            draft.hazmat_class.as_str(),
            draft.hazmat_packing_group.as_str(),
            draft.hazmat_quantity.as_str(),
            draft.hazmat_emergency_contact.as_str(),
            draft.special_handling.as_str(),
            draft.customer_rate.as_str(),
            draft.carrier_cost.as_str(),
            draft.fuel_surcharge.as_str(),
            draft.detention_expectation.as_str(),
            draft.layover_expectation.as_str(),
            draft.lumper_expectation.as_str(),
            draft.tolls_expectation.as_str(),
            draft.other_accessorial_expectation.as_str(),
            draft.accessorial_expectations.as_str(),
            draft.currency.as_str(),
            draft.carrier.as_str(),
            draft.driver_contact.as_str(),
            draft.carrier_contact.as_str(),
            draft.carrier_equipment.as_str(),
            draft.carrier_compliance_state.as_str(),
            draft.carrier_assignment_state.as_str(),
            draft.required_documents.as_str(),
            draft.internal_notes.as_str(),
        ]
        .into_iter()
        .filter(|value| !value.trim().is_empty())
        .count();

        primary_count
            + usize::from(draft.source_already_created)
            + draft
                .additional_stops
                .iter()
                .map(|stop| {
                    [
                        stop.stop_type.as_str(),
                        stop.location.as_str(),
                        stop.window_start.as_str(),
                        stop.window_end.as_str(),
                        stop.facility_timezone.as_str(),
                        stop.appointment_state.as_str(),
                        stop.facility_notes.as_str(),
                    ]
                    .into_iter()
                    .filter(|value| !value.trim().is_empty())
                    .count()
                })
                .sum::<usize>()
    };

    let navigate_for_submit = navigate.clone();
    let submit_new_load = move |_| {
        let mut current = draft.get_untracked();
        let idempotency_key = new_load_ensure_idempotency_key(&mut current);
        if new_load_duplicate_submit_state(
            submitting.get_untracked(),
            in_flight_idempotency_key.get_untracked().as_deref(),
            &idempotency_key,
        ) == "in_flight"
        {
            return;
        }
        let _ = draft.try_set(current.clone());
        let permissions = user_permissions.get_untracked();
        let document_config = document_requirement_config.get_untracked();
        let plan = match new_load_create_submission_plan_with_documents(
            &current,
            &permissions,
            idempotency_key.clone(),
            document_config.as_ref(),
        ) {
            Ok(plan) => plan,
            Err(error) => {
                focus_new_load_first_invalid(&current, &permissions);
                submit_state.set(NewLoadSubmitState {
                    status: "blocked",
                    message: error.to_string(),
                    route_target: None,
                });
                return;
            }
        };

        emit_new_load_client_observability_event(&new_load_client_observability_event(
            "new_load.create_attempt",
            &new_load_correlation_id.get_untracked(),
            &plan.route,
            &current,
            &permissions,
            "attempt",
            true,
        ));
        submitting.set(true);
        in_flight_idempotency_key.set(Some(idempotency_key));
        submit_state.set(NewLoadSubmitState {
            status: "submitting",
            message: "Creating".to_string(),
            route_target: None,
        });
        let navigate = navigate_for_submit.clone();
        spawn_local(async move {
            let request = Request::post(&plan.route)
                .header(plan.csrf_header.0, plan.csrf_header.1)
                .header(plan.idempotency_header.0, &plan.idempotency_header.1)
                .json(&plan.body);
            let response = match request {
                Ok(request) => request.send().await,
                Err(_) => {
                    emit_new_load_client_observability_event(&new_load_client_observability_event(
                        "new_load.create_failure",
                        &new_load_correlation_id.get_untracked(),
                        &plan.route,
                        &draft.get_untracked(),
                        &permissions,
                        "request_prepare_failed",
                        true,
                    ));
                    let _ = in_flight_idempotency_key.try_set(None);
                    let _ = submitting.try_set(false);
                    let _ = submit_state.try_set(NewLoadSubmitState {
                        status: "error",
                        message: "request_prepare_failed".to_string(),
                        route_target: None,
                    });
                    return;
                }
            };

            match response {
                Ok(response) if response.ok() => {
                    let body = response.json::<serde_json::Value>().await.ok();
                    if let Some(success_plan) = body.as_ref().and_then(|body| {
                        new_load_create_success_plan(
                            &draft_key.get_untracked(),
                            &draft.get_untracked(),
                            body,
                        )
                    }) {
                        remove_new_load_draft(&success_plan.remove_storage_key);
                        let _ = draft.try_set(success_plan.next_draft);
                        let _ = in_flight_idempotency_key.try_set(None);
                        let _ = submitting.try_set(false);
                        let route_target = success_plan.route_target.clone();
                        emit_new_load_client_observability_event(
                            &new_load_client_observability_event(
                                "new_load.create_success",
                                &new_load_correlation_id.get_untracked(),
                                &plan.route,
                                &draft.get_untracked(),
                                &permissions,
                                "created",
                                true,
                            ),
                        );
                        let _ = submit_state.try_set(success_plan.submit_state);
                        navigate(&route_target, Default::default());
                    } else {
                        emit_new_load_client_observability_event(
                            &new_load_client_observability_event(
                                "new_load.create_failure",
                                &new_load_correlation_id.get_untracked(),
                                &plan.route,
                                &draft.get_untracked(),
                                &permissions,
                                "load_id_missing",
                                true,
                            ),
                        );
                        let _ = in_flight_idempotency_key.try_set(None);
                        let _ = submitting.try_set(false);
                        let _ = submit_state.try_set(NewLoadSubmitState {
                            status: "error",
                            message: "201 load_id_missing".to_string(),
                            route_target: None,
                        });
                    }
                }
                Ok(response) => {
                    let status = response.status();
                    let body = response.json::<serde_json::Value>().await.ok();
                    let plan =
                        new_load_create_failure_plan(&draft.get_untracked(), status, body.as_ref());
                    emit_new_load_client_observability_event(&new_load_client_observability_event(
                        "new_load.create_failure",
                        &new_load_correlation_id.get_untracked(),
                        NEW_LOAD_CREATE_ROUTE,
                        &draft.get_untracked(),
                        &permissions,
                        plan.submit_state.message.as_str(),
                        true,
                    ));
                    let _ = in_flight_idempotency_key.try_set(None);
                    let _ = submitting.try_set(false);
                    let _ = draft.try_set(plan.next_draft);
                    let _ = submit_state.try_set(plan.submit_state);
                }
                Err(_) => {
                    let plan = new_load_transport_failure_plan(&draft.get_untracked());
                    emit_new_load_client_observability_event(&new_load_client_observability_event(
                        "new_load.create_failure",
                        &new_load_correlation_id.get_untracked(),
                        NEW_LOAD_CREATE_ROUTE,
                        &draft.get_untracked(),
                        &permissions,
                        "request_failed",
                        true,
                    ));
                    let _ = in_flight_idempotency_key.try_set(None);
                    let _ = submitting.try_set(false);
                    let _ = draft.try_set(plan.next_draft);
                    let _ = submit_state.try_set(plan.submit_state);
                }
            }
        });
    };

    let validate_new_load = move |_| {
        let current = draft.get_untracked();
        let permissions = user_permissions.get_untracked();
        let document_config = document_requirement_config.get_untracked();
        let plan =
            match new_load_validation_only_plan(&current, &permissions, document_config.as_ref()) {
                Ok(plan) => plan,
                Err(error) => {
                    submit_state.set(NewLoadSubmitState {
                        status: "blocked",
                        message: error.to_string(),
                        route_target: None,
                    });
                    return;
                }
            };

        emit_new_load_client_observability_event(&new_load_client_observability_event(
            "new_load.validation",
            &new_load_correlation_id.get_untracked(),
            &plan.route,
            &current,
            &permissions,
            "attempt",
            false,
        ));
        submitting.set(true);
        submit_state.set(NewLoadSubmitState {
            status: "validating",
            message: "Validating".to_string(),
            route_target: None,
        });
        spawn_local(async move {
            let request = Request::post(&plan.route)
                .header(plan.csrf_header.0, plan.csrf_header.1)
                .json(&plan.body);
            let response = match request {
                Ok(request) => request.send().await,
                Err(_) => {
                    let _ = submitting.try_set(false);
                    let _ = submit_state.try_set(NewLoadSubmitState {
                        status: "error",
                        message: "request_prepare_failed".to_string(),
                        route_target: None,
                    });
                    return;
                }
            };

            match response {
                Ok(response) => {
                    let status = response.status();
                    let body = response.json::<serde_json::Value>().await.ok();
                    let outcome = new_load_validation_only_outcome(
                        &draft.get_untracked(),
                        status,
                        body.as_ref(),
                    );
                    let _ = submitting.try_set(false);
                    let _ = draft.try_set(outcome.next_draft);
                    let _ = submit_state.try_set(outcome.submit_state);
                }
                Err(_) => {
                    let outcome =
                        new_load_validation_transport_failure_outcome(&draft.get_untracked());
                    let _ = submitting.try_set(false);
                    let _ = draft.try_set(outcome.next_draft);
                    let _ = submit_state.try_set(outcome.submit_state);
                }
            }
        });
    };

    let navigate_for_template_create = navigate.clone();
    let create_from_template = move |_| {
        let current = draft.get_untracked();
        let permissions = user_permissions.get_untracked();
        let plan = match new_load_template_create_plan(&current, &permissions) {
            Ok(plan) => plan,
            Err(error) => {
                submit_state.set(NewLoadSubmitState {
                    status: "blocked",
                    message: error.to_string(),
                    route_target: None,
                });
                return;
            }
        };

        submitting.set(true);
        submit_state.set(NewLoadSubmitState {
            status: "submitting",
            message: "Creating from template".to_string(),
            route_target: None,
        });
        let navigate = navigate_for_template_create.clone();
        spawn_local(async move {
            let request = Request::post(&plan.route)
                .header(plan.csrf_header.0, plan.csrf_header.1)
                .json(&plan.body);
            let response = match request {
                Ok(request) => request.send().await,
                Err(_) => {
                    let _ = submitting.try_set(false);
                    let _ = submit_state.try_set(NewLoadSubmitState {
                        status: "error",
                        message: "request_prepare_failed".to_string(),
                        route_target: None,
                    });
                    return;
                }
            };

            match response {
                Ok(response) if response.ok() => {
                    let body = response.json::<serde_json::Value>().await.ok();
                    if let Some(success_plan) = body.as_ref().and_then(|body| {
                        new_load_create_success_plan(
                            &draft_key.get_untracked(),
                            &draft.get_untracked(),
                            body,
                        )
                    }) {
                        remove_new_load_draft(&success_plan.remove_storage_key);
                        let _ = draft.try_set(success_plan.next_draft);
                        let _ = submitting.try_set(false);
                        let route_target = success_plan.route_target.clone();
                        let _ = submit_state.try_set(success_plan.submit_state);
                        navigate(&route_target, Default::default());
                    } else {
                        let _ = submitting.try_set(false);
                        let _ = submit_state.try_set(NewLoadSubmitState {
                            status: "error",
                            message: "201 load_id_missing".to_string(),
                            route_target: None,
                        });
                    }
                }
                Ok(response) => {
                    let status = response.status();
                    let body = response.json::<serde_json::Value>().await.ok();
                    let plan =
                        new_load_create_failure_plan(&draft.get_untracked(), status, body.as_ref());
                    let _ = submitting.try_set(false);
                    let _ = draft.try_set(plan.next_draft);
                    let _ = submit_state.try_set(plan.submit_state);
                }
                Err(_) => {
                    let plan = new_load_transport_failure_plan(&draft.get_untracked());
                    let _ = submitting.try_set(false);
                    let _ = draft.try_set(plan.next_draft);
                    let _ = submit_state.try_set(plan.submit_state);
                }
            }
        });
    };

    let navigate_for_tender_decision = navigate.clone();
    let run_tender_decision = Rc::new(move |action: &'static str| {
        let current = draft.get_untracked();
        let permissions = user_permissions.get_untracked();
        let plan = match new_load_tender_decision_plan(&current, &permissions, action) {
            Ok(plan) => plan,
            Err(error) => {
                submit_state.set(NewLoadSubmitState {
                    status: "blocked",
                    message: error.to_string(),
                    route_target: None,
                });
                return;
            }
        };

        submitting.set(true);
        submit_state.set(NewLoadSubmitState {
            status: "submitting",
            message: if plan.creates_backend_row {
                "Accepting tender".to_string()
            } else {
                "Rejecting tender".to_string()
            },
            route_target: None,
        });
        let navigate = navigate_for_tender_decision.clone();
        spawn_local(async move {
            let request = Request::post(&plan.route)
                .header(plan.csrf_header.0, plan.csrf_header.1)
                .json(&plan.body);
            let response = match request {
                Ok(request) => request.send().await,
                Err(_) => {
                    let _ = submitting.try_set(false);
                    let _ = submit_state.try_set(NewLoadSubmitState {
                        status: "error",
                        message: "request_prepare_failed".to_string(),
                        route_target: None,
                    });
                    return;
                }
            };

            match response {
                Ok(response) if response.ok() && plan.creates_backend_row => {
                    let body = response.json::<serde_json::Value>().await.ok();
                    if let Some(success_plan) = body.as_ref().and_then(|body| {
                        new_load_create_success_plan(
                            &draft_key.get_untracked(),
                            &draft.get_untracked(),
                            body,
                        )
                    }) {
                        remove_new_load_draft(&success_plan.remove_storage_key);
                        let _ = draft.try_set(success_plan.next_draft);
                        let _ = submitting.try_set(false);
                        let route_target = success_plan.route_target.clone();
                        let _ = submit_state.try_set(success_plan.submit_state);
                        navigate(&route_target, Default::default());
                    } else {
                        let _ = submitting.try_set(false);
                        let _ = submit_state.try_set(NewLoadSubmitState {
                            status: "error",
                            message: "201 load_id_missing".to_string(),
                            route_target: None,
                        });
                    }
                }
                Ok(response) if response.ok() => {
                    let _ = submitting.try_set(false);
                    let _ = submit_state.try_set(NewLoadSubmitState {
                        status: "rejected",
                        message: "Tender rejected".to_string(),
                        route_target: None,
                    });
                    let _ = draft.try_update(|next| {
                        next.source_already_created = true;
                    });
                }
                Ok(response) => {
                    let status = response.status();
                    let body = response.json::<serde_json::Value>().await.ok();
                    let plan =
                        new_load_create_failure_plan(&draft.get_untracked(), status, body.as_ref());
                    let _ = submitting.try_set(false);
                    let _ = draft.try_set(plan.next_draft);
                    let _ = submit_state.try_set(plan.submit_state);
                }
                Err(_) => {
                    let plan = new_load_transport_failure_plan(&draft.get_untracked());
                    let _ = submitting.try_set(false);
                    let _ = draft.try_set(plan.next_draft);
                    let _ = submit_state.try_set(plan.submit_state);
                }
            }
        });
    });
    let accept_tender = {
        let run_tender_decision = run_tender_decision.clone();
        move |_| run_tender_decision("accept")
    };
    let reject_tender = move |_| run_tender_decision("reject");

    let discard_new_load_draft = move |_: ev::MouseEvent| {
        let plan = new_load_discard_plan(&draft_key.get_untracked(), &draft.get_untracked());
        emit_new_load_client_observability_event(&new_load_client_observability_event(
            "new_load.discard",
            &new_load_correlation_id.get_untracked(),
            NEW_LOAD_BROWSER_ROUTE,
            &draft.get_untracked(),
            &user_permissions.get_untracked(),
            "discarded",
            false,
        ));
        remove_new_load_draft(&plan.remove_storage_key);
        in_flight_idempotency_key.set(None);
        draft.set(plan.next_draft);
        submit_state.set(plan.submit_state);
        save_state.set("Discarded".to_string());
    };

    let leave_new_load_workspace: Rc<dyn Fn(ev::MouseEvent)> = Rc::new(move |_: ev::MouseEvent| {
        let current = draft.get_untracked();
        let current_submit_state = submit_state.get_untracked();
        let target = "/loads";
        if new_load_should_confirm_navigation(&current, Some(&current_submit_state), target)
            && !confirm_new_load_discard_for_navigation()
        {
            return;
        }
        let (cleared, route_target) = new_load_navigation_discard_result(&current, target);
        emit_new_load_client_observability_event(&new_load_client_observability_event(
            "new_load.discard",
            &new_load_correlation_id.get_untracked(),
            NEW_LOAD_BROWSER_ROUTE,
            &current,
            &user_permissions.get_untracked(),
            "discarded",
            false,
        ));
        remove_new_load_draft(&draft_key.get_untracked());
        in_flight_idempotency_key.set(None);
        draft.set(cleared);
        submit_state.set(NewLoadSubmitState {
            status: "discarded",
            message: "Discarded".to_string(),
            route_target: None,
        });
        save_state.set("Discarded".to_string());
        navigate(&route_target, Default::default());
    });

    let run_origin_location_lookup = run_location_lookup.clone();
    let run_destination_location_lookup = run_location_lookup.clone();
    let leave_new_load_workspace_for_gate = leave_new_load_workspace.clone();
    let leave_new_load_workspace_for_actions = leave_new_load_workspace.clone();

    view! {
        <section class=NEW_LOAD_WORKSPACE_CLASSES.join(" ") aria-label="New Load">
            {move || {
                let policy = new_load_permission_policy(&user_permissions.get());
                if !session_ready.get() {
                    view! {
                        <div class="new-load-panel new-load-denied" role="status">
                            <h1>"New Load"</h1>
                            <p>"Loading"</p>
                        </div>
                    }.into_view()
                } else if !policy.can_open_workspace {
                    let leave_workspace = leave_new_load_workspace_for_gate.clone();
                    view! {
                        <div class="new-load-panel new-load-denied" role="alert">
                            <h1>"New Load"</h1>
                            <p>"Not permitted"</p>
                            <button type="button" on:click=move |event| leave_workspace(event)>"Loads"</button>
                        </div>
                    }.into_view()
                } else {
                    ().into_view()
                }
            }}
            <header
                class="new-load-header"
                hidden=move || !session_ready.get() || !new_load_permission_policy(&user_permissions.get()).can_open_workspace
            >
                <div>
                    <p>"LOADS"</p>
                    <h1>"New Load"</h1>
                </div>
                <nav aria-label="New Load sections">
                    {new_load_workspace_sections().into_iter().map(|section| {
                        view! { <a href=format!("#new-load-{}", section.id)>{section.label}</a> }
                    }).collect_view()}
                </nav>
            </header>

            <form
                class="new-load-grid"
                aria-label="New Load workspace"
                hidden=move || !session_ready.get() || !new_load_permission_policy(&user_permissions.get()).can_open_workspace
            >
                <div class="new-load-form-stack">
                    <details id="new-load-intake" class=move || new_load_panel_classes(&draft.get(), &user_permissions.get(), "intake") open=true>
                        <summary class="new-load-panel-summary">
                            <h2>"Intake"</h2>
                            <span>{move || new_load_section_summary_state(&draft.get(), &user_permissions.get(), "intake")}</span>
                        </summary>
                        <div class="new-load-field-grid">
                            <label>"Mode"<select prop:value=move || draft.get().intake_mode on:change=move |event| draft.update(|next| next.intake_mode = event_target_value(&event))>
                                <option value="blank">"Manual entry"</option>
                                <option value="customer_tender">"Customer tender"</option>
                                <option value="edi_tender">"EDI tender"</option>
                                <option value="template">"Template"</option>
                                <option value="recurring_template">"Recurring template"</option>
                            </select></label>
                            <label>"Template"<select
                                prop:value=move || draft.get().source_record_id
                                disabled=move || submitting.get() || !new_load_permission_policy(&user_permissions.get()).can_create_load || template_state.get() != "ready"
                                on:change=move |event| {
                                    let template_id = event_target_value(&event);
                                    if template_id.trim().is_empty() {
                                        return;
                                    }
                                    if let Some(template) = template_records.get_untracked().into_iter().find(|template| template.id.as_deref() == Some(template_id.as_str())) {
                                        draft.update(|next| {
                                            let _ = new_load_apply_template_selection(next, &template);
                                        });
                                    }
                                }
                            >
                                <option value="">{move || new_load_source_choice_placeholder("template", &template_state.get())}</option>
                                {move || template_records.get().into_iter().map(|template| {
                                    let id = template.id.clone().unwrap_or_default();
                                    let name = template.name.clone().unwrap_or_else(|| id.clone());
                                    view! { <option value=id>{name}</option> }
                                }).collect_view()}
                            </select>
                                <span class="new-load-field-hint">{move || new_load_source_choice_status_label("template", &template_state.get(), template_records.get().len())}</span>
                            </label>
                            <label>"Tender"<select
                                prop:value=move || draft.get().source_record_id
                                disabled=move || submitting.get() || !new_load_permission_policy(&user_permissions.get()).can_create_load || tender_state.get() != "ready"
                                on:change=move |event| {
                                    let tender_id = event_target_value(&event);
                                    if tender_id.trim().is_empty() {
                                        return;
                                    }
                                    if let Some(tender) = tender_records.get_untracked().into_iter().find(|tender| tender.id.as_deref() == Some(tender_id.as_str())) {
                                        draft.update(|next| {
                                            let _ = new_load_apply_tender_selection(next, &tender);
                                        });
                                    }
                                }
                            >
                                <option value="">{move || new_load_source_choice_placeholder("tender", &tender_state.get())}</option>
                                {move || tender_records.get().into_iter().map(|tender| {
                                    let id = tender.id.clone().unwrap_or_default();
                                    let customer = tender.customer.clone().unwrap_or_else(|| id.clone());
                                    let lane = match (tender.origin.clone(), tender.destination.clone()) {
                                        (Some(origin), Some(destination)) if !origin.trim().is_empty() && !destination.trim().is_empty() => format!("{customer} | {origin} -> {destination}"),
                                        _ => customer,
                                    };
                                    view! { <option value=id>{lane}</option> }
                                }).collect_view()}
                            </select>
                                <span class="new-load-field-hint">{move || new_load_source_choice_status_label("tender", &tender_state.get(), tender_records.get().len())}</span>
                            </label>
                            <label>"Source id"<input id="new-load-field-source-record-id" type="text" autocomplete="off" aria-invalid=move || new_load_field_aria_invalid(&draft.get(), &user_permissions.get(), "source_record_id") aria-describedby=move || new_load_field_describedby(&draft.get(), &user_permissions.get(), "source_record_id").unwrap_or_default() prop:value=move || draft.get().source_record_id on:input=move |event| draft.update(|next| next.source_record_id = event_target_value(&event))/>
                                <span id="new-load-error-source-record-id" class="new-load-field-error">{move || new_load_field_error_code(&draft.get(), &user_permissions.get(), "source_record_id").unwrap_or("")}</span>
                            </label>
                            <label>"Source label"<input type="text" autocomplete="off" prop:value=move || draft.get().source_record_label on:input=move |event| draft.update(|next| next.source_record_label = event_target_value(&event))/></label>
                            <label>"Source used"<input type="checkbox" prop:checked=move || draft.get().source_already_created on:change=move |event| draft.update(|next| next.source_already_created = event_target_checked(&event))/></label>
                        </div>
                    </details>

                    <details id="new-load-identity" class=move || new_load_panel_classes(&draft.get(), &user_permissions.get(), "identity") open=true>
                        <summary class="new-load-panel-summary">
                            <h2>"Identity"</h2>
                            <span>{move || new_load_section_summary_state(&draft.get(), &user_permissions.get(), "identity")}</span>
                        </summary>
                        <div class="new-load-field-grid">
                            <label>"Load number"<input id="new-load-field-load-number" type="text" autocomplete="off" aria-invalid=move || new_load_field_aria_invalid(&draft.get(), &user_permissions.get(), "load_number") aria-describedby=move || new_load_field_describedby(&draft.get(), &user_permissions.get(), "load_number").unwrap_or_default() prop:value=move || draft.get().load_number on:input=move |event| draft.update(|next| next.load_number = event_target_value(&event))/>
                                <span id="new-load-error-load-number" class="new-load-field-error">{move || new_load_field_error_code(&draft.get(), &user_permissions.get(), "load_number").unwrap_or("")}</span>
                            </label>
                            <label>"PO"<input type="text" autocomplete="off" prop:value=move || draft.get().po_number on:input=move |event| draft.update(|next| next.po_number = event_target_value(&event))/></label>
                            <label>"BOL"<input type="text" autocomplete="off" prop:value=move || draft.get().bol_number on:input=move |event| draft.update(|next| next.bol_number = event_target_value(&event))/></label>
                            <label>"PRO"<input type="text" autocomplete="off" prop:value=move || draft.get().pro_number on:input=move |event| draft.update(|next| next.pro_number = event_target_value(&event))/></label>
                            <label>"Pickup number"<input type="text" autocomplete="off" prop:value=move || draft.get().pickup_number on:input=move |event| draft.update(|next| next.pickup_number = event_target_value(&event))/></label>
                            <label>"Delivery number"<input type="text" autocomplete="off" prop:value=move || draft.get().delivery_number on:input=move |event| draft.update(|next| next.delivery_number = event_target_value(&event))/></label>
                        </div>
                        <div class="new-load-mini-table new-load-reference-table" role="table" aria-label=new_load_reference_control_label("summary")>
                            <div role="row"><span role="columnheader">"Ref"</span><span role="columnheader">"Value"</span></div>
                            {move || new_load_identity_reference_payload(&draft.get()).into_iter().map(|(label, value)| view! {
                                <div role="row"><span role="cell">{label}</span><span role="cell">{value}</span></div>
                            }).collect_view()}
                        </div>
                        <label>"Custom references"<textarea id="new-load-field-references" aria-label=new_load_reference_control_label("edit_custom") aria-invalid=move || new_load_field_aria_invalid(&draft.get(), &user_permissions.get(), "references") aria-describedby=move || new_load_field_describedby(&draft.get(), &user_permissions.get(), "references").unwrap_or_default() prop:value=move || draft.get().custom_references on:input=move |event| draft.update(|next| next.custom_references = event_target_value(&event))></textarea>
                            <span id="new-load-error-references" class="new-load-field-error">{move || new_load_field_error_code(&draft.get(), &user_permissions.get(), "references").unwrap_or("")}</span>
                        </label>
                    </details>

                    <details id="new-load-customer" class=move || new_load_panel_classes(&draft.get(), &user_permissions.get(), "customer") open=true>
                        <summary class="new-load-panel-summary">
                            <h2>"Customer"</h2>
                            <span>{move || new_load_section_summary_state(&draft.get(), &user_permissions.get(), "customer")}</span>
                        </summary>
                        <div class="new-load-field-grid">
                            <label>"Customer"<input id="new-load-field-customer" type="text" autocomplete="off" aria-invalid=move || new_load_field_aria_invalid(&draft.get(), &user_permissions.get(), "customer") aria-describedby=move || new_load_field_describedby(&draft.get(), &user_permissions.get(), "customer").unwrap_or_default() prop:value=move || draft.get().customer on:input=move |event| {
                                let value = event_target_value(&event);
                                draft.update(|next| {
                                    next.customer = value.clone();
                                    next.customer_id.clear();
                                });
                                run_customer_lookup(value);
                            }/>
                                <span id="new-load-error-customer" class="new-load-field-error">{move || new_load_field_error_code(&draft.get(), &user_permissions.get(), "customer").unwrap_or("")}</span>
                            </label>
                            <input type="hidden" name="customer_id" prop:value=move || draft.get().customer_id/>
                            <div class="new-load-lookup-results" aria-live="polite">
                                {move || {
                                    let state = customer_lookup_state.get();
                                    match state.status {
                                        "loading" => view! { <span>"Loading"</span> }.into_view(),
                                        "none" => view! { <span>"No customers"</span> }.into_view(),
                                        "unauthorized" => view! { <span>"Not permitted"</span> }.into_view(),
                                        "offline" => view! { <span>"Unavailable"</span> }.into_view(),
                                        "ready" => state.customers.into_iter().map(|customer| {
                                            let label = customer.name.clone();
                                            let select_customer = customer.clone();
                                            view! {
                                                <button type="button" on:click=move |_| {
                                                    draft.update(|next| new_load_apply_customer_selection(next, &select_customer));
                                                    customer_lookup_state.set(NewLoadCustomerLookupState::default());
                                                }>{label}</button>
                                            }
                                        }).collect_view().into_view(),
                                        _ => view! { <span></span> }.into_view(),
                                    }
                                }}
                            </div>
                            <label>"Customer contact"<input id="new-load-field-customer-contact" type="text" autocomplete="off" aria-invalid=move || new_load_field_aria_invalid(&draft.get(), &user_permissions.get(), "customer_contact") aria-describedby=move || new_load_field_describedby(&draft.get(), &user_permissions.get(), "customer_contact").unwrap_or_default() prop:value=move || draft.get().customer_contact on:input=move |event| draft.update(|next| next.customer_contact = event_target_value(&event))/>
                                <span id="new-load-error-customer-contact" class="new-load-field-error">{move || new_load_field_error_code(&draft.get(), &user_permissions.get(), "customer_contact").unwrap_or("")}</span>
                            </label>
                            <label>"Billing contact"<input type="text" autocomplete="off" prop:value=move || draft.get().billing_contact on:input=move |event| draft.update(|next| next.billing_contact = event_target_value(&event))/></label>
                        </div>
                    </details>

                    <details id="new-load-lane" class=move || new_load_panel_classes(&draft.get(), &user_permissions.get(), "lane") open=true>
                        <summary class="new-load-panel-summary">
                            <h2>"Lane"</h2>
                            <span>{move || new_load_section_summary_state(&draft.get(), &user_permissions.get(), "lane")}</span>
                        </summary>
                        <div class="new-load-field-grid">
                            <label>"Origin"<input id="new-load-field-origin" type="text" autocomplete="off" aria-invalid=move || new_load_field_aria_invalid(&draft.get(), &user_permissions.get(), "origin") aria-describedby=move || new_load_field_describedby(&draft.get(), &user_permissions.get(), "origin").unwrap_or_default() prop:value=move || draft.get().origin on:input=move |event| {
                                let value = event_target_value(&event);
                                draft.update(|next| {
                                    next.origin = value.clone();
                                    next.origin_location_id.clear();
                                });
                                run_origin_location_lookup("origin".to_string(), value);
                            }/>
                                <span id="new-load-error-origin" class="new-load-field-error">{move || new_load_field_error_code(&draft.get(), &user_permissions.get(), "origin").unwrap_or("")}</span>
                            </label>
                            <input type="hidden" name="origin_location_id" prop:value=move || draft.get().origin_location_id/>
                            <div class="new-load-lookup-results" aria-live="polite">
                                {move || {
                                    let state = location_lookup_state.get();
                                    if state.target != "origin" {
                                        return view! { <span></span> }.into_view();
                                    }
                                    match state.status {
                                        "loading" => view! { <span>"Loading"</span> }.into_view(),
                                        "none" => view! { <span>"No locations"</span> }.into_view(),
                                        "unauthorized" => view! { <span>"Not permitted"</span> }.into_view(),
                                        "offline" => view! { <span>"Unavailable"</span> }.into_view(),
                                        "ready" => state.locations.into_iter().map(|location| {
                                            let label = new_load_location_label(&location);
                                            let select_location = location.clone();
                                            view! {
                                                <button type="button" on:click=move |_| {
                                                    draft.update(|next| new_load_apply_location_selection(next, "origin", &select_location));
                                                    location_lookup_state.set(NewLoadLocationLookupState::default());
                                                }>{label}</button>
                                            }
                                        }).collect_view().into_view(),
                                        _ => view! { <span></span> }.into_view(),
                                    }
                                }}
                            </div>
                            <label>"Destination"<input id="new-load-field-destination" type="text" autocomplete="off" aria-invalid=move || new_load_field_aria_invalid(&draft.get(), &user_permissions.get(), "destination") aria-describedby=move || new_load_field_describedby(&draft.get(), &user_permissions.get(), "destination").unwrap_or_default() prop:value=move || draft.get().destination on:input=move |event| {
                                let value = event_target_value(&event);
                                draft.update(|next| {
                                    next.destination = value.clone();
                                    next.destination_location_id.clear();
                                });
                                run_destination_location_lookup("destination".to_string(), value);
                            }/>
                                <span id="new-load-error-destination" class="new-load-field-error">{move || new_load_field_error_code(&draft.get(), &user_permissions.get(), "destination").unwrap_or("")}</span>
                            </label>
                            <input type="hidden" name="destination_location_id" prop:value=move || draft.get().destination_location_id/>
                            <div class="new-load-lookup-results" aria-live="polite">
                                {move || {
                                    let state = location_lookup_state.get();
                                    if state.target != "destination" {
                                        return view! { <span></span> }.into_view();
                                    }
                                    match state.status {
                                        "loading" => view! { <span>"Loading"</span> }.into_view(),
                                        "none" => view! { <span>"No locations"</span> }.into_view(),
                                        "unauthorized" => view! { <span>"Not permitted"</span> }.into_view(),
                                        "offline" => view! { <span>"Unavailable"</span> }.into_view(),
                                        "ready" => state.locations.into_iter().map(|location| {
                                            let label = new_load_location_label(&location);
                                            let select_location = location.clone();
                                            view! {
                                                <button type="button" on:click=move |_| {
                                                    draft.update(|next| new_load_apply_location_selection(next, "destination", &select_location));
                                                    location_lookup_state.set(NewLoadLocationLookupState::default());
                                                }>{label}</button>
                                            }
                                        }).collect_view().into_view(),
                                        _ => view! { <span></span> }.into_view(),
                                    }
                                }}
                            </div>
                            <label>"Pickup window"<input id="new-load-field-pickup-window" type="datetime-local" aria-invalid=move || new_load_field_aria_invalid(&draft.get(), &user_permissions.get(), "pickup_window") aria-describedby=move || new_load_field_describedby(&draft.get(), &user_permissions.get(), "pickup_window").unwrap_or_default() prop:value=move || draft.get().pickup_window on:input=move |event| draft.update(|next| next.pickup_window = event_target_value(&event))/>
                                <span id="new-load-error-pickup-window" class="new-load-field-error">{move || new_load_field_error_code(&draft.get(), &user_permissions.get(), "pickup_window").unwrap_or("")}</span>
                            </label>
                            <label>"Delivery window"<input id="new-load-field-delivery-window" type="datetime-local" aria-invalid=move || new_load_field_aria_invalid(&draft.get(), &user_permissions.get(), "delivery_window") aria-describedby=move || new_load_field_describedby(&draft.get(), &user_permissions.get(), "delivery_window").unwrap_or_default() prop:value=move || draft.get().delivery_window on:input=move |event| draft.update(|next| next.delivery_window = event_target_value(&event))/>
                                <span id="new-load-error-delivery-window" class="new-load-field-error">{move || new_load_field_error_code(&draft.get(), &user_permissions.get(), "delivery_window").unwrap_or("")}</span>
                            </label>
                            <label>"Facility timezone"<input type="text" autocomplete="off" prop:value=move || draft.get().facility_timezone on:input=move |event| draft.update(|next| next.facility_timezone = event_target_value(&event))/></label>
                            <label>"Appointment state"<select prop:value=move || draft.get().appointment_state on:change=move |event| draft.update(|next| next.appointment_state = event_target_value(&event))>
                                <option value=""></option>
                                <option value="requested">"Requested"</option>
                                <option value="confirmed">"Confirmed"</option>
                            </select></label>
                        </div>
                        <label>"Facility notes"<textarea prop:value=move || draft.get().facility_notes on:input=move |event| draft.update(|next| next.facility_notes = event_target_value(&event))></textarea></label>
                    </details>

                    <details id="new-load-stops" class=move || new_load_panel_classes(&draft.get(), &user_permissions.get(), "stops") open=true>
                        <summary class="new-load-panel-summary">
                            <h2>"Stops"</h2>
                            <span>{move || new_load_section_summary_state(&draft.get(), &user_permissions.get(), "stops")}</span>
                        </summary>
                        <div class="new-load-mini-table" role="table" aria-label="Primary stops">
                            <div role="row"><span role="columnheader">"Stop"</span><span role="columnheader">"Location"</span><span role="columnheader">"Window"</span></div>
                            <div role="row"><span role="cell">"Pickup"</span><span role="cell">{move || draft.get().origin}</span><span role="cell">{move || draft.get().pickup_window}</span></div>
                            <div role="row"><span role="cell">"Delivery"</span><span role="cell">{move || draft.get().destination}</span><span role="cell">{move || draft.get().delivery_window}</span></div>
                        </div>
                        <div class="new-load-stop-actions">
                            <button type="button" aria-label=new_load_stop_action_label("add", "") on:click=move |_| {
                                draft.update(|next| {
                                    new_load_add_stop(&mut next.additional_stops);
                                });
                            }>"Add stop"</button>
                        </div>
                        <div id="new-load-field-additional-stops" class="new-load-stop-list" aria-label="Additional stops" aria-invalid=move || new_load_field_aria_invalid(&draft.get(), &user_permissions.get(), "additional_stops") aria-describedby=move || new_load_field_describedby(&draft.get(), &user_permissions.get(), "additional_stops").unwrap_or_default() tabindex="-1">
                            {move || draft.get().additional_stops.into_iter().map(|stop| {
                                let stop_id_for_type = stop.id.clone();
                                let stop_id_for_location = stop.id.clone();
                                let stop_id_for_lookup = stop.id.clone();
                                let stop_target_for_results = format!("stop:{}", stop.id);
                                let run_stop_location_lookup = run_location_lookup.clone();
                                let stop_id_for_start = stop.id.clone();
                                let stop_id_for_end = stop.id.clone();
                                let stop_id_for_timezone = stop.id.clone();
                                let stop_id_for_state = stop.id.clone();
                                let stop_id_for_notes = stop.id.clone();
                                let stop_id_for_remove = stop.id.clone();
                                let stop_id_for_up = stop.id.clone();
                                let stop_id_for_down = stop.id.clone();

                                view! {
                                    <section class="new-load-stop-row" aria-label=format!("Additional stop {}", stop.id)>
                                        <div class="new-load-stop-row-header">
                                            <span>{stop.id.clone()}</span>
                                            <div class="new-load-stop-row-controls">
                                                <button type="button" aria-label=new_load_stop_action_label("up", &stop_id_for_up) on:click=move |_| {
                                                    draft.update(|next| {
                                                        new_load_move_stop(&mut next.additional_stops, &stop_id_for_up, -1);
                                                    });
                                                }>"Up"</button>
                                                <button type="button" aria-label=new_load_stop_action_label("down", &stop_id_for_down) on:click=move |_| {
                                                    draft.update(|next| {
                                                        new_load_move_stop(&mut next.additional_stops, &stop_id_for_down, 1);
                                                    });
                                                }>"Down"</button>
                                                <button type="button" aria-label=new_load_stop_action_label("remove", &stop_id_for_remove) on:click=move |_| {
                                                    draft.update(|next| new_load_remove_stop(&mut next.additional_stops, &stop_id_for_remove));
                                                }>"Remove"</button>
                                            </div>
                                        </div>
                                        <div class="new-load-field-grid">
                                            <label>"Type"<select prop:value=stop.stop_type.clone() on:change=move |event| {
                                                let value = event_target_value(&event);
                                                draft.update(|next| {
                                                    if let Some(row) = next.additional_stops.iter_mut().find(|row| row.id == stop_id_for_type) {
                                                        row.stop_type = value;
                                                    }
                                                });
                                            }>
                                                <option value="stopoff">"Stop-off"</option>
                                                <option value="pickup">"Pickup"</option>
                                                <option value="delivery">"Delivery"</option>
                                            </select></label>
                                            <label>"Location"<input type="text" autocomplete="off" prop:value=stop.location.clone() on:input=move |event| {
                                                let value = event_target_value(&event);
                                                draft.update(|next| {
                                                    if let Some(row) = next.additional_stops.iter_mut().find(|row| row.id == stop_id_for_location) {
                                                        row.location = value.clone();
                                                        row.location_id.clear();
                                                    }
                                                });
                                                run_stop_location_lookup(format!("stop:{stop_id_for_lookup}"), value);
                                            }/></label>
                                            <input type="hidden" name=format!("{}_location_id", stop.id) prop:value=stop.location_id.clone()/>
                                            <div class="new-load-lookup-results" aria-live="polite">
                                                {move || {
                                                    let state = location_lookup_state.get();
                                                    if state.target != stop_target_for_results {
                                                        return view! { <span></span> }.into_view();
                                                    }
                                                    match state.status {
                                                        "loading" => view! { <span>"Loading"</span> }.into_view(),
                                                        "none" => view! { <span>"No locations"</span> }.into_view(),
                                                        "unauthorized" => view! { <span>"Not permitted"</span> }.into_view(),
                                                        "offline" => view! { <span>"Unavailable"</span> }.into_view(),
                                                        "ready" => state.locations.into_iter().map(|location| {
                                                            let label = new_load_location_label(&location);
                                                            let select_location = location.clone();
                                                            let target = stop_target_for_results.clone();
                                                            view! {
                                                                <button type="button" on:click=move |_| {
                                                                    draft.update(|next| new_load_apply_location_selection(next, &target, &select_location));
                                                                    location_lookup_state.set(NewLoadLocationLookupState::default());
                                                                }>{label}</button>
                                                            }
                                                        }).collect_view().into_view(),
                                                        _ => view! { <span></span> }.into_view(),
                                                    }
                                                }}
                                            </div>
                                            <label>"Window start"<input type="datetime-local" prop:value=stop.window_start.clone() on:input=move |event| {
                                                let value = event_target_value(&event);
                                                draft.update(|next| {
                                                    if let Some(row) = next.additional_stops.iter_mut().find(|row| row.id == stop_id_for_start) {
                                                        row.window_start = value;
                                                    }
                                                });
                                            }/></label>
                                            <label>"Window end"<input type="datetime-local" prop:value=stop.window_end.clone() on:input=move |event| {
                                                let value = event_target_value(&event);
                                                draft.update(|next| {
                                                    if let Some(row) = next.additional_stops.iter_mut().find(|row| row.id == stop_id_for_end) {
                                                        row.window_end = value;
                                                    }
                                                });
                                            }/></label>
                                            <label>"Timezone"<input type="text" autocomplete="off" prop:value=stop.facility_timezone.clone() on:input=move |event| {
                                                let value = event_target_value(&event);
                                                draft.update(|next| {
                                                    if let Some(row) = next.additional_stops.iter_mut().find(|row| row.id == stop_id_for_timezone) {
                                                        row.facility_timezone = value;
                                                    }
                                                });
                                            }/></label>
                                            <label>"Appointment"<select prop:value=stop.appointment_state.clone() on:change=move |event| {
                                                let value = event_target_value(&event);
                                                draft.update(|next| {
                                                    if let Some(row) = next.additional_stops.iter_mut().find(|row| row.id == stop_id_for_state) {
                                                        row.appointment_state = value;
                                                    }
                                                });
                                            }>
                                                <option value=""></option>
                                                <option value="requested">"Requested"</option>
                                                <option value="confirmed">"Confirmed"</option>
                                            </select></label>
                                        </div>
                                        <label>"Facility notes"<textarea prop:value=stop.facility_notes.clone() on:input=move |event| {
                                            let value = event_target_value(&event);
                                            draft.update(|next| {
                                                if let Some(row) = next.additional_stops.iter_mut().find(|row| row.id == stop_id_for_notes) {
                                                    row.facility_notes = value;
                                                }
                                            });
                                        }></textarea></label>
                                    </section>
                                }
                            }).collect_view()}
                        </div>
                        <span id="new-load-error-additional-stops" class="new-load-field-error">{move || new_load_field_error_code(&draft.get(), &user_permissions.get(), "additional_stops").unwrap_or("")}</span>
                    </details>

                    <details id="new-load-equipment" class=move || new_load_panel_classes(&draft.get(), &user_permissions.get(), "equipment") open=true>
                        <summary class="new-load-panel-summary">
                            <h2>"Equipment"</h2>
                            <span>{move || new_load_section_summary_state(&draft.get(), &user_permissions.get(), "equipment")}</span>
                        </summary>
                        <div class="new-load-field-grid">
                            <label>"Equipment"<input id="new-load-field-equipment-type" type="text" autocomplete="off" aria-invalid=move || new_load_field_aria_invalid(&draft.get(), &user_permissions.get(), "equipment_type") aria-describedby=move || new_load_field_describedby(&draft.get(), &user_permissions.get(), "equipment_type").unwrap_or_default() prop:value=move || draft.get().equipment_type on:input=move |event| draft.update(|next| next.equipment_type = event_target_value(&event))/>
                                <span id="new-load-error-equipment-type" class="new-load-field-error">{move || new_load_field_error_code(&draft.get(), &user_permissions.get(), "equipment_type").unwrap_or("")}</span>
                            </label>
                            <label>"Length ft"<input type="text" inputmode="numeric" autocomplete="off" prop:value=move || draft.get().equipment_length_ft on:input=move |event| draft.update(|next| next.equipment_length_ft = event_target_value(&event))/></label>
                            <label>"Weight lbs"<input type="text" inputmode="numeric" autocomplete="off" prop:value=move || draft.get().weight_lbs on:input=move |event| draft.update(|next| next.weight_lbs = event_target_value(&event))/></label>
                            <label>"Reefer"<input type="checkbox" prop:checked=move || draft.get().reefer_required on:change=move |event| draft.update(|next| next.reefer_required = event_target_checked(&event))/></label>
                            <label>"Temp set"<input type="text" inputmode="numeric" autocomplete="off" prop:value=move || draft.get().temperature_set_point on:input=move |event| draft.update(|next| next.temperature_set_point = event_target_value(&event))/></label>
                            <label>"Temp min"<input type="text" inputmode="numeric" autocomplete="off" prop:value=move || draft.get().temperature_min on:input=move |event| draft.update(|next| next.temperature_min = event_target_value(&event))/></label>
                            <label>"Temp max"<input type="text" inputmode="numeric" autocomplete="off" prop:value=move || draft.get().temperature_max on:input=move |event| draft.update(|next| next.temperature_max = event_target_value(&event))/></label>
                            <label>"Temp unit"<select prop:value=move || draft.get().temperature_unit on:change=move |event| draft.update(|next| next.temperature_unit = event_target_value(&event))>
                                <option value=""></option>
                                <option value="F">"F"</option>
                                <option value="C">"C"</option>
                            </select></label>
                            <label>"Team"<input type="checkbox" prop:checked=move || draft.get().team_required on:change=move |event| draft.update(|next| next.team_required = event_target_checked(&event))/></label>
                            <label>"Hazmat"<input type="checkbox" prop:checked=move || draft.get().hazmat_required on:change=move |event| draft.update(|next| next.hazmat_required = event_target_checked(&event))/></label>
                            <label>"UN number"<input type="text" autocomplete="off" prop:value=move || draft.get().hazmat_un_number on:input=move |event| draft.update(|next| next.hazmat_un_number = event_target_value(&event))/></label>
                            <label>"Hazmat class"<input type="text" autocomplete="off" prop:value=move || draft.get().hazmat_class on:input=move |event| draft.update(|next| next.hazmat_class = event_target_value(&event))/></label>
                            <label>"Packing group"<input type="text" autocomplete="off" prop:value=move || draft.get().hazmat_packing_group on:input=move |event| draft.update(|next| next.hazmat_packing_group = event_target_value(&event))/></label>
                            <label>"Quantity"<input type="text" autocomplete="off" prop:value=move || draft.get().hazmat_quantity on:input=move |event| draft.update(|next| next.hazmat_quantity = event_target_value(&event))/></label>
                            <label>"Emergency contact"<input type="text" autocomplete="off" prop:value=move || draft.get().hazmat_emergency_contact on:input=move |event| draft.update(|next| next.hazmat_emergency_contact = event_target_value(&event))/></label>
                        </div>
                        <label>"Special handling"<textarea prop:value=move || draft.get().special_handling on:input=move |event| draft.update(|next| next.special_handling = event_target_value(&event))></textarea></label>
                    </details>

                    <details id="new-load-financials" class=move || new_load_panel_classes(&draft.get(), &user_permissions.get(), "financials") open=true>
                        <summary class="new-load-panel-summary">
                            <h2>"Financials"</h2>
                            <span>{move || new_load_section_summary_state(&draft.get(), &user_permissions.get(), "financials")}</span>
                        </summary>
                        {move || if new_load_can_view_financials(&user_permissions.get()) {
                            view! {
                                <div class="new-load-field-grid">
                                    <label>"Customer rate"<input id="new-load-field-customer-rate" type="text" inputmode="decimal" autocomplete="off" aria-invalid=move || new_load_field_aria_invalid(&draft.get(), &user_permissions.get(), "customer_rate") aria-describedby=move || new_load_field_describedby(&draft.get(), &user_permissions.get(), "customer_rate").unwrap_or_default() prop:value=move || draft.get().customer_rate on:input=move |event| draft.update(|next| next.customer_rate = event_target_value(&event))/>
                                        <span id="new-load-error-customer-rate" class="new-load-field-error">{move || new_load_field_error_code(&draft.get(), &user_permissions.get(), "customer_rate").unwrap_or("")}</span>
                                    </label>
                                    <label>"Carrier cost"<input id="new-load-field-carrier-cost" type="text" inputmode="decimal" autocomplete="off" aria-invalid=move || new_load_field_aria_invalid(&draft.get(), &user_permissions.get(), "carrier_cost") aria-describedby=move || new_load_field_describedby(&draft.get(), &user_permissions.get(), "carrier_cost").unwrap_or_default() prop:value=move || draft.get().carrier_cost on:input=move |event| draft.update(|next| next.carrier_cost = event_target_value(&event))/>
                                        <span id="new-load-error-carrier-cost" class="new-load-field-error">{move || new_load_field_error_code(&draft.get(), &user_permissions.get(), "carrier_cost").unwrap_or("")}</span>
                                    </label>
                                    <label>"Fuel"<input id="new-load-field-fuel-surcharge" type="text" inputmode="decimal" autocomplete="off" aria-invalid=move || new_load_field_aria_invalid(&draft.get(), &user_permissions.get(), "fuel_surcharge") aria-describedby=move || new_load_field_describedby(&draft.get(), &user_permissions.get(), "fuel_surcharge").unwrap_or_default() prop:value=move || draft.get().fuel_surcharge on:input=move |event| draft.update(|next| next.fuel_surcharge = event_target_value(&event))/>
                                        <span id="new-load-error-fuel-surcharge" class="new-load-field-error">{move || new_load_field_error_code(&draft.get(), &user_permissions.get(), "fuel_surcharge").unwrap_or("")}</span>
                                    </label>
                                    <label>"Detention"<input id="new-load-field-detention-expectation" type="text" inputmode="decimal" autocomplete="off" aria-invalid=move || new_load_field_aria_invalid(&draft.get(), &user_permissions.get(), "detention_expectation") aria-describedby=move || new_load_field_describedby(&draft.get(), &user_permissions.get(), "detention_expectation").unwrap_or_default() prop:value=move || draft.get().detention_expectation on:input=move |event| draft.update(|next| next.detention_expectation = event_target_value(&event))/>
                                        <span id="new-load-error-detention-expectation" class="new-load-field-error">{move || new_load_field_error_code(&draft.get(), &user_permissions.get(), "detention_expectation").unwrap_or("")}</span>
                                    </label>
                                    <label>"Layover"<input id="new-load-field-layover-expectation" type="text" inputmode="decimal" autocomplete="off" aria-invalid=move || new_load_field_aria_invalid(&draft.get(), &user_permissions.get(), "layover_expectation") aria-describedby=move || new_load_field_describedby(&draft.get(), &user_permissions.get(), "layover_expectation").unwrap_or_default() prop:value=move || draft.get().layover_expectation on:input=move |event| draft.update(|next| next.layover_expectation = event_target_value(&event))/>
                                        <span id="new-load-error-layover-expectation" class="new-load-field-error">{move || new_load_field_error_code(&draft.get(), &user_permissions.get(), "layover_expectation").unwrap_or("")}</span>
                                    </label>
                                    <label>"Lumper"<input id="new-load-field-lumper-expectation" type="text" inputmode="decimal" autocomplete="off" aria-invalid=move || new_load_field_aria_invalid(&draft.get(), &user_permissions.get(), "lumper_expectation") aria-describedby=move || new_load_field_describedby(&draft.get(), &user_permissions.get(), "lumper_expectation").unwrap_or_default() prop:value=move || draft.get().lumper_expectation on:input=move |event| draft.update(|next| next.lumper_expectation = event_target_value(&event))/>
                                        <span id="new-load-error-lumper-expectation" class="new-load-field-error">{move || new_load_field_error_code(&draft.get(), &user_permissions.get(), "lumper_expectation").unwrap_or("")}</span>
                                    </label>
                                    <label>"Tolls"<input id="new-load-field-tolls-expectation" type="text" inputmode="decimal" autocomplete="off" aria-invalid=move || new_load_field_aria_invalid(&draft.get(), &user_permissions.get(), "tolls_expectation") aria-describedby=move || new_load_field_describedby(&draft.get(), &user_permissions.get(), "tolls_expectation").unwrap_or_default() prop:value=move || draft.get().tolls_expectation on:input=move |event| draft.update(|next| next.tolls_expectation = event_target_value(&event))/>
                                        <span id="new-load-error-tolls-expectation" class="new-load-field-error">{move || new_load_field_error_code(&draft.get(), &user_permissions.get(), "tolls_expectation").unwrap_or("")}</span>
                                    </label>
                                    <label>"Other"<input id="new-load-field-other-accessorial-expectation" type="text" inputmode="decimal" autocomplete="off" aria-invalid=move || new_load_field_aria_invalid(&draft.get(), &user_permissions.get(), "other_accessorial_expectation") aria-describedby=move || new_load_field_describedby(&draft.get(), &user_permissions.get(), "other_accessorial_expectation").unwrap_or_default() prop:value=move || draft.get().other_accessorial_expectation on:input=move |event| draft.update(|next| next.other_accessorial_expectation = event_target_value(&event))/>
                                        <span id="new-load-error-other-accessorial-expectation" class="new-load-field-error">{move || new_load_field_error_code(&draft.get(), &user_permissions.get(), "other_accessorial_expectation").unwrap_or("")}</span>
                                    </label>
                                    <label>"Currency"<input id="new-load-field-currency" type="text" autocomplete="off" aria-invalid=move || new_load_field_aria_invalid(&draft.get(), &user_permissions.get(), "currency") aria-describedby=move || new_load_field_describedby(&draft.get(), &user_permissions.get(), "currency").unwrap_or_default() prop:value=move || draft.get().currency on:input=move |event| draft.update(|next| next.currency = event_target_value(&event))/>
                                        <span id="new-load-error-currency" class="new-load-field-error">{move || new_load_field_error_code(&draft.get(), &user_permissions.get(), "currency").unwrap_or("")}</span>
                                    </label>
                                </div>
                                <label>"Accessorial expectations"<textarea prop:value=move || draft.get().accessorial_expectations on:input=move |event| draft.update(|next| next.accessorial_expectations = event_target_value(&event))></textarea></label>
                            }.into_view()
                        } else {
                            view! { <p class="new-load-restricted">"Not permitted"</p> }.into_view()
                        }}
                    </details>

                    <details id="new-load-carrier" class=move || new_load_panel_classes(&draft.get(), &user_permissions.get(), "carrier") open=true>
                        <summary class="new-load-panel-summary">
                            <h2>"Carrier"</h2>
                            <span>{move || new_load_section_summary_state(&draft.get(), &user_permissions.get(), "carrier")}</span>
                        </summary>
                        <div class="new-load-field-grid">
                            <label>"Carrier"<input type="text" autocomplete="off" prop:value=move || draft.get().carrier on:input=move |event| {
                                let value = event_target_value(&event);
                                draft.update(|next| {
                                    next.carrier_id.clear();
                                    next.carrier = value.clone();
                                });
                                run_carrier_lookup(value);
                            }/></label>
                            <input type="hidden" name="carrier_id" prop:value=move || draft.get().carrier_id/>
                            {move || {
                                let state = carrier_lookup_state.get();
                                match state.status {
                                    "loading" => view! { <div class="new-load-lookup-results">"Loading carriers"</div> }.into_view(),
                                    "none" => view! { <div class="new-load-lookup-results">"No carriers"</div> }.into_view(),
                                    "unauthorized" => view! { <div class="new-load-lookup-results">"Not permitted"</div> }.into_view(),
                                    "offline" => view! { <div class="new-load-lookup-results">"Unavailable"</div> }.into_view(),
                                    "ready" => view! {
                                        <div class="new-load-lookup-results" role="listbox" aria-label="Carrier results">
                                            {state.carriers.into_iter().map(|carrier| {
                                                let label = carrier.name.clone();
                                                let compliance = carrier.compliance_state.clone().unwrap_or_else(|| carrier.status.clone());
                                                let authority = carrier.authority_state.clone().unwrap_or_default();
                                                let safety = carrier.safety_state.clone().unwrap_or_default();
                                                let insurance = carrier.insurance_state.clone().unwrap_or_default();
                                                let selected = carrier.clone();
                                                view! {
                                                    <button type="button" on:click=move |_| {
                                                        draft.update(|next| new_load_apply_carrier_selection(next, &selected));
                                                        carrier_lookup_state.set(NewLoadCarrierLookupState::default());
                                                    }>
                                                        <span>{label}</span>
                                                        <span>{compliance}</span>
                                                        <span>{insurance}</span>
                                                        <span>{authority}</span>
                                                        <span>{safety}</span>
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>
                                    }.into_view(),
                                    _ => view! { <span></span> }.into_view(),
                                }
                            }}
                            <label>"Driver contact"<input type="text" autocomplete="off" prop:value=move || draft.get().driver_contact on:input=move |event| draft.update(|next| next.driver_contact = event_target_value(&event))/></label>
                            <label>"Carrier contact"<input type="text" autocomplete="off" prop:value=move || draft.get().carrier_contact on:input=move |event| draft.update(|next| next.carrier_contact = event_target_value(&event))/></label>
                            <label>"Carrier equipment"<input type="text" autocomplete="off" prop:value=move || draft.get().carrier_equipment on:input=move |event| draft.update(|next| next.carrier_equipment = event_target_value(&event))/></label>
                            <label>"Compliance"<select prop:value=move || draft.get().carrier_compliance_state on:change=move |event| draft.update(|next| next.carrier_compliance_state = event_target_value(&event))>
                                <option value=""></option>
                                <option value="eligible">"Eligible"</option>
                                <option value="pending">"Pending"</option>
                                <option value="failed">"Failed"</option>
                            </select></label>
                            <label>"Assignment"<select prop:value=move || draft.get().carrier_assignment_state on:change=move |event| draft.update(|next| next.carrier_assignment_state = event_target_value(&event))>
                                <option value="unassigned">"Unassigned"</option>
                                <option value="selected">"Selected"</option>
                                <option value="dispatch_ready">"Dispatch-ready"</option>
                            </select></label>
                        </div>
                    </details>

                    <details id="new-load-documents" class=move || new_load_panel_classes(&draft.get(), &user_permissions.get(), "documents") open=true>
                        <summary class="new-load-panel-summary">
                            <h2>"Documents"</h2>
                            <span>{move || new_load_section_summary_state(&draft.get(), &user_permissions.get(), "documents")}</span>
                        </summary>
                        {move || if new_load_can_manage_documents(&user_permissions.get()) {
                            view! {
                                <div class="new-load-mini-table new-load-generated-documents" role="table" aria-label="Generated documents">
                                    <div role="row"><span role="columnheader">"Document"</span><span role="columnheader">"Source"</span><span role="columnheader">"Status"</span><span role="columnheader">"Last updated"</span><span role="columnheader">"Actions"</span></div>
                                    {move || {
                                        let config = document_requirement_config.get();
                                        new_load_generated_document_rows(&draft.get(), config.as_ref()).into_iter().map(|row| view! {
                                        {
                                            let preview_kind = row.kind.clone();
                                            let preview_kind_for_status = row.kind.clone();
                                            let preview_action = row.action;
                                            let preview_disabled = row.action != "Preview";
                                            let preview_disabled_reason = row.disabled_reason;
                                            let preview_button_label = if preview_disabled_reason.is_empty() {
                                                format!("{} {}", row.action, row.label)
                                            } else {
                                                format!("{} unavailable: {}", row.label, preview_disabled_reason)
                                            };
                                            view! {
                                                <div role="row" data-document-kind=row.kind data-document-state=row.state>
                                                    <span role="cell">{row.label}</span>
                                                    <span role="cell">{row.source}</span>
                                                    <span role="cell">{row.state}</span>
                                                    <span role="cell">{move || new_load_document_preview_status(&draft.get(), &preview_kind_for_status)}</span>
                                                    <span role="cell">
                                                        <button
                                                            type="button"
                                                            disabled=preview_disabled
                                                            title=preview_disabled_reason
                                                            aria-label=preview_button_label
                                                            on:click=move |_| {
                                                                let permissions = user_permissions.get_untracked();
                                                                let config = document_requirement_config.get_untracked();
                                                                draft.update(|next| {
                                                                    let _ = new_load_generate_document_preview(
                                                                        next,
                                                                        &preview_kind,
                                                                        &permissions,
                                                                        config.as_ref(),
                                                                    );
                                                                });
                                                            }
                                                        >
                                                            {preview_action}
                                                        </button>
                                                    </span>
                                                </div>
                                            }
                                        }
                                    }).collect_view()
                                    }}
                                </div>
                            }.into_view()
                        } else {
                            view! { <p class="new-load-restricted">"Not permitted"</p> }.into_view()
                        }}
                    </details>

                    <details id="new-load-notes" class=move || new_load_panel_classes(&draft.get(), &user_permissions.get(), "notes") open=true>
                        <summary class="new-load-panel-summary">
                            <h2>"Notes"</h2>
                            <span>{move || new_load_section_summary_state(&draft.get(), &user_permissions.get(), "notes")}</span>
                        </summary>
                        <label>"Internal notes"<textarea prop:value=move || draft.get().internal_notes on:input=move |event| draft.update(|next| next.internal_notes = event_target_value(&event))></textarea></label>
                    </details>
                </div>

                <aside class="new-load-review" aria-label="New Load review">
                    <details id="new-load-review" class=move || new_load_panel_classes(&draft.get(), &user_permissions.get(), "review") open=true>
                        <summary class="new-load-panel-summary">
                            <h2>"Review"</h2>
                            <span>{move || new_load_review_status_label(&draft.get(), &user_permissions.get())}</span>
                        </summary>
                        <dl>
                            <div><dt>"Status"</dt><dd>{move || new_load_review_status_label(&draft.get(), &user_permissions.get())}</dd></div>
                            <div><dt>"Intake"</dt><dd>{move || {
                                let errors = new_load_intake_errors(&draft.get());
                                if errors.is_empty() { "Ready".to_string() } else { errors.into_iter().map(new_load_review_issue_label).collect::<Vec<_>>().join(" ") }
                            }}</dd></div>
                            <div><dt>"Identity"</dt><dd>{move || {
                                let errors = new_load_identity_errors(&draft.get());
                                if errors.is_empty() { "Ready".to_string() } else { errors.into_iter().map(new_load_review_issue_label).collect::<Vec<_>>().join(" ") }
                            }}</dd></div>
                            <div><dt>"Lane"</dt><dd>{move || {
                                let errors = new_load_lane_errors(&draft.get());
                                if errors.is_empty() { "Ready".to_string() } else { errors.into_iter().map(new_load_review_issue_label).collect::<Vec<_>>().join(" ") }
                            }}</dd></div>
                            <div><dt>"Equipment"</dt><dd>{move || {
                                let errors = new_load_equipment_errors(&draft.get());
                                if errors.is_empty() { "Ready".to_string() } else { errors.into_iter().map(new_load_review_issue_label).collect::<Vec<_>>().join(" ") }
                            }}</dd></div>
                            <div><dt>"Blockers"</dt><dd>{move || {
                                let current = draft.get();
                                let mut blockers = new_load_equipment_dispatch_blockers(&current);
                                blockers.extend(new_load_carrier_dispatch_blockers(&current));
                                blockers.extend(new_load_document_dispatch_blockers(&current));
                                if blockers.is_empty() { "None".to_string() } else { blockers.join(", ") }
                            }}</dd></div>
                            <div><dt>"Carrier"</dt><dd>{move || {
                                let errors = new_load_carrier_assignment_errors(&draft.get());
                                if errors.is_empty() { "Ready".to_string() } else { errors.into_iter().map(new_load_review_issue_label).collect::<Vec<_>>().join(" ") }
                            }}</dd></div>
                            <div><dt>"Documents"</dt><dd>{move || {
                                if !new_load_can_manage_documents(&user_permissions.get()) {
                                    "Not permitted".to_string()
                                } else {
                                    let errors = new_load_document_errors(&draft.get());
                                    if errors.is_empty() { "Ready".to_string() } else { errors.into_iter().map(new_load_review_issue_label).collect::<Vec<_>>().join(" ") }
                                }
                            }}</dd></div>
                            <div><dt>"Financials"</dt><dd>{move || {
                                let permissions = user_permissions.get();
                                if !new_load_can_view_financials(&permissions) {
                                    "Not permitted".to_string()
                                } else {
                                    let errors = new_load_financial_errors(&draft.get());
                                    if errors.is_empty() { "Ready".to_string() } else { errors.into_iter().map(new_load_review_issue_label).collect::<Vec<_>>().join(" ") }
                                }
                            }}</dd></div>
                            <div><dt>"Margin"</dt><dd>{move || {
                                new_load_margin_preview_label(&draft.get(), &user_permissions.get())
                            }}</dd></div>
                            <div><dt>"Stops"</dt><dd>{move || draft.get().additional_stops.len()}</dd></div>
                            <div><dt>"References"</dt><dd>{move || new_load_identity_reference_payload(&draft.get()).len()}</dd></div>
                            <div><dt>"Requirements"</dt><dd>{move || new_load_equipment_payload(&draft.get()).len()}</dd></div>
                            <div><dt>"Documents"</dt><dd>{move || {
                                let config = document_requirement_config.get();
                                new_load_document_requirements(&draft.get(), config.as_ref()).len()
                            }}</dd></div>
                            <div><dt>"Entered fields"</dt><dd>{move || field_count()}</dd></div>
                            <div><dt>"Draft"</dt><dd>{move || {
                                match save_state.get().as_str() {
                                    "Unsent local draft" => "No load has been created yet.".to_string(),
                                    "Created database load" => "Load created.".to_string(),
                                    "Discarded" => "Draft discarded.".to_string(),
                                    other => other.to_string(),
                                }
                            }}</dd></div>
                        </dl>
                        <div class="new-load-mini-table" role="table" aria-label="Review diff">
                            <div role="row"><span role="columnheader">"Section"</span><span role="columnheader">"Field"</span><span role="columnheader">"Value"</span></div>
                            {move || {
                                let current = draft.get();
                                let permissions = user_permissions.get();
                                let document_config = document_requirement_config.get();
                                let rows = new_load_review_diff_rows(&current, &permissions, document_config.as_ref());
                                if rows.is_empty() {
                                    view! { <div role="row"><span role="cell">"Review"</span><span role="cell">"Values"</span><span role="cell">"No entries"</span></div> }.into_view()
                                } else {
                                    rows.into_iter().map(|row| view! {
                                        <div role="row"><span role="cell">{row.section}</span><span role="cell">{row.label}</span><span role="cell">{row.value}</span></div>
                                    }).collect_view().into_view()
                                }
                            }}
                        </div>
                        <div class="new-load-issue-list" role="list" aria-label="Validation review">
                            {move || {
                                let current = draft.get();
                                let permissions = user_permissions.get();
                                let items = new_load_review_items(&current, &permissions);
                                if items.is_empty() {
                                    view! { <div class="new-load-issue-row ready" role="listitem"><span>"Ready"</span><strong>"Ready to create."</strong><em>"Review"</em></div> }.into_view()
                                } else {
                                    items.into_iter().map(|item| view! {
                                        <div class=format!("new-load-issue-row {}", item.severity) role="listitem">
                                            <span>{new_load_review_issue_severity_label(item.severity)}</span>
                                            <strong>{new_load_review_issue_label(item.code)}</strong>
                                            <em>{new_load_review_issue_area(&item)}</em>
                                        </div>
                                    }).collect_view().into_view()
                                }
                            }}
                        </div>
                    </details>
                    <details id="new-load-submit" class=move || new_load_panel_classes(&draft.get(), &user_permissions.get(), "submit") open=true>
                        <summary class="new-load-panel-summary">
                            <h2>"Submit"</h2>
                            <span>{move || submit_state.get().status}</span>
                        </summary>
                        <dl>
                            <div><dt>"State"</dt><dd>{move || {
                                match submit_state.get().status {
                                    "idle" => "Ready".to_string(),
                                    "submitting" => "Creating load".to_string(),
                                    "validating" => "Checking load".to_string(),
                                    "created" => "Created".to_string(),
                                    "error" => "Needs review".to_string(),
                                    "rate_limited" => "Try again shortly".to_string(),
                                    "offline" => "Connection issue".to_string(),
                                    "discarded" => "Discarded".to_string(),
                                    other => other.to_string(),
                                }
                            }}</dd></div>
                            <div><dt>"Message"</dt><dd>{move || submit_state.get().message}</dd></div>
                            <div><dt>"After create"</dt><dd>{move || submit_state.get().route_target.unwrap_or_else(|| "Opens the new load.".to_string())}</dd></div>
                        </dl>
                        <div class="new-load-actions">
                            <button type="button" on:click=move |event| leave_new_load_workspace_for_actions(event)>"Loads"</button>
                            <button type="button" on:click=discard_new_load_draft>"Discard"</button>
                            <button
                                type="button"
                                disabled=move || submitting.get() || !new_load_permission_policy(&user_permissions.get()).can_create_load
                                aria-disabled=move || (submitting.get() || !new_load_permission_policy(&user_permissions.get()).can_create_load).to_string()
                                on:click=validate_new_load
                            >"Validate"</button>
                            <button
                                type="button"
                                disabled=move || submitting.get() || !new_load_backend_submission_trusted(Some(&submit_state.get())) || new_load_intake_mode(&draft.get().intake_mode) != "template" || !new_load_permission_policy(&user_permissions.get()).can_create_load
                                aria-disabled=move || (submitting.get() || !new_load_backend_submission_trusted(Some(&submit_state.get())) || new_load_intake_mode(&draft.get().intake_mode) != "template" || !new_load_permission_policy(&user_permissions.get()).can_create_load).to_string()
                                on:click=create_from_template
                            >"Use template"</button>
                            <button
                                type="button"
                                disabled=move || submitting.get() || !new_load_backend_submission_trusted(Some(&submit_state.get())) || new_load_intake_mode(&draft.get().intake_mode) != "customer_tender" || draft.get().source_already_created || !new_load_permission_policy(&user_permissions.get()).can_create_load
                                aria-disabled=move || (submitting.get() || !new_load_backend_submission_trusted(Some(&submit_state.get())) || new_load_intake_mode(&draft.get().intake_mode) != "customer_tender" || draft.get().source_already_created || !new_load_permission_policy(&user_permissions.get()).can_create_load).to_string()
                                on:click=accept_tender
                            >"Accept tender"</button>
                            <button
                                type="button"
                                disabled=move || submitting.get() || !new_load_backend_submission_trusted(Some(&submit_state.get())) || new_load_intake_mode(&draft.get().intake_mode) != "customer_tender" || draft.get().source_already_created || !new_load_permission_policy(&user_permissions.get()).can_create_load
                                aria-disabled=move || (submitting.get() || !new_load_backend_submission_trusted(Some(&submit_state.get())) || new_load_intake_mode(&draft.get().intake_mode) != "customer_tender" || draft.get().source_already_created || !new_load_permission_policy(&user_permissions.get()).can_create_load).to_string()
                                on:click=reject_tender
                            >"Decline tender"</button>
                            <button
                                type="button"
                                disabled=move || submitting.get() || !new_load_backend_submission_trusted(Some(&submit_state.get())) || new_load_submit_disabled(&draft.get(), &user_permissions.get())
                                aria-disabled=move || (submitting.get() || !new_load_backend_submission_trusted(Some(&submit_state.get())) || new_load_submit_disabled(&draft.get(), &user_permissions.get())).to_string()
                                on:click=submit_new_load
                            >"Create"</button>
                        </div>
                    </details>
                </aside>
            </form>
        </section>
    }
}

#[component]
pub fn LoadDetailPage() -> impl IntoView {
    let params = use_params_map();
    let load_id = create_memo(move |_| {
        params
            .get()
            .get("load_id")
            .cloned()
            .unwrap_or_else(|| "Unknown".to_string())
    });
    let detail_state = create_rw_signal(LoadDetailPageState::Loading);

    create_effect(move |_| {
        let load_id = load_id.get();
        let Some(route) = load_detail_data_route(&load_id) else {
            detail_state.set(LoadDetailPageState::Error(load_detail_error_state(
                LoadDetailErrorKind::MissingSelection,
            )));
            return;
        };

        detail_state.set(LoadDetailPageState::Loading);
        spawn_local(async move {
            let session = match Request::get(LOADS_SESSION_ROUTE).send().await {
                Ok(response) if response.ok() => response.json::<LoadsSessionResponse>().await.ok(),
                Ok(response) => {
                    detail_state.set(LoadDetailPageState::Error(load_detail_error_from_status(
                        response.status(),
                    )));
                    return;
                }
                Err(_) => {
                    detail_state.set(LoadDetailPageState::Error(load_detail_error_state(
                        LoadDetailErrorKind::Offline,
                    )));
                    return;
                }
            };
            let Some(session) = session else {
                detail_state.set(LoadDetailPageState::Error(load_detail_error_state(
                    LoadDetailErrorKind::Degraded,
                )));
                return;
            };
            if !session.authenticated {
                detail_state.set(LoadDetailPageState::Error(load_detail_error_state(
                    LoadDetailErrorKind::Forbidden,
                )));
                return;
            }
            let permissions = session
                .user
                .map(|user| user.permissions)
                .unwrap_or_default();

            match Request::get(&route).send().await {
                Ok(response) if response.ok() => match response.json::<LoadRecord>().await {
                    Ok(load) => detail_state.set(LoadDetailPageState::Loaded { load, permissions }),
                    Err(_) => detail_state.set(LoadDetailPageState::Error(
                        load_detail_error_state(LoadDetailErrorKind::Degraded),
                    )),
                },
                Ok(response) => detail_state.set(LoadDetailPageState::Error(
                    load_detail_error_from_status(response.status()),
                )),
                Err(_) => detail_state.set(LoadDetailPageState::Error(load_detail_error_state(
                    LoadDetailErrorKind::Offline,
                ))),
            }
        });
    });

    view! {
        <section class="feature-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>{move || format!("Load {}", load_id.get())}</h1>
                </div>
                <a class="primary-action" href="/loads">"Loads"</a>
            </header>
            {move || match detail_state.get() {
                LoadDetailPageState::Loading => view! {
                    <section class="work-area detail-shell">
                        <div class="detail-placeholder" data-state="loading">
                            <p class="eyebrow">"Load Detail"</p>
                            <h2>"Loading load"</h2>
                            <p>"Refreshing the selected load workspace."</p>
                        </div>
                    </section>
                }.into_view(),
                LoadDetailPageState::Loaded { load, permissions } => load_detail_loaded_view(load, permissions),
                LoadDetailPageState::Error(error) => load_detail_error_view(error),
            }}
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_detail_route_builds_company_scoped_data_url_from_direct_navigation() {
        assert_eq!(LOAD_DETAIL_BROWSER_ROUTE, "/loads/:id");
        assert_eq!(LOAD_DETAIL_DATA_ROUTE_TEMPLATE, "/api/loadboard/loads/:id");
        assert_eq!(
            load_detail_data_route("550e8400-e29b-41d4-a716-446655440000").as_deref(),
            Some("/api/loadboard/loads/550e8400-e29b-41d4-a716-446655440000")
        );
        assert_eq!(
            load_detail_data_route(" load with space ").as_deref(),
            Some("/api/loadboard/loads/load%20with%20space")
        );
        assert_eq!(load_detail_data_route(" "), None);
    }

    #[test]
    fn load_detail_sections_cover_full_production_contract() {
        assert_eq!(
            load_detail_section_titles(),
            vec![
                "Overview",
                "Stops",
                "Carrier",
                "Tracking",
                "Documents",
                "Financials",
                "Exceptions",
                "Audit",
                "Messages",
                "Activity",
            ]
        );

        let load = test_load_record();
        let permissions = vec![
            "search.loads".to_string(),
            "search.documents".to_string(),
            "search.accounting".to_string(),
        ];
        let section_titles = load_detail_sections(&load, &permissions, None)
            .into_iter()
            .map(|section| section.title)
            .collect::<Vec<_>>();

        assert_eq!(section_titles, load_detail_section_titles());
    }

    #[test]
    fn load_detail_view_model_hydrates_sections_from_safe_load_payload_fields() {
        let mut load = test_load_record();
        load.stops.push(LoadStopRecord {
            id: "stop-3".to_string(),
            stop_type: "extra".to_string(),
            label: Some("Drop 2".to_string()),
            location: Some("Nashville, TN".to_string()),
            appointment_start: Some("2026-05-25T18:00:00Z".to_string()),
            appointment_end: Some("2026-05-25T19:00:00Z".to_string()),
            status: Some("Scheduled".to_string()),
            ..Default::default()
        });
        load.document_records.push(LoadDocumentRecord {
            id: Some("doc-1".to_string()),
            kind: Some("pod".to_string()),
            label: Some("POD".to_string()),
            state: Some("received".to_string()),
            route_target: Some("/loads/load-1/documents/doc-1".to_string()),
            blocker: None,
        });

        let permissions = vec![
            "search.loads".to_string(),
            "search.documents".to_string(),
            "search.accounting".to_string(),
        ];
        let sections = load_detail_sections(&load, &permissions, None);

        assert!(sections
            .iter()
            .find(|section| section.title == "Overview")
            .unwrap()
            .items
            .iter()
            .any(|(_, value)| value.contains("SBR-1001")));
        assert!(sections
            .iter()
            .find(|section| section.title == "Stops")
            .unwrap()
            .items
            .iter()
            .any(|(_, value)| value.contains("Nashville")));
        assert!(sections
            .iter()
            .find(|section| section.title == "Documents")
            .unwrap()
            .items
            .iter()
            .any(|(_, value)| value.contains("POD")));
        assert!(sections.iter().all(|section| section.state != "degraded"));
    }

    #[test]
    fn load_detail_permission_redacts_financials_without_accounting_permission() {
        let load = test_load_record();
        let denied = load_detail_sections(&load, &["search.loads".to_string()], None);
        let financials = denied
            .iter()
            .find(|section| section.title == "Financials")
            .expect("financial section present");

        assert_eq!(financials.state, "restricted");
        assert!(financials
            .items
            .iter()
            .any(|(label, value)| label == "Access" && value == "Restricted"));
        assert!(!financials
            .items
            .iter()
            .any(|(_, value)| value.contains("$1,800")));

        let permitted = load_detail_sections(
            &load,
            &["search.loads".to_string(), "search.accounting".to_string()],
            None,
        );
        assert!(permitted
            .iter()
            .find(|section| section.title == "Financials")
            .unwrap()
            .items
            .iter()
            .any(|(_, value)| value.contains("$1,800")));
    }

    #[test]
    fn load_detail_error_state_maps_clean_statuses_without_raw_api_copy() {
        let cases = [
            (401, LoadDetailErrorKind::Forbidden, false),
            (403, LoadDetailErrorKind::Forbidden, false),
            (404, LoadDetailErrorKind::NotFound, false),
            (409, LoadDetailErrorKind::StaleSelection, true),
            (500, LoadDetailErrorKind::Degraded, true),
            (0, LoadDetailErrorKind::Offline, true),
        ];

        for (status, expected, retryable) in cases {
            let state = load_detail_error_from_status(status);
            assert_eq!(state.kind, expected);
            assert_eq!(state.retryable, retryable);
            assert!(!state.message.contains("/api/"));
            assert!(!state.title.contains("/api/"));
        }
    }

    #[test]
    fn load_detail_broken_linked_section_uses_stale_selection_state() {
        assert_eq!(
            load_detail_linked_section_state(Some("#")),
            "stale-selection"
        );
        assert_eq!(
            load_detail_section_state(&[("Records".to_string(), "#".to_string())]),
            "stale-selection"
        );
        assert_eq!(
            load_detail_linked_section_state(Some("/loads/load-1/documents/doc-1")),
            "ready"
        );
        assert_eq!(load_detail_linked_section_state(None), "empty");
    }

    #[test]
    fn production_loads_shell_uses_backend_route_and_dense_scroll_table() {
        assert_eq!(LOADS_DATA_ROUTE, "/api/loadboard/loads");
        assert!(LOADS_TABLE_CLASSES.contains(&"loads-table-scroll"));
        assert!(LOADS_TABLE_CLASSES.contains(&"dense-loads-table"));
    }

    #[test]
    fn new_load_workspace_is_route_backed_scrollable_and_draft_scoped() {
        assert_eq!(NEW_LOAD_BROWSER_ROUTE, "/loads/new");
        assert_eq!(NEW_LOAD_CREATE_ROUTE, "/api/loadboard/loads");
        assert_eq!(
            new_load_draft_storage_key(Some(" Operator@SaberTechLogistics.com ")),
            "sabertms-new-load-draft-operator@sabertechlogistics.com"
        );
        assert!(NEW_LOAD_WORKSPACE_CLASSES.contains(&"new-load-workspace-scroll"));

        let sections: Vec<&str> = new_load_workspace_sections()
            .into_iter()
            .map(|section| section.label)
            .collect();

        assert_eq!(
            sections,
            vec![
                "Intake",
                "Identity",
                "Customer",
                "Lane",
                "Stops",
                "Equipment",
                "Financials",
                "Carrier",
                "Documents",
                "Notes",
                "Review",
                "Submit",
            ]
        );
    }

    #[test]
    fn new_load_enterprise_ui_sections_are_collapsible_dense_and_blocker_aware() {
        let sections = new_load_workspace_sections();
        assert!(sections.iter().all(|section| section.collapsible));
        for section_id in ["identity", "stops", "documents"] {
            let section = sections
                .iter()
                .find(|section| section.id == section_id)
                .unwrap_or_else(|| panic!("missing New Load section {section_id}"));
            assert!(
                section.dense_table,
                "section {section_id} must use dense repeated-row controls"
            );
        }

        let draft = NewLoadDraft {
            load_number: "SBR-900".to_string(),
            customer: "Saber Customer".to_string(),
            po_number: "PO-900".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Austin, TX".to_string(),
            pickup_window: "2026-05-25T08:00".to_string(),
            delivery_window: "2026-05-25T14:00".to_string(),
            ..Default::default()
        };
        let permissions = vec!["loads.create".to_string()];

        assert!(new_load_section_blocker_count(&draft, &permissions, "equipment") > 0);
        assert_eq!(
            new_load_section_summary_state(&draft, &permissions, "equipment"),
            "1 blocker"
        );
        assert!(new_load_section_has_visible_blockers(
            &draft,
            &permissions,
            "equipment"
        ));
        assert_eq!(
            new_load_panel_classes(&draft, &permissions, "equipment"),
            "new-load-panel new-load-section-blocked"
        );
    }

    #[test]
    fn new_load_accessibility_contract_orders_invalid_focus_and_labels_controls() {
        assert_eq!(
            new_load_required_field_order(),
            vec![
                "source_record_id",
                "load_number",
                "customer",
                "customer_contact",
                "references",
                "origin",
                "destination",
                "pickup_window",
                "delivery_window",
                "equipment_type",
                "customer_rate",
                "carrier_cost",
                "additional_stops",
            ]
        );

        let permissions = vec!["loads.create".to_string(), "loads.accounting".to_string()];
        let mut draft = NewLoadDraft {
            customer: "Saber Customer".to_string(),
            po_number: "PO-100".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Austin, TX".to_string(),
            pickup_window: "2026-05-25T08:00".to_string(),
            delivery_window: "2026-05-25T14:00".to_string(),
            equipment_type: "Dry Van".to_string(),
            customer_rate: "2500.00".to_string(),
            ..Default::default()
        };

        assert_eq!(
            new_load_first_invalid_field(&draft, &permissions),
            Some("load_number")
        );
        assert_eq!(
            new_load_field_dom_id("load_number"),
            "new-load-field-load-number"
        );
        assert_eq!(
            new_load_field_error_id("load_number"),
            "new-load-error-load-number"
        );
        assert_eq!(
            new_load_field_aria_invalid(&draft, &permissions, "load_number"),
            "true"
        );
        assert_eq!(
            new_load_field_describedby(&draft, &permissions, "load_number").as_deref(),
            Some("new-load-error-load-number")
        );

        draft.load_number = "SBR-100".to_string();
        assert_eq!(
            new_load_first_invalid_field(&draft, &permissions),
            Some("customer_contact")
        );
        assert_eq!(
            new_load_stop_action_label("remove", "stop-3"),
            "Remove stop stop-3"
        );
        assert_eq!(new_load_stop_action_label("add", ""), "Add stop");
        assert_eq!(
            new_load_reference_control_label("edit_custom"),
            "Add or edit custom references"
        );
    }

    #[test]
    fn new_load_responsive_css_keeps_form_review_and_actions_usable() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".new-load-workspace-scroll {\n  overflow-y: auto;"));
        assert!(styles.contains(".new-load-grid {\n  display: grid;"));
        assert!(styles.contains("grid-template-columns: minmax(0, 1fr) minmax(280px, 360px);"));
        assert!(styles.contains(".new-load-form-stack {\n  display: grid;"));
        assert!(styles.contains(".new-load-review {\n  position: sticky;"));
        assert!(styles.contains("max-height: calc(100dvh - 96px);"));
        assert!(styles.contains(".new-load-actions {\n  position: sticky;"));
        assert!(styles.contains("bottom: 0;"));
        assert!(styles.contains("padding-top: 10px;"));

        assert!(styles.contains("@media (max-width: 1120px)"));
        assert!(styles.contains(".new-load-grid,\n  .new-load-header"));
        assert!(styles.contains(".new-load-review {\n    position: static;"));
        assert!(styles.contains(".new-load-actions {\n    position: sticky;"));

        assert!(styles.contains("@media (max-width: 760px)"));
        assert!(styles.contains(".new-load-workspace {\n    min-height: auto;"));
        assert!(styles.contains(".new-load-header nav,\n  .new-load-actions"));
        assert!(styles.contains(".new-load-actions a,\n  .new-load-actions button"));
        assert!(styles.contains("flex: 1 1 132px;"));
        assert!(styles.contains(".new-load-review dl div {\n    grid-template-columns: 1fr;"));
    }

    #[test]
    fn new_load_route_contract_covers_creation_validation_templates_and_tenders() {
        let contract = new_load_route_contract();

        assert_eq!(contract.browser_route, "/loads/new");
        assert_eq!(contract.final_create_route, "POST /api/loadboard/loads");
        assert_eq!(
            contract.validation_route,
            "POST /api/loadboard/loads/import/validate"
        );
        assert_eq!(
            contract.template_list_route,
            "GET /api/loadboard/loads/templates"
        );
        assert_eq!(
            contract.template_create_route,
            "POST /api/loadboard/loads/templates/:template_id/create-load"
        );
        assert_eq!(
            contract.tender_list_route,
            "GET /api/loadboard/loads/tenders"
        );
        assert_eq!(
            contract.tender_accept_route,
            "POST /api/loadboard/loads/tenders/:tender_id/accept"
        );
        assert_eq!(
            contract.tender_reject_route,
            "POST /api/loadboard/loads/tenders/:tender_id/reject"
        );
        assert!(contract.stloads_publication_separate);
        assert_eq!(contract.csrf_header, "x-sabertms-csrf: loads.v1");
        assert_eq!(contract.idempotency_header, "idempotency-key");
    }

    #[test]
    fn new_load_intake_source_controls_use_plain_english_empty_states() {
        assert_eq!(
            new_load_source_choice_placeholder("template", "empty"),
            "No templates configured"
        );
        assert_eq!(
            new_load_source_choice_placeholder("tender", "empty"),
            "No tenders available"
        );
        assert_eq!(
            new_load_source_choice_status_label("template", "empty", 0),
            "No templates configured"
        );
        assert_eq!(
            new_load_source_choice_status_label("tender", "empty", 0),
            "No tenders available"
        );
        assert_eq!(
            new_load_source_choice_status_label("template", "error", 0),
            "Templates unavailable"
        );
        assert_eq!(
            new_load_source_choice_status_label("tender", "offline", 0),
            "Tenders unavailable"
        );
        assert_eq!(
            new_load_source_choice_status_label("template", "ready", 3),
            "3 templates available"
        );
        assert_eq!(
            new_load_source_choice_status_label("tender", "ready", 1),
            "1 tender available"
        );

        for state in [
            "idle",
            "loading",
            "empty",
            "error",
            "offline",
            "unauthorized",
        ] {
            let label = new_load_source_choice_status_label("template", state, 0);
            assert!(!label.to_ascii_lowercase().contains("error:"));
            assert_ne!(label, state);
        }
    }

    #[test]
    fn new_load_intake_modes_preserve_source_metadata_and_routes() {
        let mut draft = NewLoadDraft {
            intake_mode: "customer tender".to_string(),
            source_record_id: "tender-123".to_string(),
            source_record_label: "Acme Dallas tender".to_string(),
            ..Default::default()
        };

        assert_eq!(new_load_intake_mode(&draft.intake_mode), "customer_tender");
        assert_eq!(
            new_load_intake_route(&draft),
            "/api/loadboard/loads/tenders/tender-123/accept"
        );
        assert_eq!(
            new_load_intake_payload(&draft),
            vec![
                ("source_mode".to_string(), "customer_tender".to_string()),
                ("source_id".to_string(), "tender-123".to_string()),
                ("source_label".to_string(), "Acme Dallas tender".to_string()),
            ]
        );
        assert!(new_load_intake_errors(&draft).is_empty());
        assert!(!new_load_intake_payload(&draft)
            .iter()
            .any(|(key, _)| key.starts_with("stloads")));

        draft.source_already_created = true;
        assert_eq!(
            new_load_intake_errors(&draft),
            vec!["duplicate_tender_source"]
        );

        draft.source_already_created = false;
        draft.intake_mode = "template".to_string();
        assert_eq!(
            new_load_intake_route(&draft),
            "/api/loadboard/loads/templates/tender-123/create-load"
        );

        draft.intake_mode = "recurring lane template".to_string();
        assert_eq!(
            new_load_intake_mode(&draft.intake_mode),
            "recurring_template"
        );
        assert_eq!(
            new_load_intake_route(&draft),
            "/api/loadboard/loads/templates/tender-123/recurrences"
        );

        draft.source_record_id.clear();
        assert_eq!(
            new_load_intake_errors(&draft),
            vec!["source_record_required"]
        );

        draft.intake_mode = "blank".to_string();
        assert_eq!(new_load_intake_route(&draft), "/api/loadboard/loads");
        assert_eq!(
            new_load_intake_payload(&draft),
            vec![("source_mode".to_string(), "blank".to_string())]
        );
    }

    #[test]
    fn new_load_identity_reference_contract_requires_load_customer_and_reference() {
        let mut draft = NewLoadDraft {
            load_number: " SBR-100 ".to_string(),
            customer: " Saber Customer ".to_string(),
            customer_contact: "ops@example.com".to_string(),
            billing_contact: "billing@example.com".to_string(),
            po_number: " PO-1 ".to_string(),
            bol_number: " BOL-1 ".to_string(),
            pro_number: " PRO-1 ".to_string(),
            pickup_number: " PU-1 ".to_string(),
            delivery_number: " DEL-1 ".to_string(),
            custom_references: "REF-A\nREF-B".to_string(),
            ..Default::default()
        };

        assert_eq!(new_load_identity_errors(&draft), Vec::<&'static str>::new());
        assert_eq!(
            new_load_identity_reference_payload(&draft),
            vec![
                ("load_number", "SBR-100".to_string()),
                ("customer", "Saber Customer".to_string()),
                ("customer_contact", "ops@example.com".to_string()),
                ("billing_contact", "billing@example.com".to_string()),
                ("po_number", "PO-1".to_string()),
                ("bol_number", "BOL-1".to_string()),
                ("pro_number", "PRO-1".to_string()),
                ("pickup_number", "PU-1".to_string()),
                ("delivery_number", "DEL-1".to_string()),
                ("custom_reference", "REF-A".to_string()),
                ("custom_reference", "REF-B".to_string()),
            ]
        );

        draft.load_number.clear();
        assert!(new_load_identity_errors(&draft).contains(&"load_number_required"));
        draft.load_number = "SBR-100".to_string();
        draft.customer.clear();
        assert!(new_load_identity_errors(&draft).contains(&"customer_required"));
        draft.customer = "Saber Customer".to_string();
        draft.po_number.clear();
        draft.bol_number.clear();
        draft.pro_number.clear();
        draft.pickup_number.clear();
        draft.delivery_number.clear();
        draft.custom_references.clear();
        assert!(new_load_identity_errors(&draft).contains(&"reference_required"));
    }

    #[test]
    fn new_load_reference_rules_validate_required_types_without_blocking_custom_references() {
        let mut draft = NewLoadDraft {
            load_number: "SBR-REF".to_string(),
            customer: "Saber Customer".to_string(),
            customer_contact: "ops@saber.test".to_string(),
            po_number: "PO-1".to_string(),
            custom_references: "REF-A\nCustomer CUST-9".to_string(),
            ..Default::default()
        };
        let rules = vec!["po".to_string(), "customer_reference".to_string()];

        assert!(new_load_reference_rule_errors(&draft, &rules).is_empty());

        draft.custom_references = "REF-A".to_string();
        assert_eq!(
            new_load_reference_rule_errors(&draft, &rules),
            vec!["missing_required_reference"]
        );

        let payload = new_load_identity_reference_payload(&draft);
        assert!(payload.contains(&("custom_reference", "REF-A".to_string())));
    }

    #[test]
    fn new_load_lane_stop_contract_validates_sequence_timezone_and_stable_stops() {
        let mut draft = NewLoadDraft {
            origin: " Dallas, TX ".to_string(),
            destination: " Austin, TX ".to_string(),
            pickup_window: "2026-05-25T08:00".to_string(),
            delivery_window: "2026-05-25T14:00".to_string(),
            facility_timezone: "America/Chicago".to_string(),
            appointment_state: "confirmed".to_string(),
            facility_notes: "Gate 4".to_string(),
            additional_stops: vec![NewLoadStopDraft {
                id: "stop-1".to_string(),
                stop_type: "stopoff".to_string(),
                location_id: String::new(),
                location: "Waco, TX".to_string(),
                window_start: "2026-05-25T10:00".to_string(),
                window_end: "2026-05-25T11:00".to_string(),
                facility_timezone: "America/Chicago".to_string(),
                appointment_state: "requested".to_string(),
                facility_notes: "Call ahead".to_string(),
            }],
            ..Default::default()
        };

        assert_eq!(new_load_lane_errors(&draft), Vec::<&'static str>::new());
        assert_eq!(
            new_load_lane_stop_payload(&draft),
            vec![
                ("origin".to_string(), "Dallas, TX".to_string()),
                ("destination".to_string(), "Austin, TX".to_string()),
                ("pickup_window".to_string(), "2026-05-25T08:00".to_string()),
                (
                    "delivery_window".to_string(),
                    "2026-05-25T14:00".to_string()
                ),
                (
                    "facility_timezone".to_string(),
                    "America/Chicago".to_string()
                ),
                ("appointment_state".to_string(), "confirmed".to_string()),
                ("facility_notes".to_string(), "Gate 4".to_string()),
                ("stop:stop-1:type".to_string(), "stopoff".to_string()),
                ("stop:stop-1:location".to_string(), "Waco, TX".to_string()),
                (
                    "stop:stop-1:window_start".to_string(),
                    "2026-05-25T10:00".to_string()
                ),
                (
                    "stop:stop-1:window_end".to_string(),
                    "2026-05-25T11:00".to_string()
                ),
                (
                    "stop:stop-1:facility_timezone".to_string(),
                    "America/Chicago".to_string()
                ),
                (
                    "stop:stop-1:appointment_state".to_string(),
                    "requested".to_string()
                ),
                (
                    "stop:stop-1:facility_notes".to_string(),
                    "Call ahead".to_string()
                ),
            ]
        );

        assert_eq!(new_load_next_stop_id(&draft.additional_stops), "stop-2");
        let mut stops = draft.additional_stops.clone();
        new_load_remove_stop(&mut stops, "stop-1");
        assert!(stops.is_empty());

        draft.delivery_window = "2026-05-25T07:00".to_string();
        assert!(new_load_lane_errors(&draft).contains(&"delivery_before_pickup"));
        draft.delivery_window = "2026-05-25T14:00".to_string();
        draft.facility_timezone = "Mars/Base".to_string();
        assert!(new_load_lane_errors(&draft).contains(&"invalid_timezone"));
        draft.facility_timezone = "America/Chicago".to_string();
        draft.additional_stops[0].window_start = "2026-05-25T12:00".to_string();
        draft.additional_stops[0].window_end = "2026-05-25T11:00".to_string();
        assert!(new_load_lane_errors(&draft).contains(&"stop_window_invalid"));
    }

    #[test]
    fn new_load_stop_row_management_adds_removes_reorders_and_validates_rows() {
        let mut draft = NewLoadDraft {
            origin: "Dallas, TX".to_string(),
            destination: "Austin, TX".to_string(),
            pickup_window: "2026-05-25T08:00".to_string(),
            delivery_window: "2026-05-25T14:00".to_string(),
            additional_stops: vec![
                NewLoadStopDraft {
                    id: "stop-1".to_string(),
                    stop_type: "pickup".to_string(),
                    location: "Waco, TX".to_string(),
                    window_start: "2026-05-25T09:00".to_string(),
                    window_end: "2026-05-25T10:00".to_string(),
                    ..Default::default()
                },
                NewLoadStopDraft {
                    id: "stop-3".to_string(),
                    stop_type: "delivery".to_string(),
                    location: "Temple, TX".to_string(),
                    window_start: "2026-05-25T11:00".to_string(),
                    window_end: "2026-05-25T12:00".to_string(),
                    ..Default::default()
                },
            ],
            ..Default::default()
        };

        let new_id = new_load_add_stop(&mut draft.additional_stops);
        assert_eq!(new_id, "stop-4");
        assert_eq!(
            draft
                .additional_stops
                .iter()
                .map(|stop| stop.id.as_str())
                .collect::<Vec<_>>(),
            vec!["stop-1", "stop-3", "stop-4"]
        );

        assert!(new_load_move_stop(
            &mut draft.additional_stops,
            "stop-4",
            -1
        ));
        assert_eq!(
            draft
                .additional_stops
                .iter()
                .map(|stop| stop.id.as_str())
                .collect::<Vec<_>>(),
            vec!["stop-1", "stop-4", "stop-3"]
        );
        assert!(!new_load_move_stop(
            &mut draft.additional_stops,
            "stop-1",
            -1
        ));

        new_load_remove_stop(&mut draft.additional_stops, "stop-4");
        assert_eq!(
            draft
                .additional_stops
                .iter()
                .map(|stop| stop.id.as_str())
                .collect::<Vec<_>>(),
            vec!["stop-1", "stop-3"]
        );

        draft.additional_stops[0].stop_type = "warehouse".to_string();
        draft.additional_stops[0].location.clear();
        draft.additional_stops[0].window_start = "2026-05-25T13:00".to_string();
        draft.additional_stops[0].window_end = "2026-05-25T12:00".to_string();
        let errors = new_load_lane_errors(&draft);
        assert!(errors.contains(&"stop_type_invalid"));
        assert!(errors.contains(&"stop_location_required"));
        assert!(errors.contains(&"stop_window_invalid"));
    }

    #[test]
    fn new_load_equipment_requirements_capture_validate_and_block_dispatch() {
        let mut draft = NewLoadDraft {
            equipment_type: " Reefer ".to_string(),
            equipment_length_ft: "53".to_string(),
            weight_lbs: "42000".to_string(),
            reefer_required: true,
            temperature_set_point: "28".to_string(),
            temperature_min: "-10".to_string(),
            temperature_max: "34".to_string(),
            temperature_unit: "F".to_string(),
            team_required: true,
            hazmat_required: true,
            hazmat_un_number: "UN1203".to_string(),
            hazmat_class: "3".to_string(),
            hazmat_packing_group: "II".to_string(),
            hazmat_quantity: "2 pallets".to_string(),
            hazmat_emergency_contact: "CHEMTREC 800-424-9300".to_string(),
            special_handling: "Food-grade trailer".to_string(),
            ..Default::default()
        };

        assert_eq!(
            new_load_equipment_errors(&draft),
            Vec::<&'static str>::new()
        );
        assert_eq!(
            new_load_equipment_payload(&draft),
            vec![
                ("equipment_type".to_string(), "Reefer".to_string()),
                ("length_ft".to_string(), "53".to_string()),
                ("weight_lbs".to_string(), "42000".to_string()),
                ("reefer_required".to_string(), "true".to_string()),
                ("temperature_set_point".to_string(), "28".to_string()),
                ("temperature_min".to_string(), "-10".to_string()),
                ("temperature_max".to_string(), "34".to_string()),
                ("temperature_unit".to_string(), "F".to_string()),
                ("team_required".to_string(), "true".to_string()),
                ("hazmat_required".to_string(), "true".to_string()),
                ("hazmat_un_number".to_string(), "UN1203".to_string()),
                ("hazmat_class".to_string(), "3".to_string()),
                ("hazmat_packing_group".to_string(), "II".to_string()),
                ("hazmat_quantity".to_string(), "2 pallets".to_string()),
                (
                    "hazmat_emergency_contact".to_string(),
                    "CHEMTREC 800-424-9300".to_string()
                ),
                (
                    "special_requirements".to_string(),
                    "Food-grade trailer".to_string()
                ),
            ]
        );
        assert_eq!(
            new_load_equipment_dispatch_blockers(&draft),
            Vec::<String>::new()
        );

        draft.equipment_type.clear();
        assert!(new_load_equipment_errors(&draft).contains(&"equipment_type_required"));
        assert!(new_load_equipment_dispatch_blockers(&draft)
            .contains(&"Equipment requirement incomplete".to_string()));
        draft.equipment_type = "Reefer".to_string();
        draft.hazmat_un_number.clear();
        draft.hazmat_class.clear();
        draft.hazmat_packing_group.clear();
        draft.hazmat_quantity.clear();
        draft.hazmat_emergency_contact.clear();
        assert_eq!(
            new_load_equipment_errors(&draft),
            vec![
                "hazmat_class_required",
                "hazmat_emergency_contact_required",
                "hazmat_packing_group_required",
                "hazmat_quantity_required",
                "hazmat_un_number_required",
            ]
        );
        assert!(new_load_equipment_dispatch_blockers(&draft)
            .contains(&"Hazmat compliance incomplete".to_string()));

        draft.hazmat_required = false;
        draft.hazmat_un_number = "UN1203".to_string();
        draft.hazmat_class = "3".to_string();
        draft.hazmat_packing_group = "II".to_string();
        draft.hazmat_quantity = "2 pallets".to_string();
        draft.hazmat_emergency_contact = "CHEMTREC".to_string();
        draft.temperature_set_point = "40".to_string();
        assert!(new_load_equipment_errors(&draft).contains(&"temperature_set_point_out_of_range"));

        draft.temperature_set_point.clear();
        assert!(new_load_equipment_errors(&draft).contains(&"temperature_set_point_required"));
        draft.temperature_set_point = "28".to_string();
        draft.temperature_unit = "K".to_string();
        assert!(new_load_equipment_errors(&draft).contains(&"temperature_unit_invalid"));
    }

    #[test]
    fn new_load_financial_entry_is_permissioned_and_uses_explicit_values_only() {
        let draft = NewLoadDraft {
            customer_rate: "2500.00".to_string(),
            carrier_cost: "1950.00".to_string(),
            fuel_surcharge: "125.50".to_string(),
            detention_expectation: "75.00".to_string(),
            layover_expectation: "250.00".to_string(),
            lumper_expectation: "40.00".to_string(),
            tolls_expectation: "18.25".to_string(),
            other_accessorial_expectation: "33.10".to_string(),
            accessorial_expectations: "Detention possible".to_string(),
            currency: "usd".to_string(),
            ..Default::default()
        };

        assert!(new_load_can_view_financials(&[
            "loads.accounting".to_string()
        ]));
        assert!(new_load_can_view_financials(&[
            "search.accounting".to_string()
        ]));
        assert!(!new_load_can_view_financials(&["loads.create".to_string()]));
        assert_eq!(
            new_load_financial_errors(&draft),
            Vec::<&'static str>::new()
        );
        assert_eq!(
            new_load_financial_payload(&draft, &["loads.accounting".to_string()]),
            vec![
                ("customer_rate".to_string(), "2500.00".to_string()),
                ("carrier_cost".to_string(), "1950.00".to_string()),
                ("fuel_surcharge".to_string(), "125.50".to_string()),
                ("detention_expectation".to_string(), "75.00".to_string()),
                ("layover_expectation".to_string(), "250.00".to_string()),
                ("lumper_expectation".to_string(), "40.00".to_string()),
                ("tolls_expectation".to_string(), "18.25".to_string()),
                (
                    "other_accessorial_expectation".to_string(),
                    "33.10".to_string()
                ),
                (
                    "accessorial_expectations".to_string(),
                    "Detention possible".to_string()
                ),
                ("currency".to_string(), "USD".to_string()),
            ]
        );
        assert!(new_load_financial_payload(&draft, &["loads.create".to_string()]).is_empty());
        assert_eq!(
            new_load_margin_preview(&draft, &["loads.accounting".to_string()]).as_deref(),
            Some("424.50 USD")
        );
        assert_eq!(
            new_load_margin_preview_label(&draft, &["loads.accounting".to_string()]),
            "424.50 USD non-posted"
        );

        let partial = NewLoadDraft {
            customer_rate: "2500.00".to_string(),
            currency: "USD".to_string(),
            ..Default::default()
        };
        assert_eq!(
            new_load_margin_preview(&partial, &["loads.accounting".to_string()]),
            None
        );
        assert_eq!(
            new_load_margin_preview_label(&partial, &["loads.accounting".to_string()]),
            "Not posted"
        );
        assert_eq!(
            new_load_margin_preview(&draft, &["loads.create".to_string()]),
            None
        );
        assert_eq!(
            new_load_margin_preview_label(&draft, &["loads.create".to_string()]),
            "Not permitted"
        );

        let invalid = NewLoadDraft {
            customer_rate: "2,500".to_string(),
            carrier_cost: "-1".to_string(),
            fuel_surcharge: "abc".to_string(),
            detention_expectation: "1,000".to_string(),
            layover_expectation: "-5".to_string(),
            lumper_expectation: "forty".to_string(),
            tolls_expectation: "3.999".to_string(),
            other_accessorial_expectation: "bad".to_string(),
            currency: "US".to_string(),
            ..Default::default()
        };
        assert_eq!(
            new_load_financial_errors(&invalid),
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
    fn new_load_carrier_assignment_preparation_allows_unassigned_and_blocks_unsafe_dispatch_ready()
    {
        let mut draft = NewLoadDraft {
            equipment_type: "Reefer".to_string(),
            carrier_assignment_state: "unassigned".to_string(),
            ..Default::default()
        };

        assert!(new_load_carrier_assignment_errors(&draft).is_empty());
        assert_eq!(
            new_load_carrier_assignment_payload(&draft),
            vec![(
                "carrier_assignment_state".to_string(),
                "unassigned".to_string()
            )]
        );

        draft.carrier = "Blue Line Logistics".to_string();
        draft.driver_contact = "driver@blue.test".to_string();
        draft.carrier_contact = "dispatch@blue.test".to_string();
        draft.carrier_equipment = "53 Reefer".to_string();
        draft.carrier_compliance_state = "eligible".to_string();
        draft.carrier_assignment_state = "dispatch_ready".to_string();

        assert!(new_load_carrier_assignment_errors(&draft).is_empty());
        assert_eq!(
            new_load_carrier_dispatch_blockers(&draft),
            Vec::<String>::new()
        );
        let payload = new_load_carrier_assignment_payload(&draft);
        assert!(payload.contains(&("carrier".to_string(), "Blue Line Logistics".to_string())));
        assert!(payload.contains(&(
            "carrier_contact".to_string(),
            "dispatch@blue.test".to_string()
        )));
        assert!(payload.contains(&("carrier_equipment".to_string(), "53 Reefer".to_string())));
        assert!(!payload.iter().any(|(key, _)| key.starts_with("stloads")));

        draft.carrier_equipment = "Dry Van".to_string();
        assert_eq!(
            new_load_carrier_assignment_errors(&draft),
            vec!["carrier_equipment_mismatch"]
        );
        assert_eq!(
            new_load_carrier_dispatch_blockers(&draft),
            vec!["Carrier equipment mismatch".to_string()]
        );

        draft.carrier_equipment = "53 Reefer".to_string();
        draft.carrier_compliance_state = "failed".to_string();
        assert_eq!(
            new_load_carrier_assignment_errors(&draft),
            vec!["carrier_compliance_failed"]
        );
        assert_eq!(
            new_load_carrier_dispatch_blockers(&draft),
            vec!["Carrier compliance failed".to_string()]
        );
    }

    #[test]
    fn new_load_document_readiness_captures_checklist_without_requiring_uploads() {
        let mut draft = NewLoadDraft {
            required_documents: "BOL, POD, rate confirmation, lumper, customer packet".to_string(),
            hazmat_required: true,
            ..Default::default()
        };
        let company_config = NewLoadRequirementConfig {
            required_documents: vec!["bol".to_string(), "pod".to_string()],
            action_rules: vec![NewLoadRequirementActionRule {
                action: "close".to_string(),
                required_documents: vec!["bol".to_string(), "pod".to_string()],
            }],
        };

        assert_eq!(
            new_load_document_requirements(&draft, Some(&company_config)),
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
            new_load_document_readiness_items(&draft, Some(&company_config)),
            vec![
                ("BOL".to_string(), "Waiting on customer".to_string()),
                (
                    "Rate confirmation".to_string(),
                    "Waiting on carrier".to_string()
                ),
                (
                    "Customer confirmation".to_string(),
                    "Waiting on customer".to_string()
                ),
                ("POD".to_string(), "Available after delivery".to_string()),
                (
                    "Invoice packet".to_string(),
                    "Available after billing review".to_string()
                ),
                (
                    "Lumper receipt".to_string(),
                    "Waiting on customer".to_string()
                ),
                (
                    "Customer Packet".to_string(),
                    "Waiting on customer".to_string()
                ),
                (
                    "Hazmat certification".to_string(),
                    "Waiting on customer".to_string()
                ),
            ]
        );
        assert!(new_load_document_errors(&draft).is_empty());
        assert!(new_load_document_dispatch_blockers(&draft).is_empty());
        assert_eq!(
            new_load_document_payload(&draft, Some(&company_config)),
            vec![
                (
                    "required_documents".to_string(),
                    "bol,pod,rate_confirmation,lumper_receipt,customer_packet,hazmat_certification"
                        .to_string()
                ),
                ("document_readiness".to_string(), "pending".to_string()),
                (
                    "document_route".to_string(),
                    "GET /api/loadboard/loads/:id/documents".to_string()
                ),
            ]
        );
        assert_eq!(
            new_load_document_requirements_plan().route,
            "/api/loadboard/loads/requirements"
        );
        assert_eq!(
            new_load_document_post_create_routes(),
            vec![
                "GET /api/loadboard/loads/:id/documents",
                "POST /api/loadboard/loads/:id/documents",
                "PATCH /api/loadboard/loads/:id/documents/:document_id",
                "DELETE /api/loadboard/loads/:id/documents/:document_id",
            ]
        );

        draft.document_upload_required = true;
        assert!(new_load_document_errors(&draft).is_empty());
        assert!(new_load_document_dispatch_blockers(&draft).is_empty());

        let blank = NewLoadDraft::default();
        assert_eq!(
            new_load_document_requirements(&blank, Some(&company_config)),
            vec!["bol", "pod"]
        );

        let blocked = NewLoadDraft {
            required_documents: "BOL, ../../../secret".to_string(),
            ..Default::default()
        };
        assert_eq!(
            new_load_document_readiness_items(&blocked, Some(&company_config)),
            vec![
                ("BOL".to_string(), "Waiting on customer".to_string()),
                (
                    "Rate confirmation".to_string(),
                    "Waiting on carrier".to_string()
                ),
                (
                    "Customer confirmation".to_string(),
                    "Waiting on customer".to_string()
                ),
                ("POD".to_string(), "Available after delivery".to_string()),
                (
                    "Invoice packet".to_string(),
                    "Available after billing review".to_string()
                ),
            ]
        );
        assert_eq!(
            new_load_document_errors(&blocked),
            vec!["invalid_required_document_type"]
        );

        let default_blank = NewLoadDraft::default();
        assert_eq!(
            new_load_document_requirements(&default_blank, None),
            vec!["bol", "pod", "rate_confirmation"]
        );
    }

    #[test]
    fn new_load_documents_use_generated_workflow_without_upload_only_copy() {
        let mut draft = NewLoadDraft {
            load_number: "SBR-1001".to_string(),
            customer: "Atlas Foods".to_string(),
            customer_contact: "Ops Desk".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Atlanta, GA".to_string(),
            pickup_window: "2026-06-08T08:00:00-05:00".to_string(),
            delivery_window: "2026-06-09T13:00:00-04:00".to_string(),
            equipment_type: "53 Reefer".to_string(),
            required_documents: "BOL, customer confirmation".to_string(),
            customer_rate: "2400.00".to_string(),
            carrier_cost: "1900.00".to_string(),
            ..Default::default()
        };

        let company_config = NewLoadRequirementConfig {
            required_documents: vec![
                "bol".to_string(),
                "pod".to_string(),
                "rate_confirmation".to_string(),
            ],
            action_rules: Vec::new(),
        };
        let items = new_load_generated_document_rows(&draft, Some(&company_config));
        let pairs = items
            .iter()
            .map(|item| (item.label.as_str(), item.state))
            .collect::<Vec<_>>();

        assert_eq!(
            pairs,
            vec![
                ("BOL", "Ready"),
                ("Rate confirmation", "Waiting on carrier"),
                ("Customer confirmation", "Ready"),
                ("POD", "Available after delivery"),
                ("Invoice packet", "Ready"),
            ]
        );
        assert!(items.iter().all(|item| {
            matches!(
                item.state,
                "Waiting on customer"
                    | "Waiting on carrier"
                    | "Waiting on stops"
                    | "Ready"
                    | "Generated"
                    | "Needs review"
                    | "Available after delivery"
                    | "Available after billing review"
            )
        }));
        assert!(items
            .iter()
            .all(|item| !matches!(item.state, "Required" | "Optional" | "Blocked")));

        draft.carrier = "Blue Line Logistics".to_string();
        draft.carrier_assignment_state = "dispatch_ready".to_string();
        let assigned = new_load_generated_document_rows(&draft, Some(&company_config));
        assert!(assigned
            .iter()
            .any(|item| item.label == "Rate confirmation" && item.state == "Ready"));

        let source = include_str!("loads.rs");
        let panel_start = source
            .find("id=\"new-load-documents\"")
            .expect("documents panel source exists");
        let panel_end = source[panel_start..]
            .find("id=\"new-load-notes\"")
            .map(|offset| panel_start + offset)
            .expect("documents panel boundary exists");
        let panel = &source[panel_start..panel_end];
        assert!(!panel.contains("Upload before create"));
        assert!(!panel.contains("Required documents"));
        assert!(!panel.contains("type=\"checkbox\""));
        assert!(!panel.contains("document_upload_required"));
        assert!(panel.contains("Generated documents"));
        assert!(panel.contains("Document"));
        assert!(panel.contains("Source"));
        assert!(panel.contains("Status"));
        assert!(panel.contains("Last updated"));
        assert!(panel.contains("Actions"));
    }

    #[test]
    fn new_load_document_readiness_panel_has_professional_table_layout_and_disabled_reasons() {
        let blocked = NewLoadDraft {
            required_documents: "BOL, POD".to_string(),
            ..Default::default()
        };
        let rows = new_load_generated_document_rows(&blocked, None);
        let bol = rows
            .iter()
            .find(|row| row.kind == "bol")
            .expect("BOL row exists");
        assert_eq!(bol.action, "Finish customer");
        assert_eq!(bol.disabled_reason, "Enter customer and lane details first");

        let ready = NewLoadDraft {
            load_number: "SBR-1001".to_string(),
            customer: "Atlas Foods".to_string(),
            customer_contact: "Ops Desk".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Atlanta, GA".to_string(),
            pickup_window: "2026-06-08T08:00:00-05:00".to_string(),
            delivery_window: "2026-06-09T13:00:00-04:00".to_string(),
            equipment_type: "53 Reefer".to_string(),
            required_documents: "BOL, POD".to_string(),
            ..Default::default()
        };
        let ready_rows = new_load_generated_document_rows(&ready, None);
        let ready_bol = ready_rows
            .iter()
            .find(|row| row.kind == "bol")
            .expect("ready BOL row exists");
        assert_eq!(ready_bol.action, "Preview");
        assert_eq!(ready_bol.disabled_reason, "");

        let source = include_str!("loads.rs");
        let panel_start = source
            .find("id=\"new-load-documents\"")
            .expect("documents panel source exists");
        let panel_end = source[panel_start..]
            .find("id=\"new-load-notes\"")
            .map(|offset| panel_start + offset)
            .expect("documents panel boundary exists");
        let panel = &source[panel_start..panel_end];
        assert!(panel.contains("new-load-generated-documents"));
        assert!(panel.contains("title=preview_disabled_reason"));
        assert!(panel.contains("aria-label=preview_button_label"));
        assert!(panel.contains("data-document-state=row.state"));
        assert!(!panel.contains("card"));

        let styles = include_str!("../../styles.css");
        assert!(styles.contains(".new-load-generated-documents div"));
        assert!(styles.contains("grid-template-columns: minmax(140px, 1.1fr) minmax(130px, 0.9fr) minmax(150px, 1fr) minmax(130px, 0.8fr) minmax(150px, 0.9fr);"));
        assert!(styles.contains(".new-load-generated-documents span"));
        assert!(styles.contains("min-height: 38px;"));
        assert!(styles.contains(".new-load-generated-documents button:disabled"));
        assert!(styles.contains("@media (max-width: 760px)"));
    }

    #[test]
    fn new_load_document_preview_generation_is_draft_scoped_redacted_and_stale_aware() {
        let mut draft = NewLoadDraft {
            load_number: "SBR-1001".to_string(),
            customer: "Atlas Foods".to_string(),
            customer_contact: "jane.customer@example.com 555-111-2222".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Atlanta, GA".to_string(),
            pickup_window: "2026-06-08T08:00:00-05:00".to_string(),
            delivery_window: "2026-06-09T13:00:00-04:00".to_string(),
            equipment_type: "53 Reefer".to_string(),
            carrier: "Blue Line Logistics".to_string(),
            carrier_assignment_state: "dispatch_ready".to_string(),
            customer_rate: "2400.00".to_string(),
            carrier_cost: "1900.00".to_string(),
            internal_notes: "Do not expose margin or private note.".to_string(),
            required_documents: "BOL, rate confirmation, customer packet".to_string(),
            ..Default::default()
        };

        let company_config = NewLoadRequirementConfig {
            required_documents: vec![
                "bol".to_string(),
                "pod".to_string(),
                "rate_confirmation".to_string(),
            ],
            action_rules: Vec::new(),
        };

        let preview = new_load_generate_document_preview(
            &mut draft,
            "rate_confirmation",
            &["loads.create".to_string(), "loads.documents".to_string()],
            Some(&company_config),
        )
        .expect("operator can preview rate confirmation without accounting permission");

        assert_eq!(preview.document_kind, "rate_confirmation");
        assert_eq!(preview.label, "Rate confirmation");
        assert_eq!(
            preview.preview_route,
            "/loads/new#document-preview-rate_confirmation"
        );
        assert_eq!(preview.state, "Draft preview");
        assert!(preview.financial_values_redacted);
        assert!(preview.restricted_values_redacted);
        assert!(!preview.final_document_created);
        assert_eq!(draft.document_previews.len(), 1);
        assert_eq!(
            new_load_document_preview_status(&draft, "rate_confirmation"),
            "Preview current"
        );
        let encoded = encode_new_load_draft(&draft);
        assert!(encoded.contains("\"document_previews\""));
        let preview_json = serde_json::to_string(&draft.document_previews).unwrap();
        assert!(!preview_json.contains("2400.00"));
        assert!(!preview_json.contains("1900.00"));
        assert!(!preview_json.contains("Do not expose margin"));
        assert!(!preview_json.contains("jane.customer@example.com"));
        assert!(!preview_json.contains("555-111-2222"));

        draft.customer = "Atlas Foods Updated".to_string();
        assert_eq!(
            new_load_document_preview_status(&draft, "rate_confirmation"),
            "Preview stale"
        );

        let accounting_preview = new_load_generate_document_preview(
            &mut draft,
            "rate_confirmation",
            &[
                "loads.create".to_string(),
                "loads.documents".to_string(),
                "loads.accounting".to_string(),
            ],
            Some(&company_config),
        )
        .expect("accounting user can preview permitted financial summary");
        assert!(!accounting_preview.financial_values_redacted);
        assert!(accounting_preview.restricted_values_redacted);

        assert_eq!(
            new_load_generate_document_preview(
                &mut draft,
                "customer_packet",
                &["loads.create".to_string(), "loads.documents".to_string()],
                Some(&company_config),
            )
            .unwrap_err(),
            "document_template_missing"
        );
    }

    #[test]
    fn new_load_generated_documents_are_saved_versioned_and_visible_after_create() {
        let draft = NewLoadDraft {
            load_number: "SBR-1001".to_string(),
            customer_id: "customer-1".to_string(),
            customer: "Atlas Foods".to_string(),
            customer_contact: "ops@atlas.test".to_string(),
            po_number: "PO-1001".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Atlanta, GA".to_string(),
            pickup_window: "2026-06-08T08:00:00-05:00".to_string(),
            delivery_window: "2026-06-09T13:00:00-04:00".to_string(),
            equipment_type: "53 Reefer".to_string(),
            carrier_id: "carrier-1".to_string(),
            carrier: "Blue Line Logistics".to_string(),
            carrier_assignment_state: "dispatch_ready".to_string(),
            carrier_equipment: "53 Reefer".to_string(),
            carrier_compliance_state: "eligible".to_string(),
            required_documents: "BOL, rate confirmation".to_string(),
            customer_rate: "2400.00".to_string(),
            carrier_cost: "1900.00".to_string(),
            internal_notes: "private margin note".to_string(),
            ..Default::default()
        };
        let permissions = vec![
            "loads.create".to_string(),
            "loads.documents".to_string(),
            "loads.accounting".to_string(),
        ];
        let config = NewLoadRequirementConfig {
            required_documents: vec!["bol".to_string(), "pod".to_string()],
            action_rules: Vec::new(),
        };

        let plan = new_load_create_submission_plan_with_documents(
            &draft,
            &permissions,
            "idem-1".to_string(),
            Some(&config),
        )
        .unwrap_or_else(|error| {
            panic!(
                "ready draft can include generated document persistence: {error}; blockers: {:?}",
                new_load_validation_blockers(&draft, &permissions)
            )
        });
        let generated = plan
            .body
            .get("generated_documents")
            .and_then(|value| value.as_array())
            .expect("create payload includes generated document records");

        assert!(generated.iter().any(|document| {
            document["document_kind"] == "bol"
                && document["template_id"] == "new-load-bol-v1"
                && document["version"] == 1
                && document["state"] == "ready_to_generate"
                && document["visibility_route"] == "/documents?entity_type=load&entity_id=:load_id"
        }));
        assert!(generated.iter().any(|document| {
            document["document_kind"] == "rate_confirmation"
                && document["customer_id"] == "customer-1"
                && document["carrier_id"] == "carrier-1"
                && document["duplicate_policy"] == "new_version_requires_reason"
        }));

        let generated_json = serde_json::to_string(generated).unwrap();
        assert!(!generated_json.contains("private margin note"));
        assert!(!generated_json.contains("1900.00"));
        assert!(!generated_json.contains("ops@atlas.test"));

        let records = new_load_generated_document_library_records(
            "load-1",
            "audit-1",
            &draft,
            &permissions,
            Some(&config),
        )
        .expect("generated records can be materialized after load create");
        assert!(records.iter().all(|record| record.load_id == "load-1"));
        assert!(records
            .iter()
            .all(|record| record.audit_reference == "audit-1"));
        assert!(records.iter().all(|record| record.version == 1));
        assert!(records
            .iter()
            .all(|record| record.documents_tab_route
                == "/documents?entity_type=load&entity_id=load-1"));

        let duplicate =
            new_load_generated_document_duplicate_decision(&records, "bol", None, &permissions);
        assert_eq!(
            duplicate.unwrap_err(),
            "document_generation_reason_required"
        );
        let versioned = new_load_generated_document_duplicate_decision(
            &records,
            "bol",
            Some("customer revised pickup window"),
            &permissions,
        )
        .expect("reasoned regeneration creates a new version");
        assert_eq!(versioned.next_version, 2);
        assert_eq!(versioned.reason, "customer revised pickup window");

        let other_company_records = new_load_generated_document_library_records(
            "other-load",
            "audit-2",
            &draft,
            &permissions,
            Some(&config),
        )
        .expect("other tenant records can be modeled separately");
        assert!(new_load_generated_documents_visible_for_load(
            &records, "load-1"
        ));
        assert!(!new_load_generated_documents_visible_for_load(
            &other_company_records,
            "load-1"
        ));
    }

    #[test]
    fn new_load_generated_document_exports_are_permissioned_formatted_and_redacted() {
        let draft = NewLoadDraft {
            load_number: "SBR 1001".to_string(),
            customer_id: "customer-1".to_string(),
            customer: "Atlas Foods LLC".to_string(),
            customer_contact: "ops@atlas.test 555-111-2222".to_string(),
            po_number: "PO-1001".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Atlanta, GA".to_string(),
            pickup_window: "2026-06-08T08:00:00-05:00".to_string(),
            delivery_window: "2026-06-09T13:00:00-04:00".to_string(),
            equipment_type: "53 Reefer".to_string(),
            carrier_id: "carrier-1".to_string(),
            carrier: "Blue Line Logistics".to_string(),
            carrier_assignment_state: "dispatch_ready".to_string(),
            carrier_equipment: "53 Reefer".to_string(),
            carrier_compliance_state: "eligible".to_string(),
            required_documents: "BOL, rate confirmation".to_string(),
            customer_rate: "2400.00".to_string(),
            carrier_cost: "1900.00".to_string(),
            internal_notes: "private margin note".to_string(),
            ..Default::default()
        };
        let document_permissions = vec![
            "loads.create".to_string(),
            "loads.documents".to_string(),
            "loads.accounting".to_string(),
            "loads.export".to_string(),
        ];
        let config = NewLoadRequirementConfig {
            required_documents: vec!["bol".to_string(), "pod".to_string()],
            action_rules: Vec::new(),
        };
        let records = new_load_generated_document_library_records(
            "load-1",
            "audit-1",
            &draft,
            &document_permissions,
            Some(&config),
        )
        .expect("generated documents can be exported after create");

        let bol_pdf = new_load_generated_document_export_action(
            &records,
            "bol",
            "pdf",
            &draft,
            &document_permissions,
        )
        .expect("BOL PDF export is available");
        assert_eq!(bol_pdf.method, "POST");
        assert_eq!(
            bol_pdf.route,
            "/api/loadboard/loads/load-1/documents/bol/export?format=pdf"
        );
        let bol_timestamp = new_load_export_timestamp_slug(
            &records
                .iter()
                .find(|record| record.document_kind == "bol")
                .expect("BOL record exists")
                .created_at,
        );
        assert_eq!(
            bol_pdf.filename,
            format!("sbr-1001_atlas-foods-llc_bol_v1_{bol_timestamp}.pdf")
        );
        assert_eq!(bol_pdf.content_type, "application/pdf");
        assert_eq!(
            bol_pdf.content_disposition,
            format!("attachment; filename=\"{}\"", bol_pdf.filename)
        );
        assert!(bol_pdf.enabled);
        assert!(!bol_pdf.redacted);

        let rate_docx = new_load_generated_document_export_action(
            &records,
            "rate_confirmation",
            "docx",
            &draft,
            &document_permissions,
        )
        .expect("rate confirmation DOCX export is available");
        assert_eq!(
            rate_docx.content_type,
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
        );
        assert_eq!(
            rate_docx.filename,
            format!(
                "sbr-1001_atlas-foods-llc_rate-confirmation_v1_{}.docx",
                new_load_export_timestamp_slug(
                    &records
                        .iter()
                        .find(|record| record.document_kind == "rate_confirmation")
                        .expect("rate confirmation record exists")
                        .created_at
                )
            )
        );

        let redacted = new_load_generated_document_export_action(
            &records,
            "rate_confirmation",
            "pdf",
            &draft,
            &["loads.documents".to_string(), "loads.export".to_string()],
        )
        .expect("non-accounting operator can export with financial redaction");
        assert!(redacted.redacted);
        let redacted_json = serde_json::to_string(&redacted).unwrap();
        assert!(!redacted_json.contains("2400.00"));
        assert!(!redacted_json.contains("1900.00"));
        assert!(!redacted_json.contains("ops@atlas.test"));
        assert!(!redacted_json.contains("private margin note"));

        assert_eq!(
            new_load_generated_document_export_action(
                &records,
                "bol",
                "xlsx",
                &draft,
                &document_permissions,
            )
            .unwrap_err(),
            "document_export_format_unsupported"
        );
        assert_eq!(
            new_load_generated_document_export_action(
                &records,
                "bol",
                "pdf",
                &draft,
                &["loads.documents".to_string()],
            )
            .unwrap_err(),
            "document_export_not_permitted"
        );

        let packet = new_load_generated_document_packet_export_action(
            &records,
            "pdf",
            &draft,
            &document_permissions,
        )
        .expect("ready generated documents can export as a packet");
        assert_eq!(
            packet.route,
            "/api/loadboard/loads/load-1/documents/export-packet?format=pdf"
        );
        assert_eq!(
            packet.filename,
            format!(
                "sbr-1001_atlas-foods-llc_generated-documents_packet_{}.pdf",
                new_load_export_timestamp_slug(&records[0].created_at)
            )
        );
        assert_eq!(packet.content_type, "application/pdf");
        assert_eq!(packet.document_count, records.len());

        let empty_packet = new_load_generated_document_packet_export_empty_state(
            &[],
            "pdf",
            &draft,
            &document_permissions,
        );
        assert_eq!(empty_packet.state, "No generated documents ready");
        assert!(!empty_packet.enabled);
    }

    #[test]
    fn new_load_generated_document_audit_trail_is_redacted_permissioned_and_history_safe() {
        let draft = NewLoadDraft {
            load_number: "SBR 1001".to_string(),
            customer_id: "customer-1".to_string(),
            customer: "Atlas Foods LLC".to_string(),
            customer_contact: "ops@atlas.test 555-111-2222".to_string(),
            po_number: "PO-1001".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Atlanta, GA".to_string(),
            pickup_window: "2026-06-08T08:00:00-05:00".to_string(),
            delivery_window: "2026-06-09T13:00:00-04:00".to_string(),
            equipment_type: "53 Reefer".to_string(),
            carrier_id: "carrier-1".to_string(),
            carrier: "Blue Line Logistics".to_string(),
            carrier_assignment_state: "dispatch_ready".to_string(),
            carrier_equipment: "53 Reefer".to_string(),
            carrier_compliance_state: "eligible".to_string(),
            carrier_contact: "dispatch@blueline.test".to_string(),
            driver_contact: "Driver 555-333-4444".to_string(),
            required_documents: "BOL, rate confirmation".to_string(),
            customer_rate: "2400.00".to_string(),
            carrier_cost: "1900.00".to_string(),
            internal_notes: "private margin note".to_string(),
            ..Default::default()
        };
        let document_permissions = vec![
            "loads.create".to_string(),
            "loads.documents".to_string(),
            "loads.accounting".to_string(),
            "loads.export".to_string(),
        ];
        let records = new_load_generated_document_library_records(
            "load-1",
            "audit-1",
            &draft,
            &document_permissions,
            None,
        )
        .expect("generated documents have audit references");
        let bol_record = records
            .iter()
            .find(|record| record.document_kind == "bol")
            .expect("BOL record exists");

        for action in new_load_generated_document_audit_actions() {
            let event = new_load_generated_document_audit_event(
                action,
                &draft,
                Some(bol_record),
                "bol",
                "operator-1",
                "company-1",
                Some("operator requested document action"),
                "corr-1",
                &document_permissions,
            )
            .expect("permitted operators can create generated document audit events");
            assert_eq!(event.actor, "operator-1");
            assert_eq!(event.company, "company-1");
            assert_eq!(event.document_kind, "bol");
            assert_eq!(event.template_id.as_deref(), Some("new-load-bol-v1"));
            assert_eq!(event.version, Some(1));
            assert_eq!(event.load_id.as_deref(), Some("load-1"));
            assert_eq!(event.correlation_id, "corr-1");
            assert!(event
                .changed_source_fields
                .contains(&"load_number".to_string()));
            assert!(event.changed_source_fields.contains(&"lane".to_string()));

            let payload = serde_json::to_string(&event).unwrap();
            for restricted in [
                "ops@atlas.test",
                "555-111-2222",
                "dispatch@blueline.test",
                "555-333-4444",
                "2400.00",
                "1900.00",
                "private margin note",
                "margin",
                "cookie",
                "credential",
            ] {
                assert!(
                    !payload.contains(restricted),
                    "audit event leaked restricted value {restricted}"
                );
            }
        }

        assert_eq!(
            new_load_generated_document_audit_event(
                "export",
                &draft,
                Some(bol_record),
                "bol",
                "operator-1",
                "company-1",
                Some("operator requested document action"),
                "corr-1",
                &["loads.documents".to_string()],
            )
            .unwrap_err(),
            "document_audit_not_permitted"
        );

        let history_events = vec![
            new_load_generated_document_audit_event(
                "preview",
                &draft,
                None,
                "bol",
                "operator-1",
                "company-1",
                Some("previewed before create"),
                "corr-preview",
                &document_permissions,
            )
            .expect("preview audit can be created before load id exists"),
            new_load_generated_document_audit_event(
                "export",
                &draft,
                Some(bol_record),
                "bol",
                "operator-1",
                "company-1",
                Some("exported for dispatch"),
                "corr-export",
                &document_permissions,
            )
            .expect("export audit can be created after load exists"),
        ];
        let history = new_load_generated_document_history(&history_events, &document_permissions)
            .expect("permitted operators can see safe generated document history");
        assert_eq!(history.len(), 2);
        assert_eq!(history[0].action, "preview");
        assert_eq!(history[0].route, "/loads/new#generated-documents");
        assert_eq!(
            history[1].route,
            "/api/loadboard/loads/load-1/documents/bol/export"
        );
        let history_payload = serde_json::to_string(&history).unwrap();
        assert!(!history_payload.contains("ops@atlas.test"));
        assert!(!history_payload.contains("2400.00"));
        assert!(!history_payload.contains("private margin note"));
        assert_eq!(
            new_load_generated_document_history(&history_events, &["loads.create".to_string()])
                .unwrap_err(),
            "document_history_not_permitted"
        );
    }

    #[test]
    fn new_load_validation_review_separates_blockers_warnings_and_submit_state() {
        let mut draft = NewLoadDraft {
            load_number: "SBR-200".to_string(),
            customer: "Saber Customer".to_string(),
            customer_contact: "ops@saber.test".to_string(),
            po_number: "PO-200".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Austin, TX".to_string(),
            pickup_window: "2026-05-25T08:00".to_string(),
            delivery_window: "2026-05-25T14:00".to_string(),
            equipment_type: "Dry Van".to_string(),
            carrier_assignment_state: "unassigned".to_string(),
            ..Default::default()
        };
        let permissions = vec!["loads.create".to_string()];

        let warnings = new_load_validation_warning_codes(&draft, &permissions);
        assert!(warnings.contains(&"carrier_unassigned".to_string()));
        assert!(!new_load_submit_disabled(&draft, &permissions));

        draft.customer.clear();
        let blockers = new_load_validation_blocker_codes(&draft, &permissions);
        assert!(blockers.contains(&"customer_required".to_string()));
        assert_eq!(
            new_load_field_error_code(&draft, &permissions, "customer"),
            Some("customer_required")
        );
        assert!(new_load_submit_disabled(&draft, &permissions));

        let review = new_load_review_items(&draft, &permissions);
        assert!(review.iter().any(|item| {
            item.section == "Customer"
                && item.field == "customer"
                && item.code == "customer_required"
                && item.severity == "blocker"
        }));

        draft.customer = "Saber Customer".to_string();
        draft.customer_contact.clear();
        draft.pickup_window.clear();
        draft.delivery_window.clear();
        draft.equipment_type.clear();
        let blockers = new_load_validation_blocker_codes(&draft, &permissions);
        for code in [
            "contact_required",
            "pickup_at_required",
            "delivery_at_required",
            "equipment_type_required",
        ] {
            assert!(blockers.contains(&code.to_string()));
        }
        let review = new_load_review_items(&draft, &permissions);
        assert!(review.iter().any(|item| {
            item.section == "Lane"
                && item.field == "pickup_window"
                && item.code == "pickup_at_required"
                && item.severity == "blocker"
        }));
    }

    #[test]
    fn new_load_review_copy_is_plain_english_for_operators() {
        let draft = NewLoadDraft::default();
        let permissions = vec![
            "loads.create".to_string(),
            "loads.accounting".to_string(),
            "loads.documents".to_string(),
        ];
        let items = new_load_review_items(&draft, &permissions);

        assert_eq!(
            new_load_review_status_label(&draft, &permissions),
            "Needs 9 items | 4 notes"
        );
        assert!(items.iter().any(|item| {
            item.code == "customer_required"
                && new_load_review_issue_label(item.code) == "Enter a customer."
        }));
        assert!(items.iter().any(|item| {
            item.code == "pickup_at_required"
                && new_load_review_issue_label(item.code) == "Choose a pickup time."
        }));
        assert!(items.iter().any(|item| {
            item.code == "equipment_type_required"
                && new_load_review_issue_label(item.code) == "Add equipment type."
        }));
        assert!(items.iter().any(|item| {
            item.code == "carrier_unassigned"
                && new_load_review_issue_label(item.code) == "Carrier can be assigned later."
        }));
        assert!(new_load_issue_list_is_operator_facing(&items));
        assert!(!items
            .iter()
            .map(|item| new_load_review_issue_label(item.code))
            .any(|label| label.contains("POST /api") || label.contains("customer_required")));
    }

    #[test]
    fn new_load_review_diff_shows_entered_values_without_blank_rows() {
        let draft = NewLoadDraft {
            load_number: "SBR-500".to_string(),
            customer: "Saber Customer".to_string(),
            customer_contact: "ops@saber.test".to_string(),
            po_number: "PO-500".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Austin, TX".to_string(),
            pickup_window: "2026-05-25T08:00".to_string(),
            delivery_window: "2026-05-25T14:00".to_string(),
            equipment_type: "Dry Van".to_string(),
            weight_lbs: "42000".to_string(),
            customer_rate: "2500.00".to_string(),
            carrier_cost: "1900.00".to_string(),
            carrier: "Blue Line Transport".to_string(),
            carrier_assignment_state: "selected".to_string(),
            required_documents: "BOL, POD".to_string(),
            internal_notes: "Dispatch only note".to_string(),
            ..Default::default()
        };
        let permissions = vec![
            "loads.create".to_string(),
            "loads.accounting".to_string(),
            "loads.documents".to_string(),
        ];

        let rows = new_load_review_diff_rows(&draft, &permissions, None);
        assert!(rows.iter().all(|row| !row.value.trim().is_empty()));
        assert!(rows
            .iter()
            .any(|row| row.section == "Identity" && row.label == "Load" && row.value == "SBR-500"));
        assert!(rows.iter().any(|row| row.section == "Customer"
            && row.label == "Customer"
            && row.value == "Saber Customer"));
        assert!(rows.iter().any(|row| row.section == "Lane"
            && row.label == "Lane"
            && row.value == "Dallas, TX -> Austin, TX"));
        assert!(rows.iter().any(|row| row.section == "Equipment"
            && row.label == "Equipment"
            && row.value == "Dry Van"));
        assert!(rows.iter().any(|row| row.section == "Financials"
            && row.label == "Margin"
            && row.value == "600.00 USD non-posted"));
        assert!(rows.iter().any(|row| row.section == "Carrier"
            && row.label == "Carrier"
            && row.value == "Blue Line Transport"));
        assert!(rows.iter().any(|row| row.section == "Documents"
            && row.label == "Required"
            && row.value == "BOL, POD"));
        assert!(rows.iter().all(|row| row.label != "Billing contact"));

        let restricted_rows =
            new_load_review_diff_rows(&draft, &["loads.create".to_string()], None);
        assert!(restricted_rows
            .iter()
            .all(|row| row.section != "Financials" && row.section != "Documents"));
    }

    #[test]
    fn new_load_create_submission_plan_uses_route_headers_and_sanitized_payload() {
        let draft = NewLoadDraft {
            create_idempotency_key: " idem-300 ".to_string(),
            load_number: " SBR-300 ".to_string(),
            customer_id: "550e8400-e29b-41d4-a716-446655440000".to_string(),
            customer: " Saber Customer ".to_string(),
            customer_contact: " ops@saber.test ".to_string(),
            po_number: " PO-300 ".to_string(),
            origin: " Dallas, TX ".to_string(),
            destination: " Austin, TX ".to_string(),
            pickup_window: "2026-05-25T08:00".to_string(),
            delivery_window: "2026-05-25T14:00".to_string(),
            equipment_type: "Reefer".to_string(),
            equipment_length_ft: "53".to_string(),
            weight_lbs: "42000".to_string(),
            hazmat_required: true,
            hazmat_un_number: "UN1203".to_string(),
            hazmat_class: "3".to_string(),
            hazmat_packing_group: "II".to_string(),
            hazmat_quantity: "1 drum".to_string(),
            hazmat_emergency_contact: "CHEMTREC".to_string(),
            required_documents: "BOL, POD".to_string(),
            customer_rate: "2500.00".to_string(),
            carrier_cost: "1900.00".to_string(),
            internal_notes: "Do not submit this browser-only note".to_string(),
            ..Default::default()
        };
        let permissions = vec![
            "loads.create".to_string(),
            "loads.accounting".to_string(),
            "loads.documents".to_string(),
        ];

        let plan =
            new_load_create_submission_plan(&draft, &permissions, "idem-300".to_string()).unwrap();

        assert_eq!(plan.route, "/api/loadboard/loads");
        assert_eq!(plan.method, "POST");
        assert_eq!(plan.csrf_header, ("x-sabertms-csrf", "loads.v1"));
        assert_eq!(
            plan.idempotency_header,
            ("idempotency-key", "idem-300".to_string())
        );
        assert_eq!(plan.body["load_number"], "SBR-300");
        assert_eq!(plan.body["status"], "entered");
        assert_eq!(
            plan.body["customer_id"],
            "550e8400-e29b-41d4-a716-446655440000"
        );
        assert_eq!(plan.body["customer"], "Saber Customer");
        assert_eq!(plan.body["origin"], "Dallas, TX");
        assert_eq!(plan.body["destination"], "Austin, TX");
        assert_eq!(plan.body["length_ft"], 53);
        assert_eq!(plan.body["weight_lbs"], 42000);
        assert_eq!(plan.body["hazmat_required"], true);
        assert_eq!(plan.body["customer_rate"], "2500.00");
        assert_eq!(plan.body["carrier_cost"], "1900.00");
        assert_eq!(plan.body["references"][0], "PO PO-300");
        assert_eq!(plan.body["required_documents"][0], "bol");
        assert!(plan.body.get("internal_notes").is_none());
        assert!(plan
            .body
            .as_object()
            .unwrap()
            .keys()
            .all(|key| !key.starts_with("stloads")));

        assert_eq!(
            new_load_success_route_target(&serde_json::json!({ "id": "load-300" })).as_deref(),
            Some("/loads/load-300")
        );
        assert_eq!(
            new_load_failure_message(
                409,
                Some(&serde_json::json!({ "error": "duplicate_load_number" }))
            ),
            "409 duplicate_load_number"
        );
    }

    #[test]
    fn new_load_observability_events_are_sanitized_and_route_owned() {
        let draft = NewLoadDraft {
            load_number: "SBR-SECRET".to_string(),
            customer: "Sensitive Customer".to_string(),
            customer_contact: "ops@sensitive.example".to_string(),
            custom_references: "SECRET-REF".to_string(),
            internal_notes: "password token bearer".to_string(),
            source_record_id: "tender-obs".to_string(),
            source_record_label: "Sensitive Tender".to_string(),
            intake_mode: "customer_tender".to_string(),
            ..Default::default()
        };
        let permissions = vec!["loads.create".to_string()];

        for required in [
            "new_load.open",
            "new_load.validation",
            "new_load.create_attempt",
            "new_load.create_success",
            "new_load.create_failure",
            "new_load.discard",
            "new_load.recover_draft",
        ] {
            assert!(new_load_observability_event_names().contains(&required));
        }

        let event = new_load_client_observability_event(
            "new_load.create_attempt",
            "corr-obs-1",
            "/api/loadboard/loads/tenders/tender-obs/accept",
            &draft,
            &permissions,
            "attempt",
            true,
        );

        assert_eq!(event["event"], "new_load.create_attempt");
        assert_eq!(event["correlation_id"], "corr-obs-1");
        assert_eq!(
            event["route"],
            "/api/loadboard/loads/tenders/tender-obs/accept"
        );
        assert_eq!(event["source_mode"], "customer_tender");
        assert_eq!(event["creates_backend_row"], true);
        assert_eq!(event["outcome"], "attempt");
        assert!(event["field_count"].as_u64().unwrap() > 0);
        assert!(event.get("load_number").is_none());
        assert!(event.get("customer").is_none());
        assert!(event.get("internal_notes").is_none());

        let encoded = event.to_string();
        for forbidden in [
            "SBR-SECRET",
            "Sensitive Customer",
            "ops@sensitive.example",
            "SECRET-REF",
            "password",
            "token",
            "bearer",
        ] {
            assert!(!encoded.contains(forbidden), "leaked {forbidden}");
        }
    }

    #[test]
    fn new_load_customer_lookup_uses_real_customer_route_and_preserves_selected_id() {
        let plan = new_load_customer_lookup_plan(" Saber ");
        assert_eq!(plan.route, "/api/customers?q=Saber&limit=8");
        assert_eq!(plan.state, "ready");

        let too_short = new_load_customer_lookup_plan("S");
        assert_eq!(too_short.route, "/api/customers?q=&limit=8");
        assert_eq!(too_short.state, "empty");

        let selected = NewLoadCustomerLookupRecord {
            id: "550e8400-e29b-41d4-a716-446655440000".to_string(),
            name: "Saber Customer".to_string(),
            status: "active".to_string(),
            email: Some("ops@saber.test".to_string()),
            credit_status: Some("credit_hold".to_string()),
            credit_hold_reason: Some("Credit review pending".to_string()),
            status_reason: None,
            load_creation_blocked: false,
            setup_blockers: Vec::new(),
            data_quality_issues: vec![NewLoadCustomerSetupIssue {
                code: Some("missing_service_rules".to_string()),
                label: Some("Configure service rules".to_string()),
                severity: Some("medium".to_string()),
                blocks_production: false,
                ..Default::default()
            }],
            load_defaults: Some(NewLoadCustomerDefaults {
                default_mode: Some("truckload".to_string()),
                default_equipment_type: Some("Reefer".to_string()),
                default_commodity: Some("Frozen food".to_string()),
                temperature_min_f: Some("-10".to_string()),
                temperature_max_f: Some("34".to_string()),
                reference_requirements: vec!["po".to_string(), "bol".to_string()],
                insurance_requirements: Some("$250k cargo".to_string()),
                special_instructions: Some("Food-grade trailer".to_string()),
                override_permission_required: true,
            }),
        };
        let mut draft = NewLoadDraft::default();
        new_load_apply_customer_selection(&mut draft, &selected);
        assert_eq!(draft.customer_id, selected.id);
        assert_eq!(draft.customer, selected.name);
        assert_eq!(draft.customer_contact, "ops@saber.test");
        assert_eq!(draft.intake_mode, "truckload");
        assert_eq!(draft.equipment_type, "Reefer");
        assert_eq!(draft.temperature_min, "-10");
        assert_eq!(draft.temperature_max, "34");
        assert_eq!(draft.temperature_unit, "F");
        assert!(draft.reefer_required);
        assert_eq!(draft.custom_references, "po, bol");
        assert!(draft.special_handling.contains("Commodity: Frozen food"));
        assert!(draft.special_handling.contains("Insurance: $250k cargo"));
        assert!(draft
            .special_handling
            .contains("Instructions: Food-grade trailer"));
        assert_eq!(
            draft.customer_required_reference_types,
            vec!["po".to_string(), "bol".to_string()]
        );
        assert!(!draft.customer_load_creation_blocked);
        assert!(draft
            .customer_setup_warnings
            .contains(&"customer_credit_hold_warning".to_string()));
        assert!(draft
            .customer_setup_warnings
            .contains(&"missing_service_rules".to_string()));
        assert_eq!(draft.customer_setup_reason, "Credit review pending");

        let warning_codes =
            new_load_validation_warning_codes(&draft, &["loads.create".to_string()]);
        assert!(warning_codes.contains(&"customer_setup_warning".to_string()));
        let blocker_codes =
            new_load_validation_blocker_codes(&draft, &["loads.create".to_string()]);
        assert!(blocker_codes.contains(&"missing_required_reference".to_string()));

        let mut override_draft = NewLoadDraft {
            customer_contact: "dispatch@override.test".to_string(),
            equipment_type: "Flatbed".to_string(),
            special_handling: "Operator override".to_string(),
            ..Default::default()
        };
        new_load_apply_customer_selection(&mut override_draft, &selected);
        assert_eq!(override_draft.customer_contact, "dispatch@override.test");
        assert_eq!(override_draft.equipment_type, "Flatbed");
        assert_eq!(override_draft.special_handling, "Operator override");

        let payload = new_load_create_payload(
            &NewLoadDraft {
                load_number: "SBR-401".to_string(),
                customer_id: draft.customer_id,
                customer: draft.customer,
                customer_contact: draft.customer_contact,
                po_number: "PO-401".to_string(),
                origin: "Dallas, TX".to_string(),
                destination: "Austin, TX".to_string(),
                pickup_window: "2026-05-25T08:00".to_string(),
                delivery_window: "2026-05-25T14:00".to_string(),
                equipment_type: "Dry Van".to_string(),
                ..Default::default()
            },
            &["loads.create".to_string()],
            None,
        )
        .unwrap();
        assert_eq!(
            payload["customer_id"],
            "550e8400-e29b-41d4-a716-446655440000"
        );
        assert_eq!(payload["customer"], "Saber Customer");
    }

    #[test]
    fn new_load_customer_selection_blocks_customer_setup_that_prevents_load_creation() {
        let selected = NewLoadCustomerLookupRecord {
            id: "550e8400-e29b-41d4-a716-446655440010".to_string(),
            name: "Blocked Customer".to_string(),
            status: "blocked".to_string(),
            email: None,
            credit_status: None,
            credit_hold_reason: None,
            status_reason: Some("Missing billing setup".to_string()),
            load_creation_blocked: true,
            setup_blockers: vec![NewLoadCustomerSetupIssue {
                key: Some("billing".to_string()),
                label: Some("Complete billing setup".to_string()),
                severity: Some("high".to_string()),
                blocks_production: true,
                ..Default::default()
            }],
            data_quality_issues: Vec::new(),
            load_defaults: None,
        };
        let mut draft = NewLoadDraft {
            load_number: "SBR-410".to_string(),
            customer_contact: "ops@saber.test".to_string(),
            po_number: "PO-410".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Austin, TX".to_string(),
            pickup_window: "2026-05-25T08:00".to_string(),
            delivery_window: "2026-05-25T14:00".to_string(),
            equipment_type: "Dry Van".to_string(),
            ..Default::default()
        };

        new_load_apply_customer_selection(&mut draft, &selected);

        assert!(draft.customer_load_creation_blocked);
        assert_eq!(draft.customer_setup_reason, "Missing billing setup");
        assert!(draft
            .customer_setup_blockers
            .contains(&"customer_load_creation_blocked".to_string()));
        assert!(draft
            .customer_setup_blockers
            .contains(&"billing".to_string()));
        assert!(
            new_load_validation_blocker_codes(&draft, &["loads.create".to_string()])
                .contains(&"customer_load_creation_blocked".to_string())
        );
        assert_eq!(
            new_load_create_submission_plan(
                &draft,
                &["loads.create".to_string()],
                "idem".to_string()
            )
            .unwrap_err(),
            "customer_load_creation_blocked"
        );
    }

    #[test]
    fn new_load_location_lookup_preserves_origin_destination_and_stop_ids() {
        let plan = new_load_location_lookup_plan(" Dallas ");
        assert_eq!(plan.route, "/api/locations?q=Dallas&limit=8");
        assert_eq!(plan.state, "ready");
        assert_eq!(new_load_location_lookup_plan("D").state, "empty");

        let location = NewLoadLocationLookupRecord {
            id: "660e8400-e29b-41d4-a716-446655440001".to_string(),
            name: "Dock 9".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
        };
        let destination = NewLoadLocationLookupRecord {
            id: "660e8400-e29b-41d4-a716-446655440002".to_string(),
            name: "Receiver".to_string(),
            city: Some("Austin".to_string()),
            state: Some("TX".to_string()),
            ..location.clone()
        };
        let mut draft = NewLoadDraft {
            load_number: "SBR-402".to_string(),
            customer: "Saber Customer".to_string(),
            customer_contact: "ops@saber.test".to_string(),
            po_number: "PO-402".to_string(),
            pickup_window: "2026-05-25T08:00".to_string(),
            delivery_window: "2026-05-25T14:00".to_string(),
            equipment_type: "Dry Van".to_string(),
            additional_stops: vec![NewLoadStopDraft {
                id: "stop-1".to_string(),
                stop_type: "stopoff".to_string(),
                ..Default::default()
            }],
            ..Default::default()
        };
        new_load_apply_location_selection(&mut draft, "origin", &location);
        new_load_apply_location_selection(&mut draft, "destination", &destination);
        new_load_apply_location_selection(&mut draft, "stop:stop-1", &location);

        assert_eq!(draft.origin_location_id, location.id);
        assert_eq!(draft.origin, "Dock 9, Dallas, TX");
        assert_eq!(draft.destination_location_id, destination.id);
        assert_eq!(draft.additional_stops[0].location_id, location.id);

        let payload = new_load_create_payload(&draft, &["loads.create".to_string()], None).unwrap();
        assert_eq!(
            payload["origin_location_id"],
            "660e8400-e29b-41d4-a716-446655440001"
        );
        assert_eq!(
            payload["destination_location_id"],
            "660e8400-e29b-41d4-a716-446655440002"
        );
    }

    #[test]
    fn new_load_place_autocomplete_route_uses_server_proxy_without_key() {
        let route = new_load_place_autocomplete_route(" Dallas yard ").unwrap();

        assert_eq!(
            route,
            "/api/places/autocomplete?input=Dallas%20yard&limit=5"
        );
        assert!(!route.contains("key="));
        assert!(new_load_place_autocomplete_route("D").is_none());
    }

    #[test]
    fn new_load_google_suggestions_merge_as_free_text_locations() {
        let local = vec![NewLoadLocationLookupRecord {
            id: "660e8400-e29b-41d4-a716-446655440001".to_string(),
            name: "Dock 9".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: None,
            country: "US".to_string(),
        }];
        let duplicate = NewLoadPlaceSuggestion {
            place_id: "place-1".to_string(),
            description: "Dock 9, Dallas, TX".to_string(),
            main_text: "Dock 9".to_string(),
            secondary_text: "Dallas, TX".to_string(),
        };
        let new_place = NewLoadPlaceSuggestion {
            place_id: "place-2".to_string(),
            description: "Saber Terminal, Fort Worth, TX".to_string(),
            main_text: "Saber Terminal".to_string(),
            secondary_text: "Fort Worth, TX".to_string(),
        };

        let google = vec![
            new_load_place_suggestion_to_location(&duplicate),
            new_load_place_suggestion_to_location(&new_place),
        ];
        let merged = new_load_merge_location_suggestions(local, google);

        assert_eq!(merged.len(), 2);
        assert_eq!(merged[1].id, "");
        assert_eq!(merged[1].name, "Saber Terminal, Fort Worth, TX");
        assert_eq!(merged[1].country, "US");
    }

    #[test]
    fn new_load_carrier_lookup_surfaces_compliance_and_blocks_failed_dispatch_ready() {
        let plan = new_load_carrier_lookup_plan(" Blue ");
        assert_eq!(plan.route, "/api/carriers?q=Blue&limit=8");
        assert_eq!(plan.state, "ready");
        assert_eq!(new_load_carrier_lookup_plan("B").state, "empty");

        let selected = NewLoadCarrierLookupRecord {
            id: "770e8400-e29b-41d4-a716-446655440001".to_string(),
            name: "Blue Line Transport".to_string(),
            status: "active".to_string(),
            mc_number: Some("MC123".to_string()),
            dot_number: Some("DOT456".to_string()),
            email: Some("dispatch@blue.test".to_string()),
            phone: None,
            insurance_state: Some("clear".to_string()),
            authority_state: Some("active".to_string()),
            safety_state: Some("satisfactory".to_string()),
            compliance_state: Some("eligible".to_string()),
        };

        let mut draft = NewLoadDraft {
            equipment_type: "Dry Van".to_string(),
            carrier_assignment_state: "dispatch_ready".to_string(),
            ..Default::default()
        };
        new_load_apply_carrier_selection(&mut draft, &selected);

        assert_eq!(draft.carrier_id, selected.id);
        assert_eq!(draft.carrier, selected.name);
        assert_eq!(draft.carrier_contact, "dispatch@blue.test");
        assert_eq!(draft.carrier_equipment, "Dry Van");
        assert_eq!(draft.carrier_compliance_state, "eligible");
        assert!(new_load_carrier_assignment_errors(&draft).is_empty());

        let mut blocked = selected.clone();
        blocked.compliance_state = Some("failed".to_string());
        blocked.insurance_state = Some("expired".to_string());
        new_load_apply_carrier_selection(&mut draft, &blocked);

        assert_eq!(
            new_load_carrier_assignment_errors(&draft),
            vec!["carrier_compliance_failed"]
        );
    }

    #[test]
    fn new_load_import_validation_plan_uses_csrf_header() {
        let rows = vec![serde_json::json!({
            "row_number": 1,
            "load_number": "SBR-400",
            "customer": "Saber Customer",
            "origin": "Dallas, TX",
            "destination": "Austin, TX",
            "pickup_at": "2026-05-25T08:00:00Z",
            "delivery_at": "2026-05-25T14:00:00Z",
            "rate": "2500.00",
            "references": "PO-400"
        })];

        let plan = new_load_import_validation_plan(rows.clone());

        assert_eq!(plan.route, "/api/loadboard/loads/import/validate");
        assert_eq!(plan.method, "POST");
        assert_eq!(plan.csrf_header, ("x-sabertms-csrf", "loads.v1"));
        assert_eq!(plan.body["rows"], serde_json::Value::Array(rows));
    }

    #[test]
    fn new_load_validation_only_plan_uses_intake_route_without_create_side_effects() {
        let draft = NewLoadDraft {
            load_number: " SBR-401 ".to_string(),
            customer: " Saber Customer ".to_string(),
            po_number: " PO-401 ".to_string(),
            origin: " Dallas, TX ".to_string(),
            destination: " Austin, TX ".to_string(),
            pickup_window: "2026-05-25T08:00:00Z".to_string(),
            delivery_window: "2026-05-25T14:00:00Z".to_string(),
            equipment_type: " Van ".to_string(),
            customer_rate: "2500.00".to_string(),
            ..Default::default()
        };
        let permissions = vec!["loads.create".to_string(), "loads.accounting".to_string()];

        let plan = new_load_validation_only_plan(&draft, &permissions, None).unwrap();
        let row = &plan.body["rows"][0];

        assert_eq!(plan.route, "/api/loadboard/loads/import/validate");
        assert_eq!(plan.method, "POST");
        assert_eq!(plan.csrf_header, ("x-sabertms-csrf", "loads.v1"));
        assert_eq!(row["load_number"], "SBR-401");
        assert_eq!(row["customer"], "Saber Customer");
        assert_eq!(row["references"][0], "PO PO-401");
        assert_eq!(row["rate"], "2500.00");
        assert!(plan.body.get("idempotency-key").is_none());
        assert_ne!(plan.route, "/api/loadboard/loads");

        let response = serde_json::json!({
            "valid": false,
            "errors": [
                { "row_number": 1, "field": "customer", "code": "customer_required" }
            ],
            "warnings": [
                { "row_number": 1, "field": "references", "code": "reference_review_required" }
            ]
        });
        let outcome = new_load_validation_only_outcome(&draft, 200, Some(&response));

        assert_eq!(outcome.next_draft, draft);
        assert_eq!(outcome.submit_state.status, "validation_failed");
        assert_eq!(
            outcome.machine_codes,
            vec!["customer_required", "reference_review_required"]
        );
        assert!(!outcome.creates_backend_row);
        assert!(outcome.route_target.is_none());
        assert!(!outcome.clears_draft);
    }

    #[test]
    fn new_load_template_selection_and_create_plan_use_template_routes_with_source_metadata() {
        let template = LoadTemplateRecord {
            id: Some("template-401".to_string()),
            name: Some("Dallas Austin Dry Van".to_string()),
            customer: Some("Saber Customer".to_string()),
            origin: Some("Dallas, TX".to_string()),
            destination: Some("Austin, TX".to_string()),
            equipment: Some("Dry Van 53".to_string()),
            references: Some(vec!["PO".to_string(), "BOL".to_string()]),
            recurrence: None,
            route_target: Some("/loads/templates/template-401".to_string()),
        };
        let permissions = vec!["loads.create".to_string()];

        let list_plan = new_load_template_list_plan(&permissions).unwrap();
        assert_eq!(list_plan.route, "/api/loadboard/loads/templates");
        assert_eq!(list_plan.method, "GET");

        let mut draft = NewLoadDraft {
            load_number: " SBR-TPL-401 ".to_string(),
            ..Default::default()
        };
        new_load_apply_template_selection(&mut draft, &template).unwrap();

        assert_eq!(draft.intake_mode, "template");
        assert_eq!(draft.source_record_id, "template-401");
        assert_eq!(draft.source_record_label, "Dallas Austin Dry Van");
        assert_eq!(draft.customer, "Saber Customer");
        assert_eq!(draft.origin, "Dallas, TX");
        assert_eq!(draft.destination, "Austin, TX");
        assert_eq!(draft.equipment_type, "Dry Van 53");

        let create_plan = new_load_template_create_plan(&draft, &permissions).unwrap();
        assert_eq!(
            create_plan.route,
            "/api/loadboard/loads/templates/template-401/create-load"
        );
        assert_eq!(create_plan.method, "POST");
        assert_eq!(create_plan.csrf_header, ("x-sabertms-csrf", "loads.v1"));
        assert_eq!(create_plan.body["load_number"], "SBR-TPL-401");
        assert_eq!(
            create_plan.source_metadata,
            vec![
                ("source_mode".to_string(), "template".to_string()),
                ("source_id".to_string(), "template-401".to_string()),
                (
                    "source_label".to_string(),
                    "Dallas Austin Dry Van".to_string()
                ),
            ]
        );
        assert!(!create_plan
            .body
            .as_object()
            .unwrap()
            .contains_key("stloads"));
        assert!(new_load_template_create_plan(&draft, &["loads.read".to_string()]).is_err());
    }

    #[test]
    fn new_load_tender_selection_accept_and_reject_plans_use_tender_routes_without_duplicates() {
        let tender = LoadCustomerTenderRecord {
            id: Some("tender-501".to_string()),
            source: Some("edi".to_string()),
            customer: Some("Saber Customer".to_string()),
            origin: Some("Dallas, TX".to_string()),
            destination: Some("Austin, TX".to_string()),
            pickup_at: Some("2026-05-25T08:00:00Z".to_string()),
            delivery_at: Some("2026-05-25T14:00:00Z".to_string()),
            rate: Some("2500.00".to_string()),
            references: Some(vec!["PO-501".to_string()]),
            state: Some("received".to_string()),
            route_target: Some("/loads/tenders/tender-501".to_string()),
        };
        let permissions = vec!["loads.create".to_string()];

        let list_plan = new_load_tender_list_plan(&permissions).unwrap();
        assert_eq!(list_plan.route, "/api/loadboard/loads/tenders");
        assert_eq!(list_plan.method, "GET");

        let mut draft = NewLoadDraft {
            load_number: " SBR-TDR-501 ".to_string(),
            ..Default::default()
        };
        new_load_apply_tender_selection(&mut draft, &tender).unwrap();

        assert_eq!(draft.intake_mode, "customer_tender");
        assert_eq!(draft.source_record_id, "tender-501");
        assert_eq!(draft.source_record_label, "edi tender-501");
        assert_eq!(draft.customer, "Saber Customer");
        assert_eq!(draft.origin, "Dallas, TX");
        assert_eq!(draft.destination, "Austin, TX");
        assert_eq!(draft.pickup_window, "2026-05-25T08:00:00Z");
        assert_eq!(draft.delivery_window, "2026-05-25T14:00:00Z");
        assert_eq!(draft.customer_rate, "2500.00");
        assert_eq!(draft.custom_references, "PO-501");

        let accept_plan = new_load_tender_decision_plan(&draft, &permissions, "accept").unwrap();
        assert_eq!(
            accept_plan.route,
            "/api/loadboard/loads/tenders/tender-501/accept"
        );
        assert_eq!(accept_plan.method, "POST");
        assert_eq!(accept_plan.csrf_header, ("x-sabertms-csrf", "loads.v1"));
        assert_eq!(accept_plan.body["load_number"], "SBR-TDR-501");
        assert!(accept_plan.creates_backend_row);
        assert_eq!(
            accept_plan.source_metadata,
            vec![
                ("source_mode".to_string(), "customer_tender".to_string()),
                ("source_id".to_string(), "tender-501".to_string()),
                ("source_label".to_string(), "edi tender-501".to_string()),
            ]
        );

        let reject_plan = new_load_tender_decision_plan(&draft, &permissions, "reject").unwrap();
        assert_eq!(
            reject_plan.route,
            "/api/loadboard/loads/tenders/tender-501/reject"
        );
        assert!(!reject_plan.creates_backend_row);
        assert!(reject_plan.body.get("load_number").is_none());
        assert!(
            new_load_tender_decision_plan(&draft, &["loads.read".to_string()], "accept").is_err()
        );

        let mut already_decided = tender.clone();
        already_decided.state = Some("accepted".to_string());
        assert_eq!(
            new_load_tender_decision_guard(&already_decided),
            Err("duplicate_tender_source")
        );
    }

    #[test]
    fn new_load_idempotency_key_is_draft_owned_and_blocks_same_inflight_submit() {
        let mut draft = NewLoadDraft {
            load_number: " SBR-301 ".to_string(),
            customer: " Saber Customer ".to_string(),
            customer_contact: "ops@saber.test".to_string(),
            po_number: "PO-301".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Austin, TX".to_string(),
            pickup_window: "2026-05-25T08:00".to_string(),
            delivery_window: "2026-05-25T14:00".to_string(),
            equipment_type: "Van".to_string(),
            ..Default::default()
        };
        let first_key = new_load_ensure_idempotency_key(&mut draft);
        assert!(first_key.starts_with("new-load:sbr-301:"));
        assert_eq!(draft.create_idempotency_key, first_key);

        draft.customer = "Updated Customer".to_string();
        let second_key = new_load_ensure_idempotency_key(&mut draft);
        assert_eq!(second_key, first_key);
        assert_eq!(
            new_load_duplicate_submit_state(true, Some(&first_key), &second_key),
            "in_flight"
        );
        assert_eq!(
            new_load_duplicate_submit_state(false, Some(&first_key), &second_key),
            "ready"
        );
        assert_eq!(
            new_load_duplicate_submit_state(true, Some("other-key"), &second_key),
            "ready"
        );

        let plan = new_load_create_submission_plan(
            &draft,
            &["loads.create".to_string()],
            second_key.clone(),
        )
        .unwrap();
        assert_eq!(
            plan.idempotency_header,
            ("idempotency-key", second_key.clone())
        );
        assert_eq!(
            new_load_success_route_target(&serde_json::json!({
                "id": "load-301",
                "replayed": true
            }))
            .as_deref(),
            Some("/loads/load-301")
        );
        assert_eq!(
            new_load_clear_draft_after_create(&draft).create_idempotency_key,
            ""
        );
        assert_eq!(new_load_discard_draft(&draft).create_idempotency_key, "");
    }

    #[test]
    fn new_load_create_success_plan_routes_to_detail_and_preserves_created_identity() {
        let draft = NewLoadDraft {
            create_idempotency_key: "idem-success".to_string(),
            load_number: "SBR-900".to_string(),
            customer: "Saber Customer".to_string(),
            ..Default::default()
        };
        let body = serde_json::json!({
            "load_id": "load-900",
            "load_number": "SBR-900"
        });

        let plan = new_load_create_success_plan("draft-key", &draft, &body)
            .expect("success body should route");
        assert_eq!(plan.route_target, "/loads/load-900");
        assert_eq!(plan.created_load_id, "load-900");
        assert_eq!(plan.created_load_number, "SBR-900");
        assert_eq!(plan.remove_storage_key, "draft-key");
        assert_eq!(plan.next_draft, NewLoadDraft::default());
        assert_eq!(plan.submit_state.status, "created");
        assert_eq!(plan.submit_state.message, "Created SBR-900");
        assert_eq!(
            plan.submit_state.route_target.as_deref(),
            Some("/loads/load-900")
        );

        assert_eq!(
            new_load_create_success_plan("draft-key", &draft, &serde_json::json!({ "ok": true })),
            None
        );
        assert_eq!(
            new_load_create_success_plan(
                "draft-key",
                &draft,
                &serde_json::json!({ "id": "load-901" })
            )
            .expect("id-only response should use draft load number")
            .created_load_number,
            "SBR-900"
        );
    }

    #[test]
    fn new_load_create_failure_plan_preserves_values_and_marks_retryable_errors() {
        let draft = NewLoadDraft {
            create_idempotency_key: "idem-fail".to_string(),
            load_number: "SBR-FAIL".to_string(),
            customer: "Saber Customer".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Austin, TX".to_string(),
            ..Default::default()
        };

        for (status, expected_state, body, message, retryable) in [
            (
                400,
                "error",
                serde_json::json!({ "error": "customer_required" }),
                "400 customer_required",
                false,
            ),
            (
                403,
                "error",
                serde_json::json!({ "error": "loads_permission_forbidden" }),
                "403 loads_permission_forbidden",
                false,
            ),
            (
                409,
                "error",
                serde_json::json!({ "error": "duplicate_load_number" }),
                "409 duplicate_load_number",
                false,
            ),
            (
                429,
                "rate_limited",
                serde_json::json!({ "error": "rate_limited", "retryable": true }),
                "429 rate_limited",
                true,
            ),
            (
                500,
                "error",
                serde_json::json!({ "error": "load_create_failed" }),
                "500 load_create_failed",
                true,
            ),
        ] {
            let plan = new_load_create_failure_plan(&draft, status, Some(&body));
            assert_eq!(plan.next_draft, draft);
            assert_eq!(plan.submit_state.status, expected_state);
            assert_eq!(plan.submit_state.message, message);
            assert_eq!(plan.retryable, retryable);
            assert!(plan.route_target.is_none());
            assert!(!plan.clears_draft);
        }

        let transport = new_load_transport_failure_plan(&draft);
        assert_eq!(transport.next_draft, draft);
        assert_eq!(transport.submit_state.status, "offline");
        assert_eq!(transport.submit_state.message, "offline");
        assert!(transport.retryable);
        assert!(!transport.clears_draft);
    }

    #[test]
    fn new_load_rate_limit_failure_preserves_draft_and_surfaces_retry_timing() {
        let draft = NewLoadDraft {
            create_idempotency_key: "idem-rate-limit".to_string(),
            load_number: "SBR-RATE".to_string(),
            customer: "Saber Customer".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Austin, TX".to_string(),
            ..Default::default()
        };
        let body = serde_json::json!({
            "error": "rate_limited",
            "message": "Try again shortly",
            "retryable": true,
            "retry_after_seconds": 45,
            "correlation_id": "loads-rate-1"
        });

        let create_plan = new_load_create_failure_plan(&draft, 429, Some(&body));
        assert_eq!(create_plan.next_draft, draft);
        assert_eq!(create_plan.submit_state.status, "rate_limited");
        assert_eq!(
            create_plan.submit_state.message,
            "429 rate_limited retry_after=45s"
        );
        assert!(create_plan.retryable);
        assert!(!create_plan.clears_draft);

        let validation = new_load_validation_only_outcome(&draft, 429, Some(&body));
        assert_eq!(validation.next_draft, draft);
        assert_eq!(validation.submit_state.status, "rate_limited");
        assert_eq!(
            validation.submit_state.message,
            "429 rate_limited retry_after=45s"
        );
        assert!(!validation.creates_backend_row);
        assert!(!validation.clears_draft);
    }

    #[test]
    fn new_load_offline_degraded_states_preserve_draft_and_avoid_fake_rows() {
        let draft = NewLoadDraft {
            create_idempotency_key: "idem-offline".to_string(),
            load_number: "SBR-OFFLINE".to_string(),
            customer: "Saber Customer".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Austin, TX".to_string(),
            ..Default::default()
        };

        let lookup = new_load_lookup_degraded_state("customers", "/api/customers?q=Saber&limit=8");
        assert_eq!(lookup.status, "offline");
        assert_eq!(lookup.route, "/api/customers?q=Saber&limit=8");
        assert_eq!(lookup.record_count, 0);
        assert!(lookup.preserve_draft);
        assert!(!lookup.creates_backend_row);

        let create = new_load_transport_failure_plan(&draft);
        assert_eq!(create.next_draft, draft);
        assert_eq!(create.submit_state.status, "offline");
        assert_eq!(create.submit_state.message, "offline");
        assert!(create.retryable);
        assert!(!create.clears_draft);
        assert!(create.route_target.is_none());
        assert!(!new_load_backend_submission_trusted(Some(
            &create.submit_state
        )));

        let validation = new_load_validation_transport_failure_outcome(&draft);
        assert_eq!(validation.next_draft, draft);
        assert_eq!(validation.submit_state.status, "offline");
        assert!(!validation.creates_backend_row);
        assert!(!validation.clears_draft);
        assert!(validation.route_target.is_none());
    }

    #[test]
    fn new_load_security_review_checklist_is_documented_for_release() {
        let checklist = include_str!("../../../docs/new-load-security-review-checklist.md");
        let routes = include_str!("../../../apiroutes.md");

        for expected in [
            "New Load security review checklist",
            "No credentials, tokens, cookies, bearer values, API keys, CSRF values, database URLs, or session values are logged",
            "No internal notes, restricted notes, customer contact values, carrier contact values, references, rates, margins, or financial values are written to client observability events",
            "POST /api/loadboard/loads",
            "POST /api/loadboard/loads/import/validate",
            "POST /api/loadboard/loads/templates/:template_id/create-load",
            "POST /api/loadboard/loads/tenders/:tender_id/accept",
            "POST /api/loadboard/loads/tenders/:tender_id/reject",
            "loads.create",
            "loads.accounting",
            "loads.documents",
            "x-sabertms-csrf: loads.v1",
            "idempotency-key",
            "search_audit_log",
            "Release blocker",
            "Security review completion",
        ] {
            assert!(
                checklist.contains(expected),
                "missing New Load security checklist text {expected}"
            );
        }

        assert!(routes.contains("New Load security review checklist"));
        assert!(routes.contains("docs/new-load-security-review-checklist.md"));
    }

    #[test]
    fn new_load_release_runbook_is_documented_for_code_engine_release() {
        let runbook = include_str!("../../../docs/new-load-release-runbook.md");
        let routes = include_str!("../../../apiroutes.md");

        for expected in [
            "New Load release runbook",
            "Code Engine release alignment",
            "DATABASE_URL",
            "DATABASE_SCHEMA",
            "RUN_MIGRATIONS",
            "COOKIE_SECURE",
            "GET /api/auth/session",
            "POST /api/loadboard/loads",
            "POST /api/loadboard/loads/import/validate",
            "POST /api/loadboard/loads/templates/:template_id/create-load",
            "POST /api/loadboard/loads/tenders/:tender_id/accept",
            "POST /api/loadboard/loads/tenders/:tender_id/reject",
            "loads.create",
            "loads.accounting",
            "loads.documents",
            "x-sabertms-csrf: loads.v1",
            "idempotency-key",
            "Rollback criteria",
            "Post-deploy checks",
            "auth",
            "create",
            "detail redirect",
            "audit",
            "search_audit_log",
            "No demo, placeholder, or production dummy loads",
        ] {
            assert!(
                runbook.contains(expected),
                "missing New Load release runbook text {expected}"
            );
        }

        assert!(routes.contains("New Load release runbook"));
        assert!(routes.contains("docs/new-load-release-runbook.md"));
    }

    #[test]
    fn new_load_smoke_test_policy_forbids_dummy_production_records() {
        let policy = include_str!("../../../docs/new-load-smoke-test-policy.md");
        let routes = include_str!("../../../apiroutes.md");

        for expected in [
            "New Load smoke test policy",
            "POST /api/loadboard/loads",
            "POST /api/loadboard/loads/import/validate",
            "GET /api/auth/session",
            "GET /api/loadboard/loads/:id",
            "GET /api/loadboard/loads/:id/events",
            "search_audit_log",
            "test-company payloads",
            "No production dummy loads",
            "No placeholder customers",
            "No fake carriers",
            "No fake rates",
            "cleanup or archival",
            "smoke route",
            "tester role",
            "environment",
            "result",
            "created load id",
            "credentials must not be recorded",
        ] {
            assert!(
                policy.contains(expected),
                "missing New Load smoke policy text {expected}"
            );
        }

        assert!(routes.contains("New Load smoke test policy"));
        assert!(routes.contains("docs/new-load-smoke-test-policy.md"));
    }

    #[test]
    fn new_load_draft_handling_is_local_discardable_and_not_a_backend_row() {
        let draft = NewLoadDraft {
            load_number: "SBR-LOCAL".to_string(),
            customer: "Saber Customer".to_string(),
            po_number: "PO-LOCAL".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Austin, TX".to_string(),
            ..Default::default()
        };
        let created = NewLoadSubmitState {
            status: "created",
            message: "Created".to_string(),
            route_target: Some("/loads/load-1".to_string()),
        };
        let discarded = NewLoadSubmitState {
            status: "discarded",
            message: "Discarded".to_string(),
            route_target: None,
        };

        assert_eq!(
            new_load_draft_scope_label(Some("operator@sabertechlogistics.com")),
            "session:operator@sabertechlogistics.com"
        );
        assert_eq!(
            new_load_draft_state_label(&draft, None),
            "Unsent local draft"
        );
        assert!(!new_load_draft_has_backend_identity(&draft));
        assert!(!new_load_draft_renders_as_load_row(&draft));
        assert_eq!(
            new_load_draft_state_label(&draft, Some(&created)),
            "Created database load"
        );
        assert_eq!(
            new_load_draft_state_label(&draft, Some(&discarded)),
            "Discarded"
        );
        assert_eq!(
            new_load_clear_draft_after_create(&draft),
            NewLoadDraft::default()
        );
        assert_eq!(new_load_discard_draft(&draft), NewLoadDraft::default());
    }

    #[test]
    fn new_load_discard_plan_removes_session_draft_and_recovery_uses_saved_json() {
        let draft = NewLoadDraft {
            create_idempotency_key: "idem-discard".to_string(),
            load_number: "SBR-DISCARD".to_string(),
            customer: "Saber Customer".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Austin, TX".to_string(),
            ..Default::default()
        };
        let storage_key = new_load_draft_storage_key(Some("operator@sabertechlogistics.com"));
        let saved = encode_new_load_draft(&draft);

        let recovered = new_load_recover_draft_from_session(saved.as_str())
            .expect("saved local draft should recover");
        assert_eq!(recovered.load_number, "SBR-DISCARD");
        assert_eq!(recovered.create_idempotency_key, "idem-discard");

        let discard = new_load_discard_plan(&storage_key, &draft);
        assert_eq!(discard.remove_storage_key, storage_key);
        assert_eq!(discard.next_draft, NewLoadDraft::default());
        assert_eq!(discard.submit_state.status, "discarded");
        assert_eq!(discard.submit_state.message, "Discarded");
        assert!(!discard.creates_backend_row);
        assert_eq!(
            new_load_recover_draft_from_session("not-json"),
            None,
            "invalid draft recovery data must not create a draft"
        );
    }

    #[test]
    fn new_load_unsaved_navigation_requires_explicit_discard_until_create_or_discard() {
        let draft = NewLoadDraft {
            load_number: "SBR-UNSAVED".to_string(),
            customer: "Saber Customer".to_string(),
            ..Default::default()
        };
        let idle = NewLoadSubmitState {
            status: "idle",
            message: "Ready".to_string(),
            route_target: None,
        };
        let created = NewLoadSubmitState {
            status: "created",
            message: "Created".to_string(),
            route_target: Some("/loads/load-1".to_string()),
        };
        let discarded = NewLoadSubmitState {
            status: "discarded",
            message: "Discarded".to_string(),
            route_target: None,
        };

        assert!(new_load_draft_is_dirty(&draft));
        assert!(new_load_should_confirm_navigation(
            &draft,
            Some(&idle),
            "/loads"
        ));
        assert!(new_load_should_confirm_navigation(
            &draft,
            Some(&idle),
            "/dashboard"
        ));
        assert!(!new_load_should_confirm_navigation(
            &draft,
            Some(&idle),
            "/loads/new"
        ));
        assert!(!new_load_should_confirm_navigation(
            &draft,
            Some(&idle),
            "#new-load-review"
        ));
        assert!(!new_load_should_confirm_navigation(
            &NewLoadDraft::default(),
            Some(&idle),
            "/loads"
        ));
        assert!(!new_load_should_confirm_navigation(
            &draft,
            Some(&created),
            "/loads/load-1"
        ));
        assert!(!new_load_should_confirm_navigation(
            &draft,
            Some(&discarded),
            "/loads"
        ));
        assert_eq!(
            new_load_navigation_discard_result(&draft, "/loads"),
            (NewLoadDraft::default(), "/loads".to_string())
        );
    }

    #[test]
    fn new_load_permission_policy_hides_create_and_restricted_controls() {
        let denied = new_load_permission_policy(&["loads.read".to_string()]);
        assert!(!denied.can_open_workspace);
        assert!(!denied.can_create_load);
        assert!(!denied.can_view_accounting);
        assert!(!denied.can_manage_documents);
        assert!(!denied.can_prepare_stloads);
        assert!(!denied.can_view_admin_controls);
        assert_eq!(
            denied.create_denial_code,
            Some("loads_permission_forbidden")
        );
        assert!(denied.hidden_controls.contains(&"new_load"));
        assert!(denied.hidden_sections.contains(&"financials"));
        assert!(denied.hidden_sections.contains(&"documents"));
        assert!(denied.hidden_sections.contains(&"stloads"));
        assert!(denied.hidden_sections.contains(&"admin"));

        let mut draft = NewLoadDraft {
            load_number: "SBR-PERM".to_string(),
            customer: "Saber Customer".to_string(),
            customer_contact: "ops@saber.test".to_string(),
            po_number: "PO-PERM".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Austin, TX".to_string(),
            pickup_window: "2026-05-25T08:00".to_string(),
            delivery_window: "2026-05-25T14:00".to_string(),
            equipment_type: "Dry Van".to_string(),
            required_documents: "BOL, POD".to_string(),
            document_upload_required: true,
            customer_rate: "2500.00".to_string(),
            carrier_cost: "1800.00".to_string(),
            ..Default::default()
        };
        assert_eq!(
            new_load_create_submission_plan(
                &draft,
                &["loads.read".to_string()],
                "idem-denied".to_string()
            )
            .unwrap_err(),
            "loads_permission_forbidden"
        );
        assert!(new_load_submit_disabled(
            &draft,
            &["loads.read".to_string()]
        ));

        let dispatcher = new_load_permission_policy(&[
            "loads.create".to_string(),
            "loads.documents".to_string(),
            "loads.stloads".to_string(),
        ]);
        assert!(dispatcher.can_open_workspace);
        assert!(dispatcher.can_create_load);
        assert!(dispatcher.can_manage_documents);
        assert!(dispatcher.can_prepare_stloads);
        assert!(!dispatcher.can_view_accounting);
        assert!(dispatcher.hidden_sections.contains(&"financials"));
        assert!(!dispatcher.hidden_sections.contains(&"documents"));
        assert!(!dispatcher.hidden_sections.contains(&"stloads"));

        let dispatcher_payload =
            new_load_create_payload(&draft, &["loads.create".to_string()], None).unwrap();
        assert!(dispatcher_payload.get("customer_rate").is_none());
        assert!(dispatcher_payload.get("carrier_cost").is_none());
        assert!(dispatcher_payload.get("required_documents").is_none());
        assert!(dispatcher_payload.get("document_upload_required").is_none());

        draft.document_upload_required = false;
        let accounting_docs_payload = new_load_create_payload(
            &draft,
            &[
                "loads.create".to_string(),
                "loads.accounting".to_string(),
                "loads.documents".to_string(),
            ],
            None,
        )
        .unwrap();
        assert_eq!(accounting_docs_payload["customer_rate"], "2500.00");
        assert_eq!(accounting_docs_payload["required_documents"][0], "bol");

        let legacy = new_load_permission_policy(&[
            "search.loads".to_string(),
            "search.documents".to_string(),
            "search.accounting".to_string(),
            "search.admin".to_string(),
        ]);
        assert!(legacy.can_open_workspace);
        assert!(legacy.can_create_load);
        assert!(legacy.can_manage_documents);
        assert!(legacy.can_view_accounting);
        assert!(legacy.can_prepare_stloads);
        assert!(legacy.can_view_admin_controls);
    }

    #[test]
    fn new_load_frontend_tests_cover_validation_permissions_draft_and_create_states() {
        let source = include_str!("loads.rs");
        for required_test in [
            "new_load_validation_review_separates_blockers_warnings_and_submit_state",
            "new_load_permission_policy_hides_create_and_restricted_controls",
            "new_load_draft_handling_is_local_discardable_and_not_a_backend_row",
            "new_load_create_submission_plan_uses_route_headers_and_sanitized_payload",
            "new_load_reference_rules_validate_required_types_without_blocking_custom_references",
            "new_load_import_validation_plan_uses_csrf_header",
            "new_load_validation_only_plan_uses_intake_route_without_create_side_effects",
            "new_load_template_selection_and_create_plan_use_template_routes_with_source_metadata",
            "new_load_tender_selection_accept_and_reject_plans_use_tender_routes_without_duplicates",
            "new_load_observability_events_are_sanitized_and_route_owned",
            "new_load_idempotency_key_is_draft_owned_and_blocks_same_inflight_submit",
            "new_load_review_diff_shows_entered_values_without_blank_rows",
            "new_load_unsaved_navigation_requires_explicit_discard_until_create_or_discard",
            "new_load_discard_plan_removes_session_draft_and_recovery_uses_saved_json",
            "new_load_create_success_plan_routes_to_detail_and_preserves_created_identity",
            "new_load_create_failure_plan_preserves_values_and_marks_retryable_errors",
            "new_load_rate_limit_failure_preserves_draft_and_surfaces_retry_timing",
            "new_load_offline_degraded_states_preserve_draft_and_avoid_fake_rows",
            "new_load_security_review_checklist_is_documented_for_release",
            "new_load_release_runbook_is_documented_for_code_engine_release",
            "new_load_smoke_test_policy_forbids_dummy_production_records",
            "new_load_stop_row_management_adds_removes_reorders_and_validates_rows",
            "new_load_equipment_requirements_capture_validate_and_block_dispatch",
            "new_load_financial_entry_is_permissioned_and_uses_explicit_values_only",
            "new_load_document_readiness_captures_checklist_without_requiring_uploads",
            "new_load_document_readiness_panel_has_professional_table_layout_and_disabled_reasons",
            "new_load_generated_documents_are_saved_versioned_and_visible_after_create",
            "new_load_generated_document_exports_are_permissioned_formatted_and_redacted",
            "new_load_generated_document_audit_trail_is_redacted_permissioned_and_history_safe",
            "new_load_customer_lookup_uses_real_customer_route_and_preserves_selected_id",
            "new_load_location_lookup_preserves_origin_destination_and_stop_ids",
            "new_load_carrier_lookup_surfaces_compliance_and_blocks_failed_dispatch_ready",
        ] {
            assert!(
                source.contains(required_test),
                "missing New Load frontend test {required_test}"
            );
        }

        let permissions = vec![
            "loads.create".to_string(),
            "loads.accounting".to_string(),
            "loads.documents".to_string(),
        ];
        let mut draft = NewLoadDraft {
            load_number: "SBR-FE-1".to_string(),
            customer: "Saber Customer".to_string(),
            customer_contact: "ops@saber.test".to_string(),
            po_number: "PO-FE-1".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Austin, TX".to_string(),
            pickup_window: "2026-05-25T08:00".to_string(),
            delivery_window: "2026-05-25T14:00".to_string(),
            equipment_type: "Dry Van".to_string(),
            customer_rate: "2500.00".to_string(),
            carrier_cost: "1900.00".to_string(),
            required_documents: "BOL, POD".to_string(),
            document_upload_required: false,
            ..Default::default()
        };

        assert!(new_load_validation_blocker_codes(&draft, &permissions).is_empty());
        let plan = new_load_create_submission_plan(&draft, &permissions, "idem-fe-1".to_string())
            .expect("valid frontend create plan");
        assert_eq!(plan.route, "/api/loadboard/loads");
        assert_eq!(plan.method, "POST");
        assert_eq!(plan.body["load_number"], "SBR-FE-1");
        assert_eq!(plan.body["customer_rate"], "2500.00");
        assert_eq!(plan.body["required_documents"][0], "bol");
        assert_eq!(
            new_load_success_route_target(&serde_json::json!({ "load_id": "load-fe-1" }))
                .as_deref(),
            Some("/loads/load-fe-1")
        );

        draft.customer.clear();
        assert_eq!(
            new_load_field_error_code(&draft, &permissions, "customer"),
            Some("customer_required")
        );
        assert_eq!(
            new_load_create_submission_plan(&draft, &permissions, "idem-fe-2".to_string())
                .unwrap_err(),
            "new_load_blocked"
        );
        assert_eq!(
            new_load_failure_message(
                400,
                Some(&serde_json::json!({ "error": "customer_required" }))
            ),
            "400 customer_required"
        );
        assert_eq!(
            new_load_draft_state_label(&draft, None),
            "Unsent local draft"
        );
        assert_eq!(
            new_load_discard_draft(&draft),
            NewLoadDraft::default(),
            "discard must reset local frontend draft only"
        );

        let restricted_payload =
            new_load_create_payload(&draft, &["loads.create".to_string()], None).unwrap_err();
        assert_eq!(restricted_payload, "new_load_blocked");
        draft.customer = "Saber Customer".to_string();
        let restricted_payload =
            new_load_create_payload(&draft, &["loads.create".to_string()], None).unwrap();
        assert!(restricted_payload.get("customer_rate").is_none());
        assert!(restricted_payload.get("required_documents").is_none());

        let route_docs = include_str!("../../../apiroutes.md");
        for required_doc in [
            "New Load frontend test coverage:",
            "/loads/new",
            "POST /api/loadboard/loads",
            "required field validation",
            "permission-filtered accounting and document controls",
            "draft preservation and discard behavior",
            "successful create response handling",
            "failed create value preservation",
        ] {
            assert!(
                route_docs.contains(required_doc),
                "missing New Load frontend test route doc {required_doc}"
            );
        }
    }

    #[test]
    fn new_load_route_documentation_covers_production_contract() {
        let route_docs = include_str!("../../../apiroutes.md");

        for required_doc in [
            "New Load route documentation completeness:",
            "Browser route: /loads/new",
            "Session route: GET /api/auth/session",
            "Create route: POST /api/loadboard/loads",
            "Validation route: POST /api/loadboard/loads/import/validate",
            "Template route: POST /api/loadboard/loads/templates/:template_id/create-load",
            "Tender route: POST /api/loadboard/loads/tenders/:tender_id/accept",
            "Permission: loads.create",
            "CSRF: x-sabertms-csrf: loads.v1",
            "Idempotency: idempotency-key",
            "Audit: load_created",
            "Validation errors: route-safe machine codes",
            "No-route UI behavior:",
            "STLoads separation: no STLoads publication",
            "STLoads route: POST /api/loadboard/stloads/push?load_id={load_id}",
            "New Load generated document persistence:",
            "POST /api/loadboard/loads/:id/documents",
            "/documents?entity_type=load&entity_id=:load_id",
            "New Load generated document exports:",
            "POST /api/loadboard/loads/:id/documents/:document_kind/export?format=pdf",
            "POST /api/loadboard/loads/:id/documents/export-packet?format=pdf",
            "New Load generated document audit trail:",
            "POST /api/loadboard/loads/:id/documents/:document_kind/send",
            "document_audit_not_permitted",
            "document_history_not_permitted",
        ] {
            assert!(
                route_docs.contains(required_doc),
                "missing New Load route documentation {required_doc}"
            );
        }
    }

    #[test]
    fn new_load_production_acceptance_criteria_are_documented() {
        let route_docs = include_str!("../../../apiroutes.md");

        for required_doc in [
            "New Load production acceptance criteria:",
            "Minimum v1 workflow:",
            "operator opens /loads/new",
            "GET /api/auth/session",
            "POST /api/loadboard/loads",
            "POST /api/loadboard/loads/import/validate",
            "GET /api/loadboard/loads/templates",
            "POST /api/loadboard/loads/templates/:template_id/create-load",
            "GET /api/loadboard/loads/tenders",
            "POST /api/loadboard/loads/tenders/:tender_id/accept",
            "Release blockers:",
            "real backend creation",
            "company scoping",
            "audit event",
            "validation",
            "permission checks",
            "No demo data:",
            "Accepted evidence:",
            "manual QA evidence",
            "STLoads remains separate",
        ] {
            assert!(
                route_docs.contains(required_doc),
                "missing New Load production acceptance criteria {required_doc}"
            );
        }
    }

    #[test]
    fn loads_table_column_set_matches_production_contract_and_permissions() {
        let labels: Vec<&str> = visible_load_columns(&["search.loads".to_string()])
            .into_iter()
            .map(|column| column.label)
            .collect();

        assert_eq!(
            labels,
            vec![
                "Load",
                "Status",
                "Lifecycle",
                "Customer",
                "Origin",
                "Destination",
                "Pickup",
                "Delivery",
                "Carrier",
                "Equip",
                "Driver",
                "Refs",
                "Docs",
                "Track",
                "Board",
                "Updated",
                "Owner",
            ]
        );

        let accounting_labels: Vec<&str> =
            visible_load_columns(&["search.loads".to_string(), "search.accounting".to_string()])
                .into_iter()
                .map(|column| column.label)
                .collect();

        assert!(accounting_labels.contains(&"Rate"));
        assert!(accounting_labels.contains(&"Margin"));
    }

    #[test]
    fn load_reference_numbers_are_visible_filterable_and_in_summary() {
        let mut load = test_load_record();
        load.references = Some("PO PO-1 | BOL BOL-1 | PRO PRO-1".to_string());

        let labels: Vec<&str> = visible_load_columns(&["search.loads".to_string()])
            .into_iter()
            .map(|column| column.label)
            .collect();
        assert!(labels.contains(&"Refs"));

        let filters = LoadCommandFilters {
            reference: "PO-1".to_string(),
            ..Default::default()
        };
        assert!(should_request_loads(&filters));
        assert_eq!(loads_search_url(&filters), "/loads?reference=PO-1");
        assert_eq!(
            load_filters_from_query_string("reference=PO-1").reference,
            "PO-1"
        );

        let items = load_summary_items(&load, &["search.loads".to_string()], None);
        assert!(items
            .iter()
            .any(|(label, value)| label == "Refs" && value.contains("PO PO-1")));
    }

    #[test]
    fn load_accessorial_workflow_surfaces_accounting_readiness_and_routes() {
        let mut load = test_load_record();
        load.accessorials = Some("Detention requested $150 | Lumper approved $85".to_string());
        load.accessorial_state = Some("requested".to_string());
        load.accessorial_records = vec![
            LoadAccessorialRecord {
                id: Some("acc-1".to_string()),
                kind: Some("detention".to_string()),
                label: Some("Detention".to_string()),
                status: Some("requested".to_string()),
                amount: Some("$150".to_string()),
                billing_state: Some("pending".to_string()),
                margin_impact: Some("-$150".to_string()),
                reason_code: Some("facility_delay".to_string()),
                stop_id: Some("stop-1".to_string()),
                timeline_evidence: Some("Arrived 08:00 | Released 13:30".to_string()),
                document_ids: vec!["doc-1".to_string()],
                approval_state: Some("requested".to_string()),
                customer_visible: Some(true),
                carrier_visible: Some(true),
                audit_reference: Some("AUD-1".to_string()),
                route_target: Some("/loads/load-1/accessorials/acc-1".to_string()),
                note: None,
            },
            LoadAccessorialRecord {
                id: Some("acc-2".to_string()),
                kind: Some("lumper".to_string()),
                label: Some("Lumper".to_string()),
                status: Some("billed".to_string()),
                amount: Some("$85".to_string()),
                billing_state: Some("billed".to_string()),
                margin_impact: Some("$0".to_string()),
                reason_code: Some("lumper_receipt".to_string()),
                stop_id: None,
                timeline_evidence: Some("Receipt uploaded".to_string()),
                document_ids: vec!["doc-2".to_string()],
                approval_state: Some("approved".to_string()),
                customer_visible: Some(true),
                carrier_visible: Some(false),
                audit_reference: Some("AUD-2".to_string()),
                route_target: Some("/loads/load-1/accessorials/acc-2".to_string()),
                note: None,
            },
        ];

        let items = load_accessorial_items(&load, &["search.accounting".to_string()]);
        assert!(items
            .iter()
            .any(|(label, value)| label == "Open" && value.contains("Detention")));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Billed" && value.contains("Lumper")));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Routes" && value.contains("/accessorials/acc-1")));
        assert!(items.iter().any(|(label, value)| {
            label == "Evidence" && value.contains("facility_delay") && value.contains("doc-1")
        }));
        assert!(items.iter().any(|(label, value)| {
            label == "Visibility"
                && value.contains("Customer visible")
                && value.contains("Carrier visible")
        }));
        assert!(items.iter().any(|(label, value)| {
            label == "Actions"
                && value.contains("/approve")
                && value.contains("/reject")
                && value.contains("/billing-handoff")
        }));

        let restricted = load_accessorial_items(&load, &["search.loads".to_string()]);
        assert!(restricted
            .iter()
            .any(|(label, value)| label == "State" && value == "Restricted"));
        assert!(restricted.iter().all(|(_, value)| !value.contains("$150")));

        let accounting = load_accounting_items(&load, &["search.accounting".to_string()]);
        assert!(accounting
            .iter()
            .any(|(label, value)| label == "Accessorials" && value.contains("Detention")));
        assert!(load_accounting_readiness(&load)
            .blockers
            .contains(&"Accessorial review".to_string()));

        let source = include_str!("loads.rs");
        for expected in [
            "LoadAccessorialRecord",
            "load_accessorial_items",
            "load_accessorial_action_route",
            "load_accessorial_evidence_summary",
            "load_accessorial_visibility_summary",
            "load_accessorial_workflow_actions",
            "/api/loadboard/loads/:id/accessorials",
            "/api/loadboard/loads/:id/accessorials/:accessorial_id",
            "/api/loadboard/loads/:id/accessorials/:accessorial_id/approve",
            "/api/loadboard/loads/:id/accessorials/:accessorial_id/reject",
            "/api/loadboard/loads/:id/accessorials/:accessorial_id/billing-handoff",
        ] {
            assert!(
                source.contains(expected),
                "missing frontend accessorial contract {expected}"
            );
        }
    }

    #[test]
    fn load_rate_confirmation_workflow_surfaces_state_documents_and_actions() {
        let mut load = test_load_record();
        load.carrier = Some("Blue Line".to_string());
        load.rate = Some("$2,500".to_string());
        load.rate_confirmation_records = vec![LoadRateConfirmationRecord {
            state: Some("sent".to_string()),
            carrier: Some("Blue Line".to_string()),
            rate: Some("$2,500".to_string()),
            version: Some(1),
            version_history: vec![LoadRateConfirmationVersion {
                version: Some(1),
                state: Some("sent".to_string()),
                rate: Some("$2,500".to_string()),
                reason: None,
                document_route: None,
            }],
            sent_to: Some("dispatch@blueline.test".to_string()),
            accepted_by: None,
            document_id: None,
            document_route: None,
            dispatch_blocked: Some(true),
        }];

        let items = load_rate_confirmation_items(&load, &["search.documents".to_string()]);
        assert!(items
            .iter()
            .any(|(label, value)| label == "State" && value == "Sent"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Dispatch" && value == "Blocked"));
        assert!(items.iter().any(|(label, value)| {
            label == "Actions"
                && value.contains("/api/loadboard/loads/load-1/rate-confirmation")
                && value.contains("/rate-confirmation/preview")
                && value.contains("/rate-confirmation/send")
                && value.contains("/rate-confirmation/resend")
                && value.contains("/rate-confirmation/revisions")
                && value.contains("/rate-confirmation/void")
                && value.contains("/rate-confirmation/acceptance")
                && value.contains("/rate-confirmation/rejection")
        }));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Version" && value == "v1 | sent"));

        load.rate_confirmation_records[0].state = Some("accepted".to_string());
        load.rate_confirmation_records[0].accepted_by = Some("Carrier".to_string());
        load.rate_confirmation_records[0].document_id = Some("doc-1".to_string());
        let accepted = load_rate_confirmation_items(&load, &["search.documents".to_string()]);
        assert!(accepted
            .iter()
            .any(|(label, value)| label == "Document" && value == "/documents/doc-1"));
        assert!(accepted
            .iter()
            .any(|(label, value)| label == "Dispatch" && value == "Clear"));

        let source = include_str!("loads.rs");
        for expected in [
            "Rate Confirmation",
            "LoadRateConfirmationRecord",
            "load_rate_confirmation_items",
            "load_rate_confirmation_version_summary",
            "/api/loadboard/loads/:id/rate-confirmation",
            "/api/loadboard/loads/:id/rate-confirmation/preview",
            "/api/loadboard/loads/:id/rate-confirmation/send",
            "/api/loadboard/loads/:id/rate-confirmation/resend",
            "/api/loadboard/loads/:id/rate-confirmation/revisions",
            "/api/loadboard/loads/:id/rate-confirmation/void",
            "/api/loadboard/loads/:id/rate-confirmation/acceptance",
            "/api/loadboard/loads/:id/rate-confirmation/rejection",
        ] {
            assert!(
                source.contains(expected),
                "missing frontend rate confirmation contract {expected}"
            );
        }
    }

    #[test]
    fn load_customer_tender_intake_workflow_surfaces_state_lane_and_actions() {
        let mut load = test_load_record();
        load.customer_tender_records = vec![LoadCustomerTenderRecord {
            id: Some("tender-1".to_string()),
            source: Some("manual".to_string()),
            customer: Some("Acme".to_string()),
            origin: Some("Dallas, TX".to_string()),
            destination: Some("Austin, TX".to_string()),
            pickup_at: Some("2026-05-24T10:00:00Z".to_string()),
            delivery_at: Some("2026-05-24T18:00:00Z".to_string()),
            rate: Some("$1,250".to_string()),
            references: Some(vec!["PO-1".to_string()]),
            state: Some("received".to_string()),
            route_target: Some("/loads/tenders/tender-1".to_string()),
        }];

        let items = load_customer_tender_items(&load, &["search.loads".to_string()]);
        assert!(items
            .iter()
            .any(|(label, value)| label == "State" && value == "Received"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Lane" && value == "Dallas, TX -> Austin, TX"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Refs" && value.contains("PO-1")));
        assert!(items.iter().any(|(label, value)| {
            label == "Actions"
                && value.contains("/api/loadboard/loads/tenders")
                && value.contains("/accept")
                && value.contains("/reject")
        }));

        let source = include_str!("loads.rs");
        for expected in [
            "Customer Tender",
            "LoadCustomerTenderRecord",
            "load_customer_tender_items",
            "/api/loadboard/loads/tenders",
            "/api/loadboard/loads/tenders/:tender_id/accept",
            "/api/loadboard/loads/tenders/:tender_id/reject",
        ] {
            assert!(
                source.contains(expected),
                "missing frontend customer tender contract {expected}"
            );
        }
    }

    #[test]
    fn load_template_workflow_surfaces_patterns_recurrence_and_actions() {
        let mut load = test_load_record();
        load.load_template_records = vec![LoadTemplateRecord {
            id: Some("template-1".to_string()),
            name: Some("Dallas Austin Dry Van".to_string()),
            customer: Some("Acme".to_string()),
            origin: Some("Dallas, TX".to_string()),
            destination: Some("Austin, TX".to_string()),
            equipment: Some("Dry van 53".to_string()),
            references: Some(vec!["PO".to_string(), "BOL".to_string()]),
            recurrence: Some("weekly".to_string()),
            route_target: Some("/loads/templates/template-1".to_string()),
        }];

        let items = load_template_items(&load, &["search.loads".to_string()]);
        assert!(items
            .iter()
            .any(|(label, value)| label == "Template" && value == "Dallas Austin Dry Van"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Lane" && value == "Dallas, TX -> Austin, TX"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Recurring" && value == "Weekly"));
        assert!(items.iter().any(|(label, value)| {
            label == "Actions"
                && value.contains("/api/loadboard/loads/templates")
                && value.contains("/create-load")
                && value.contains("/recurrences")
        }));

        let source = include_str!("loads.rs");
        for expected in [
            "Templates",
            "LoadTemplateRecord",
            "load_template_items",
            "/api/loadboard/loads/templates",
            "/api/loadboard/loads/templates/:template_id/create-load",
            "/api/loadboard/loads/templates/:template_id/recurrences",
        ] {
            assert!(
                source.contains(expected),
                "missing frontend load template contract {expected}"
            );
        }
    }

    #[test]
    fn load_exception_management_surfaces_table_state_owner_escalation_and_actions() {
        let mut load = test_load_record();
        load.exception_state = Some("open".to_string());
        load.exception_severity = Some("critical".to_string());
        load.exception_records = vec![LoadExceptionRecord {
            id: Some("exception-1".to_string()),
            reason_code: Some("carrier".to_string()),
            reason_label: Some("Carrier".to_string()),
            owner: Some("ops@saber.test".to_string()),
            severity: Some("critical".to_string()),
            state: Some("blocked".to_string()),
            due_at: Some("2026-05-24T12:00:00Z".to_string()),
            root_cause: Some("Driver unavailable".to_string()),
            blocking_state: Some("dispatch_blocked".to_string()),
            next_action: Some("Recover carrier".to_string()),
            sla_at: Some("2026-05-24T13:00:00Z".to_string()),
            audit_reference: Some("AUD-EX-1".to_string()),
            resolution_note: None,
            route_target: Some("/loads/load-1/exceptions/exception-1".to_string()),
        }];

        assert_eq!(load_exception_table_state(&load), "Critical open");
        let items = load_exception_items(&load, &["search.loads".to_string()]);
        assert!(items
            .iter()
            .any(|(label, value)| label == "Reason" && value == "Carrier"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Owner" && value == "ops@saber.test"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Due" && value.contains("2026-05-24")));
        assert!(items
            .iter()
            .any(|(label, value)| { label == "Root cause" && value == "Driver unavailable" }));
        assert!(items
            .iter()
            .any(|(label, value)| { label == "Blocker" && value == "dispatch_blocked" }));
        assert!(items
            .iter()
            .any(|(label, value)| { label == "Next" && value == "Recover carrier" }));
        assert!(items
            .iter()
            .any(|(label, value)| { label == "SLA" && value.contains("2026-05-24") }));
        assert!(items
            .iter()
            .any(|(label, value)| { label == "Audit" && value == "AUD-EX-1" }));
        assert!(items.iter().any(|(label, value)| {
            label == "Actions"
                && value.contains("/api/loadboard/loads/load-1/exceptions")
                && value.contains("PATCH")
                && value.contains("/resolve")
                && value.contains("/escalate")
        }));
        assert_eq!(
            load_exception_dashboard_state(&load),
            "Critical | blocked | dispatch_blocked"
        );
        assert!(load_exception_search_text(&load).contains("Driver unavailable"));
        assert_eq!(load_exception_task_state(&load), "exception_blocked");

        let source = include_str!("loads.rs");
        for expected in [
            "Exceptions",
            "LoadExceptionRecord",
            "load_exception_items",
            "load_exception_table_state",
            "load_exception_dashboard_state",
            "load_exception_search_text",
            "load_exception_task_state",
            "/api/loadboard/loads/:id/exceptions",
            "/api/loadboard/loads/:id/exceptions/:exception_id",
            "/api/loadboard/loads/:id/exceptions/:exception_id/resolve",
            "/api/loadboard/loads/:id/exceptions/:exception_id/escalate",
        ] {
            assert!(
                source.contains(expected),
                "missing frontend exception contract {expected}"
            );
        }
    }

    #[test]
    fn load_appointment_workflow_surfaces_confirmed_windows_timezone_and_missing_state() {
        let mut load = test_load_record();
        load.appointment_state = Some("confirmed".to_string());
        load.appointment_timezone = Some("America/Chicago".to_string());
        load.appointment_records = vec![LoadAppointmentRecord {
            id: Some("appointment-1".to_string()),
            stop_type: Some("pickup".to_string()),
            requested_start_at: Some("2026-05-24T10:00:00Z".to_string()),
            requested_end_at: Some("2026-05-24T12:00:00Z".to_string()),
            confirmed_start_at: Some("2026-05-24T11:00:00Z".to_string()),
            confirmed_end_at: Some("2026-05-24T13:00:00Z".to_string()),
            facility_timezone: Some("America/Chicago".to_string()),
            state: Some("confirmed".to_string()),
            route_target: Some("/loads/load-1/appointments/appointment-1".to_string()),
        }];

        assert_eq!(
            load_appointment_table_state(&load),
            "Confirmed America/Chicago"
        );
        let items = load_appointment_items(&load, &["search.loads".to_string()]);
        assert!(items
            .iter()
            .any(|(label, value)| label == "State" && value == "Confirmed"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Stop" && value == "Pickup"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Timezone" && value == "America/Chicago"));
        assert!(items.iter().any(|(label, value)| {
            label == "Actions"
                && value.contains("/api/loadboard/loads/load-1/appointments")
                && value.contains("/confirm")
        }));

        load.appointment_records.clear();
        load.appointment_state = Some("missing".to_string());
        assert_eq!(load_appointment_table_state(&load), "Missing");

        let source = include_str!("loads.rs");
        for expected in [
            "Appointments",
            "LoadAppointmentRecord",
            "load_appointment_items",
            "load_appointment_table_state",
            "/api/loadboard/loads/:id/appointments",
            "/api/loadboard/loads/:id/appointments/:appointment_id/confirm",
        ] {
            assert!(
                source.contains(expected),
                "missing frontend appointment contract {expected}"
            );
        }
    }

    #[test]
    fn load_column_state_keeps_required_identity_columns_visible() {
        let state = LoadColumnState::from_storage("customer,origin");
        let labels: Vec<&str> = state
            .visible_columns_for_permissions(&["search.loads".to_string()])
            .into_iter()
            .map(|column| column.label)
            .collect();

        assert_eq!(
            labels,
            vec!["Load", "Status", "Lifecycle", "Customer", "Origin"]
        );
    }

    #[test]
    fn load_column_state_persists_and_restores_supported_columns() {
        let mut state = LoadColumnState::default();
        state.toggle("carrier");
        state.toggle("driver");
        state.toggle("unknown");

        assert!(!state.is_visible("carrier"));
        assert!(!state.is_visible("driver"));
        assert!(state.is_visible("load"));

        let restored = LoadColumnState::from_storage(&state.storage_value());
        assert!(!restored.is_visible("carrier"));
        assert!(!restored.is_visible("driver"));
        assert!(restored.is_visible("load"));
    }

    #[test]
    fn load_column_storage_key_is_user_scoped() {
        assert_eq!(
            load_column_storage_key(Some(" Operator@SaberTechLogistics.com ")),
            "sabertms-loads-columns-operator@sabertechlogistics.com"
        );
        assert_eq!(
            load_column_storage_key(None),
            "sabertms-loads-columns-workspace"
        );
    }

    #[test]
    fn load_density_normalizes_storage_values() {
        assert_eq!(
            LoadDensity::from_storage(Some("compact")),
            LoadDensity::Compact
        );
        assert_eq!(
            LoadDensity::from_storage(Some("expanded")),
            LoadDensity::Expanded
        );
        assert_eq!(
            LoadDensity::from_storage(Some("bad")),
            LoadDensity::Standard
        );
        assert_eq!(LoadDensity::from_storage(None), LoadDensity::Standard);
    }

    #[test]
    fn load_density_classes_are_stable() {
        assert_eq!(LoadDensity::Compact.class_name(), "loads-density-compact");
        assert_eq!(LoadDensity::Standard.class_name(), "loads-density-standard");
        assert_eq!(LoadDensity::Expanded.class_name(), "loads-density-expanded");
    }

    #[test]
    fn load_virtual_table_window_renders_all_small_pages() {
        let window =
            load_virtual_table_window(LOADS_VIRTUAL_MIN_ROWS - 1, 9_000.0, LoadDensity::Standard);

        assert_eq!(window.start, 0);
        assert_eq!(window.end, LOADS_VIRTUAL_MIN_ROWS - 1);
        assert_eq!(window.before_px, 0);
        assert_eq!(window.after_px, 0);
        assert_eq!(window.rendered_rows(), LOADS_VIRTUAL_MIN_ROWS - 1);
    }

    #[test]
    fn load_virtual_table_window_uses_density_aware_stable_heights() {
        assert_eq!(load_virtual_row_height_px(LoadDensity::Compact), 30);
        assert_eq!(load_virtual_row_height_px(LoadDensity::Standard), 36);
        assert_eq!(load_virtual_row_height_px(LoadDensity::Expanded), 44);

        let window = load_virtual_table_window(250, 3_600.0, LoadDensity::Standard);

        assert_eq!(window.row_height_px, 36);
        assert_eq!(window.start, 92);
        assert_eq!(window.end, 136);
        assert_eq!(window.before_px, 3_312);
        assert_eq!(window.after_px, 4_104);
        assert_eq!(window.rendered_rows(), 44);
    }

    #[test]
    fn load_virtual_table_window_clamps_scroll_edges_without_jumps() {
        let top = load_virtual_table_window(100, -40.0, LoadDensity::Standard);
        assert_eq!(top.start, 0);
        assert_eq!(top.before_px, 0);

        let bottom = load_virtual_table_window(100, 99_999.0, LoadDensity::Standard);
        assert_eq!(bottom.start, 56);
        assert_eq!(bottom.end, 100);
        assert_eq!(bottom.after_px, 0);
    }

    #[test]
    fn load_density_storage_key_is_user_scoped() {
        assert_eq!(
            load_density_storage_key(Some(" Operator@SaberTechLogistics.com ")),
            "sabertms-loads-density-operator@sabertechlogistics.com"
        );
        assert_eq!(
            load_density_storage_key(None),
            "sabertms-loads-density-workspace"
        );
    }

    #[test]
    fn load_severity_mapping_marks_required_operational_risks() {
        let mut load = test_load_record();
        load.status = "Late delivery".to_string();
        load.carrier = None;
        load.documents = Some("Missing POD".to_string());
        load.tracking = Some("Tracking gap".to_string());
        load.margin = Some("Billing hold".to_string());
        load.stloads_state = Some("Sync failed".to_string());

        let severities = load_severities(&load);

        assert!(severities.contains(&LoadSeverity::Late));
        assert!(severities.contains(&LoadSeverity::MissingCarrier));
        assert!(severities.contains(&LoadSeverity::MissingDocuments));
        assert!(severities.contains(&LoadSeverity::TrackingGap));
        assert!(severities.contains(&LoadSeverity::BillingHold));
        assert!(severities.contains(&LoadSeverity::StloadsSyncFailure));
    }

    #[test]
    fn load_row_class_combines_stable_severity_classes() {
        let mut load = test_load_record();
        load.status = "At risk".to_string();
        load.carrier = Some("Blue Line Transport".to_string());
        load.pickup_at = Some("2099-05-24T08:00:00Z".to_string());
        load.delivery_at = Some("2099-05-25T12:00:00Z".to_string());

        assert_eq!(load_row_class(&load), "loads-row loads-severity-at-risk");
    }

    #[test]
    fn delivered_load_without_carrier_is_not_marked_missing_carrier() {
        let mut load = test_load_record();
        load.status = "Delivered".to_string();
        load.carrier = None;

        assert!(!load_severities(&load).contains(&LoadSeverity::MissingCarrier));
    }

    #[test]
    fn load_eta_risk_marks_late_and_at_risk_pickup_and_delivery_states() {
        let now = "2026-05-24T10:00:00Z";
        let mut load = test_load_record();
        load.status = "covered".to_string();
        load.pickup_at = Some("2026-05-24T08:00:00Z".to_string());
        load.delivery_at = Some("2026-05-25T12:00:00Z".to_string());

        let late_pickup = load_eta_risk(&load, now);
        assert_eq!(late_pickup.state, LoadEtaRiskState::PickupLate);
        assert_eq!(late_pickup.label, "Late pickup");
        assert_eq!(late_pickup.reason, "Pickup past due");
        assert_eq!(late_pickup.route_target, "/loads/load-1/stops/pickup");
        assert!(load_severities_at(&load, now).contains(&LoadSeverity::Late));

        load.status = "in_transit".to_string();
        load.pickup_at = Some("2026-05-24T08:00:00Z".to_string());
        load.delivery_at = Some("2026-05-24T09:30:00Z".to_string());
        let late_delivery = load_eta_risk(&load, now);
        assert_eq!(late_delivery.state, LoadEtaRiskState::DeliveryLate);
        assert_eq!(late_delivery.label, "Late delivery");
        assert_eq!(late_delivery.reason, "Delivery past due");
        assert_eq!(late_delivery.route_target, "/loads/load-1/stops/delivery");

        load.delivery_at = Some("2026-05-24T11:30:00Z".to_string());
        let delivery_risk = load_eta_risk(&load, now);
        assert_eq!(delivery_risk.state, LoadEtaRiskState::DeliveryRisk);
        assert_eq!(delivery_risk.label, "Delivery risk");
        assert_eq!(delivery_risk.reason, "Delivery inside 2h");
        assert!(load_severities_at(&load, now).contains(&LoadSeverity::AtRisk));

        load.status = "covered".to_string();
        load.pickup_at = Some("2026-05-24T11:00:00Z".to_string());
        load.delivery_at = Some("2026-05-24T18:00:00Z".to_string());
        let pickup_risk = load_eta_risk(&load, now);
        assert_eq!(pickup_risk.state, LoadEtaRiskState::PickupRisk);
        assert_eq!(pickup_risk.label, "Pickup risk");
        assert_eq!(pickup_risk.reason, "Pickup inside 2h");
    }

    #[test]
    fn load_operational_alerts_cover_required_categories_and_routes() {
        let now = "2026-05-24T10:00:00Z";
        let mut pickup = test_load_record();
        pickup.status = "covered".to_string();
        pickup.pickup_at = Some("2026-05-24T08:00:00Z".to_string());
        pickup.delivery_at = Some("2026-05-25T12:00:00Z".to_string());
        pickup.carrier = None;
        pickup.documents = Some("Missing POD".to_string());
        pickup.tracking = Some("Stale tracking".to_string());
        pickup.stloads_state = Some("Sync failed".to_string());
        pickup.margin = Some("Billing hold".to_string());

        let alerts = load_operational_alerts_at(&pickup, now, &["search.accounting".to_string()]);

        assert_eq!(
            alerts
                .iter()
                .map(|alert| alert.kind.as_str())
                .collect::<Vec<_>>(),
            vec![
                "late_pickup",
                "missing_carrier",
                "missing_documents",
                "stale_tracking",
                "failed_stloads",
                "billing_hold"
            ]
        );
        assert!(alerts
            .iter()
            .all(|alert| !alert.label.contains("placeholder")));
        assert!(alerts.iter().any(|alert| {
            alert.label == "Late pickup"
                && alert.detail == "Pickup past due"
                && alert.route_target == "/loads/load-1/stops/pickup"
        }));
        assert!(alerts.iter().any(|alert| {
            alert.label == "Missing carrier"
                && alert.detail == "Carrier needed"
                && alert.route_target == "/loads/load-1/carrier"
        }));
        assert!(alerts.iter().any(|alert| {
            alert.label == "Missing docs"
                && alert.detail == "Missing POD"
                && alert.route_target == "/loads/load-1/documents"
        }));
        assert!(alerts.iter().any(|alert| {
            alert.label == "Stale tracking"
                && alert.detail == "Stale tracking"
                && alert.route_target == "/loads/load-1/tracking"
        }));
        assert!(alerts.iter().any(|alert| {
            alert.label == "STLoads failed"
                && alert.detail == "Sync failed"
                && alert.route_target == "/loads/load-1/stloads/reconciliation"
        }));
        assert!(alerts.iter().any(|alert| {
            alert.label == "Billing hold"
                && alert.detail == "Billing hold"
                && alert.route_target == "/loads/load-1/accounting"
        }));

        let mut delivery = test_load_record();
        delivery.status = "in_transit".to_string();
        delivery.pickup_at = Some("2026-05-24T08:00:00Z".to_string());
        delivery.delivery_at = Some("2026-05-24T09:30:00Z".to_string());
        let delivery_alerts = load_operational_alerts_at(&delivery, now, &[]);
        assert!(delivery_alerts.iter().any(|alert| {
            alert.kind.as_str() == "late_delivery"
                && alert.label == "Late delivery"
                && alert.route_target == "/loads/load-1/stops/delivery"
        }));
    }

    #[test]
    fn load_operational_alert_items_are_terse_actionable_and_permission_filtered() {
        let now = "2026-05-24T10:00:00Z";
        let mut load = test_load_record();
        load.status = "covered".to_string();
        load.pickup_at = Some("2026-05-24T08:00:00Z".to_string());
        load.delivery_at = Some("2026-05-25T12:00:00Z".to_string());
        load.carrier = None;
        load.margin = Some("Billing hold".to_string());

        let denied = load_operational_alert_items_at(&load, now, &[]);
        assert!(denied
            .iter()
            .any(|(label, value)| label == "Count" && value == "2 open"));
        assert!(denied.iter().any(|(label, value)| {
            label == "Alerts" && value == "Late pickup -> /loads/load-1/stops/pickup | Missing carrier -> /loads/load-1/carrier"
        }));
        assert!(!denied
            .iter()
            .any(|(_, value)| value.contains("/loads/load-1/accounting")));

        let permitted = load_operational_alert_items_at(
            &load,
            now,
            &["search.loads".to_string(), "search.accounting".to_string()],
        );
        assert!(permitted
            .iter()
            .any(|(label, value)| label == "Count" && value == "3 open"));
        assert!(permitted.iter().any(|(label, value)| {
            label == "Alerts" && value.contains("Billing hold -> /loads/load-1/accounting")
        }));
        assert!(permitted.iter().any(|(label, value)| {
            label == "Actions"
                && value.contains(
                    "POST /api/loadboard/loads/load-1/alerts/billing_hold/acknowledgements",
                )
                && value.contains("audit loads.alert_acknowledge")
        }));

        let clear = test_load_record();
        let clear_items = load_operational_alert_items_at(&clear, "2026-05-24T06:00:00Z", &[]);
        assert!(clear_items
            .iter()
            .any(|(label, value)| label == "Count" && value == "Clear"));
        assert!(clear_items
            .iter()
            .any(|(label, value)| label == "Alerts" && value == "No alerts"));
    }

    #[test]
    fn load_alert_acknowledgement_keeps_unresolved_alerts_visible_and_audited() {
        let now = "2026-05-24T10:00:00Z";
        let mut load = test_load_record();
        load.status = "covered".to_string();
        load.pickup_at = Some("2026-05-24T08:00:00Z".to_string());
        load.delivery_at = Some("2026-05-25T12:00:00Z".to_string());
        load.audit_records = vec![LoadAuditRecord {
            id: Some("ack-1".to_string()),
            event_type: Some("load_alert_acknowledged".to_string()),
            label: Some("Alert acknowledged".to_string()),
            occurred_at: Some("2026-05-24T10:01:00Z".to_string()),
            actor: Some("ops@saber.test".to_string()),
            source: Some("loads".to_string()),
            route_target: Some("/loads/load-1/audit/ack-1".to_string()),
            summary: Some("late_pickup acknowledged by ops@saber.test".to_string()),
        }];

        let alerts = load_operational_alerts_at(&load, now, &["search.loads".to_string()]);
        let items = load_operational_alert_items_at(&load, now, &["search.loads".to_string()]);

        assert!(alerts
            .iter()
            .any(|alert| alert.kind.as_str() == "late_pickup"));
        assert!(items.iter().any(|(label, value)| {
            label == "Alerts" && value.contains("Late pickup -> /loads/load-1/stops/pickup")
        }));
        assert!(items.iter().any(|(label, value)| {
            label == "Acknowledged" && value.contains("late_pickup acknowledged")
        }));
        assert!(items.iter().any(|(label, value)| {
            label == "Actions"
                && value.contains(
                    "POST /api/loadboard/loads/load-1/alerts/late_pickup/acknowledgements",
                )
                && value.contains("idempotency load-1:alert_acknowledge:late_pickup")
                && value.contains("audit loads.alert_acknowledge")
        }));
    }

    #[test]
    fn load_alert_acknowledgement_action_requires_load_permission() {
        let now = "2026-05-24T10:00:00Z";
        let mut load = test_load_record();
        load.status = "covered".to_string();
        load.pickup_at = Some("2026-05-24T08:00:00Z".to_string());
        load.delivery_at = Some("2026-05-25T12:00:00Z".to_string());

        let denied = load_operational_alert_items_at(&load, now, &[]);

        assert!(denied
            .iter()
            .any(|(label, value)| { label == "Actions" && value == "Not permitted" }));
    }

    #[test]
    fn load_summary_surfaces_eta_risk_without_verbose_copy() {
        let mut load = test_load_record();
        load.status = "in_transit".to_string();
        load.pickup_at = Some("2026-05-24T08:00:00Z".to_string());
        load.delivery_at = Some("2026-05-24T09:30:00Z".to_string());

        let items = load_summary_items_at(
            &load,
            &["search.loads".to_string()],
            "2026-05-24T10:00:00Z",
            None,
        );

        assert!(items.iter().any(|(label, value)| {
            label == "ETA"
                && value == "Late delivery | Delivery past due | /loads/load-1/stops/delivery"
        }));

        assert!(include_str!("../../../apiroutes.md").contains("ETA and late-risk policy"));
    }

    #[test]
    fn loads_command_bar_defines_required_operator_controls() {
        let controls: Vec<&str> = LOADS_COMMAND_CONTROLS
            .iter()
            .map(|control| control.id)
            .collect();

        assert_eq!(
            controls,
            vec![
                "q",
                "status",
                "date_range",
                "customer",
                "carrier",
                "refresh",
                "export",
                "new_load",
            ]
        );
    }

    #[test]
    fn loads_command_bar_permissions_disable_unavailable_actions() {
        let read_only = loads_command_permissions(&["search.loads".to_string()]);
        assert!(read_only.can_filter);
        assert!(read_only.can_refresh);
        assert!(!read_only.can_export);
        assert!(read_only.can_create_load);

        let export_only = loads_command_permissions(&["search.export".to_string()]);
        assert!(!export_only.can_filter);
        assert!(!export_only.can_refresh);
        assert!(export_only.can_export);
        assert!(!export_only.can_create_load);
    }

    #[test]
    fn load_permission_policy_gates_required_controls_and_restricted_data() {
        assert_eq!(
            LOADS_PERMISSION_TOKENS,
            &[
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
            ]
        );

        let mut load = test_load_record();
        load.documents = Some("Missing POD".to_string());
        let denied = load_permission_policy(Some(&load), &[]);

        assert!(!denied.can_create_load);
        assert!(!denied.can_update_load);
        assert!(!denied.can_export);
        assert!(!denied.can_view_accounting);
        assert!(!denied.can_upload_documents);
        assert!(!denied.can_assign_carrier);
        assert!(!denied.can_push_stloads);
        assert!(denied.hidden_fields.contains(&"accounting"));
        assert_eq!(
            load_permission_denial_reason("push_stloads", &denied),
            "Not permitted"
        );

        let allowed = load_permission_policy(
            Some(&load),
            &[
                "search.loads".to_string(),
                "search.documents".to_string(),
                "search.accounting".to_string(),
                "search.export".to_string(),
            ],
        );

        assert!(allowed.can_create_load);
        assert!(allowed.can_update_load);
        assert!(allowed.can_export);
        assert!(allowed.can_view_accounting);
        assert!(allowed.can_upload_documents);
        assert!(allowed.can_assign_carrier);
        assert!(allowed.can_push_stloads);
        assert!(!allowed.hidden_fields.contains(&"accounting"));
    }

    #[test]
    fn load_permission_policy_handles_create_without_selected_load_and_terminal_records() {
        let create_only = load_permission_policy(None, &["search.loads".to_string()]);
        assert!(create_only.can_create_load);
        assert!(!create_only.can_update_load);
        assert!(!create_only.can_assign_carrier);

        let mut closed = test_load_record();
        closed.status = "Closed".to_string();
        let policy = load_permission_policy(
            Some(&closed),
            &[
                "search.loads".to_string(),
                "search.documents".to_string(),
                "search.export".to_string(),
            ],
        );

        assert!(policy.can_create_load);
        assert!(!policy.can_update_load);
        assert!(!policy.can_assign_carrier);
        assert!(!policy.can_push_stloads);
        assert_eq!(
            load_permission_denial_reason("update_load", &policy),
            "Closed load"
        );
    }

    #[test]
    fn responsive_loads_css_keeps_dense_desktop_table_and_scroll_axes() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".loads-table-scroll"));
        assert!(styles.contains("overflow: auto"));
        assert!(styles.contains("max-height: min(64vh, 760px)"));
        assert!(styles.contains(".loads-virtual-spacer td"));
        assert!(styles.contains(".dense-loads-table table"));
        assert!(styles.contains("min-width: 1720px"));
        assert!(styles.contains(".loads-workspace-grid"));
        assert!(styles.contains("var(--loads-inspector-width, 380px)"));
    }

    #[test]
    fn responsive_loads_css_covers_tablet_and_mobile_operator_layouts() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains("@media (max-width: 1120px)"));
        assert!(styles.contains(".loads-command-bar,\n  .loads-grid-header"));
        assert!(styles.contains(".loads-workspace-grid,\n  .loads-workspace-grid.inspector-open"));
        assert!(styles.contains("@media (max-width: 760px)"));
        assert!(styles.contains(".loads-inspector-drawer.inspector-open"));
        assert!(styles.contains("height: calc(100dvh - 16px)"));
        assert!(styles.contains(".loads-command-actions a,\n  .loads-command-actions button"));
        assert!(styles.contains(".loads-table-scroll {\n    max-width: 100%;"));
    }

    #[test]
    fn loads_accessibility_contract_names_table_rows_and_actions() {
        let source = include_str!("loads.rs");

        assert!(source.contains("aria-label=\"Loads table\""));
        assert!(source.contains("scope=\"col\""));
        assert!(source.contains("aria-selected"));
        assert!(source.contains("aria-label=load_row_aria_label"));
        assert!(source.contains("aria-label=load_action_aria_label"));
        assert!(source.contains("loads-virtual-spacer"));
        assert!(source.contains("aria-hidden=\"true\""));
    }

    #[test]
    fn loads_accessibility_helpers_keep_labels_terse_and_specific() {
        let load = test_load_record();
        let action = load_action_button(
            &load,
            "Push STLoads",
            "/api/loadboard/stloads/push?load_id=load-1".to_string(),
            "POST",
            "loads.push_stloads",
            false,
            "Not permitted".to_string(),
        );

        assert_eq!(
            load_row_aria_label(&load),
            "Load SBR-1001 Covered Dallas, TX to Atlanta, GA"
        );
        assert_eq!(
            load_action_aria_label(&action),
            "Push STLoads unavailable: Not permitted"
        );
        assert!(load_action_aria_label(&action).len() < 80);
    }

    #[test]
    fn loads_accessibility_css_covers_focus_and_dark_contrast_hooks() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".loads-page:focus-visible"));
        assert!(styles.contains(".loads-command-bar input:focus-visible"));
        assert!(styles.contains(".loads-action-button:focus-visible"));
        assert!(styles.contains(".loads-filter-chip:focus-visible"));
        assert!(styles.contains("outline: 2px solid rgba(135, 198, 231, 0.75)"));
        assert!(styles.contains("color: #eef8ff"));
        assert!(styles.contains("color: #9bd7f5"));
    }

    #[test]
    fn loads_frontend_contract_tests_cover_required_operator_surfaces() {
        assert_eq!(
            LOADS_FRONTEND_CONTRACT_AREAS,
            &[
                "table_columns",
                "filters",
                "sorting",
                "selection",
                "inspector_sections",
                "empty_states",
                "loading_states",
                "error_states",
                "permissions",
                "responsive_classes",
            ]
        );

        let permissions = vec![
            "search.loads".to_string(),
            "search.documents".to_string(),
            "search.accounting".to_string(),
            "search.export".to_string(),
        ];
        let load = test_load_record();
        let filters = LoadCommandFilters {
            query: "SBR".to_string(),
            status: "covered".to_string(),
            sort: "pickup_asc".to_string(),
            selected_id: load.id.clone(),
            inspector: "open".to_string(),
            document_state: "missing".to_string(),
            tracking_state: "stale".to_string(),
            accounting_state: "hold".to_string(),
            stloads_state: "posted".to_string(),
            ..Default::default()
        };

        assert!(LOAD_COLUMNS
            .iter()
            .any(|column| column.id == "load" && column.required));
        assert!(LOAD_COLUMNS
            .iter()
            .any(|column| column.id == "rate" && column.permission == Some("search.accounting")));
        assert!(loads_data_url(&filters).contains("/api/loadboard/loads?q=SBR"));
        assert!(loads_search_url(&filters).contains("sort=pickup_asc"));
        assert_eq!(
            selected_load_record(&[load.clone()], &filters).map(|load| load.id.as_str()),
            Some("load-1")
        );
        assert_eq!(
            load_inspector_section_titles(),
            vec![
                "Summary",
                "Service",
                "Alerts",
                "Notifications",
                "Customer Tender",
                "Templates",
                "Exceptions",
                "Appointments",
                "Stops",
                "Contacts",
                "Carrier",
                "Rate Confirmation",
                "Tracking",
                "Documents",
                "Attachments",
                "Claims",
                "Messages",
                "Notes",
                "Tasks",
                "Data Quality",
                "Profitability",
                "Accounting",
                "STLoads",
                "Audit",
            ]
        );
        assert_eq!(
            load_table_empty_state(&filters, true, &permissions).kind,
            "no-results"
        );
        assert_eq!(
            load_loading_kind(&filters, true, true, false),
            LoadLoadingKind::Refresh
        );
        assert!(load_error_state(LoadErrorKind::BackendUnavailable, true).preserve_existing_data);
        assert!(load_permission_policy(Some(&load), &permissions).can_push_stloads);

        let styles = include_str!("../../styles.css");
        assert!(styles.contains(".loads-workspace-grid"));
        assert!(styles.contains("@media (max-width: 760px)"));

        let route_docs = include_str!("../../../apiroutes.md");
        assert!(route_docs.contains("Loads frontend contract tests:"));
        assert!(route_docs.contains("GET   /api/loadboard/loads"));
        assert!(route_docs.contains("POST  /api/loadboard/stloads/push?load_id={load_id}"));
    }

    #[test]
    fn loads_export_url_keeps_filters_in_query_string() {
        let filters = LoadCommandFilters {
            query: "SBR 1001".to_string(),
            status: "covered".to_string(),
            date_range: "today".to_string(),
            customer: "Acme".to_string(),
            carrier: "Blue Line".to_string(),
            ..Default::default()
        };

        assert_eq!(
            loads_export_url(&filters),
            "/api/loadboard/loads/export?q=SBR%201001&status=covered&date_range=today&customer=Acme&carrier=Blue%20Line"
        );
    }

    #[test]
    fn loads_data_url_keeps_search_filters_in_query_string() {
        let filters = LoadCommandFilters {
            query: "REF 42".to_string(),
            status: "covered".to_string(),
            date_range: "this_week".to_string(),
            customer: "Acme".to_string(),
            carrier: "Blue Line".to_string(),
            ..Default::default()
        };

        assert_eq!(
            loads_data_url(&filters),
            "/api/loadboard/loads?q=REF%2042&status=covered&date_range=this_week&customer=Acme&carrier=Blue%20Line"
        );
        assert_eq!(
            loads_search_url(&filters),
            "/loads?q=REF%2042&status=covered&date_range=this_week&customer=Acme&carrier=Blue%20Line"
        );
    }

    #[test]
    fn load_search_policy_blocks_broad_empty_queries() {
        assert!(!should_request_loads(&LoadCommandFilters::default()));

        let mut short_query = LoadCommandFilters::default();
        short_query.query = "A".to_string();
        assert!(!should_request_loads(&short_query));

        short_query.status = "covered".to_string();
        assert!(should_request_loads(&short_query));

        let mut reference_query = LoadCommandFilters::default();
        reference_query.query = "REF42".to_string();
        assert!(should_request_loads(&reference_query));
    }

    #[test]
    fn load_empty_state_distinguishes_ready_empty_and_no_results_without_demo_rows() {
        let ready = load_table_empty_state(&LoadCommandFilters::default(), false, &[]);

        assert_eq!(ready.kind, "ready");
        assert_eq!(ready.title, "Ready");
        assert_eq!(ready.detail, "Search or filter loads");
        assert_eq!(ready.action_href, None);

        let empty = load_table_empty_state(&LoadCommandFilters::default(), true, &[]);

        assert_eq!(empty.kind, "empty");
        assert_eq!(empty.title, "No loads");
        assert_eq!(empty.detail, "No load records returned");
        assert_eq!(empty.action_href, None);

        let filtered = LoadCommandFilters {
            status: "covered".to_string(),
            customer: "Acme".to_string(),
            ..Default::default()
        };
        let no_results = load_table_empty_state(&filtered, true, &["search.loads".to_string()]);

        assert_eq!(no_results.kind, "no-results");
        assert_eq!(no_results.title, "No results");
        assert_eq!(no_results.detail, "No loads match these filters");
        assert_eq!(no_results.action_label, Some("Clear filters"));
        assert_eq!(no_results.action_href.as_deref(), Some("/loads"));
        assert!(!no_results.detail.to_ascii_lowercase().contains("demo"));
        assert!(!no_results
            .detail
            .to_ascii_lowercase()
            .contains("placeholder"));
    }

    #[test]
    fn load_clear_filters_url_resets_loads_route_without_preserving_filter_params() {
        let filters = LoadCommandFilters {
            query: "SBR".to_string(),
            status: "covered".to_string(),
            customer: "Acme".to_string(),
            selected_id: "load-1".to_string(),
            inspector: "open".to_string(),
            ..Default::default()
        };

        assert_eq!(load_clear_filters_url(&filters), "/loads");
    }

    #[test]
    fn load_loading_kind_distinguishes_initial_refresh_pagination_inspector_and_stloads_sync() {
        let mut filters = LoadCommandFilters::default();

        assert_eq!(
            load_loading_kind(&filters, false, false, false),
            LoadLoadingKind::Initial
        );
        assert_eq!(
            load_loading_kind(&filters, true, true, false),
            LoadLoadingKind::Refresh
        );

        filters.cursor = "25".to_string();
        assert_eq!(
            load_loading_kind(&filters, true, true, false),
            LoadLoadingKind::Pagination
        );

        filters.cursor.clear();
        filters.selected_id = "load-1".to_string();
        filters.inspector = "open".to_string();
        assert_eq!(
            load_loading_kind(&filters, true, false, false),
            LoadLoadingKind::Inspector
        );
        assert_eq!(
            load_loading_kind(&filters, true, true, true),
            LoadLoadingKind::StloadsSync
        );
    }

    #[test]
    fn load_loading_labels_are_short_stable_and_accessible() {
        let kinds = [
            LoadLoadingKind::Initial,
            LoadLoadingKind::Refresh,
            LoadLoadingKind::Pagination,
            LoadLoadingKind::Inspector,
            LoadLoadingKind::StloadsSync,
        ];

        for kind in kinds {
            assert!(load_loading_label(kind).len() <= 12);
            assert!(load_loading_aria_label(kind).contains("loading"));
        }

        assert_eq!(load_loading_label(LoadLoadingKind::Initial), "Loading");
        assert_eq!(load_loading_label(LoadLoadingKind::Refresh), "Refreshing");
        assert_eq!(load_loading_label(LoadLoadingKind::Pagination), "Paging");
        assert_eq!(load_loading_label(LoadLoadingKind::Inspector), "Loading");
        assert_eq!(load_loading_label(LoadLoadingKind::StloadsSync), "Syncing");
        assert_eq!(
            load_loading_table_class(),
            "loads-table-state loads-loading-state"
        );
    }

    #[test]
    fn load_stloads_sync_loading_reads_load_and_push_state_without_demo_rows() {
        let mut load = test_load_record();
        assert!(!load_has_stloads_sync_loading(&[load.clone()]));

        load.stloads_state = Some("Queued".to_string());
        assert!(load_has_stloads_sync_loading(&[load.clone()]));

        load.stloads_state = Some("Posted".to_string());
        load.stloads_records.push(LoadStloadsRecord {
            push_status: Some("Syncing".to_string()),
            ..Default::default()
        });
        assert!(load_has_stloads_sync_loading(&[load]));
    }

    #[test]
    fn load_filters_round_trip_url_query_state() {
        let filters = load_filters_from_query_string(
            "q=SBR%201001&status=covered&date_range=today&customer=Acme&carrier=Blue%20Line",
        );

        assert_eq!(filters.query, "SBR 1001");
        assert_eq!(filters.status, "covered");
        assert_eq!(filters.date_range, "today");
        assert_eq!(filters.customer, "Acme");
        assert_eq!(filters.carrier, "Blue Line");
    }

    #[test]
    fn builtin_load_saved_filters_cover_required_views() {
        let labels: Vec<String> = builtin_load_saved_filters()
            .into_iter()
            .map(|view| view.label)
            .collect();

        assert_eq!(
            labels,
            vec![
                "Active",
                "Uncovered",
                "Covered",
                "In Transit",
                "Delivered",
                "Exceptions",
                "Needs Docs",
                "Needs Billing",
                "STLoads Posted",
            ]
        );
    }

    #[test]
    fn load_saved_filter_apply_uses_existing_load_url_contract() {
        let view = builtin_load_saved_filters()
            .into_iter()
            .find(|view| view.id == "needs-docs")
            .expect("needs-docs view");

        assert_eq!(loads_search_url(&view.filters), "/loads?q=missing%20docs");
    }

    #[test]
    fn load_custom_saved_views_serialize_and_restore_current_filters() {
        let filters = LoadCommandFilters {
            query: "REF 42".to_string(),
            status: "covered".to_string(),
            date_range: "today".to_string(),
            customer: "Acme".to_string(),
            carrier: "Blue Line".to_string(),
            ..Default::default()
        };
        let custom = custom_load_saved_view("Ops Watch", &filters);
        let encoded = encode_custom_load_saved_views(&[custom.clone()]);
        let restored = decode_custom_load_saved_views(&encoded);

        assert_eq!(restored, vec![custom]);
    }

    #[test]
    fn load_saved_view_storage_keys_are_user_scoped() {
        assert_eq!(
            load_saved_views_storage_key(Some(" Operator@SaberTechLogistics.com ")),
            "sabertms-loads-saved-views-operator@sabertechlogistics.com"
        );
        assert_eq!(
            load_selected_view_storage_key(None),
            "sabertms-loads-selected-view-workspace"
        );
    }

    #[test]
    fn load_preferences_payload_covers_persisted_operator_state() {
        let mut filters = LoadCommandFilters {
            query: "SBR".to_string(),
            status: "covered".to_string(),
            sort: "pickup_asc".to_string(),
            inspector: "open".to_string(),
            selected_id: "load-1".to_string(),
            ..Default::default()
        };
        let mut columns = LoadColumnState::default();
        columns.toggle("carrier");

        let payload = load_preferences_payload(
            &columns,
            LoadDensity::Compact,
            Some("covered"),
            &filters,
            440,
            "tracking",
            Some("America/New_York"),
            &[custom_load_saved_view("Covered Dallas", &filters)],
        );

        assert_eq!(payload.columns, columns.storage_value());
        assert_eq!(payload.density, "compact");
        assert_eq!(payload.selected_view.as_deref(), Some("covered"));
        assert_eq!(payload.sort, "pickup_asc");
        assert_eq!(payload.filters.query, "SBR");
        assert_eq!(payload.filters.status, "covered");
        assert_eq!(payload.inspector_width_px, 440);
        assert_eq!(payload.timeline_filter, "tracking");
        assert_eq!(
            payload.display_timezone.as_deref(),
            Some("America/New_York")
        );
        assert_eq!(payload.saved_views.len(), 1);
        assert_eq!(
            decode_load_preferences(&encode_load_preferences(&payload)),
            Some(payload)
        );

        filters.sort = "bad".to_string();
        let normalized = load_preferences_payload(
            &columns,
            LoadDensity::Expanded,
            None,
            &filters,
            900,
            "bad",
            Some("Not/AZone"),
            &[],
        );
        assert_eq!(normalized.sort, "updated_desc");
        assert_eq!(normalized.inspector_width_px, LOADS_INSPECTOR_WIDTH_MAX);
        assert_eq!(normalized.timeline_filter, "all");
        assert_eq!(normalized.display_timezone, None);
    }

    #[test]
    fn load_preferences_restore_prefers_backend_then_local_then_defaults() {
        let local = LoadPreferences {
            columns: "load,status,customer".to_string(),
            density: "compact".to_string(),
            selected_view: Some("local".to_string()),
            sort: "pickup_asc".to_string(),
            filters: LoadCommandFilters {
                query: "local".to_string(),
                ..Default::default()
            },
            inspector_width_px: 420,
            timeline_filter: "document".to_string(),
            display_timezone: Some("America/Chicago".to_string()),
            saved_views: Vec::new(),
        };
        let backend = LoadPreferences {
            columns: "load,status,carrier".to_string(),
            density: "expanded".to_string(),
            selected_view: Some("backend".to_string()),
            sort: "delivery_desc".to_string(),
            filters: LoadCommandFilters {
                query: "backend".to_string(),
                ..Default::default()
            },
            inspector_width_px: 460,
            timeline_filter: "stloads".to_string(),
            display_timezone: Some("America/New_York".to_string()),
            saved_views: Vec::new(),
        };

        assert_eq!(
            load_restore_preferences(Some(backend.clone()), Some(local.clone())).source,
            LoadPreferenceSource::Backend
        );
        assert_eq!(
            load_restore_preferences(None, Some(local.clone())).source,
            LoadPreferenceSource::Local
        );
        assert_eq!(
            load_restore_preferences(None, None).source,
            LoadPreferenceSource::Default
        );
        assert_eq!(
            load_restore_preferences(Some(backend), Some(local))
                .preferences
                .filters
                .query,
            "backend"
        );
    }

    #[test]
    fn load_preferences_reset_returns_production_defaults_and_user_scoped_key() {
        let reset = load_default_preferences();

        assert_eq!(reset.columns, LoadColumnState::default().storage_value());
        assert_eq!(reset.density, "standard");
        assert_eq!(reset.selected_view, None);
        assert_eq!(reset.sort, "updated_desc");
        assert_eq!(reset.filters, LoadCommandFilters::default());
        assert_eq!(reset.inspector_width_px, LOADS_INSPECTOR_WIDTH_DEFAULT);
        assert_eq!(reset.timeline_filter, "all");

        assert_eq!(
            load_preferences_storage_key(Some(" Operator@SaberTechLogistics.com ")),
            "sabertms-loads-preferences-operator@sabertechlogistics.com"
        );
    }

    #[test]
    fn advanced_load_filters_round_trip_url_and_data_routes() {
        let filters = LoadCommandFilters {
            query: "SBR".to_string(),
            status: "covered".to_string(),
            date_range: "custom".to_string(),
            customer: "Acme".to_string(),
            carrier: "Blue Line".to_string(),
            reference: "PO-123".to_string(),
            sort: String::new(),
            limit: String::new(),
            cursor: String::new(),
            selected_id: String::new(),
            inspector: String::new(),
            owner: "ops@saber.test".to_string(),
            origin: "Dallas".to_string(),
            destination: "Atlanta".to_string(),
            pickup_from: "2026-05-24".to_string(),
            pickup_to: "2026-05-25".to_string(),
            delivery_from: "2026-05-26".to_string(),
            delivery_to: "2026-05-27".to_string(),
            document_state: "missing".to_string(),
            tracking_state: "stale".to_string(),
            accounting_state: "hold".to_string(),
            stloads_state: "posted".to_string(),
        };

        assert_eq!(
            loads_search_url(&filters),
            "/loads?q=SBR&status=covered&date_range=custom&customer=Acme&carrier=Blue%20Line&reference=PO-123&owner=ops%40saber.test&origin=Dallas&destination=Atlanta&pickup_from=2026-05-24&pickup_to=2026-05-25&delivery_from=2026-05-26&delivery_to=2026-05-27&document_state=missing&tracking_state=stale&accounting_state=hold&stloads_state=posted"
        );
        assert_eq!(
            load_filters_from_query_string(&loads_search_url(&filters).replace("/loads?", "")),
            filters
        );
    }

    #[test]
    fn advanced_load_filter_chips_are_removable_and_terse() {
        let mut filters = LoadCommandFilters {
            owner: "ops@saber.test".to_string(),
            origin: "Dallas".to_string(),
            accounting_state: "hold".to_string(),
            ..Default::default()
        };
        let chips = active_load_filter_chips(&filters, &["search.accounting".to_string()]);

        assert_eq!(
            chips.iter().map(|chip| chip.label).collect::<Vec<_>>(),
            vec!["Owner", "Origin", "Acct"]
        );

        clear_load_filter(&mut filters, "origin");
        assert_eq!(filters.origin, "");
        assert_eq!(filters.owner, "ops@saber.test");
    }

    #[test]
    fn advanced_load_filters_hide_accounting_without_permission() {
        let filters = LoadCommandFilters {
            accounting_state: "hold".to_string(),
            tracking_state: "stale".to_string(),
            ..Default::default()
        };

        assert_eq!(
            active_load_filter_chips(&filters, &["search.loads".to_string()])
                .into_iter()
                .map(|chip| chip.id)
                .collect::<Vec<_>>(),
            vec!["tracking_state"]
        );
    }

    #[test]
    fn load_sort_round_trips_url_data_export_and_saved_view_state() {
        let filters = LoadCommandFilters {
            query: "SBR".to_string(),
            sort: "pickup_asc".to_string(),
            ..Default::default()
        };

        assert_eq!(loads_search_url(&filters), "/loads?q=SBR&sort=pickup_asc");
        assert_eq!(
            loads_data_url(&filters),
            "/api/loadboard/loads?q=SBR&sort=pickup_asc"
        );
        assert_eq!(
            loads_export_url(&filters),
            "/api/loadboard/loads/export?q=SBR&sort=pickup_asc"
        );
        assert_eq!(
            load_filters_from_query_string("q=SBR&sort=pickup_asc"),
            filters
        );

        let custom = custom_load_saved_view("Pickup", &filters);
        let restored = decode_custom_load_saved_views(&encode_custom_load_saved_views(&[custom]));

        assert_eq!(restored[0].filters.sort, "pickup_asc");
    }

    #[test]
    fn load_sort_options_cover_production_columns_and_storage_key_is_user_scoped() {
        let sort_ids = LOADS_SORT_OPTIONS
            .iter()
            .map(|(value, _)| *value)
            .collect::<Vec<_>>();

        for required in [
            "load_asc",
            "load_desc",
            "status_asc",
            "status_desc",
            "customer_asc",
            "customer_desc",
            "pickup_asc",
            "pickup_desc",
            "delivery_asc",
            "delivery_desc",
            "carrier_asc",
            "carrier_desc",
            "rate_asc",
            "rate_desc",
            "margin_asc",
            "margin_desc",
            "updated_asc",
            "updated_desc",
            "owner_asc",
            "owner_desc",
            "stloads_asc",
            "stloads_desc",
        ] {
            assert!(sort_ids.contains(&required), "missing sort {required}");
        }

        assert_eq!(
            load_sort_storage_key(Some(" Operator@SaberTechLogistics.com ")),
            "sabertms-loads-sort-operator@sabertechlogistics.com"
        );
        assert_eq!(normalize_load_sort(Some("bad")), "updated_desc");
    }

    #[test]
    fn load_pagination_round_trips_url_data_route_and_clears_cursor_on_filter_change() {
        let filters = LoadCommandFilters {
            query: "SBR".to_string(),
            limit: "50".to_string(),
            cursor: "100".to_string(),
            sort: "updated_desc".to_string(),
            ..Default::default()
        };

        assert_eq!(
            loads_search_url(&filters),
            "/loads?q=SBR&sort=updated_desc&limit=50&cursor=100"
        );
        assert_eq!(
            loads_data_url(&filters),
            "/api/loadboard/loads?q=SBR&sort=updated_desc&limit=50&cursor=100"
        );
        assert_eq!(
            load_filters_from_query_string("q=SBR&limit=50&cursor=100").cursor,
            "100"
        );

        let mut next = filters.clone();
        reset_load_cursor(&mut next);
        assert_eq!(next.cursor, "");
        assert_eq!(next.limit, "50");
    }

    #[test]
    fn load_pagination_links_preserve_filters_and_bound_page_size() {
        let filters = LoadCommandFilters {
            query: "SBR".to_string(),
            limit: "999".to_string(),
            cursor: "bad".to_string(),
            ..Default::default()
        };

        assert_eq!(normalize_load_limit(Some(&filters.limit)), "100");
        assert_eq!(normalize_load_cursor(Some(&filters.cursor)), "");
        assert_eq!(
            loads_next_page_url(&filters, Some(75)),
            "/loads?q=SBR&limit=100&cursor=75"
        );
        assert_eq!(loads_previous_page_url(&filters), "/loads?q=SBR&limit=100");
    }

    #[test]
    fn load_selection_round_trips_url_and_clears_missing_records() {
        let mut filters = LoadCommandFilters {
            query: "SBR".to_string(),
            selected_id: "load-1".to_string(),
            ..Default::default()
        };

        assert_eq!(
            loads_search_url(&filters),
            "/loads?q=SBR&selected_id=load-1"
        );
        assert_eq!(
            load_filters_from_query_string("q=SBR&selected_id=load-1").selected_id,
            "load-1"
        );

        clear_missing_load_selection(&mut filters, &[test_load_record()]);
        assert_eq!(filters.selected_id, "load-1");
        clear_missing_load_selection(&mut filters, &[]);
        assert_eq!(filters.selected_id, "");
    }

    #[test]
    fn load_selection_moves_within_visible_rows_and_marks_row_class() {
        let mut first = test_load_record();
        first.id = "load-1".to_string();
        let mut second = test_load_record();
        second.id = "load-2".to_string();
        let loads = vec![first.clone(), second.clone()];

        assert_eq!(
            move_load_selection(&loads, "load-1", 1).as_deref(),
            Some("load-2")
        );
        assert_eq!(
            move_load_selection(&loads, "load-2", 1).as_deref(),
            Some("load-2")
        );
        assert_eq!(
            selectable_load_row_class(&first, "load-1"),
            format!("{} loads-row-selected", load_row_class(&first))
        );
    }

    #[test]
    fn load_keyboard_shortcuts_do_not_steal_text_input_keys() {
        assert!(should_handle_load_shortcut("ArrowDown", false));
        assert!(should_handle_load_shortcut("ArrowUp", false));
        assert!(should_handle_load_shortcut("Enter", false));
        assert!(should_handle_load_shortcut("Escape", false));
        assert!(should_handle_load_shortcut("Escape", true));

        assert!(!should_handle_load_shortcut("ArrowDown", true));
        assert!(!should_handle_load_shortcut("ArrowUp", true));
        assert!(!should_handle_load_shortcut("Enter", true));
        assert!(!should_handle_load_shortcut("/", false));
    }

    #[test]
    fn load_keyboard_open_and_close_inspector_round_trips_url() {
        let mut filters = LoadCommandFilters {
            selected_id: "load-1".to_string(),
            ..Default::default()
        };

        open_load_inspector(&mut filters);
        assert!(load_inspector_is_open(&filters));
        assert_eq!(
            loads_search_url(&filters),
            "/loads?selected_id=load-1&inspector=open"
        );
        assert_eq!(
            load_filters_from_query_string("selected_id=load-1&inspector=open"),
            filters
        );

        close_load_inspector(&mut filters);
        assert!(!load_inspector_is_open(&filters));
        assert_eq!(loads_search_url(&filters), "/loads?selected_id=load-1");
    }

    #[test]
    fn load_inspector_drawer_uses_selected_row_and_required_sections() {
        let mut load = test_load_record();
        load.id = "load-42".to_string();
        let loads = vec![load.clone()];
        let filters = LoadCommandFilters {
            selected_id: "load-42".to_string(),
            inspector: "open".to_string(),
            ..Default::default()
        };

        assert_eq!(
            selected_load_record(&loads, &filters).map(|record| record.id.as_str()),
            Some("load-42")
        );
        assert_eq!(
            load_inspector_section_titles(),
            vec![
                "Summary",
                "Service",
                "Alerts",
                "Notifications",
                "Customer Tender",
                "Templates",
                "Exceptions",
                "Appointments",
                "Stops",
                "Contacts",
                "Carrier",
                "Rate Confirmation",
                "Tracking",
                "Documents",
                "Attachments",
                "Claims",
                "Messages",
                "Notes",
                "Tasks",
                "Data Quality",
                "Profitability",
                "Accounting",
                "STLoads",
                "Audit",
            ]
        );
        assert_eq!(
            loads_workspace_class(&filters),
            "loads-workspace-grid inspector-open"
        );
    }

    #[test]
    fn load_inspector_drawer_has_no_selection_state_without_placeholder_records() {
        let filters = LoadCommandFilters::default();

        assert!(selected_load_record(&[test_load_record()], &filters).is_none());
        assert_eq!(
            load_inspector_empty_message(&filters),
            "No selection".to_string()
        );
        assert_eq!(
            loads_workspace_class(&filters),
            "loads-workspace-grid inspector-closed"
        );
    }

    #[test]
    fn load_summary_inspector_section_uses_required_terse_fields() {
        let load = test_load_record();
        let items = load_summary_items(&load, &["search.loads".to_string()], None);

        assert_eq!(
            items
                .iter()
                .map(|(label, _)| label.as_str())
                .collect::<Vec<_>>(),
            vec![
                "Load",
                "Status",
                "Lifecycle phase",
                "Next safe action",
                "Lifecycle blockers",
                "Cust",
                "Orig",
                "Dest",
                "Pickup",
                "Delivery",
                "ETA",
                "Equip",
                "Hazmat",
                "Refs",
                "Owner",
                "SLA",
                "Source of truth",
                "Updated",
            ]
        );
        assert!(items
            .iter()
            .any(|(label, value)| label == "Cust" && value == "Saber Customer"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Pickup" && value == "2026-05-24 08:00"));
    }

    #[test]
    fn load_summary_inspector_marks_missing_required_data_and_hides_denied_fields() {
        let mut load = test_load_record();
        load.customer = None;
        load.customer_id = None;
        load.origin = None;
        load.origin_location_id = None;
        load.delivery_at = None;
        load.owner = Some("ops@saber.test".to_string());

        let permitted = load_summary_items(&load, &["search.loads".to_string()], None);
        assert!(permitted
            .iter()
            .any(|(label, value)| label == "Cust" && value == "Missing"));
        assert!(permitted
            .iter()
            .any(|(label, value)| label == "Orig" && value == "Missing"));
        assert!(permitted
            .iter()
            .any(|(label, value)| label == "Delivery" && value == "Missing"));

        let denied = load_summary_items(&load, &[], None);
        assert!(denied.iter().all(|(label, _)| label != "Owner"));
    }

    #[test]
    fn load_stops_inspector_builds_pickup_delivery_and_extra_stop_rows() {
        let mut load = test_load_record();
        load.stops = vec![LoadStopRecord {
            id: "stop-3".to_string(),
            stop_type: "stopoff".to_string(),
            label: Some("Stop 3".to_string()),
            location: Some("Memphis, TN".to_string()),
            appointment_start: Some("2026-05-24T16:00:00Z".to_string()),
            appointment_end: Some("2026-05-24T18:00:00Z".to_string()),
            status: Some("scheduled".to_string()),
            ..Default::default()
        }];

        let rows = load_stop_rows(&load);

        assert_eq!(
            rows.iter()
                .map(|row| row.label.as_str())
                .collect::<Vec<_>>(),
            vec!["Pickup", "Delivery", "Stop 3"]
        );
        assert_eq!(rows[0].location, "Dallas, TX");
        assert_eq!(rows[0].window, "2026-05-24 08:00");
        assert_eq!(rows[0].state, "Scheduled");
        assert_eq!(rows[0].route_target, "/loads/load-1/stops/pickup");
        assert_eq!(rows[2].route_target, "/loads/load-1/stops/stop-3");
    }

    #[test]
    fn load_stops_inspector_marks_missing_late_and_completed_states() {
        let mut load = test_load_record();
        load.status = "Delivered".to_string();
        load.delivery_at = None;
        load.stops = vec![LoadStopRecord {
            id: "late-stop".to_string(),
            stop_type: "delivery".to_string(),
            label: Some("Late Stop".to_string()),
            location: Some("Atlanta, GA".to_string()),
            appointment_start: Some("2026-05-24T16:00:00Z".to_string()),
            appointment_end: None,
            status: Some("late".to_string()),
            ..Default::default()
        }];

        let rows = load_stop_rows(&load);

        assert!(rows
            .iter()
            .any(|row| row.label == "Pickup" && row.state == "Done"));
        assert!(rows
            .iter()
            .any(|row| row.label == "Delivery" && row.state == "Missing appt"));
        assert!(rows
            .iter()
            .any(|row| row.label == "Late Stop" && row.state == "Late"));
        assert!(load_stop_items(&load)
            .iter()
            .any(|(_, value)| value.contains("/loads/load-1/stops/late-stop")));
    }

    #[test]
    fn load_stop_management_status_surfaces_across_detail_tracking_documents_and_rows() {
        let mut load = test_load_record();
        load.stops = vec![LoadStopRecord {
            id: "managed-stop-1".to_string(),
            stop_type: "delivery".to_string(),
            sequence: Some(3),
            address: Some("Atlanta, GA".to_string()),
            contact_name: Some("Receiver".to_string()),
            appointment_start: Some("2026-05-25T08:00:00Z".to_string()),
            appointment_end: Some("2026-05-25T10:00:00Z".to_string()),
            facility_timezone: Some("America/New_York".to_string()),
            arrival_status: Some("arrived".to_string()),
            departure_status: Some("pending".to_string()),
            document_ids: vec!["doc-1".to_string(), "doc-2".to_string()],
            route_target: Some("/loads/load-1/stops/managed-stop-1".to_string()),
            ..Default::default()
        }];

        let stop_rows = load_stop_rows(&load);
        assert!(stop_rows.iter().any(|row| {
            row.label == "Stop 3"
                && row.location == "Atlanta, GA"
                && row.state.contains("Arrived/Pending")
                && row.state.contains("2 docs")
                && row.route_target == "/loads/load-1/stops/managed-stop-1"
        }));

        let tracking = load_tracking_items(&load);
        assert!(tracking
            .iter()
            .any(|(label, value)| label == "Stops" && value.contains("Arrived/Pending")));

        let documents = load_document_items(&load, &["search.documents".to_string()]);
        assert!(documents
            .iter()
            .any(|(label, value)| label == "Stops" && value.contains("3:2")));

        let detail = load_detail_sections(
            &load,
            &["search.loads".to_string(), "search.documents".to_string()],
            None,
        );
        assert!(detail
            .iter()
            .find(|section| section.title == "Stops")
            .unwrap()
            .items
            .iter()
            .any(|(_, value)| value.contains("Atlanta, GA")));
    }

    #[test]
    fn load_carrier_assignment_inspector_shows_assignment_state_and_actions() {
        let load = test_load_record();
        let permissions = vec!["search.loads".to_string(), "search.accounting".to_string()];
        let items = load_carrier_items(&load, &permissions);

        assert_eq!(
            items
                .iter()
                .map(|(label, _)| label.as_str())
                .collect::<Vec<_>>(),
            vec![
                "Carrier",
                "Contact",
                "Dispatch",
                "Equip",
                "Rate",
                "Tender",
                "Compliance",
                "State",
                "Actions",
                "Audit",
            ]
        );
        assert!(items
            .iter()
            .any(|(label, value)| label == "Carrier" && value == "Blue Line Transport"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "State" && value == "Assigned"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Tender" && value == "Accepted"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Compliance" && value == "Unknown"));
        assert!(items.iter().any(|(label, value)| {
            label == "Actions"
                && value.contains("/loads/load-1/carrier-assignment")
                && value.contains("Assign")
                && value.contains("Update")
        }));
        assert!(items.iter().any(|(label, value)| {
            label == "Audit" && value == "/loads/load-1/events?category=assignment"
        }));
    }

    #[test]
    fn load_carrier_assignment_inspector_surfaces_missing_carrier_and_hides_denied_rate_actions() {
        let mut load = test_load_record();
        load.carrier = None;
        load.driver_contact = None;
        load.rate = Some("$1,800".to_string());
        let items = load_carrier_items(&load, &[]);

        assert!(items
            .iter()
            .any(|(label, value)| label == "Carrier" && value == "Missing"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "State" && value == "Needs carrier"));
        assert!(items.iter().any(|(label, value)| {
            label == "Actions"
                && value.contains("Not permitted")
                && !value.contains("/loads/load-1/carrier-assignment")
        }));
        assert!(items.iter().all(|(label, _)| label != "Rate"));
    }

    #[test]
    fn load_carrier_assignment_workflow_surfaces_tender_compliance_and_audit_routes() {
        let mut load = test_load_record();
        load.carrier_assignments = vec![LoadCarrierAssignmentRecord {
            carrier: Some("Blue Line Transport".to_string()),
            contact: Some("dispatch@blueline.test".to_string()),
            equipment: Some("53V".to_string()),
            tender_state: Some("tendered".to_string()),
            compliance_state: Some("insurance expiring".to_string()),
            insurance_state: None,
            authority_state: None,
            safety_state: None,
            blocked_reason: None,
            override_reason: None,
            audit_route: Some("/loads/load-1/events?category=assignment".to_string()),
            ..Default::default()
        }];

        let items = load_carrier_items(
            &load,
            &["search.loads".to_string(), "search.accounting".to_string()],
        );

        assert_eq!(
            items
                .iter()
                .map(|(label, _)| label.as_str())
                .collect::<Vec<_>>(),
            vec![
                "Carrier",
                "Contact",
                "Dispatch",
                "Equip",
                "Rate",
                "Tender",
                "Compliance",
                "State",
                "Actions",
                "Audit",
            ]
        );
        assert!(items
            .iter()
            .any(|(label, value)| label == "Tender" && value == "Tendered"));
        assert!(items.iter().any(|(label, value)| {
            label == "Compliance" && value == "Warn: insurance expiring"
        }));
        assert!(items.iter().any(|(label, value)| {
            label == "Actions"
                && value.contains("Accept")
                && value.contains("Decline")
                && value.contains("/loads/load-1/carrier-assignment?action=accept")
                && value.contains("/loads/load-1/carrier-assignment?action=decline")
        }));
        assert!(items.iter().any(|(label, value)| {
            label == "Audit" && value == "/loads/load-1/events?category=assignment"
        }));
    }

    #[test]
    fn load_carrier_assignment_workflow_routes_reassignments_to_assignment_api() {
        let mut load = test_load_record();
        load.carrier_assignments = vec![LoadCarrierAssignmentRecord {
            carrier: Some("Old Carrier".to_string()),
            contact: None,
            equipment: None,
            tender_state: Some("accepted".to_string()),
            compliance_state: Some("clear".to_string()),
            insurance_state: None,
            authority_state: None,
            safety_state: None,
            blocked_reason: None,
            override_reason: None,
            audit_route: None,
            ..Default::default()
        }];

        assert_eq!(load_carrier_assignment_state(&load), "Accepted");
        assert_eq!(
            load_carrier_assignment_route_with_action(&load, "reassign"),
            "/loads/load-1/carrier-assignment?action=reassign"
        );
        assert_eq!(
            load_carrier_assignment_api_route(&load),
            "/api/loadboard/loads/load-1/carrier-assignment"
        );
    }

    #[test]
    fn load_carrier_assignment_surfaces_rows_dashboard_search_exports_tasks_and_detail() {
        let mut load = test_load_record();
        load.carrier_assignments = vec![LoadCarrierAssignmentRecord {
            carrier_id: Some("carrier-1".to_string()),
            carrier: Some("Northstar Express".to_string()),
            contact: Some("dispatch@northstar.test".to_string()),
            dispatch_contact: Some("Night dispatch".to_string()),
            driver_contact: Some("Pat Driver".to_string()),
            equipment: Some("Reefer".to_string()),
            tender_state: Some("accepted".to_string()),
            assignment_state: Some("assigned".to_string()),
            compliance_state: Some("eligible".to_string()),
            eligibility: Some("eligible".to_string()),
            audit_route: Some("/loads/load-1/events?category=assignment".to_string()),
            route_target: Some("/loads/load-1/carrier-assignment".to_string()),
            ..Default::default()
        }];

        assert_eq!(
            load_carrier_table_cell(&load),
            "Northstar Express | Assigned"
        );
        assert_eq!(
            load_carrier_assignment_dashboard_state(&load),
            "Assigned | Clear | carrier_assignment_ready"
        );
        assert!(load_carrier_assignment_search_text(&load).contains("Night dispatch"));
        assert_eq!(
            load_carrier_assignment_task_state(&load),
            "carrier_assignment_ready"
        );

        let items = load_carrier_items(&load, &["search.loads".to_string()]);
        assert!(items
            .iter()
            .any(|(label, value)| label == "Dispatch" && value == "Night dispatch"));
        assert!(items.iter().any(|(label, value)| {
            label == "Actions" && value.contains("/loads/load-1/carrier-assignment")
        }));
        assert!(items.iter().any(|(label, value)| {
            label == "Audit" && value == "/loads/load-1/events?category=assignment"
        }));
        assert_eq!(
            load_carrier_assignment_api_route(&load),
            "/api/loadboard/loads/load-1/carrier-assignment"
        );
    }

    #[test]
    fn load_carrier_compliance_checks_surface_required_states_and_routes() {
        let mut load = test_load_record();
        load.status = "Covered".to_string();
        load.carrier_assignments = vec![LoadCarrierAssignmentRecord {
            carrier: Some("Blocked Carrier".to_string()),
            contact: None,
            equipment: Some("53V".to_string()),
            tender_state: Some("accepted".to_string()),
            compliance_state: Some("blocked".to_string()),
            insurance_state: Some("expiring".to_string()),
            authority_state: Some("inactive".to_string()),
            safety_state: Some("conditional".to_string()),
            blocked_reason: Some("DNU".to_string()),
            override_reason: None,
            audit_route: None,
            ..Default::default()
        }];

        let items = load_carrier_items(&load, &["search.loads".to_string()]);

        assert!(items
            .iter()
            .any(|(label, value)| label == "Insurance" && value == "Warn: expiring"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Authority" && value == "Block: inactive"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Safety" && value == "Warn: conditional"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Blocked" && value == "Blocked: DNU"));
        assert!(items.iter().any(|(label, value)| {
            label == "Override"
                && value == "Reason required | /loads/load-1/carrier-compliance/override"
        }));
        assert_eq!(
            load_carrier_compliance_override_api_route(&load),
            "/api/loadboard/loads/load-1/carrier-compliance/override"
        );
    }

    #[test]
    fn load_carrier_compliance_blocks_dispatch_until_reasoned_override_exists() {
        let permissions = vec!["search.loads".to_string()];
        let mut load = test_load_record();
        load.status = "Covered".to_string();
        load.carrier_assignments = vec![LoadCarrierAssignmentRecord {
            carrier: Some("Blocked Carrier".to_string()),
            contact: None,
            equipment: None,
            tender_state: Some("accepted".to_string()),
            compliance_state: Some("blocked".to_string()),
            insurance_state: Some("expired".to_string()),
            authority_state: Some("inactive".to_string()),
            safety_state: Some("unsatisfactory".to_string()),
            blocked_reason: Some("Safety hold".to_string()),
            override_reason: None,
            audit_route: None,
            ..Default::default()
        }];

        assert_eq!(
            load_lifecycle_required_field_blockers(&load, "dispatched"),
            vec!["Carrier compliance"]
        );
        assert!(load_action_buttons(&load, &permissions)
            .iter()
            .any(|action| {
                action.label == "Update status"
                    && !action.enabled
                    && action.disabled_reason == "Carrier compliance"
            }));

        load.carrier_assignments[0].override_reason =
            Some("Ops approved alternate evidence".to_string());

        assert!(load_lifecycle_required_field_blockers(&load, "dispatched").is_empty());
        assert!(load_action_buttons(&load, &permissions)
            .iter()
            .any(|action| { action.label == "Update status" && action.enabled }));
        assert_eq!(
            load_carrier_compliance_override_state(&load, &permissions),
            "Override: Ops approved alternate evidence | /loads/load-1/events?category=assignment"
        );
    }

    #[test]
    fn load_equipment_requirements_surface_and_gate_dispatch() {
        let permissions = vec!["search.loads".to_string()];
        let mut load = test_load_record();
        load.status = "Covered".to_string();
        load.carrier = Some("Blue Line".to_string());
        load.equipment_requirements = Some("53 ft reefer | Hazmat | Team | 42000 lbs".to_string());
        load.carrier_eligible = Some(false);
        load.carrier_eligibility_reason = Some("Equipment mismatch".to_string());

        let summary = load_summary_items(&load, &permissions, None);
        assert!(summary.iter().any(|(label, value)| {
            label == "Equip" && value.contains("53 ft reefer") && value.contains("Hazmat")
        }));
        assert_eq!(
            load_lifecycle_required_field_blockers(&load, "dispatched"),
            vec!["Equipment mismatch"]
        );
        assert!(load_action_buttons(&load, &permissions)
            .iter()
            .any(|action| {
                action.label == "Update status"
                    && !action.enabled
                    && action.disabled_reason == "Equipment mismatch"
            }));

        load.carrier_eligible = Some(true);
        load.carrier_eligibility_reason = None;
        assert!(load_lifecycle_required_field_blockers(&load, "dispatched").is_empty());
    }

    #[test]
    fn load_hazmat_compliance_surfaces_documents_and_blocks_dispatch_until_ready_or_overridden() {
        let permissions = vec!["search.loads".to_string()];
        let mut load = test_load_record();
        load.status = "Covered".to_string();
        load.carrier = Some("Blue Line".to_string());
        load.hazmat_required = Some(true);
        load.hazmat_class = Some("3".to_string());
        load.hazmat_emergency_contact = Some("CHEMTREC".to_string());

        let required = load_required_documents(&load);
        assert!(required.contains(&"Hazmat certification".to_string()));
        assert_eq!(
            load_lifecycle_required_field_blockers(&load, "dispatched"),
            vec!["Hazmat compliance"]
        );

        let summary = load_summary_items(&load, &permissions, None);
        assert!(summary
            .iter()
            .any(|(label, value)| label == "Hazmat" && value == "Blocked"));

        load.hazmat_un_number = Some("UN1203".to_string());
        load.document_records = vec![LoadDocumentRecord {
            id: Some("doc-1".to_string()),
            kind: Some("hazmat_certification".to_string()),
            label: Some("Hazmat certification".to_string()),
            state: Some("received".to_string()),
            route_target: None,
            blocker: None,
        }];
        assert!(load_lifecycle_required_field_blockers(&load, "dispatched").is_empty());

        load.document_records.clear();
        load.hazmat_override_reason = Some("Safety manager approved carrier packet".to_string());
        assert!(load_lifecycle_required_field_blockers(&load, "dispatched").is_empty());
    }

    #[test]
    fn load_contact_selection_surfaces_customer_carrier_after_hours_and_history() {
        let permissions = vec!["search.loads".to_string()];
        let mut load = test_load_record();
        load.customer_contact = Some("Jane Customer | jane@shipper.test".to_string());
        load.carrier_contact = Some("Dispatch | dispatch@carrier.test".to_string());
        load.after_hours_contact = Some("Night desk | 800-555-0100".to_string());
        load.contact_history = Some("Ops updated contacts | after hours confirmed".to_string());

        let contacts = load_contact_items(&load, &permissions);
        assert!(contacts
            .iter()
            .any(|(label, value)| label == "Customer" && value.contains("Jane Customer")));
        assert!(contacts
            .iter()
            .any(|(label, value)| label == "Carrier" && value.contains("Dispatch")));
        assert!(contacts
            .iter()
            .any(|(label, value)| label == "After hours" && value.contains("Night desk")));
        assert!(contacts
            .iter()
            .any(|(label, value)| label == "History" && value.contains("after hours confirmed")));
        assert!(contacts
            .iter()
            .any(|(label, value)| { label == "Action" && value == "/loads/load-1/contacts" }));

        let sections = load_inspector_section_titles();
        assert!(sections.contains(&"Contacts"));
    }

    #[test]
    fn load_notes_inspector_shows_visibility_counts_and_routes_without_internal_body_leakage() {
        let permissions = vec!["search.loads".to_string()];
        let mut load = test_load_record();
        load.note_records = vec![
            LoadNoteRecord {
                id: Some("note-internal".to_string()),
                visibility: Some("internal".to_string()),
                body: Some("Internal dispatch note".to_string()),
                created_at: Some("2026-05-24T09:10:00Z".to_string()),
                actor: Some("ops@saber.test".to_string()),
                route_target: Some("/loads/load-1/notes/note-internal".to_string()),
                visibility_route: Some("/loads/load-1/notes/note-internal/visibility".to_string()),
            },
            LoadNoteRecord {
                id: Some("note-customer".to_string()),
                visibility: Some("customer".to_string()),
                body: Some("Customer-visible appointment note".to_string()),
                created_at: Some("2026-05-24T09:20:00Z".to_string()),
                actor: Some("ops@saber.test".to_string()),
                route_target: Some("/loads/load-1/notes/note-customer".to_string()),
                visibility_route: Some("/loads/load-1/notes/note-customer/visibility".to_string()),
            },
        ];

        let notes = load_note_items(&load, &permissions);

        assert!(notes
            .iter()
            .any(|(label, value)| label == "Internal" && value == "1"));
        assert!(notes
            .iter()
            .any(|(label, value)| label == "Customer" && value == "1"));
        assert!(notes
            .iter()
            .any(|(label, value)| label == "Latest" && value.contains("Customer-visible")));
        assert!(!notes
            .iter()
            .any(|(_, value)| value.contains("Internal dispatch note")));
        assert!(notes
            .iter()
            .any(|(label, value)| label == "Action" && value == "/loads/load-1/notes"));
        assert!(notes.iter().any(|(label, value)| {
            label == "Visibility" && value.contains("/loads/load-1/notes/note-customer/visibility")
        }));

        let sections = load_inspector_section_titles();
        assert!(sections.contains(&"Notes"));
    }

    #[test]
    fn load_tracking_inspector_shows_latest_next_progress_and_event_route() {
        let mut load = test_load_record();
        load.tracking_events = vec![LoadTrackingEvent {
            id: "event-1".to_string(),
            label: Some("Arrived pickup".to_string()),
            occurred_at: Some("2026-05-24T08:30:00Z".to_string()),
            location: Some("Dallas, TX".to_string()),
            status: Some("current".to_string()),
            next_expected_at: Some("2026-05-24T12:30:00Z".to_string()),
        }];

        let items = load_tracking_items(&load);

        assert_eq!(
            items
                .iter()
                .map(|(label, _)| label.as_str())
                .collect::<Vec<_>>(),
            vec!["Latest", "Next", "Progress", "State", "Stops", "Timeline"]
        );
        assert!(items
            .iter()
            .any(|(label, value)| label == "Latest" && value.contains("Arrived pickup")));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Next" && value == "2026-05-24 12:30"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Progress" && value == "Pickup complete"));
        assert!(items.iter().any(|(label, value)| {
            label == "Timeline"
                && value == "/tracking?load_id=load-1&event_id=event-1&indicator=current"
        }));
    }

    #[test]
    fn load_tracking_inspector_marks_gaps_and_keeps_failures_terse() {
        let mut load = test_load_record();
        load.tracking = Some("Tracking provider failed with token abc123".to_string());
        load.pickup_at = Some("2026-05-24T08:00:00Z".to_string());
        load.delivery_at = None;
        load.tracking_events = Vec::new();

        let items = load_tracking_items(&load);

        assert!(items
            .iter()
            .any(|(label, value)| label == "Latest" && value == "No tracking"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Next" && value == "Carrier update needed"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Progress" && value == "Pickup scheduled"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "State" && value == "Tracking gap"));
        assert!(items
            .iter()
            .any(|(_, value)| { value == "/tracking?load_id=load-1&indicator=tracking_gap" }));
        assert!(items.iter().all(|(_, value)| !value.contains("abc123")));
    }

    #[test]
    fn load_tracking_stale_detection_marks_missing_stale_and_current_updates() {
        let now = "2026-05-24T18:00:00Z";
        let mut load = test_load_record();
        load.status = "in_transit".to_string();
        load.pickup_at = Some("2026-05-24T08:00:00Z".to_string());
        load.delivery_at = Some("2026-05-25T08:00:00Z".to_string());
        load.tracking_events = Vec::new();

        let missing = load_tracking_freshness(&load, latest_tracking_event(&load), now);
        assert_eq!(missing.state, LoadTrackingFreshnessState::Missing);
        assert_eq!(missing.label, "Tracking missing");
        assert_eq!(missing.next_update, "Now");

        load.tracking = Some("missing".to_string());
        let missing_read_model = load_tracking_freshness(&load, latest_tracking_event(&load), now);
        assert_eq!(
            missing_read_model.state,
            LoadTrackingFreshnessState::Missing
        );
        assert_eq!(missing_read_model.label, "Tracking missing");
        load.tracking = None;

        load.tracking_events = vec![LoadTrackingEvent {
            id: "event-stale".to_string(),
            label: Some("Check call".to_string()),
            occurred_at: Some("2026-05-24T11:00:00Z".to_string()),
            location: Some("Dallas, TX".to_string()),
            status: Some("current".to_string()),
            next_expected_at: Some("2026-05-24T15:00:00Z".to_string()),
        }];
        let stale = load_tracking_freshness(&load, latest_tracking_event(&load), now);
        assert_eq!(stale.state, LoadTrackingFreshnessState::Stale);
        assert_eq!(stale.label, "Tracking stale");
        assert_eq!(stale.next_update, "2026-05-24 15:00");

        load.tracking_events = vec![LoadTrackingEvent {
            id: "event-current".to_string(),
            label: Some("ELD update".to_string()),
            occurred_at: Some("2026-05-24T17:10:00Z".to_string()),
            location: Some("Texarkana, TX".to_string()),
            status: Some("current".to_string()),
            next_expected_at: Some("2026-05-24T21:10:00Z".to_string()),
        }];
        let current = load_tracking_freshness(&load, latest_tracking_event(&load), now);
        assert_eq!(current.state, LoadTrackingFreshnessState::Current);
        assert_eq!(current.label, "Current");
        assert_eq!(current.next_update, "2026-05-24 21:10");
    }

    #[test]
    fn load_documents_inspector_shows_required_received_missing_readiness_and_routes() {
        let mut load = test_load_record();
        load.document_records = vec![
            LoadDocumentRecord {
                id: Some("doc-bol".to_string()),
                kind: Some("BOL".to_string()),
                label: Some("BOL".to_string()),
                state: Some("received".to_string()),
                route_target: Some("/documents/doc-bol".to_string()),
                blocker: None,
            },
            LoadDocumentRecord {
                id: None,
                kind: Some("POD".to_string()),
                label: Some("POD".to_string()),
                state: Some("missing".to_string()),
                route_target: None,
                blocker: Some("billing".to_string()),
            },
            LoadDocumentRecord {
                id: None,
                kind: Some("Rate confirmation".to_string()),
                label: Some("Rate confirmation".to_string()),
                state: Some("pending".to_string()),
                route_target: None,
                blocker: Some("dispatch".to_string()),
            },
        ];

        let items = load_document_items(&load, &["search.documents".to_string()]);

        assert_eq!(
            items
                .iter()
                .map(|(label, _)| label.as_str())
                .collect::<Vec<_>>(),
            vec![
                "Required",
                "Received",
                "Missing",
                "Readiness",
                "Action",
                "Records",
                "Stops",
                "Print",
                "Blockers"
            ]
        );
        assert!(items
            .iter()
            .any(|(label, value)| label == "Required" && value.contains("POD")));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Received" && value == "BOL"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Missing" && value.contains("POD")));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Readiness" && value == "Blocked"));
        assert!(items.iter().any(|(label, value)| {
            label == "Action" && value == "/loads/load-1/documents/attach"
        }));
        assert!(items
            .iter()
            .any(|(label, value)| { label == "Records" && value.contains("/documents/doc-bol") }));
        assert!(items.iter().any(|(label, value)| {
            label == "Print"
                && value.contains("Load sheet")
                && value.contains("Rate confirmation")
                && value.contains("BOL packet")
                && value.contains("POD packet")
        }));
        assert!(items.iter().any(|(label, value)| {
            label == "Blockers" && value.contains("Dispatch") && value.contains("Billing")
        }));
    }

    #[test]
    fn load_print_output_actions_are_permissioned_and_route_to_output_types() {
        let load = test_load_record();
        assert!(load_print_output_actions(&load, &[]).is_empty());

        let actions = load_print_output_actions(&load, &["search.documents".to_string()]);
        assert_eq!(actions.len(), 4);
        assert_eq!(actions[0].0, "Load sheet");
        assert!(actions[0]
            .1
            .contains("/loads/load-1/print-outputs?output_type=load_sheet"));
        assert!(actions.iter().any(|(label, route)| {
            label == "Rate confirmation" && route.contains("output_type=rate_confirmation")
        }));
        assert!(actions.iter().any(
            |(label, route)| label == "BOL packet" && route.contains("output_type=bol_packet")
        ));
        assert!(actions.iter().any(
            |(label, route)| label == "POD packet" && route.contains("output_type=pod_packet")
        ));
    }

    #[test]
    fn load_documents_inspector_hides_actions_without_permission_and_uses_safe_fallbacks() {
        let mut load = test_load_record();
        load.documents = Some("Missing POD".to_string());
        load.document_records = Vec::new();

        let items = load_document_items(&load, &[]);

        assert!(items
            .iter()
            .any(|(label, value)| label == "Missing" && value == "POD"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Readiness" && value == "Blocked"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Action" && value == "Not permitted"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Records" && value == "/loads/load-1/documents"));
    }

    #[test]
    fn load_attachments_inspector_counts_categories_and_hides_sensitive_without_permission() {
        let mut load = test_load_record();
        load.attachment_records = vec![
            LoadAttachmentRecord {
                id: Some("att-photo".to_string()),
                category: Some("photo".to_string()),
                file_name: Some("seal.jpg".to_string()),
                content_type: Some("image/jpeg".to_string()),
                size_bytes: Some(2048),
                sensitive: Some(false),
                created_at: Some("2026-05-24T09:10:00Z".to_string()),
                route_target: Some("/loads/load-1/attachments/att-photo".to_string()),
                event_route: Some("/loads/load-1/events?category=document".to_string()),
            },
            LoadAttachmentRecord {
                id: Some("att-claim".to_string()),
                category: Some("claim_file".to_string()),
                file_name: Some("damage.pdf".to_string()),
                content_type: Some("application/pdf".to_string()),
                size_bytes: Some(4096),
                sensitive: Some(true),
                created_at: Some("2026-05-24T09:15:00Z".to_string()),
                route_target: Some("/loads/load-1/attachments/att-claim".to_string()),
                event_route: Some("/loads/load-1/events?category=document".to_string()),
            },
        ];

        let denied = load_attachment_items(&load, &[]);
        assert!(denied
            .iter()
            .any(|(label, value)| label == "Photos" && value == "1"));
        assert!(denied
            .iter()
            .any(|(label, value)| label == "Claims" && value == "1"));
        assert!(!denied.iter().any(|(_, value)| value.contains("damage.pdf")));
        assert!(denied
            .iter()
            .any(|(label, value)| label == "Upload" && value == "Not permitted"));

        let allowed = load_attachment_items(&load, &["search.documents".to_string()]);
        assert!(allowed
            .iter()
            .any(|(label, value)| label == "Latest" && value.contains("damage.pdf")));
        assert!(allowed
            .iter()
            .any(|(label, value)| label == "Upload" && value == "/loads/load-1/attachments"));
        assert!(allowed
            .iter()
            .any(|(label, value)| label == "Timeline" && value.contains("category=document")));

        assert!(load_inspector_section_titles().contains(&"Attachments"));
    }

    #[test]
    fn load_claims_inspector_surfaces_osd_state_links_and_accounting_hold() {
        let mut load = test_load_record();
        load.claim_records = vec![
            LoadClaimRecord {
                id: Some("claim-1".to_string()),
                kind: Some("damage".to_string()),
                label: Some("Damage".to_string()),
                state: Some("investigating".to_string()),
                description: Some("Case damage at receiver".to_string()),
                document_ids: vec!["doc-1".to_string()],
                photo_attachment_ids: vec!["att-1".to_string()],
                accounting_hold: Some(true),
                customer_contact: Some("Jane Customer".to_string()),
                carrier_contact: Some("Carrier Claims".to_string()),
                created_at: Some("2026-05-24T09:15:00Z".to_string()),
                route_target: Some("/loads/load-1/claims/claim-1".to_string()),
                document_route: Some("/loads/load-1/documents".to_string()),
                attachment_route: Some("/loads/load-1/attachments".to_string()),
                accounting_route: Some("/loads/load-1/accounting".to_string()),
                event_route: Some("/loads/load-1/events?category=document".to_string()),
            },
            LoadClaimRecord {
                id: Some("claim-2".to_string()),
                kind: Some("shortage".to_string()),
                label: Some("Shortage".to_string()),
                state: Some("closed".to_string()),
                description: Some("One case short".to_string()),
                created_at: Some("2026-05-24T08:00:00Z".to_string()),
                ..LoadClaimRecord::default()
            },
        ];

        let denied = load_claim_items(&load, &[]);
        assert!(denied
            .iter()
            .any(|(label, value)| label == "Open" && value == "1"));
        assert!(denied
            .iter()
            .any(|(label, value)| label == "Damage" && value == "1"));
        assert!(denied
            .iter()
            .any(|(label, value)| label == "Short/Over" && value == "1"));
        assert!(denied
            .iter()
            .any(|(label, value)| label == "Hold" && value == "1"));
        assert!(denied
            .iter()
            .any(|(label, value)| label == "Action" && value == "Not permitted"));

        let permitted = load_claim_items(&load, &["search.loads".to_string()]);
        assert!(permitted.iter().any(|(label, value)| {
            label == "Latest" && value.contains("Damage") && value.contains("Investigating")
        }));
        assert!(permitted
            .iter()
            .any(|(label, value)| label == "Action" && value == "/loads/load-1/claims"));
        assert!(permitted
            .iter()
            .any(|(label, value)| label == "Records" && value == "/loads/load-1/claims/claim-1"));
        assert!(permitted
            .iter()
            .any(|(label, value)| label == "Evidence" && value == "/loads/load-1/documents"));
        assert!(permitted
            .iter()
            .any(|(label, value)| label == "Accounting" && value == "/loads/load-1/accounting"));
        assert!(permitted
            .iter()
            .any(|(label, value)| label == "Timeline" && value.contains("category=document")));
        assert!(load_inspector_section_titles().contains(&"Claims"));
    }

    #[test]
    fn load_notifications_surface_operator_events_channels_and_quiet_hours() {
        let source = include_str!("loads.rs");
        for contract in [
            "load_notification_items",
            "load_notification_rows",
            "assigned_load_changed",
            "exception_open",
            "stale_tracking",
            "missing_documents",
            "stloads_failure",
            "notification_channel_ready",
            "Quiet",
            "\"Notifications\"",
        ] {
            assert!(
                source.contains(contract),
                "missing load notification UI contract {contract}"
            );
        }
    }

    #[test]
    fn load_service_level_inspector_tracks_pickup_delivery_exception_and_customer_state() {
        let source = include_str!("loads.rs");
        for contract in [
            "load_service_level_items",
            "load_service_level_state",
            "on_time_pickup",
            "on_time_delivery",
            "exception_rate",
            "customer_service_state",
            "\"Service\"",
        ] {
            assert!(
                source.contains(contract),
                "missing load service level UI contract {contract}"
            );
        }
    }

    #[test]
    fn load_messages_inspector_shows_recent_unread_routes_without_message_bodies() {
        let mut load = test_load_record();
        load.message_records = vec![
            LoadMessageRecord {
                id: Some("msg-1".to_string()),
                channel: Some("carrier".to_string()),
                status: Some("unread".to_string()),
                created_at: Some("2026-05-24T10:15:00Z".to_string()),
                route_target: Some("/messages/msg-1".to_string()),
                subject: Some("ETA update".to_string()),
                body: Some("Driver says token abc123 should never render".to_string()),
            },
            LoadMessageRecord {
                id: Some("msg-2".to_string()),
                channel: Some("customer".to_string()),
                status: Some("read".to_string()),
                created_at: Some("2026-05-24T09:00:00Z".to_string()),
                route_target: None,
                subject: Some("Appointment".to_string()),
                body: Some("Do not expose body".to_string()),
            },
        ];

        let items = load_message_items(&load, &["search.documents".to_string()]);

        assert_eq!(
            items
                .iter()
                .map(|(label, _)| label.as_str())
                .collect::<Vec<_>>(),
            vec!["Recent", "Unread", "Latest", "Route"]
        );
        assert!(items
            .iter()
            .any(|(label, value)| label == "Recent" && value == "2"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Unread" && value == "1"));
        assert!(items.iter().any(|(label, value)| {
            label == "Latest" && value.contains("Carrier") && value.contains("2026-05-24 10:15")
        }));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Route" && value == "/messages/msg-1"));
        assert!(items.iter().all(|(_, value)| {
            !value.contains("abc123") && !value.contains("Do not expose body")
        }));
    }

    #[test]
    fn load_tasks_inspector_shows_open_overdue_create_and_task_routes() {
        let mut load = test_load_record();
        load.task_records = vec![
            LoadTaskRecord {
                id: Some("task-1".to_string()),
                title: Some("Confirm pickup".to_string()),
                status: Some("open".to_string()),
                due_at: Some("2026-05-24T07:30:00Z".to_string()),
                route_target: None,
                overdue: Some(true),
            },
            LoadTaskRecord {
                id: Some("task-2".to_string()),
                title: Some("Send POD".to_string()),
                status: Some("done".to_string()),
                due_at: Some("2026-05-25T12:00:00Z".to_string()),
                route_target: Some("/tasks/task-2".to_string()),
                overdue: Some(false),
            },
        ];

        let items = load_task_items(&load, &["search.read".to_string()]);

        assert_eq!(
            items
                .iter()
                .map(|(label, _)| label.as_str())
                .collect::<Vec<_>>(),
            vec!["Open", "Overdue", "Next", "Create", "Records"]
        );
        assert!(items
            .iter()
            .any(|(label, value)| label == "Open" && value == "1"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Overdue" && value == "1"));
        assert!(items.iter().any(|(label, value)| {
            label == "Next" && value.contains("Confirm pickup") && value.contains("Overdue")
        }));
        assert!(items.iter().any(|(label, value)| {
            label == "Create"
                && value == "/tasks?entity_type=load&entity_id=load-1&title=Follow%20up"
        }));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Records" && value.contains("/tasks/task-1")));
    }

    #[test]
    fn load_message_and_task_inspector_hides_restricted_actions_and_uses_terse_empty_states() {
        let load = test_load_record();

        let message_items = load_message_items(&load, &[]);
        let task_items = load_task_items(&load, &[]);

        assert!(message_items
            .iter()
            .any(|(label, value)| label == "Recent" && value == "0"));
        assert!(message_items
            .iter()
            .any(|(label, value)| label == "Latest" && value == "No messages"));
        assert!(task_items
            .iter()
            .any(|(label, value)| label == "Open" && value == "0"));
        assert!(task_items
            .iter()
            .any(|(label, value)| label == "Create" && value == "Not permitted"));
        assert!(task_items
            .iter()
            .any(|(label, value)| label == "Records" && value == "/loads/load-1/tasks"));
    }

    #[test]
    fn load_accounting_inspector_shows_rate_cost_margin_billing_invoice_holds_and_routes() {
        let mut load = test_load_record();
        load.accounting_records = vec![LoadAccountingRecord {
            rate: Some("$1,800".to_string()),
            cost: Some("$1,450".to_string()),
            margin: Some("$350".to_string()),
            accessorials: Some("$75 detention".to_string()),
            billing_state: Some("Billing hold".to_string()),
            invoice_readiness: Some("Needs POD".to_string()),
            invoice_id: Some("invoice-1".to_string()),
            invoice_route: Some("/accounting/invoices/invoice-1".to_string()),
            hold: Some("Missing POD".to_string()),
        }];

        let items = load_accounting_items(&load, &["search.accounting".to_string()]);

        assert_eq!(
            items
                .iter()
                .map(|(label, _)| label.as_str())
                .collect::<Vec<_>>(),
            vec![
                "Rate",
                "Cost",
                "Margin",
                "Accessorials",
                "Billing",
                "Invoice",
                "Holds",
                "Ready",
                "Action",
                "Records",
            ]
        );
        assert!(items
            .iter()
            .any(|(label, value)| label == "Rate" && value == "$1,800"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Cost" && value == "$1,450"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Margin" && value == "$350"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Accessorials" && value == "$75 detention"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Billing" && value == "Billing hold"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Invoice" && value == "Needs POD"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Holds" && value == "Missing POD"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Ready" && value == "Blocked"));
        assert!(items.iter().any(|(label, value)| {
            label == "Action" && value == "Blocked: Billing hold, Invoice not ready"
        }));
        assert!(items.iter().any(|(label, value)| {
            label == "Records" && value == "/accounting/invoices/invoice-1"
        }));
    }

    #[test]
    fn load_profitability_inspector_is_permission_gated_and_flags_margin_risk() {
        let mut load = test_load_record();
        load.revenue = Some("$2,000".to_string());
        load.cost = Some("$1,450".to_string());
        load.margin = Some("$550".to_string());
        load.accessorials = Some("Detention approved $150".to_string());
        load.projected_profit = Some("$700".to_string());
        load.actual_profit = Some("$550".to_string());
        load.margin_risk = Some("clear".to_string());

        let denied = load_profitability_items(&load, &[]);
        assert_eq!(
            denied,
            vec![("State".to_string(), "Not permitted".to_string())]
        );

        let allowed = load_profitability_items(&load, &["search.accounting".to_string()]);
        for expected in [
            "Revenue",
            "Cost",
            "Accessorials",
            "Projected Profit",
            "Actual Profit",
            "Margin Risk",
        ] {
            assert!(
                allowed.iter().any(|(label, _)| label == expected),
                "missing profitability item {expected}"
            );
        }
        assert!(allowed
            .iter()
            .any(|(label, value)| label == "Projected Profit" && value == "$700"));

        load.margin_risk = Some("negative_margin".to_string());
        let risk = load_profitability_items(&load, &["search.accounting".to_string()]);
        assert!(risk
            .iter()
            .any(|(label, value)| label == "Margin Risk" && value == "Negative margin"));
        assert!(load_inspector_section_titles().contains(&"Profitability"));
    }

    #[test]
    fn load_data_quality_inspector_surfaces_required_issue_categories() {
        let mut load = test_load_record();
        load.data_quality_issues = Some(
            "missing_lane_data,missing_contact,invalid_appointment,missing_rate,stale_carrier_compliance,missing_documents,missing_references"
                .to_string(),
        );

        let items = load_data_quality_items(&load);
        assert!(items
            .iter()
            .any(|(label, value)| label == "State" && value == "7 issues"));
        for expected in [
            "Missing lane data",
            "Missing contact",
            "Invalid appointment",
            "Missing rate",
            "Stale carrier compliance",
            "Missing documents",
            "Missing references",
        ] {
            assert!(
                items
                    .iter()
                    .any(|(label, value)| label == "Issues" && value.contains(expected)),
                "missing data quality label {expected}"
            );
        }
        assert!(items
            .iter()
            .any(|(label, value)| label == "Route" && value.contains("section=data-quality")));
        assert!(load_inspector_section_titles().contains(&"Data Quality"));
    }

    #[test]
    fn load_accounting_inspector_hides_denied_data_and_marks_missing_billing_fields() {
        let mut load = test_load_record();
        load.rate = None;
        load.margin = None;
        load.documents = None;
        load.accounting_records = Vec::new();

        let denied = load_accounting_items(&load, &[]);
        let permitted = load_accounting_items(&load, &["search.accounting".to_string()]);

        assert!(denied
            .iter()
            .any(|(label, value)| label == "State" && value == "Not permitted"));
        assert!(denied
            .iter()
            .all(|(label, _)| { label != "Rate" && label != "Cost" && label != "Margin" }));
        assert!(permitted
            .iter()
            .any(|(label, value)| label == "Rate" && value == "Missing"));
        assert!(permitted
            .iter()
            .any(|(label, value)| label == "Cost" && value == "Missing"));
        assert!(permitted
            .iter()
            .any(|(label, value)| label == "Margin" && value == "Missing"));
        assert!(permitted
            .iter()
            .any(|(label, value)| label == "Accessorials" && value == "None"));
        assert!(permitted
            .iter()
            .any(|(label, value)| label == "Billing" && value == "Needs review"));
        assert!(permitted
            .iter()
            .any(|(label, value)| label == "Invoice" && value == "Not ready"));
        assert!(permitted
            .iter()
            .any(|(label, value)| label == "Ready" && value == "Blocked"));
        assert!(permitted.iter().any(|(label, value)| {
            label == "Action"
                && value == "Blocked: Missing rate, Missing cost, Missing margin, Invoice not ready"
        }));
        assert!(permitted
            .iter()
            .any(|(label, value)| label == "Records" && value == "/loads/load-1/accounting"));
    }

    #[test]
    fn load_accounting_readiness_allows_billing_when_required_data_is_ready() {
        let mut load = test_load_record();
        load.documents = Some("Ready".to_string());
        load.accounting_records = vec![LoadAccountingRecord {
            rate: Some("$2,100".to_string()),
            cost: Some("$1,600".to_string()),
            margin: Some("$500".to_string()),
            accessorials: None,
            billing_state: Some("Ready".to_string()),
            invoice_readiness: Some("Ready".to_string()),
            invoice_id: None,
            invoice_route: None,
            hold: None,
        }];

        let readiness = load_accounting_readiness(&load);
        let items = load_accounting_items(&load, &["search.accounting".to_string()]);

        assert_eq!(readiness.state, "Ready");
        assert!(readiness.blockers.is_empty());
        assert!(items
            .iter()
            .any(|(label, value)| label == "Action" && value == "Bill | /loads/load-1/accounting"));
    }

    #[test]
    fn load_stloads_inspector_shows_publish_sync_portal_and_push_action() {
        let mut load = test_load_record();
        load.stloads_records = vec![LoadStloadsRecord {
            publish_state: Some("Posted".to_string()),
            last_push_at: Some("2026-05-24T11:30:00Z".to_string()),
            last_response: Some("Accepted".to_string()),
            sync_error: None,
            portal_route: Some("/load-boards/stloads/load-1".to_string()),
            push_status: Some("posted".to_string()),
            ..Default::default()
        }];

        let items = load_stloads_items(&load, &["search.loads".to_string()]);

        assert_eq!(
            items
                .iter()
                .map(|(label, _)| label.as_str())
                .collect::<Vec<_>>(),
            vec![
                "Publish",
                "Last Push",
                "Response",
                "Sync",
                "Remote",
                "Last Sync",
                "Last Fail",
                "Error Queue",
                "Errors",
                "Retry",
                "Resolve",
                "Portal",
                "Recon",
                "Withdraw",
                "Republish",
                "Action"
            ]
        );
        assert!(items
            .iter()
            .any(|(label, value)| label == "Publish" && value == "Posted"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Last Push" && value == "2026-05-24 11:30"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Response" && value == "Accepted"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Sync" && value == "Synced"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Remote" && value == "Missing"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Last Sync" && value == "-"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Last Fail" && value == "-"));
        assert!(items
            .iter()
            .any(|(label, value)| { label == "Portal" && value == "/load-boards/stloads/load-1" }));
        assert!(items.iter().any(|(label, value)| {
            label == "Recon" && value == "/loads/load-1/stloads/reconciliation"
        }));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Action" && value == "Already posted"));
    }

    #[test]
    fn load_stloads_reconciliation_normalizes_supported_states_and_links_remote_record() {
        let mut load = test_load_record();
        load.stloads_records = vec![LoadStloadsRecord {
            publish_state: Some("remote accepted".to_string()),
            last_push_at: Some("2026-05-24T11:30:00Z".to_string()),
            last_response: Some("accepted by loadboard".to_string()),
            sync_error: None,
            portal_route: Some("/load-boards/stloads/STL-9001".to_string()),
            push_status: Some("accepted".to_string()),
            remote_record_id: Some("STL-9001".to_string()),
            remote_route: Some("/load-boards/stloads/STL-9001".to_string()),
            last_successful_sync_at: Some("2026-05-24T11:45:00Z".to_string()),
            last_failure_at: None,
            last_failure: None,
        }];

        let items = load_stloads_items(&load, &["search.loads".to_string()]);

        assert_eq!(load_stloads_reconciliation_state(&load), "Accepted");
        assert!(items
            .iter()
            .any(|(label, value)| label == "Remote" && value == "STL-9001"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Last Sync" && value == "2026-05-24 11:45"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Last Fail" && value == "-"));
        assert!(items.iter().any(|(label, value)| {
            label == "Portal" && value == "/load-boards/stloads/STL-9001"
        }));
        assert_eq!(
            load_stloads_reconciliation_route(&load),
            "/loads/load-1/stloads/reconciliation"
        );
        assert_eq!(
            load_stloads_reconciliation_api_route(&load),
            "/api/loadboard/loads/load-1/stloads/reconciliation"
        );

        for (raw, expected) in [
            ("push queued", "Pushed"),
            ("accepted", "Accepted"),
            ("posted", "Posted"),
            ("sync failed", "Failed"),
            ("withdrawn", "Withdrawn"),
            ("republished", "Republished"),
            ("synced", "Synced"),
        ] {
            load.stloads_state = Some(raw.to_string());
            load.stloads_records = Vec::new();
            assert_eq!(load_stloads_reconciliation_state(&load), expected);
        }
    }

    #[test]
    fn load_stloads_reconciliation_surfaces_last_failure_without_losing_sync_context() {
        let mut load = test_load_record();
        load.stloads_records = vec![LoadStloadsRecord {
            publish_state: Some("failed".to_string()),
            last_push_at: Some("2026-05-24T11:30:00Z".to_string()),
            last_response: Some("rejected".to_string()),
            sync_error: Some("remote validation failed".to_string()),
            portal_route: None,
            push_status: Some("failed".to_string()),
            remote_record_id: Some("STL-9001".to_string()),
            remote_route: None,
            last_successful_sync_at: Some("2026-05-24T10:45:00Z".to_string()),
            last_failure_at: Some("2026-05-24T11:50:00Z".to_string()),
            last_failure: Some("Remote validation failed".to_string()),
        }];

        let items = load_stloads_items(&load, &["search.loads".to_string()]);

        assert_eq!(load_stloads_reconciliation_state(&load), "Failed");
        assert!(items
            .iter()
            .any(|(label, value)| label == "Last Sync" && value == "2026-05-24 10:45"));
        assert!(items.iter().any(|(label, value)| {
            label == "Last Fail" && value == "2026-05-24 11:50 | Remote validation failed"
        }));
        assert!(items.iter().any(|(label, value)| {
            label == "Recon" && value == "/loads/load-1/stloads/reconciliation"
        }));
    }

    #[test]
    fn load_stloads_withdraw_action_requires_posted_remote_record_and_carries_audit_metadata() {
        let mut load = test_load_record();
        load.stloads_records = vec![LoadStloadsRecord {
            publish_state: Some("posted".to_string()),
            push_status: Some("posted".to_string()),
            remote_record_id: Some("STL-9001".to_string()),
            remote_route: Some("/load-boards/stloads/STL-9001".to_string()),
            ..Default::default()
        }];

        let items = load_stloads_items(&load, &["search.loads".to_string()]);

        assert!(items.iter().any(|(label, value)| {
            label == "Withdraw"
                && value.contains("POST /api/loadboard/stloads/withdraw?load_id=load-1")
                && value.contains("idempotency load-1:stloads_withdraw")
                && value.contains("audit loads.stloads_withdraw")
        }));
        assert_eq!(
            load_stloads_outbound_idempotency_key(&load, "withdraw"),
            "load-1:stloads_withdraw"
        );
        assert_eq!(
            load_stloads_outbound_audit_operation("withdraw"),
            "loads.stloads_withdraw"
        );

        load.stloads_records[0].remote_record_id = None;
        assert_eq!(
            load_stloads_withdraw_action(&load, &["search.loads".to_string()]),
            "Not eligible"
        );
        assert_eq!(load_stloads_withdraw_action(&load, &[]), "Not permitted");
    }

    #[test]
    fn load_stloads_republish_action_requires_withdrawn_or_failed_state_and_carries_audit_metadata()
    {
        let mut load = test_load_record();
        load.stloads_records = vec![LoadStloadsRecord {
            publish_state: Some("withdrawn".to_string()),
            push_status: Some("withdrawn".to_string()),
            remote_record_id: Some("STL-9001".to_string()),
            last_successful_sync_at: Some("2026-05-24T10:45:00Z".to_string()),
            ..Default::default()
        }];

        let items = load_stloads_items(&load, &["search.loads".to_string()]);

        assert!(items.iter().any(|(label, value)| {
            label == "Republish"
                && value.contains("POST /api/loadboard/stloads/republish?load_id=load-1")
                && value.contains("idempotency load-1:stloads_republish")
                && value.contains("audit loads.stloads_republish")
        }));
        assert_eq!(
            load_stloads_republish_action(&load, &["search.loads".to_string()]),
            "POST /api/loadboard/stloads/republish?load_id=load-1 | idempotency load-1:stloads_republish | audit loads.stloads_republish"
        );

        load.stloads_records[0].publish_state = Some("posted".to_string());
        load.stloads_records[0].push_status = Some("posted".to_string());
        assert_eq!(
            load_stloads_republish_action(&load, &["search.loads".to_string()]),
            "Not eligible"
        );
        assert_eq!(load_stloads_republish_action(&load, &[]), "Not permitted");
    }

    #[test]
    fn load_stloads_sync_error_queue_lists_retryable_and_non_retryable_actions() {
        let mut load = test_load_record();
        load.stloads_records = vec![
            LoadStloadsRecord {
                publish_state: Some("failed".to_string()),
                push_status: Some("failed".to_string()),
                sync_error: Some("Remote timeout".to_string()),
                last_failure_at: Some("2026-05-24T11:50:00Z".to_string()),
                remote_record_id: Some("STL-9001".to_string()),
                ..Default::default()
            },
            LoadStloadsRecord {
                publish_state: Some("rejected".to_string()),
                push_status: Some("validation failed".to_string()),
                sync_error: Some("Missing pickup address".to_string()),
                last_failure_at: Some("2026-05-24T11:55:00Z".to_string()),
                remote_record_id: Some("STL-9002".to_string()),
                ..Default::default()
            },
        ];

        let items = load_stloads_items(&load, &["search.loads".to_string()]);

        assert!(items
            .iter()
            .any(|(label, value)| label == "Error Queue" && value == "2 open"));
        assert!(items.iter().any(|(label, value)| {
            label == "Errors"
                && value.contains("STL-9001 Retryable Remote timeout")
                && value.contains("STL-9002 Non-retryable Missing pickup address")
        }));
        assert!(items.iter().any(|(label, value)| {
            label == "Retry"
                && value.contains(
                    "POST /api/loadboard/stloads/errors/retry?load_id=load-1&error_id=STL-9001",
                )
                && value.contains("idempotency load-1:stloads_retry:STL-9001")
                && value.contains("audit loads.stloads_retry")
        }));
        assert!(items.iter().any(|(label, value)| {
            label == "Resolve"
                && value.contains(
                    "POST /api/loadboard/stloads/errors/resolve?load_id=load-1&error_id=STL-9002",
                )
                && value.contains("idempotency load-1:stloads_resolve:STL-9002")
                && value.contains("audit loads.stloads_resolve")
        }));

        let denied = load_stloads_items(&load, &[]);
        assert!(denied
            .iter()
            .any(|(label, value)| label == "Retry" && value == "Not permitted"));
        assert!(denied
            .iter()
            .any(|(label, value)| label == "Resolve" && value == "Not permitted"));
    }

    #[test]
    fn load_stloads_sync_error_queue_uses_terse_empty_state_without_placeholder_rows() {
        let load = test_load_record();
        let items = load_stloads_items(&load, &["search.loads".to_string()]);

        assert!(items
            .iter()
            .any(|(label, value)| label == "Error Queue" && value == "Clear"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Errors" && value == "No sync errors"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Retry" && value == "No action"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Resolve" && value == "No action"));
    }

    #[test]
    fn load_stloads_inspector_handles_errors_rate_limits_partial_failures_and_denied_push() {
        let mut load = test_load_record();
        load.stloads_state = Some("Rate limited partial failure".to_string());
        load.stloads_records = Vec::new();

        let denied = load_stloads_items(&load, &[]);
        let permitted = load_stloads_items(&load, &["search.loads".to_string()]);

        assert!(denied
            .iter()
            .any(|(label, value)| label == "Action" && value == "Not permitted"));
        assert!(permitted
            .iter()
            .any(|(label, value)| label == "Publish" && value == "Rate limited"));
        assert!(permitted
            .iter()
            .any(|(label, value)| label == "Response" && value == "Partial failure"));
        assert!(permitted
            .iter()
            .any(|(label, value)| label == "Sync" && value == "Sync issue"));
        assert!(permitted
            .iter()
            .any(|(label, value)| label == "Portal" && value == "/load-boards/stloads"));
        assert!(permitted
            .iter()
            .any(|(label, value)| label == "Action" && value == "Retry later"));
    }

    #[test]
    fn load_stloads_inspector_disables_push_when_load_is_not_eligible() {
        let mut load = test_load_record();
        load.status = "Delivered".to_string();
        load.stloads_state = Some("Internal".to_string());

        let items = load_stloads_items(&load, &["search.loads".to_string()]);

        assert!(items
            .iter()
            .any(|(label, value)| label == "Action" && value == "Not eligible"));
    }

    #[test]
    fn load_audit_timeline_sorts_backend_events_and_covers_required_families() {
        let mut load = test_load_record();
        load.audit_records = vec![
            LoadAuditRecord {
                id: Some("audit-status".to_string()),
                event_type: Some("status_change".to_string()),
                label: Some("Status changed".to_string()),
                occurred_at: Some("2026-05-24T09:10:00Z".to_string()),
                actor: Some("ops@saber.test".to_string()),
                source: Some("api".to_string()),
                route_target: None,
                summary: Some("Covered".to_string()),
            },
            LoadAuditRecord {
                id: Some("audit-assignment".to_string()),
                event_type: Some("assignment_change".to_string()),
                label: Some("Assigned carrier".to_string()),
                occurred_at: Some("2026-05-24T09:20:00Z".to_string()),
                actor: Some("carrier@saber.test".to_string()),
                source: Some("dispatch".to_string()),
                route_target: Some("/loads/load-1/carrier-assignment".to_string()),
                summary: Some("Blue Line".to_string()),
            },
            LoadAuditRecord {
                id: Some("audit-document".to_string()),
                event_type: Some("document_event".to_string()),
                label: Some("Document received".to_string()),
                occurred_at: Some("2026-05-24T09:30:00Z".to_string()),
                actor: Some("docs@saber.test".to_string()),
                source: Some("documents".to_string()),
                route_target: Some("/documents/doc-1".to_string()),
                summary: Some("BOL".to_string()),
            },
            LoadAuditRecord {
                id: Some("audit-tracking".to_string()),
                event_type: Some("tracking_event".to_string()),
                label: Some("Tracking update".to_string()),
                occurred_at: Some("2026-05-24T09:40:00Z".to_string()),
                actor: Some("system".to_string()),
                source: Some("tracking".to_string()),
                route_target: Some("/tracking?load_id=load-1".to_string()),
                summary: Some("Arrived pickup".to_string()),
            },
            LoadAuditRecord {
                id: Some("audit-accounting".to_string()),
                event_type: Some("accounting_event".to_string()),
                label: Some("Billing hold".to_string()),
                occurred_at: Some("2026-05-24T09:50:00Z".to_string()),
                actor: Some("billing@saber.test".to_string()),
                source: Some("accounting".to_string()),
                route_target: Some("/loads/load-1/accounting".to_string()),
                summary: Some("Needs POD".to_string()),
            },
            LoadAuditRecord {
                id: Some("audit-stloads".to_string()),
                event_type: Some("stloads_handoff".to_string()),
                label: Some("STLoads push queued".to_string()),
                occurred_at: Some("2026-05-24T10:00:00Z".to_string()),
                actor: Some("ops@saber.test".to_string()),
                source: Some("stloads".to_string()),
                route_target: Some("/load-boards/stloads/load-1".to_string()),
                summary: Some("Queued".to_string()),
            },
            LoadAuditRecord {
                id: Some("audit-user".to_string()),
                event_type: Some("user_action".to_string()),
                label: Some("Note added".to_string()),
                occurred_at: Some("2026-05-24T10:10:00Z".to_string()),
                actor: Some("ops@saber.test".to_string()),
                source: Some("operator".to_string()),
                route_target: Some("/loads/load-1/audit/audit-user".to_string()),
                summary: Some("Called carrier".to_string()),
            },
        ];

        let rows = load_audit_rows(&load);
        let items = load_audit_items(&load);

        assert_eq!(rows.first().map(|row| row.label.as_str()), Some("Action"));
        assert_eq!(
            rows.first().map(|row| row.when.as_str()),
            Some("2026-05-24 10:10")
        );
        assert_eq!(rows.last().map(|row| row.label.as_str()), Some("Status"));
        assert_eq!(rows.len(), 7);
        assert!(rows.iter().any(|row| row.label == "Assignment"));
        assert!(rows.iter().any(|row| row.label == "Document"));
        assert!(rows.iter().any(|row| row.label == "Tracking"));
        assert!(rows.iter().any(|row| row.label == "Accounting"));
        assert!(rows.iter().any(|row| row.label == "STLoads"));
        assert!(rows
            .iter()
            .any(|row| row.actor == "ops@saber.test" && row.source == "Operator"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Timeline" && value.contains("Action")));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Route" && value == "/loads/load-1/audit"));
    }

    #[test]
    fn load_audit_timeline_omits_sensitive_values_and_uses_updated_fallback() {
        let mut load = test_load_record();
        load.audit_records = vec![LoadAuditRecord {
            id: Some("audit-secret".to_string()),
            event_type: Some("user_action".to_string()),
            label: Some("Token changed".to_string()),
            occurred_at: Some("2026-05-24T10:10:00Z".to_string()),
            actor: Some("ops@saber.test".to_string()),
            source: Some("operator".to_string()),
            route_target: None,
            summary: Some("secret bearer token abc123".to_string()),
        }];

        let items = load_audit_items(&load);
        let rendered = items
            .iter()
            .map(|(_, value)| value.as_str())
            .collect::<Vec<_>>()
            .join(" ");

        assert!(rendered.contains("Sensitive update"));
        assert!(!rendered.contains("abc123"));
        assert!(!rendered.to_ascii_lowercase().contains("bearer"));

        load.audit_records = Vec::new();
        let fallback = load_audit_items(&load);

        assert_eq!(
            fallback,
            vec![
                ("Latest".to_string(), "2026-05-24 09:00".to_string()),
                ("Timeline".to_string(), "No audit events".to_string()),
                ("Route".to_string(), "/loads/load-1/audit".to_string()),
            ]
        );
    }

    #[test]
    fn load_audit_timeline_filters_cover_required_event_families() {
        let mut load = test_load_record();
        load.audit_records = vec![
            test_load_audit_record("status", "status_change"),
            test_load_audit_record("assignment", "carrier_assignment"),
            test_load_audit_record("document", "document_received"),
            test_load_audit_record("tracking", "tracking_event"),
            test_load_audit_record("accounting", "accounting_event"),
            test_load_audit_record("stloads", "stloads_push_queued"),
            test_load_audit_record("user", "user_action"),
        ];

        for (filter, label) in [
            ("status", "Status"),
            ("assignment", "Assignment"),
            ("document", "Document"),
            ("tracking", "Tracking"),
            ("accounting", "Accounting"),
            ("stloads", "STLoads"),
            ("user_action", "Action"),
        ] {
            let rows = load_audit_rows_for_filter(&load, filter);
            assert_eq!(rows.len(), 1, "{filter}");
            assert_eq!(rows[0].label, label);
        }

        assert_eq!(load_audit_rows_for_filter(&load, "all").len(), 7);
        assert_eq!(
            normalize_load_timeline_filter(Some("action")),
            "user_action"
        );
        assert_eq!(normalize_load_timeline_filter(Some("bad")), "all");
    }

    #[test]
    fn load_preferences_persist_selected_timeline_filter() {
        let filters = LoadCommandFilters::default();
        let columns = LoadColumnState::default();
        let payload = load_preferences_payload(
            &columns,
            LoadDensity::Compact,
            None,
            &filters,
            380,
            "tracking",
            None,
            &[],
        );

        assert_eq!(payload.timeline_filter, "tracking");

        let mut restored = decode_load_preferences(&encode_load_preferences(&payload)).unwrap();
        assert_eq!(restored.timeline_filter, "tracking");

        restored.timeline_filter = "not-real".to_string();
        assert_eq!(normalize_load_preferences(restored).timeline_filter, "all");
    }

    #[test]
    fn load_timezone_display_uses_facility_then_user_timezone_and_handles_dst_boundaries() {
        let mut load = test_load_record();
        load.pickup_at = Some("2026-03-08T07:30:00Z".to_string());
        load.delivery_at = Some("2026-03-08T08:30:00Z".to_string());
        load.appointment_records = vec![
            LoadAppointmentRecord {
                id: Some("pickup-appt".to_string()),
                stop_type: Some("pickup".to_string()),
                facility_timezone: Some("America/Chicago".to_string()),
                ..Default::default()
            },
            LoadAppointmentRecord {
                id: Some("delivery-appt".to_string()),
                stop_type: Some("delivery".to_string()),
                facility_timezone: Some("America/Chicago".to_string()),
                ..Default::default()
            },
        ];

        assert_eq!(
            load_schedule_timestamp(
                &load,
                "pickup",
                load.pickup_at.as_deref(),
                Some("America/New_York")
            ),
            "2026-03-08 01:30 CST"
        );
        assert_eq!(
            load_schedule_timestamp(
                &load,
                "delivery",
                load.delivery_at.as_deref(),
                Some("America/New_York")
            ),
            "2026-03-08 03:30 CDT"
        );

        load.appointment_records.clear();
        load.appointment_timezone = None;
        assert_eq!(
            load_schedule_timestamp(
                &load,
                "pickup",
                load.pickup_at.as_deref(),
                Some("America/New_York")
            ),
            "2026-03-08 03:30 EDT"
        );
        assert_eq!(
            load_schedule_timestamp(&load, "pickup", Some("bad-date"), Some("America/New_York")),
            "bad-date"
        );
    }

    #[test]
    fn load_timezone_contract_documents_utc_storage_and_no_new_route() {
        let source = include_str!("loads.rs");
        for expected in [
            "chrono_tz::Tz",
            "load_schedule_timestamp",
            "load_stop_timezone",
            "display_timezone",
        ] {
            assert!(
                source.contains(expected),
                "missing loads timezone frontend contract {expected}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        for expected in [
            "Loads timezone handling",
            "stored as UTC",
            "facility timezone",
            "user display timezone",
            "This adds no new backend route",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing loads timezone route doc {expected}"
            );
        }
    }

    #[test]
    fn load_action_buttons_cover_core_mutations_with_idempotency_and_audit_metadata() {
        let load = test_load_record();
        let permissions = vec![
            "search.loads".to_string(),
            "search.read".to_string(),
            "search.documents".to_string(),
        ];

        let actions = load_action_buttons(&load, &permissions);

        assert_eq!(
            actions
                .iter()
                .map(|action| action.label)
                .collect::<Vec<_>>(),
            vec![
                "Assign carrier",
                "Update status",
                "Create task",
                "Upload docs",
                "Push STLoads",
                "Cancel",
                "Hold",
                "Close",
            ]
        );
        assert!(actions
            .iter()
            .all(|action| action.audit_operation.starts_with("loads.")));
        assert!(actions
            .iter()
            .filter(|action| action.method == "POST" || action.method == "PATCH")
            .all(|action| action.idempotency_key.starts_with("load-1:")));
        assert!(actions.iter().any(|action| {
            action.label == "Assign carrier"
                && action.route == "/api/dashboard/actions/assign"
                && action.enabled
        }));
        assert!(actions.iter().any(|action| {
            action.label == "Push STLoads"
                && action.route == "/api/loadboard/stloads/push?load_id=load-1"
                && action.enabled
        }));
        assert!(actions.iter().any(|action| {
            action.label == "Upload docs"
                && action.route == "/loads/load-1/documents/attach"
                && action.method == "GET"
        }));
    }

    #[test]
    fn load_action_buttons_disable_unsafe_or_unpermitted_actions_with_reasons() {
        let mut load = test_load_record();
        load.status = "Closed".to_string();
        load.documents = Some("Ready".to_string());

        let denied = load_action_buttons(&load, &[]);
        let permitted = load_action_buttons(
            &load,
            &[
                "search.loads".to_string(),
                "search.read".to_string(),
                "search.documents".to_string(),
            ],
        );

        assert!(denied.iter().all(|action| !action.enabled));
        assert!(denied
            .iter()
            .any(|action| action.label == "Assign carrier"
                && action.disabled_reason == "Not permitted"));
        assert!(permitted.iter().any(|action| {
            action.label == "Cancel" && !action.enabled && action.disabled_reason == "Closed load"
        }));
        assert!(permitted.iter().any(|action| {
            action.label == "Upload docs"
                && !action.enabled
                && action.disabled_reason == "Docs complete"
        }));

        let mut posted = test_load_record();
        posted.stloads_state = Some("Posted".to_string());
        let posted_actions = load_action_buttons(&posted, &["search.loads".to_string()]);
        assert!(posted_actions.iter().any(|action| {
            action.label == "Push STLoads"
                && !action.enabled
                && action.disabled_reason == "Already posted"
        }));
    }

    #[test]
    fn load_lifecycle_next_actions_match_status_state_machine() {
        let mut load = test_load_record();

        load.status = "Quote".to_string();
        assert_eq!(load_lifecycle_next_actions(&load), vec!["Intake", "Cancel"]);

        load.status = "Intake".to_string();
        assert_eq!(
            load_lifecycle_next_actions(&load),
            vec!["Create", "Hold", "Cancel"]
        );

        load.status = "Entered".to_string();
        assert_eq!(
            load_lifecycle_next_actions(&load),
            vec!["Tender", "Cover", "Hold", "Cancel"]
        );

        load.status = "Covered".to_string();
        assert_eq!(
            load_lifecycle_next_actions(&load),
            vec!["Dispatch", "Hold", "Cancel"]
        );

        load.status = "In Transit".to_string();
        assert_eq!(load_lifecycle_next_actions(&load), vec!["Deliver", "Hold"]);

        load.status = "Delivered".to_string();
        assert_eq!(load_lifecycle_next_actions(&load), vec!["Bill"]);

        load.status = "Billed".to_string();
        assert_eq!(load_lifecycle_next_actions(&load), vec!["Close"]);

        load.status = "Closed".to_string();
        assert!(load_lifecycle_next_actions(&load).is_empty());
    }

    #[test]
    fn load_lifecycle_summary_surfaces_row_and_inspector_clarity() {
        let mut load = test_load_record();
        load.status = "Covered".to_string();
        load.carrier = None;
        load.owner = Some("ops@saber.test".to_string());
        load.stloads_state = Some("Saber local".to_string());

        let row = load_lifecycle_row_summary(&load);
        assert_eq!(row.phase, "Covered");
        assert_eq!(row.next_safe_action, "Dispatch blocked");
        assert_eq!(row.blockers, "Missing carrier");
        assert_eq!(row.owner, "ops@saber.test");
        assert_eq!(row.sla_state, "At risk");
        assert_eq!(row.source_of_truth, "Saber TMS");

        let summary = load_summary_items_at(
            &load,
            &["search.loads".to_string()],
            "2026-06-14T12:00:00Z",
            None,
        );
        for label in [
            "Lifecycle phase",
            "Next safe action",
            "Lifecycle blockers",
            "Owner",
            "SLA",
            "Source of truth",
        ] {
            assert!(
                summary.iter().any(|(item_label, _)| item_label == label),
                "missing inspector lifecycle field {label}"
            );
        }
    }

    #[test]
    fn load_action_buttons_only_enable_legal_lifecycle_status_actions() {
        let permissions = vec!["search.loads".to_string(), "search.read".to_string()];
        let mut load = test_load_record();

        load.status = "Entered".to_string();
        let entered = load_action_buttons(&load, &permissions);
        assert!(entered
            .iter()
            .any(|action| action.label == "Hold" && action.enabled));
        assert!(entered
            .iter()
            .any(|action| action.label == "Cancel" && action.enabled));
        assert!(entered
            .iter()
            .any(|action| action.label == "Close" && !action.enabled));

        load.status = "Delivered".to_string();
        let delivered = load_action_buttons(&load, &permissions);
        assert!(delivered
            .iter()
            .any(|action| action.label == "Close" && !action.enabled));
        assert!(delivered
            .iter()
            .any(|action| action.label == "Hold" && !action.enabled));
        assert!(delivered
            .iter()
            .any(|action| action.label == "Cancel" && !action.enabled));

        load.status = "Billed".to_string();
        let billed = load_action_buttons(&load, &permissions);
        assert!(billed
            .iter()
            .any(|action| action.label == "Close" && action.enabled));
    }

    #[test]
    fn load_lifecycle_required_field_blockers_drive_action_reasons() {
        let permissions = vec!["search.loads".to_string()];
        let mut load = test_load_record();

        load.status = "Covered".to_string();
        load.carrier = None;
        assert_eq!(
            load_lifecycle_required_field_blockers(&load, "dispatched"),
            vec!["Missing carrier"]
        );

        load.status = "Delivered".to_string();
        load.carrier = Some("Blue Line Transport".to_string());
        load.documents = Some("Missing POD".to_string());
        assert_eq!(
            load_lifecycle_required_field_blockers(&load, "closed"),
            vec!["Missing documents"]
        );

        let actions = load_action_buttons(&load, &permissions);
        assert!(actions.iter().any(|action| {
            action.label == "Close" && !action.enabled && action.disabled_reason == "Missing docs"
        }));
    }

    #[test]
    fn load_bulk_actions_build_routes_and_partial_feedback() {
        let selected = vec!["load-1".to_string(), "load-2".to_string()];
        let actions = load_bulk_actions(
            &selected,
            &["search.loads".to_string(), "search.export".to_string()],
        );

        assert!(actions.iter().any(|action| {
            action.label == "Bulk status"
                && action.route == "/api/loadboard/loads/bulk"
                && action.enabled
        }));
        assert!(actions
            .iter()
            .any(|action| action.label == "Bulk export" && action.enabled));
        assert_eq!(
            load_bulk_result_message(&LoadBulkOutcome {
                changed: 2,
                failed: 1,
                skipped: 3,
            }),
            "2 changed, 1 failed, 3 skipped"
        );
    }

    #[test]
    fn load_optimistic_status_update_reconciles_backend_load_without_losing_context() {
        let original = test_load_record();
        let mut backend = test_load_record();
        backend.status = "On Hold".to_string();
        backend.updated_at = "2026-05-24T10:30:00Z".to_string();

        let pending = load_apply_optimistic_status(
            vec![original.clone()],
            &original.id,
            "hold",
            "ops@saber.test",
        );

        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].id, original.id);
        assert_eq!(pending[0].status, "Hold pending");
        assert_eq!(pending[0].owner.as_deref(), Some("ops@saber.test"));
        assert_eq!(pending[0].customer, original.customer);

        let reconciled = load_reconcile_optimistic_load(pending, &original.id, Some(backend));

        assert_eq!(reconciled.len(), 1);
        assert_eq!(reconciled[0].id, original.id);
        assert_eq!(reconciled[0].status, "On Hold");
        assert_eq!(reconciled[0].updated_at, "2026-05-24T10:30:00Z");
    }

    #[test]
    fn load_concurrency_conflict_preserves_context_and_prompts_refresh() {
        let original = test_load_record();
        let pending = load_apply_optimistic_status(
            vec![original.clone()],
            &original.id,
            "hold",
            "ops@saber.test",
        );

        let conflicted = load_apply_concurrency_conflict(pending, &original);

        assert_eq!(conflicted.len(), 1);
        assert_eq!(conflicted[0].id, original.id);
        assert_eq!(conflicted[0].status, original.status);
        assert_eq!(conflicted[0].updated_at, original.updated_at);
        assert_eq!(
            conflicted[0].audit_records[0].summary.as_deref(),
            Some("Updated by another user. Refresh.")
        );
    }

    #[test]
    fn load_multi_tab_and_multi_user_conflict_restores_backend_row() {
        let original = test_load_record();
        let mut backend_authoritative = test_load_record();
        backend_authoritative.status = "Dispatched".to_string();
        backend_authoritative.updated_at = "2026-05-24T10:31:00Z".to_string();
        backend_authoritative.owner = Some("second-user@saber.test".to_string());

        let stale_tab_pending = load_apply_optimistic_status(
            vec![original.clone()],
            &original.id,
            "hold",
            "ops@saber.test",
        );

        let conflicted = load_apply_concurrency_conflict(stale_tab_pending, &backend_authoritative);

        assert_eq!(conflicted.len(), 1);
        assert_eq!(conflicted[0].id, original.id);
        assert_eq!(conflicted[0].status, "Dispatched");
        assert_eq!(conflicted[0].updated_at, "2026-05-24T10:31:00Z");
        assert_eq!(
            conflicted[0].owner.as_deref(),
            Some("second-user@saber.test")
        );
        assert_eq!(
            conflicted[0].audit_records[0].summary.as_deref(),
            Some("Updated by another user. Refresh.")
        );
        assert_eq!(
            conflicted[0].audit_records[0].event_type.as_deref(),
            Some("conflict")
        );
        assert_eq!(
            conflicted[0].audit_records[0].label.as_deref(),
            Some("Conflict")
        );
    }

    #[test]
    fn load_optimistic_task_update_reconciles_or_rolls_back_with_terse_feedback() {
        let original = test_load_record();
        let pending_task_id = load_optimistic_task_id(&original.id, "confirm_pickup");

        let pending = load_apply_optimistic_task(
            vec![original.clone()],
            &original.id,
            "Confirm pickup",
            "confirm_pickup",
        );

        let pending_load = pending.iter().find(|load| load.id == original.id).unwrap();
        assert_eq!(pending_load.task_records.len(), 1);
        assert_eq!(
            pending_load.task_records[0].id.as_deref(),
            Some(pending_task_id.as_str())
        );
        assert_eq!(
            pending_load.task_records[0].status.as_deref(),
            Some("pending")
        );

        let reconciled_task = LoadTaskRecord {
            id: Some("task-99".to_string()),
            title: Some("Confirm pickup".to_string()),
            status: Some("open".to_string()),
            due_at: Some("2026-05-24T12:00:00Z".to_string()),
            route_target: Some("/tasks/task-99".to_string()),
            overdue: Some(false),
        };

        let reconciled = load_reconcile_optimistic_task(
            pending.clone(),
            &original.id,
            &pending_task_id,
            Some(reconciled_task),
        );
        let reconciled_load = reconciled
            .iter()
            .find(|load| load.id == original.id)
            .unwrap();
        assert!(reconciled_load
            .task_records
            .iter()
            .any(|task| task.id.as_deref() == Some("task-99")));
        assert!(!reconciled_load
            .task_records
            .iter()
            .any(|task| task.id.as_deref() == Some(pending_task_id.as_str())));

        let rolled_back = load_rollback_optimistic_load(pending, &original);
        assert_eq!(rolled_back[0].task_records.len(), 0);
        assert_eq!(
            load_optimistic_failure_message("backend rejected token abc123"),
            "Action failed"
        );
    }

    #[test]
    fn load_refresh_success_preserves_selection_and_clears_stale_state() {
        let mut filters = LoadCommandFilters {
            selected_id: "load-1".to_string(),
            inspector: "open".to_string(),
            ..Default::default()
        };
        let page = LoadsListResponse {
            contract_version: LOADS_CONTRACT_VERSION.to_string(),
            contract: None,
            loads: vec![test_load_record()],
            next_cursor: Some(25),
            limit: 25,
            cursor: 0,
            section_errors: Vec::new(),
        };

        let outcome = load_refresh_success(filters.clone(), page);

        assert_eq!(outcome.selected_id.as_deref(), Some("load-1"));
        assert_eq!(outcome.filters.selected_id, "load-1");
        assert_eq!(outcome.stale_sections, Vec::<String>::new());
        assert_eq!(outcome.message, None);
        assert_eq!(outcome.limit, 25);
        assert_eq!(outcome.next_cursor, Some(25));

        filters.selected_id = "missing".to_string();
        let cleared = load_refresh_success(
            filters,
            LoadsListResponse {
                contract_version: LOADS_CONTRACT_VERSION.to_string(),
                contract: None,
                loads: vec![test_load_record()],
                next_cursor: None,
                limit: 50,
                cursor: 50,
                section_errors: Vec::new(),
            },
        );

        assert_eq!(cleared.selected_id, None);
        assert_eq!(cleared.filters.selected_id, "");
        assert_eq!(cleared.cursor, 50);
    }

    #[test]
    fn load_partial_section_errors_preserve_selection_and_mark_only_failed_sections() {
        let mut filters = LoadCommandFilters {
            selected_id: "load-1".to_string(),
            inspector: "open".to_string(),
            ..Default::default()
        };
        let load = test_load_record();
        filters.selected_id = load.id.clone();
        let page = LoadsListResponse {
            contract_version: LOADS_CONTRACT_VERSION.to_string(),
            contract: None,
            loads: vec![load],
            next_cursor: None,
            limit: 25,
            cursor: 0,
            section_errors: vec![
                LoadSectionError {
                    section: "documents".to_string(),
                    code: "load_documents_query_failed".to_string(),
                    retryable: true,
                },
                LoadSectionError {
                    section: "accounting".to_string(),
                    code: "load_accounting_query_failed".to_string(),
                    retryable: true,
                },
            ],
        };

        let outcome = load_refresh_success(filters, page);

        assert_eq!(outcome.loads.len(), 1);
        assert_eq!(outcome.selected_id.as_deref(), Some("load-1"));
        assert_eq!(
            outcome.stale_sections,
            vec!["documents".to_string(), "accounting".to_string()]
        );
        assert_eq!(outcome.message.as_deref(), Some("Partial failure"));
        assert_eq!(outcome.error_kind, Some(LoadErrorKind::PartialFailure));
        assert!(load_refresh_section_is_stale(
            &outcome.stale_sections,
            "documents"
        ));
        assert!(!load_refresh_section_is_stale(
            &outcome.stale_sections,
            "table"
        ));
    }

    #[test]
    fn load_refresh_failure_keeps_rows_and_marks_table_and_inspector_stale() {
        let filters = LoadCommandFilters {
            selected_id: "load-1".to_string(),
            inspector: "open".to_string(),
            ..Default::default()
        };
        let previous = vec![test_load_record()];

        let outcome =
            load_refresh_failure(previous.clone(), filters, LoadErrorKind::BackendUnavailable);

        assert_eq!(outcome.loads.len(), previous.len());
        assert_eq!(outcome.loads[0].id, previous[0].id);
        assert_eq!(outcome.selected_id.as_deref(), Some("load-1"));
        assert_eq!(
            outcome.stale_sections,
            vec!["table".to_string(), "inspector".to_string()]
        );
        assert_eq!(outcome.message.as_deref(), Some("Loads unavailable"));
        assert_eq!(
            load_refresh_stale_message(&outcome.stale_sections).as_deref(),
            Some("Stale")
        );
        assert!(load_refresh_section_is_stale(
            &outcome.stale_sections,
            "table"
        ));
    }

    #[test]
    fn load_error_policy_maps_operator_safe_states_and_retry_scope() {
        let cases = [
            (
                LoadErrorKind::PermissionDenied,
                "Permission denied",
                false,
                "Check access",
            ),
            (LoadErrorKind::Offline, "Offline", true, "Retry loads"),
            (
                LoadErrorKind::BackendUnavailable,
                "Loads unavailable",
                true,
                "Retry loads",
            ),
            (
                LoadErrorKind::PartialFailure,
                "Partial failure",
                true,
                "Retry section",
            ),
            (
                LoadErrorKind::RateLimited,
                "Rate limited",
                true,
                "Retry later",
            ),
            (
                LoadErrorKind::StloadsUnavailable,
                "STLoads unavailable",
                true,
                "Retry STLoads",
            ),
        ];

        for (kind, message, retryable, retry_label) in cases {
            let state = load_error_state(kind, false);
            assert_eq!(state.message, message);
            assert_eq!(state.retryable, retryable);
            assert_eq!(state.retry_label, retry_label);
            assert!(!state.message.to_ascii_lowercase().contains("token"));
            assert!(!state.detail.to_ascii_lowercase().contains("password"));
        }
    }

    #[test]
    fn load_feature_degradation_policy_scopes_dependency_failures() {
        let accounting = load_feature_degradation_policy("accounting_unavailable");
        assert_eq!(accounting.sections, vec!["accounting"]);
        assert_eq!(accounting.retry_label, "Retry accounting");
        assert!(accounting.unaffected_workflows.contains(&"documents"));
        assert!(accounting.unaffected_workflows.contains(&"stloads"));

        let stloads = load_feature_degradation_policy("stloads_unavailable");
        assert_eq!(stloads.sections, vec!["stloads"]);
        assert_eq!(stloads.retry_label, "Retry STLoads");
        assert!(stloads.unaffected_workflows.contains(&"accounting"));
        assert!(stloads.unaffected_workflows.contains(&"documents"));

        let documents = load_feature_degradation_policy("documents_unavailable");
        assert_eq!(
            documents.sections,
            vec!["documents", "attachments", "print"]
        );
        assert_eq!(documents.retry_label, "Retry documents");
        assert!(documents.unaffected_workflows.contains(&"accounting"));
        assert!(documents.unaffected_workflows.contains(&"stloads"));

        for policy in [accounting, stloads, documents] {
            assert!(policy.preserve_table);
            assert!(policy.preserve_inspector);
            assert!(!policy.message.to_ascii_lowercase().contains("token"));
            assert!(!policy.message.to_ascii_lowercase().contains("password"));
        }
    }

    #[test]
    fn load_refresh_failure_uses_scoped_error_state_without_full_screen_failure() {
        let filters = LoadCommandFilters {
            selected_id: "load-1".to_string(),
            inspector: "open".to_string(),
            ..Default::default()
        };
        let previous = vec![test_load_record()];

        let outcome =
            load_refresh_failure(previous.clone(), filters, LoadErrorKind::StloadsUnavailable);

        assert_eq!(outcome.loads.len(), previous.len());
        assert_eq!(outcome.message.as_deref(), Some("STLoads unavailable"));
        assert_eq!(outcome.error_kind, Some(LoadErrorKind::StloadsUnavailable));
        assert_eq!(outcome.stale_sections, vec!["stloads".to_string()]);

        let state = load_error_state(outcome.error_kind.unwrap(), true);
        assert!(state.preserve_existing_data);
        assert_eq!(state.retry_label, "Retry STLoads");
    }

    #[test]
    fn stloads_degraded_refresh_marks_only_stloads_section_unavailable() {
        let filters = LoadCommandFilters {
            selected_id: "load-1".to_string(),
            inspector: "open".to_string(),
            ..Default::default()
        };
        let previous = vec![test_load_record()];

        let outcome =
            load_refresh_failure(previous.clone(), filters, LoadErrorKind::StloadsUnavailable);

        assert_eq!(outcome.loads.len(), previous.len());
        assert_eq!(outcome.loads[0].id, previous[0].id);
        assert_eq!(outcome.selected_id.as_deref(), Some("load-1"));
        assert_eq!(outcome.stale_sections, vec!["stloads".to_string()]);
        assert!(!load_refresh_section_is_stale(
            &outcome.stale_sections,
            "table"
        ));
        assert!(!load_refresh_section_is_stale(
            &outcome.stale_sections,
            "inspector"
        ));
        assert!(load_refresh_section_is_stale(
            &outcome.stale_sections,
            "stloads"
        ));
        assert_eq!(
            load_error_state(outcome.error_kind.unwrap(), true).retry_label,
            "Retry STLoads"
        );
    }

    #[test]
    fn load_error_kind_from_status_and_transport_covers_route_failures() {
        assert_eq!(
            load_error_kind_from_status(403),
            LoadErrorKind::PermissionDenied
        );
        assert_eq!(load_error_kind_from_status(429), LoadErrorKind::RateLimited);
        assert_eq!(
            load_error_kind_from_status(503),
            LoadErrorKind::BackendUnavailable
        );
        assert_eq!(
            load_error_kind_from_transport("network error"),
            LoadErrorKind::Offline
        );
        assert_eq!(
            load_error_kind_from_transport("stloads unavailable"),
            LoadErrorKind::StloadsUnavailable
        );
        assert_eq!(
            load_error_kind_from_transport("partial response"),
            LoadErrorKind::PartialFailure
        );
    }

    #[test]
    fn loads_frontend_accepts_v1_and_older_optional_contract_shapes() {
        let v1 = serde_json::json!({
            "contract_version": "loads.v1",
            "contract": {
                "read_models": ["list", "detail", "events", "documents", "accounting", "tracking", "stloads"],
                "mutation_models": ["create", "status_update", "tracking_event", "document_mutation", "stloads_push"],
                "backward_compatible_fields": ["contract_version", "section_errors", "next_cursor"],
                "breaking_change_rules": ["additive_fields_only_for_v1", "preserve_existing_field_names"]
            },
            "loads": [{
                "contract_version": "loads.v1",
                "id": "load-1",
                "load_number": "SBR-1001",
                "status": "covered",
                "customer_id": null,
                "updated_at": "2026-05-24T09:00:00Z"
            }],
            "next_cursor": null,
            "limit": 25,
            "cursor": 0,
            "section_errors": []
        });
        let response: LoadsListResponse = serde_json::from_value(v1).unwrap();

        assert_eq!(response.contract_version, LOADS_CONTRACT_VERSION);
        assert!(response
            .contract
            .as_ref()
            .unwrap()
            .read_models
            .contains(&"list".to_string()));
        assert_eq!(response.loads[0].contract_version, LOADS_CONTRACT_VERSION);

        let older = serde_json::json!({
            "loads": [{
                "id": "load-2",
                "load_number": "SBR-1002",
                "status": "entered",
                "customer_id": null,
                "updated_at": "2026-05-24T10:00:00Z"
            }],
            "next_cursor": null,
            "limit": 25,
            "cursor": 0,
            "section_errors": []
        });
        let older_response: LoadsListResponse = serde_json::from_value(older).unwrap();

        assert_eq!(older_response.contract_version, LOADS_CONTRACT_VERSION);
        assert!(older_response.contract.is_none());
        assert_eq!(
            older_response.loads[0].contract_version,
            LOADS_CONTRACT_VERSION
        );
    }

    fn test_load_record() -> LoadRecord {
        LoadRecord {
            contract_version: LOADS_CONTRACT_VERSION.to_string(),
            id: "load-1".to_string(),
            load_number: "SBR-1001".to_string(),
            status: "Covered".to_string(),
            customer_id: Some("customer-1".to_string()),
            customer: Some("Saber Customer".to_string()),
            origin_location_id: Some("origin-1".to_string()),
            origin: Some("Dallas, TX".to_string()),
            destination_location_id: Some("destination-1".to_string()),
            destination: Some("Atlanta, GA".to_string()),
            pickup_at: Some("2026-05-24T08:00:00Z".to_string()),
            delivery_at: Some("2026-05-25T12:00:00Z".to_string()),
            carrier: Some("Blue Line Transport".to_string()),
            driver_contact: Some("driver".to_string()),
            customer_contact: None,
            carrier_contact: None,
            after_hours_contact: None,
            contact_history: None,
            references: Some("PO PO-1".to_string()),
            rate: Some("$1,800".to_string()),
            revenue: Some("$1,800".to_string()),
            cost: None,
            margin: Some("$350".to_string()),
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
            documents: Some("Ready".to_string()),
            tracking: Some("Current".to_string()),
            stloads_state: Some("Internal".to_string()),
            owner: Some("ops@saber.test".to_string()),
            stops: Vec::new(),
            carrier_assignments: Vec::new(),
            tracking_events: Vec::new(),
            document_records: Vec::new(),
            attachment_records: Vec::new(),
            claim_records: Vec::new(),
            message_records: Vec::new(),
            note_records: Vec::new(),
            task_records: Vec::new(),
            accounting_records: Vec::new(),
            accessorial_records: Vec::new(),
            rate_confirmation_records: Vec::new(),
            exception_records: Vec::new(),
            appointment_records: Vec::new(),
            customer_tender_records: Vec::new(),
            load_template_records: Vec::new(),
            stloads_records: Vec::new(),
            audit_records: Vec::new(),
            updated_at: "2026-05-24T09:00:00Z".to_string(),
        }
    }

    fn test_load_audit_record(id: &str, event_type: &str) -> LoadAuditRecord {
        LoadAuditRecord {
            id: Some(format!("audit-{id}")),
            event_type: Some(event_type.to_string()),
            label: Some(id.to_string()),
            occurred_at: Some(format!("2026-05-24T09:0{}:00Z", id.len() % 10)),
            actor: Some("ops@saber.test".to_string()),
            source: Some("api".to_string()),
            route_target: None,
            summary: Some(id.to_string()),
        }
    }
}
