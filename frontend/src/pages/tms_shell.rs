use crate::features::{Feature, FEATURES};
use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_query_map, NavigateOptions};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{json, Map, Value};
use wasm_bindgen_futures::spawn_local;

pub const TMS_SHELL_READY_MESSAGE: &str =
    "Start a customer-safe load draft from the Saber Launch shell.";
pub const STARTER_BUILD_LOAD_TITLE: &str = "Build load";
const SABER_LAUNCH_PRODUCT_NAME: &str = "Saber Launch";
const SABER_LAUNCH_TIER_LABEL: &str = "Saber Launch";
const STARTER_SUPPORT_PRODUCTION_EMAIL: &str = "development@sabertechlogistics.com";
const STARTER_SUPPORT_PRODUCTION_MAILTO: &str = "mailto:development@sabertechlogistics.com";
const TMS_CUSTOMER_ROUTE: &str = "/tms";
const STARTER_BUILD_LOAD_FEATURE_ID: &str = "loads";
const STARTER_RATES_FEATURE_ID: &str = "rates";
const TMS_SHELL_SESSION_ROUTE: &str = "/api/auth/session";
const TMS_SHELL_LOGOUT_ROUTE: &str = "/api/auth/logout";
const STARTER_TMS_ENTITLEMENT_ROUTE: &str = "/api/starter-tms/entitlement";
const STARTER_TMS_CHECKOUT_ROUTE: &str = "/api/starter-tms/billing/checkout";
const STARTER_TMS_BILLING_PORTAL_ROUTE: &str = "/api/starter-tms/billing/portal";
const STARTER_TMS_BILLING_CSRF_HEADER: &str = "x-sabertms-csrf";
const STARTER_TMS_BILLING_CSRF_TOKEN: &str = "starter-tms.v1";
const STARTER_TMS_BILLING_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const STARTER_HOME_SUMMARY_ROUTE: &str = "/api/starter-tms/home-summary";
const STARTER_LOAD_SUMMARY_ROUTE: &str = "/api/starter-tms/load-summary";
const STARTER_LOAD_STATUSES_ROUTE: &str = "/api/starter-tms/load-statuses";
const STARTER_TRACKING_ROUTE: &str = "/api/starter-tms/tracking";
const STARTER_SETTINGS_ROUTE: &str = "/api/starter-tms/settings";
const STARTER_RATES_ROUTE: &str = "/api/starter-tms/rates";
const STARTER_TEAM_ROUTE: &str = "/api/starter-tms/team";
const STARTER_SUPPORT_ROUTE: &str = "/api/starter-tms/support";
const STARTER_TMS_USAGE_ROUTE: &str = "/api/starter-tms/usage";
const STARTER_DOCUMENTS_ROUTE: &str = "/api/starter-tms/documents";
const STARTER_DOCUMENTS_CSRF_HEADER: &str = "x-sabertms-csrf";
const STARTER_DOCUMENTS_CSRF_TOKEN: &str = "starter-tms.v1";
const STARTER_DOCUMENTS_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const STARTER_FOLLOW_UPS_ROUTE: &str = "/api/starter-tms/follow-ups";
const STARTER_FOLLOW_UPS_CSRF_HEADER: &str = "x-sabertms-csrf";
const STARTER_FOLLOW_UPS_CSRF_TOKEN: &str = "starter-tms.v1";
const STARTER_FOLLOW_UPS_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const STARTER_DOCUMENT_RETENTION_ROUTE: &str = "/api/starter-tms/document-retention";
const STARTER_STLOADS_ROUTE: &str = "/api/starter-tms/stloads";
const STARTER_STLOADS_PUSH_ROUTE: &str = "/api/starter-tms/stloads/push";
const STARTER_STLOADS_QUEUE_ROUTE: &str = "/api/starter-tms/stloads/queue";
const STARTER_STLOADS_REQUEUE_ROUTE: &str = "/api/starter-tms/stloads/requeue";
const STARTER_STLOADS_WITHDRAW_ROUTE: &str = "/api/starter-tms/stloads/withdraw";
const STARTER_STLOADS_CLOSE_ROUTE: &str = "/api/starter-tms/stloads/close";
const STARTER_STLOADS_CSRF_HEADER: &str = "x-sabertms-csrf";
const STARTER_STLOADS_CSRF_TOKEN: &str = "starter-tms.v1";
const STARTER_STLOADS_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const STARTER_PLACE_AUTOCOMPLETE_ROUTE: &str = "/api/places/autocomplete";
const STARTER_PLACE_DISTANCE_ROUTE: &str = "/api/places/distance";
const STARTER_LOAD_CREATE_ROUTE: &str = "/api/loadboard/loads";
const NEW_LOAD_RATE_LOOKUP_ROUTE: &str = "/api/finance/rates";
const QUOTE_RATE_LOOKUP_ROUTE: &str = "/api/finance/rates";
const NEW_LOAD_RATE_DRAFT_HANDOFF_ROUTE: &str = "/api/finance/rates";
const NEW_LOAD_RATE_DRAFT_HANDOFF_CSRF_TOKEN: &str = "finance.v1";
const STARTER_LOAD_CREATE_CSRF_HEADER: &str = "x-sabertms-csrf";
const STARTER_LOAD_CREATE_CSRF_TOKEN: &str = "loads.v1";
const STARTER_LOAD_CREATE_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const UNIFIED_TMS_NETWORK_CSRF_HEADER: &str = "x-sabertms-csrf";
const UNIFIED_TMS_NETWORK_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const UNIFIED_TMS_SHIPPERS_ROUTE: &str = "/api/shippers?limit=25";
const UNIFIED_TMS_SHIPPERS_WRITE_ROUTE: &str = "/api/shippers";
const UNIFIED_TMS_SHIPPERS_CSRF_TOKEN: &str = "shippers.v1";
const UNIFIED_TMS_CARRIERS_ROUTE: &str = "/api/carriers?limit=25";
const UNIFIED_TMS_CARRIERS_WRITE_ROUTE: &str = "/api/carriers";
const UNIFIED_TMS_CARRIERS_CSRF_TOKEN: &str = "carriers.v1";
const UNIFIED_TMS_ASSETS_ROUTE: &str = "/api/assets?limit=25";
const UNIFIED_TMS_ASSETS_WRITE_ROUTE: &str = "/api/assets";
const UNIFIED_TMS_ASSETS_CSRF_TOKEN: &str = "assets.v1";
const STARTER_TMS_OBSERVABILITY_ROUTE: &str = "/api/starter-tms/observability/events";
const STARTER_TMS_OBSERVABILITY_CSRF_HEADER: &str = "x-sabertms-csrf";
const STARTER_TMS_OBSERVABILITY_CSRF_TOKEN: &str = "starter-tms.v1";
const STARTER_TMS_OBSERVABILITY_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const STARTER_SETTINGS_CSRF_HEADER: &str = "x-sabertms-csrf";
const STARTER_SETTINGS_CSRF_TOKEN: &str = "starter-tms.v1";
const STARTER_SETTINGS_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const STARTER_RATES_CSRF_HEADER: &str = "x-sabertms-csrf";
const STARTER_RATES_CSRF_TOKEN: &str = "starter-tms.v1";
const STARTER_RATES_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const STARTER_PLACE_AUTOCOMPLETE_LIMIT: usize = 5;
const STARTER_PICKUP_DATALIST_ID: &str = "starter-pickup-place-options";
const STARTER_DROPOFF_DATALIST_ID: &str = "starter-dropoff-place-options";
const STARTER_TMS_PANEL_HEADING_ID: &str = "starter-tms-panel-heading";
const STARTER_TMS_FORM_STATUS_ID: &str = "starter-tms-form-status";
const STARTER_TMS_VALIDATION_SUMMARY_ID: &str = "starter-tms-validation-summary";
const STARTER_TMS_MILEAGE_STATUS_ID: &str = "starter-tms-mileage-status";
const STARTER_TMS_CREATED_LOAD_STATUS_ID: &str = "starter-tms-created-load-status";
const STARTER_DOCUMENT_UPLOADS_ENABLED: bool = true;
const STARTER_DOCUMENT_CHECKLIST_ONLY_COPY: &str =
    "Required paperwork can be selected, packet-exported, or uploaded after a Saber Launch load exists.";
const STARTER_DOCUMENT_RETENTION_WINDOW_FALLBACK: &str = "90 days";
const STARTER_DOCUMENT_NO_STORED_FILES_COPY: &str = "No stored files yet";

#[derive(Clone, Debug, Deserialize)]
struct TmsShellSessionResponse {
    authenticated: bool,
    #[serde(default)]
    user: Option<TmsShellUser>,
}

#[derive(Clone, Debug, Deserialize)]
struct TmsShellUser {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    display_name: Option<String>,
    #[serde(default)]
    company_name: Option<String>,
}

fn trimmed_or_none(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn starter_default_true() -> bool {
    true
}

fn starter_default_pricing_mode() -> String {
    "per_mile".to_string()
}

fn starter_default_currency() -> String {
    "USD".to_string()
}

fn starter_default_authority_status() -> String {
    "not_confirmed".to_string()
}

fn starter_default_linehaul_rate_cents_per_mile() -> i64 {
    250
}

fn starter_default_minimum_charge_cents() -> i64 {
    75000
}

fn starter_default_fuel_surcharge_basis_points() -> i32 {
    1500
}

fn starter_default_accessorial_policy() -> String {
    "approval_required".to_string()
}

fn starter_default_quote_expiration_days() -> i16 {
    7
}

fn company_identity(user: Option<&TmsShellUser>) -> String {
    user.and_then(|user| trimmed_or_none(user.company_name.as_deref()))
        .unwrap_or_else(|| "Workspace".to_string())
}

fn account_identity(user: Option<&TmsShellUser>) -> String {
    user.and_then(|user| {
        trimmed_or_none(user.display_name.as_deref())
            .or_else(|| trimmed_or_none(user.email.as_deref()))
    })
    .unwrap_or_else(|| "Signed in".to_string())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterTmsSection {
    BuildLoad,
    Route,
    Freight,
    Docs,
    Rate,
    Review,
}

impl StarterTmsSection {
    fn id(self) -> &'static str {
        match self {
            Self::BuildLoad => "customer",
            Self::Route => "route",
            Self::Freight => "freight",
            Self::Docs => "documents",
            Self::Rate => "rate",
            Self::Review => "review-create",
        }
    }

    fn from_id(id: &str) -> Option<Self> {
        match id {
            "customer" => Some(Self::BuildLoad),
            "route" => Some(Self::Route),
            "freight" => Some(Self::Freight),
            "documents" => Some(Self::Docs),
            "rate" => Some(Self::Rate),
            "review-create" => Some(Self::Review),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterTmsWorkspaceArea {
    Build,
    Home,
    Loads,
    Tracking,
    Push,
    FollowUps,
    Rates,
    Settings,
    Team,
    Support,
    Plan,
    Retention,
    HowTo,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq)]
enum UnifiedTmsNetworkKind {
    Shippers,
    Carriers,
    Assets,
}

impl UnifiedTmsNetworkKind {
    fn label(self) -> &'static str {
        match self {
            Self::Shippers => "Shippers",
            Self::Carriers => "Carriers",
            Self::Assets => "Assets",
        }
    }

    fn read_route(self) -> &'static str {
        match self {
            Self::Shippers => UNIFIED_TMS_SHIPPERS_ROUTE,
            Self::Carriers => UNIFIED_TMS_CARRIERS_ROUTE,
            Self::Assets => UNIFIED_TMS_ASSETS_ROUTE,
        }
    }

    fn write_route(self) -> &'static str {
        match self {
            Self::Shippers => UNIFIED_TMS_SHIPPERS_WRITE_ROUTE,
            Self::Carriers => UNIFIED_TMS_CARRIERS_WRITE_ROUTE,
            Self::Assets => UNIFIED_TMS_ASSETS_WRITE_ROUTE,
        }
    }

    fn csrf_token(self) -> &'static str {
        match self {
            Self::Shippers => UNIFIED_TMS_SHIPPERS_CSRF_TOKEN,
            Self::Carriers => UNIFIED_TMS_CARRIERS_CSRF_TOKEN,
            Self::Assets => UNIFIED_TMS_ASSETS_CSRF_TOKEN,
        }
    }
}

impl StarterTmsWorkspaceArea {
    fn id(self) -> &'static str {
        match self {
            Self::Build => "build",
            Self::Home => "home",
            Self::Loads => "loads",
            Self::Tracking => "tracking",
            Self::Push => "push",
            Self::FollowUps => "follow-ups",
            Self::Rates => "rates",
            Self::Settings => "settings",
            Self::Team => "team",
            Self::Support => "support",
            Self::Plan => "plan",
            Self::Retention => "documents",
            Self::HowTo => "how-to",
        }
    }

    fn from_id(id: &str) -> Option<Self> {
        match id {
            "build" => Some(Self::Build),
            "home" => Some(Self::Home),
            "loads" => Some(Self::Loads),
            "tracking" => Some(Self::Tracking),
            "push" => Some(Self::Push),
            "follow-ups" => Some(Self::FollowUps),
            "rates" => Some(Self::Rates),
            "settings" => Some(Self::Settings),
            "team" => Some(Self::Team),
            "support" => Some(Self::Support),
            "plan" => Some(Self::Plan),
            "documents" => Some(Self::Retention),
            "how-to" => Some(Self::HowTo),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterAutocompleteKind {
    None,
    Place,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct StarterTmsNavItem {
    section: StarterTmsSection,
    label: &'static str,
    summary: &'static str,
    source_feature_id: &'static str,
    customer_route: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct StarterShellAreaNavItem {
    area: StarterTmsWorkspaceArea,
    label: &'static str,
    summary: &'static str,
    customer_route: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum UnifiedTmsModuleId {
    Dashboard,
    Operations,
    Search,
    SearchQuality,
    NewLoad,
    Loads,
    Tasks,
    LoadBoards,
    Tracking,
    LtlOrders,
    Edi,
    Customers,
    Shippers,
    Assets,
    Carriers,
    Locations,
    Rates,
    Documents,
    DocumentTemplates,
    Reporting,
    Accounting,
    Factoring,
    CarrierPayments,
    Ifta,
    Fuel,
    Settings,
    Integrations,
    Compliance,
    Audit,
    Help,
    Messages,
    ContactLog,
}

impl UnifiedTmsModuleId {
    fn key(self) -> &'static str {
        match self {
            Self::Dashboard => "dashboard",
            Self::Operations => "operations",
            Self::Search => "search",
            Self::SearchQuality => "search-quality",
            Self::NewLoad => "new-load",
            Self::Loads => "loads",
            Self::Tasks => "tasks",
            Self::LoadBoards => "load-boards",
            Self::Tracking => "tracking",
            Self::LtlOrders => "ltl-orders",
            Self::Edi => "edi",
            Self::Customers => "customers",
            Self::Shippers => "shippers",
            Self::Assets => "assets",
            Self::Carriers => "carriers",
            Self::Locations => "locations",
            Self::Rates => "rates",
            Self::Documents => "documents",
            Self::DocumentTemplates => "document-templates",
            Self::Reporting => "reporting",
            Self::Accounting => "accounting",
            Self::Factoring => "factoring",
            Self::CarrierPayments => "carrier-payments",
            Self::Ifta => "ifta",
            Self::Fuel => "fuel",
            Self::Settings => "settings",
            Self::Integrations => "integrations",
            Self::Compliance => "compliance",
            Self::Audit => "audit",
            Self::Help => "help",
            Self::Messages => "messages",
            Self::ContactLog => "contact-log",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct UnifiedTmsShellModule {
    id: UnifiedTmsModuleId,
    group: &'static str,
    label: &'static str,
    summary: &'static str,
    readiness: &'static str,
    gating_keys: &'static [&'static str],
    open_for_review: bool,
    routes: &'static [&'static str],
    child_actions: &'static [&'static str],
    area: Option<StarterTmsWorkspaceArea>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct UnifiedTmsOpenModuleContract {
    module_id: UnifiedTmsModuleId,
    label: &'static str,
    summary: &'static str,
    readiness_state: &'static str,
    customer_boundary: &'static str,
    customer_destination: &'static str,
    routes: Vec<&'static str>,
    actions: Vec<&'static str>,
    source_feature_id: &'static str,
    read_api_route: Option<&'static str>,
    open_for_review: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct StarterHowToStep {
    key: &'static str,
    title: &'static str,
    state: &'static str,
    summary: &'static str,
    detail: &'static str,
    action_label: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct StarterHowToContext {
    step_key: &'static str,
    label: &'static str,
    detail: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct StarterActionAuditItem {
    id: &'static str,
    label: &'static str,
    surface: &'static str,
    allowed_destination: &'static str,
    disabled_next_action: &'static str,
    post_action_destination: &'static str,
    retry_operation: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct StarterEndToEndRouteMapItem {
    key: &'static str,
    label: &'static str,
    customer_route: &'static str,
    api_route: &'static str,
    mutation: bool,
    csrf: bool,
    idempotent: bool,
    recovery: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct StarterWorkflowObservabilityEvent {
    semantic_key: &'static str,
    emitted_event: &'static str,
    operation: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct StarterBuildLoadField {
    section: StarterTmsSection,
    id: &'static str,
    label: &'static str,
    input_type: &'static str,
    placeholder: &'static str,
    customer_route: &'static str,
    autocomplete_kind: StarterAutocompleteKind,
    lookup_route: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterLoadCreateState {
    Idle,
    Submitting,
    Created,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterLoadSummaryState {
    Loading,
    Empty,
    Ready,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterHomeSummaryState {
    Loading,
    Empty,
    Ready,
    Degraded,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterLoadStatusesState {
    Loading,
    Empty,
    Ready,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterTrackingState {
    Loading,
    Empty,
    Ready,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterSettingsState {
    Loading,
    Ready,
    Saving,
    Saved,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterRatesState {
    Loading,
    Ready,
    Saving,
    Saved,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum NewLoadRateSelectorState {
    Loading,
    Ready,
    NoMatch,
    Denied,
    Stale,
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NewLoadRateDisposition {
    SelectedRate,
    NoMatchingRate,
    SpotRateRequest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NewLoadRateDraftHandoffState {
    Idle,
    Saving,
    Saved,
    Denied,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum UnifiedTmsNetworkState {
    Loading,
    Ready,
    Saving,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterTeamState {
    Loading,
    Ready,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterSupportState {
    Loading,
    Ready,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterPlanUsageState {
    Loading,
    Ready,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterBillingCheckoutState {
    Idle,
    Starting,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterDocumentRetentionState {
    Loading,
    Ready,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterDocumentsState {
    Loading,
    Empty,
    Ready,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterDocumentUploadState {
    Idle,
    Uploading,
    Succeeded,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterFollowUpsState {
    Loading,
    Empty,
    Ready,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterFollowUpActionState {
    Idle,
    Running,
    Succeeded,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterStloadsState {
    Loading,
    Empty,
    Ready,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterStloadsActionState {
    Idle,
    Running,
    Succeeded,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct StarterDocumentOption {
    kind: &'static str,
    label: &'static str,
    detail: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct StarterFreightPacketField {
    label: &'static str,
    value: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct StarterFreightPacketSection {
    title: &'static str,
    fields: Vec<StarterFreightPacketField>,
    notes: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct StarterFreightPacketDocument {
    kind: &'static str,
    title: &'static str,
    requirement: &'static str,
    subscribed_company_required: bool,
    completion_state: &'static str,
    legal_reference: &'static str,
    sections: Vec<StarterFreightPacketSection>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct UnifiedTmsRateDocumentRouteContract {
    module: UnifiedTmsModuleId,
    browser_route: &'static str,
    read_route: &'static str,
    write_route: Option<&'static str>,
    upload_route: Option<&'static str>,
    preview_route: Option<&'static str>,
    export_route: Option<&'static str>,
    customer_safe_fields: &'static [&'static str],
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct UnifiedTmsLoadRateContext {
    load_reference: String,
    source_route: &'static str,
    write_route: &'static str,
    pricing_mode: String,
    currency: String,
    linehaul_rate_cents_per_mile: i64,
    minimum_charge_cents: i64,
    fuel_surcharge_basis_points: i32,
    accessorial_policy: String,
    quote_expiration_days: i16,
    rate_confirmation_required: bool,
    carrier_facing_total_cents: Option<i64>,
    load_specific_override_state: &'static str,
    customer_quote_terms: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct UnifiedTmsPacketBlocker {
    code: &'static str,
    label: &'static str,
    fix_module: UnifiedTmsModuleId,
    fix_area: StarterTmsWorkspaceArea,
    fix_section: StarterTmsSection,
    fix_route: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct UnifiedTmsFreightPacketManifest {
    subscribed_company: String,
    export_label: &'static str,
    pdf_export_available: bool,
    preview_route: &'static str,
    export_route: &'static str,
    upload_route: &'static str,
    selected_documents: Vec<String>,
    attached_document_count: usize,
    cross_border_readiness: String,
    blocker_codes: Vec<&'static str>,
}

const STARTER_DOCUMENT_OPTIONS: &[StarterDocumentOption] = &[
    StarterDocumentOption {
        kind: "bol",
        label: "BOL",
        detail: "Bill of lading required before dispatch or closeout.",
    },
    StarterDocumentOption {
        kind: "rate_confirmation",
        label: "Rate confirmation",
        detail: "Carrier rate confirmation should be collected.",
    },
    StarterDocumentOption {
        kind: "pod",
        label: "POD",
        detail: "Proof of delivery required after delivery.",
    },
    StarterDocumentOption {
        kind: "lumper_receipt",
        label: "Lumper receipt",
        detail: "Collect if unloading fees apply.",
    },
    StarterDocumentOption {
        kind: "scale_ticket",
        label: "Scale ticket",
        detail: "Collect when weight evidence is required.",
    },
    StarterDocumentOption {
        kind: "hazmat_certification",
        label: "Hazmat certification",
        detail: "Collect only for regulated freight.",
    },
];

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(default)]
struct StarterDocumentChecklist {
    bol: bool,
    rate_confirmation: bool,
    pod: bool,
    lumper_receipt: bool,
    scale_ticket: bool,
    hazmat_certification: bool,
}

impl Default for StarterDocumentChecklist {
    fn default() -> Self {
        Self {
            bol: false,
            rate_confirmation: false,
            pod: false,
            lumper_receipt: false,
            scale_ticket: false,
            hazmat_certification: false,
        }
    }
}

impl StarterDocumentChecklist {
    fn selected(&self, kind: &str) -> bool {
        match kind {
            "bol" => self.bol,
            "rate_confirmation" => self.rate_confirmation,
            "pod" => self.pod,
            "lumper_receipt" => self.lumper_receipt,
            "scale_ticket" => self.scale_ticket,
            "hazmat_certification" => self.hazmat_certification,
            _ => false,
        }
    }

    fn set(&mut self, kind: &str, selected: bool) {
        match kind {
            "bol" => self.bol = selected,
            "rate_confirmation" => self.rate_confirmation = selected,
            "pod" => self.pod = selected,
            "lumper_receipt" => self.lumper_receipt = selected,
            "scale_ticket" => self.scale_ticket = selected,
            "hazmat_certification" => self.hazmat_certification = selected,
            _ => {}
        }
    }

    fn has_selection(&self) -> bool {
        STARTER_DOCUMENT_OPTIONS
            .iter()
            .any(|option| self.selected(option.kind))
    }
}

impl<'de> Deserialize<'de> for StarterDocumentChecklist {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;
        Ok(match value {
            serde_json::Value::String(value) => starter_document_checklist_from_text(&value),
            serde_json::Value::Array(values) => {
                let mut checklist = StarterDocumentChecklist::default();
                for value in values.into_iter().filter_map(|value| {
                    value
                        .as_str()
                        .and_then(starter_document_kind)
                        .map(|kind| kind.to_string())
                }) {
                    checklist.set(&value, true);
                }
                checklist
            }
            serde_json::Value::Object(values) => {
                let mut checklist = StarterDocumentChecklist::default();
                for option in STARTER_DOCUMENT_OPTIONS {
                    if values
                        .get(option.kind)
                        .and_then(serde_json::Value::as_bool)
                        .unwrap_or(false)
                    {
                        checklist.set(option.kind, true);
                    }
                }
                checklist
            }
            _ => StarterDocumentChecklist::default(),
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct StarterSectionCard {
    section: StarterTmsSection,
    label: &'static str,
    detail: &'static str,
    source_feature_id: &'static str,
    customer_route: &'static str,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct StarterPlaceSuggestion {
    #[serde(default)]
    place_id: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    main_text: String,
    #[serde(default)]
    secondary_text: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct StarterPlaceAutocompleteResponse {
    #[serde(default)]
    suggestions: Vec<StarterPlaceSuggestion>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct StarterPlaceDistanceResponse {
    #[serde(default)]
    miles: f64,
    #[serde(default)]
    meters: u64,
    #[serde(default)]
    distance_text: String,
    #[serde(default)]
    duration_text: Option<String>,
    #[serde(default)]
    provider: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct StarterCreatedLoad {
    #[serde(default)]
    id: String,
    #[serde(default)]
    load_number: String,
    #[serde(default)]
    status: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterLoadSummaryResponse {
    #[serde(default)]
    source: String,
    #[serde(default)]
    customer_route: String,
    #[serde(default)]
    empty: bool,
    #[serde(default)]
    loads: Vec<StarterLoadSummaryItem>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterLoadSummaryItem {
    #[serde(default)]
    id: String,
    #[serde(default)]
    load_number: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    draft_status: String,
    #[serde(default)]
    pickup_summary: String,
    #[serde(default)]
    dropoff_summary: String,
    #[serde(default)]
    customer_reference: String,
    #[serde(default)]
    created_at: String,
    #[serde(default)]
    next_action: String,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct UnifiedCurrentLoadRow {
    id: String,
    load_number: String,
    reference: String,
    origin: String,
    destination: String,
    equipment: String,
    status: String,
    mileage: String,
    rate_readiness: String,
    document_readiness: String,
    last_updated: String,
    next_action: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct UnifiedTmsNetworkFieldSpec {
    label: &'static str,
    payload_key: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct UnifiedTmsNetworkSpec {
    kind: UnifiedTmsNetworkKind,
    label: &'static str,
    read_route: &'static str,
    write_route: &'static str,
    fields: Vec<UnifiedTmsNetworkFieldSpec>,
    forbidden_terms: Vec<&'static str>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
struct UnifiedTmsNetworkDraft {
    primary: String,
    location: String,
    contact: String,
    phone_email: String,
    authority: String,
    equipment: String,
    readiness: String,
    notes: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
struct UnifiedTmsNetworkRecord {
    kind: String,
    id: String,
    primary: String,
    location: String,
    contact: String,
    phone_email: String,
    authority: String,
    equipment: String,
    readiness: String,
    notes: String,
    updated_at: String,
}

#[derive(Clone, Copy)]
struct UnifiedTmsNetworkSignals {
    records: RwSignal<Vec<UnifiedTmsNetworkRecord>>,
    state: RwSignal<UnifiedTmsNetworkState>,
    draft: RwSignal<UnifiedTmsNetworkDraft>,
    selected_id: RwSignal<Option<String>>,
    notice: RwSignal<Option<String>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct UnifiedTmsNetworkSelection {
    kind: UnifiedTmsNetworkKind,
    name: String,
    location: String,
    contact: String,
    equipment: String,
    readiness: String,
    notes: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct UnifiedTmsShipperListResponse {
    #[serde(default)]
    shippers: Vec<UnifiedTmsShipperApiRecord>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct UnifiedTmsShipperApiRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    primary_pickup_location: Option<String>,
    #[serde(default)]
    primary_contact: Option<String>,
    #[serde(default)]
    after_hours_contact: Option<String>,
    #[serde(default)]
    pickup_instructions: Option<String>,
    #[serde(default)]
    driver_facing_instructions: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct UnifiedTmsCarrierListResponse {
    #[serde(default)]
    carriers: Vec<UnifiedTmsCarrierApiRecord>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct UnifiedTmsCarrierApiRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    legal_name: Option<String>,
    #[serde(default)]
    status: String,
    #[serde(default)]
    dispatch_contact: Option<String>,
    #[serde(default)]
    after_hours_contact: Option<String>,
    #[serde(default)]
    mc_number: Option<String>,
    #[serde(default)]
    dot_number: Option<String>,
    #[serde(default)]
    authority_state: Option<String>,
    #[serde(default)]
    insurance_state: Option<String>,
    #[serde(default)]
    equipment_offered: Option<String>,
    #[serde(default)]
    equipment_types: Option<String>,
    #[serde(default)]
    preferred_lanes: Option<String>,
    #[serde(default)]
    capacity_notes: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct UnifiedTmsAssetListResponse {
    #[serde(default)]
    assets: Vec<UnifiedTmsAssetApiRecord>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct UnifiedTmsAssetApiRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    unit_number: String,
    #[serde(default)]
    asset_type: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    current_location: Option<String>,
    #[serde(default)]
    assigned_carrier: Option<String>,
    #[serde(default)]
    equipment_class: Option<String>,
    #[serde(default)]
    equipment_type: Option<String>,
    #[serde(default)]
    weight_capacity: Option<String>,
    #[serde(default)]
    available_now: Option<bool>,
    #[serde(default)]
    compliance_hold: Option<bool>,
    #[serde(default)]
    dispatch_hold: Option<bool>,
    #[serde(default)]
    current_load: Option<String>,
    #[serde(default)]
    next_planned_load: Option<String>,
    #[serde(default)]
    ownership_notes: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterTrackingResponse {
    #[serde(default)]
    source: String,
    #[serde(default)]
    customer_route: String,
    #[serde(default)]
    empty: bool,
    #[serde(default)]
    tracking: Vec<StarterTrackingItem>,
    #[serde(default)]
    stable_errors: Vec<String>,
    #[serde(default)]
    audit_evidence: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterTrackingItem {
    #[serde(default)]
    load_id: String,
    #[serde(default)]
    load_number: String,
    #[serde(default)]
    customer_reference: String,
    #[serde(default)]
    lifecycle_label: String,
    #[serde(default)]
    eta: String,
    #[serde(default)]
    check_call_note: String,
    #[serde(default)]
    customer_safe_next_action: String,
    #[serde(default)]
    evidence_state: String,
    #[serde(default)]
    audit_evidence: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterStloadsResponse {
    #[serde(default)]
    source: String,
    #[serde(default)]
    customer_route: String,
    #[serde(default)]
    target_state: String,
    #[serde(default)]
    empty: bool,
    #[serde(default)]
    loads: Vec<StarterStloadsLoadItem>,
    #[serde(default)]
    stable_errors: Vec<String>,
    #[serde(default)]
    audit_evidence: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterStloadsLoadItem {
    #[serde(default)]
    load_id: String,
    #[serde(default)]
    load_number: String,
    #[serde(default)]
    customer_reference: String,
    #[serde(default)]
    pickup_summary: String,
    #[serde(default)]
    dropoff_summary: String,
    #[serde(default)]
    posting_state: String,
    #[serde(default)]
    posting_label: String,
    #[serde(default)]
    next_action: String,
    #[serde(default)]
    bid_number: Option<String>,
    #[serde(default)]
    broker_contact: Option<StarterStloadsBrokerContact>,
    #[serde(default)]
    actions: Vec<String>,
    #[serde(default)]
    stable_errors: Vec<String>,
    #[serde(default)]
    audit_evidence: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterStloadsBrokerContact {
    #[serde(default)]
    name: String,
    #[serde(default)]
    email: String,
    #[serde(default)]
    phone: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterStloadsActionRequest {
    load_id: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterStloadsActionResponse {
    #[serde(default)]
    source: String,
    #[serde(default)]
    customer_route: String,
    #[serde(default)]
    load_id: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    message: String,
    #[serde(default)]
    audit_evidence: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterFollowUpsResponse {
    #[serde(default)]
    source: String,
    #[serde(default)]
    customer_route: String,
    #[serde(default)]
    empty: bool,
    #[serde(default)]
    follow_ups: Vec<StarterFollowUpItem>,
    #[serde(default)]
    supported_types: Vec<StarterFollowUpType>,
    #[serde(default)]
    mutation_allowed: bool,
    #[serde(default)]
    stable_errors: Vec<String>,
    #[serde(default)]
    audit_evidence: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterFollowUpType {
    #[serde(default)]
    key: String,
    #[serde(default)]
    label: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterFollowUpItem {
    #[serde(default)]
    follow_up_id: String,
    #[serde(default)]
    load_id: String,
    #[serde(default)]
    load_number: String,
    #[serde(default)]
    customer_reference: String,
    #[serde(default)]
    follow_up_type: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    evidence_label: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    action_available: bool,
    #[serde(default)]
    allowed_actions: Vec<String>,
    #[serde(default)]
    next_action: String,
    #[serde(default)]
    audit_evidence: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterFollowUpActionResponse {
    #[serde(default)]
    source: String,
    #[serde(default)]
    customer_route: String,
    #[serde(default)]
    replayed: bool,
    #[serde(default)]
    follow_up: StarterFollowUpItem,
    #[serde(default)]
    audit_evidence: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterHomeSummaryResponse {
    #[serde(default)]
    source: String,
    #[serde(default)]
    customer_route: String,
    #[serde(default)]
    empty: bool,
    #[serde(default)]
    draft_count: i64,
    #[serde(default)]
    draft_state: String,
    #[serde(default)]
    created_load_count: usize,
    #[serde(default)]
    recent_loads: Vec<StarterLoadSummaryItem>,
    #[serde(default)]
    open_actions: Vec<StarterHomeActionItem>,
    #[serde(default)]
    account: StarterHomeAccountSummary,
    #[serde(default)]
    billing: StarterHomeReadiness,
    #[serde(default)]
    mileage: StarterHomeReadiness,
    #[serde(default)]
    documents: StarterHomeReadiness,
    #[serde(default)]
    partial_failure: bool,
    #[serde(default)]
    audit_evidence: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterHomeActionItem {
    #[serde(default)]
    key: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    detail: String,
    #[serde(default)]
    state: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterHomeAccountSummary {
    #[serde(default)]
    model: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    state: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterHomeReadiness {
    #[serde(default)]
    state: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    detail: String,
    #[serde(default)]
    available: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterLoadStatusesResponse {
    #[serde(default)]
    source: String,
    #[serde(default)]
    customer_route: String,
    #[serde(default)]
    mutation_allowed: bool,
    #[serde(default)]
    mutation_state: String,
    #[serde(default)]
    empty: bool,
    #[serde(default)]
    statuses: Vec<StarterLoadStatusItem>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterLoadStatusItem {
    #[serde(default)]
    id: String,
    #[serde(default)]
    load_number: String,
    #[serde(default)]
    customer_reference: String,
    #[serde(default)]
    lifecycle_state: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    read_only: bool,
    #[serde(default)]
    mutation_state: String,
    #[serde(default)]
    next_action: String,
    #[serde(default)]
    support_next_step: String,
    #[serde(default)]
    audit_evidence: String,
    #[serde(default)]
    updated_at: String,
    #[serde(default)]
    created_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterSettingsResponse {
    #[serde(default)]
    source: String,
    #[serde(default)]
    customer_route: String,
    #[serde(default)]
    account: StarterAccountSettings,
    #[serde(default)]
    company: StarterCompanySettings,
    #[serde(default)]
    broker_compliance: StarterBrokerComplianceSettings,
    #[serde(default)]
    readiness: StarterBrokerReadiness,
    #[serde(default)]
    notifications: StarterNotificationPreferences,
    #[serde(default)]
    session_controls: StarterSessionControls,
    #[serde(default)]
    billing: StarterBillingSettings,
    #[serde(default)]
    write_enabled: bool,
    #[serde(default)]
    replayed: bool,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterAccountSettings {
    #[serde(default)]
    display_name: String,
    #[serde(default)]
    email: String,
    #[serde(default)]
    phone: Option<String>,
    #[serde(default)]
    password_management_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterCompanySettings {
    #[serde(default)]
    company_display_name: String,
    #[serde(default)]
    primary_contact_name: Option<String>,
    #[serde(default)]
    primary_contact_email: Option<String>,
    #[serde(default)]
    primary_contact_phone: Option<String>,
    #[serde(default)]
    billing_contact_name: Option<String>,
    #[serde(default)]
    billing_contact_email: Option<String>,
    #[serde(default)]
    billing_contact_phone: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
struct StarterBrokerComplianceSettings {
    #[serde(default)]
    legal_business_name: Option<String>,
    #[serde(default)]
    mc_number: Option<String>,
    #[serde(default)]
    dot_number: Option<String>,
    #[serde(default = "starter_default_authority_status")]
    broker_authority_status: String,
    #[serde(default)]
    boc3_filing_confirmed: bool,
    #[serde(default)]
    fmcsa_profile_confirmed: bool,
    #[serde(default)]
    kyc_certification_confirmed: bool,
}

impl Default for StarterBrokerComplianceSettings {
    fn default() -> Self {
        Self {
            legal_business_name: None,
            mc_number: None,
            dot_number: None,
            broker_authority_status: starter_default_authority_status(),
            boc3_filing_confirmed: false,
            fmcsa_profile_confirmed: false,
            kyc_certification_confirmed: false,
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterBrokerReadiness {
    #[serde(default)]
    can_create_load: bool,
    #[serde(default)]
    state: String,
    #[serde(default)]
    blockers: Vec<String>,
    #[serde(default)]
    required_fields: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
struct StarterNotificationPreferences {
    #[serde(default = "starter_default_true")]
    load_created_email: bool,
    #[serde(default = "starter_default_true")]
    status_update_email: bool,
    #[serde(default = "starter_default_true")]
    support_updates_email: bool,
}

impl Default for StarterNotificationPreferences {
    fn default() -> Self {
        Self {
            load_created_email: true,
            status_update_email: true,
            support_updates_email: true,
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterSessionControls {
    #[serde(default)]
    sign_out_available: bool,
    #[serde(default)]
    password_change_available: bool,
    #[serde(default)]
    password_change_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterBillingSettings {
    #[serde(default)]
    billing_contact_placeholder: bool,
    #[serde(default)]
    stripe_customer_visible: bool,
    #[serde(default)]
    plan_identifier_visible: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterRatesResponse {
    #[serde(default)]
    source: String,
    #[serde(default)]
    customer_route: String,
    #[serde(default)]
    configuration: StarterBrokerRateConfiguration,
    #[serde(default)]
    write_enabled: bool,
    #[serde(default)]
    replayed: bool,
    #[serde(default)]
    updated_at: Option<String>,
    #[serde(default)]
    audit_evidence: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct NewLoadRateLookupResponse {
    #[serde(default)]
    records: Vec<NewLoadRateOption>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct NewLoadRateOption {
    #[serde(default)]
    id: String,
    #[serde(default)]
    customer_name: String,
    #[serde(default)]
    carrier_name: Option<String>,
    #[serde(default)]
    origin: String,
    #[serde(default)]
    destination: String,
    #[serde(default)]
    equipment: Option<String>,
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    service_level: Option<String>,
    #[serde(default)]
    commodity: Option<String>,
    #[serde(default)]
    hazmat_allowed: Option<bool>,
    #[serde(default)]
    rate_type: Option<String>,
    #[serde(default)]
    sell_amount: Option<String>,
    #[serde(default)]
    cost_amount: Option<String>,
    #[serde(default)]
    margin_amount: Option<String>,
    #[serde(default)]
    margin_percent: Option<String>,
    #[serde(default)]
    currency: Option<String>,
    #[serde(default)]
    effective_date: Option<String>,
    #[serde(default)]
    expiration_date: Option<String>,
    #[serde(default)]
    effective_status: Option<String>,
    #[serde(default)]
    approval_state: Option<String>,
    #[serde(default)]
    version: Option<i32>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    accessorial_indicator: Option<String>,
    #[serde(default)]
    fuel_indicator: Option<String>,
    #[serde(default)]
    conflict_warning: Option<String>,
    #[serde(default)]
    replacement_warning: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
struct StarterBrokerRateConfiguration {
    #[serde(default = "starter_default_pricing_mode")]
    pricing_mode: String,
    #[serde(default = "starter_default_currency")]
    currency: String,
    #[serde(default = "starter_default_linehaul_rate_cents_per_mile")]
    linehaul_rate_cents_per_mile: i64,
    #[serde(default = "starter_default_minimum_charge_cents")]
    minimum_charge_cents: i64,
    #[serde(default = "starter_default_fuel_surcharge_basis_points")]
    fuel_surcharge_basis_points: i32,
    #[serde(default = "starter_default_accessorial_policy")]
    accessorial_policy: String,
    #[serde(default = "starter_default_quote_expiration_days")]
    quote_expiration_days: i16,
    #[serde(default = "starter_default_true")]
    rate_confirmation_required: bool,
    #[serde(default)]
    customer_quote_terms: Option<String>,
}

impl Default for StarterBrokerRateConfiguration {
    fn default() -> Self {
        Self {
            pricing_mode: starter_default_pricing_mode(),
            currency: starter_default_currency(),
            linehaul_rate_cents_per_mile: starter_default_linehaul_rate_cents_per_mile(),
            minimum_charge_cents: starter_default_minimum_charge_cents(),
            fuel_surcharge_basis_points: starter_default_fuel_surcharge_basis_points(),
            accessorial_policy: starter_default_accessorial_policy(),
            quote_expiration_days: starter_default_quote_expiration_days(),
            rate_confirmation_required: true,
            customer_quote_terms: Some(
                "Rates are estimates until the broker confirms the load.".to_string(),
            ),
        }
    }
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterRatesUpdatePayload {
    configuration: StarterBrokerRateConfiguration,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterTeamResponse {
    #[serde(default)]
    source: String,
    #[serde(default)]
    customer_route: String,
    #[serde(default)]
    model: String,
    #[serde(default)]
    seat_limit: u8,
    #[serde(default)]
    active_user_count: u8,
    #[serde(default)]
    invite_enabled: bool,
    #[serde(default)]
    invite_state: String,
    #[serde(default)]
    user: StarterTeamUser,
    #[serde(default)]
    pending_invites: Vec<StarterTeamInvite>,
    #[serde(default)]
    disabled_users: Vec<StarterTeamDisabledUser>,
    #[serde(default)]
    audit_evidence: String,
    #[serde(default)]
    support_next_step: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterTeamUser {
    #[serde(default)]
    display_name: String,
    #[serde(default)]
    email: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    role_label: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterTeamInvite {
    #[serde(default)]
    email: String,
    #[serde(default)]
    status: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterTeamDisabledUser {
    #[serde(default)]
    display_name: String,
    #[serde(default)]
    email: String,
    #[serde(default)]
    status: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterSupportResponse {
    #[serde(default)]
    source: String,
    #[serde(default)]
    customer_route: String,
    #[serde(default)]
    contact: StarterSupportContact,
    #[serde(default)]
    categories: Vec<StarterSupportCategory>,
    #[serde(default)]
    load_reference: StarterSupportLoadReference,
    #[serde(default)]
    storage_state: String,
    #[serde(default)]
    message_create_enabled: bool,
    #[serde(default)]
    validation_state: String,
    #[serde(default)]
    rate_limit_state: String,
    #[serde(default)]
    next_step: String,
    #[serde(default)]
    audit_evidence: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterSupportContact {
    #[serde(default)]
    label: String,
    #[serde(default)]
    email: String,
    #[serde(default)]
    contact_method: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterSupportCategory {
    #[serde(default)]
    key: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    load_reference_recommended: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterSupportLoadReference {
    #[serde(default)]
    label: String,
    #[serde(default)]
    hint: String,
    #[serde(default)]
    required: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterPlanUsageResponse {
    #[serde(default)]
    source: String,
    #[serde(default)]
    customer_route: String,
    #[serde(default)]
    plan: Option<String>,
    #[serde(default)]
    entitlement_state: String,
    #[serde(default)]
    active_tier: String,
    #[serde(default)]
    plan_label: String,
    #[serde(default)]
    admin_build_access: bool,
    #[serde(default)]
    billing_available: bool,
    #[serde(default)]
    upgrade_required: bool,
    #[serde(default)]
    upgrade_route: String,
    #[serde(default)]
    trial: StarterPlanTrial,
    #[serde(default)]
    tiers: Vec<StarterPlanTier>,
    #[serde(default)]
    limits: Vec<StarterPlanLimit>,
    #[serde(default)]
    policies: Vec<StarterPlanPolicy>,
    #[serde(default)]
    audit_evidence: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterPlanTrial {
    #[serde(default)]
    status: String,
    #[serde(default)]
    days: i64,
    #[serde(default)]
    days_remaining: i64,
    #[serde(default)]
    started_at: Option<String>,
    #[serde(default)]
    ends_at: Option<String>,
    #[serde(default)]
    upgrade_required: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterPlanTier {
    #[serde(default)]
    code: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    state: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    enabled: bool,
    #[serde(default)]
    checkout_enabled: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterBillingSessionRequest {
    return_path: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct StarterBillingSessionResponse {
    #[serde(default)]
    url: String,
    #[serde(default)]
    state: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterPlanLimit {
    #[serde(default)]
    key: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    limit: i64,
    #[serde(default)]
    used: i64,
    #[serde(default)]
    remaining: i64,
    #[serde(default)]
    state: String,
    #[serde(default)]
    enabled: bool,
    #[serde(default)]
    server_enforced: bool,
    #[serde(default)]
    reset: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterPlanPolicy {
    #[serde(default)]
    key: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    value: String,
    #[serde(default)]
    state: String,
    #[serde(default)]
    server_enforced: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterDocumentRetentionResponse {
    #[serde(default)]
    source: String,
    #[serde(default)]
    customer_route: String,
    #[serde(default)]
    mode: String,
    #[serde(default)]
    retention: StarterDocumentRetentionPolicy,
    #[serde(default)]
    uploads: StarterDocumentUploadPolicy,
    #[serde(default)]
    cleanup: StarterDocumentCleanupPolicy,
    #[serde(default)]
    stable_errors: Vec<String>,
    #[serde(default)]
    audit_evidence: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterDocumentRetentionPolicy {
    #[serde(default)]
    retention_days: i64,
    #[serde(default)]
    retention_window: String,
    #[serde(default)]
    retention_metadata_state: String,
    #[serde(default)]
    checklist_state: String,
    #[serde(default)]
    scope: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterDocumentUploadPolicy {
    #[serde(default)]
    uploads_enabled: bool,
    #[serde(default)]
    upload_state: String,
    #[serde(default)]
    file_records_created: bool,
    #[serde(default)]
    document_upload_required: bool,
    #[serde(default)]
    malware_scan_state: String,
    #[serde(default)]
    storage_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterDocumentCleanupPolicy {
    #[serde(default)]
    delete_enabled: bool,
    #[serde(default)]
    restore_enabled: bool,
    #[serde(default)]
    cleanup_job_enabled: bool,
    #[serde(default)]
    cleanup_state: String,
    #[serde(default)]
    legal_hold_state: String,
    #[serde(default)]
    cross_company_scope: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterDocumentsResponse {
    #[serde(default)]
    source: String,
    #[serde(default)]
    customer_route: String,
    #[serde(default)]
    empty: bool,
    #[serde(default)]
    documents: Vec<StarterDocumentItem>,
    #[serde(default)]
    upload_intents: Vec<StarterDocumentIntent>,
    #[serde(default)]
    scan_states: Vec<StarterDocumentScanState>,
    #[serde(default)]
    retention_days: i64,
    #[serde(default)]
    packet_export_enabled: bool,
    #[serde(default)]
    audit_evidence: String,
    #[serde(default)]
    stable_errors: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterDocumentItem {
    #[serde(default)]
    safe_document_ref: String,
    #[serde(default)]
    load_id: String,
    #[serde(default)]
    load_number: String,
    #[serde(default)]
    intent: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    file_name: String,
    #[serde(default)]
    content_type: String,
    #[serde(default)]
    file_size_bytes: i64,
    #[serde(default)]
    scan_state: String,
    #[serde(default)]
    scan_label: String,
    #[serde(default)]
    packet_state: String,
    #[serde(default)]
    retention_state: String,
    #[serde(default)]
    retention_expires_at: String,
    #[serde(default)]
    created_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterDocumentIntent {
    #[serde(default)]
    intent: String,
    #[serde(default)]
    label: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterDocumentScanState {
    #[serde(default)]
    state: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    customer_next_action: String,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterDocumentUploadPayload {
    load_id: String,
    intent: String,
    file_name: String,
    content_type: String,
    file_size_bytes: i64,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterDocumentUploadResponse {
    #[serde(default)]
    source: String,
    #[serde(default)]
    customer_route: String,
    #[serde(default)]
    replayed: bool,
    #[serde(default)]
    document: StarterDocumentItem,
    #[serde(default)]
    packet_export_enabled: bool,
    #[serde(default)]
    audit_evidence: String,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterSettingsUpdatePayload {
    account: StarterSettingsAccountUpdate,
    company: StarterCompanySettings,
    broker_compliance: StarterBrokerComplianceSettings,
    notifications: StarterNotificationPreferences,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterSettingsAccountUpdate {
    display_name: String,
    phone: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
struct StarterLoadCreatePayload {
    load_number: String,
    status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    customer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    customer_contact: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    origin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    destination: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pickup_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    delivery_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    references: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    equipment_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    weight_lbs: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    special_requirements: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    required_documents: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    document_upload_required: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    source_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    source_label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    source_already_created: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    selected_rate_snapshot: Option<StarterSelectedRateSnapshot>,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
struct NewLoadRateDraftHandoffPayload {
    #[serde(skip_serializing_if = "Option::is_none")]
    customer_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    carrier_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    origin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    destination: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    equipment: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    service_level: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sell_amount: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cost_amount: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    effective_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expiration_date: Option<String>,
    approval_state: String,
    effective_status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterSelectedRatePricingSnapshot {
    #[serde(skip_serializing_if = "Option::is_none")]
    sell_amount: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cost_amount: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    margin_amount: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    margin_percent: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterSelectedRateEffectiveWindow {
    #[serde(skip_serializing_if = "Option::is_none")]
    effective_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expiration_date: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterSelectedRateSnapshot {
    immutable_rate_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    version: Option<i32>,
    pricing_snapshot: StarterSelectedRatePricingSnapshot,
    effective_window: StarterSelectedRateEffectiveWindow,
    #[serde(skip_serializing_if = "Option::is_none")]
    accessorial_reference: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fuel_reference: Option<String>,
    selected_actor: String,
    selected_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rate_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    carrier_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    effective_status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    approval_state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    conflict_warning: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    replacement_warning: Option<String>,
    origin: String,
    destination: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
struct StarterObservabilityEventPayload {
    event_name: String,
    operation: String,
    severity: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    failure_category: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    correlation_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    metadata: Option<Value>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct StarterPlaceSelection {
    #[serde(default)]
    place_id: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    label: String,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum StarterMileageEstimateState {
    Pending,
    ReadyForEstimate,
    Estimating,
    Ready,
    Unavailable,
}

impl Default for StarterMileageEstimateState {
    fn default() -> Self {
        Self::Pending
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
struct StarterMileageDraft {
    state: StarterMileageEstimateState,
    label: String,
    detail: String,
    ready_for_estimate: bool,
    uses_fake_mileage: bool,
    estimated_miles: Option<String>,
    distance_text: Option<String>,
    duration_text: Option<String>,
}

impl Default for StarterMileageDraft {
    fn default() -> Self {
        Self {
            state: StarterMileageEstimateState::Pending,
            label: "Mileage pending".to_string(),
            detail: "Choose pickup and drop-off to prepare mileage.".to_string(),
            ready_for_estimate: false,
            uses_fake_mileage: false,
            estimated_miles: None,
            distance_text: None,
            duration_text: None,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
struct StarterTmsDraft {
    customer_name: String,
    customer_contact: String,
    load_reference: String,
    carrier_name: String,
    pickup_location: String,
    pickup_date: String,
    dropoff_location: String,
    delivery_date: String,
    mode: String,
    equipment: String,
    service_level: String,
    commodity: String,
    hazmat: bool,
    weight: String,
    required_docs: StarterDocumentChecklist,
    pickup_selection: Option<StarterPlaceSelection>,
    dropoff_selection: Option<StarterPlaceSelection>,
    mileage: StarterMileageDraft,
    selected_rate_snapshot: Option<StarterSelectedRateSnapshot>,
}

impl Default for StarterTmsDraft {
    fn default() -> Self {
        Self {
            customer_name: String::new(),
            customer_contact: String::new(),
            load_reference: String::new(),
            carrier_name: String::new(),
            pickup_location: String::new(),
            pickup_date: String::new(),
            dropoff_location: String::new(),
            delivery_date: String::new(),
            mode: String::new(),
            equipment: String::new(),
            service_level: String::new(),
            commodity: String::new(),
            hazmat: false,
            weight: String::new(),
            required_docs: StarterDocumentChecklist::default(),
            pickup_selection: None,
            dropoff_selection: None,
            mileage: StarterMileageDraft::default(),
            selected_rate_snapshot: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterDraftNoticeKind {
    Info,
    Success,
    Error,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct StarterDraftNotice {
    kind: StarterDraftNoticeKind,
    message: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterValidationSeverity {
    Blocker,
    Warning,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct StarterValidationIssue {
    section: StarterTmsSection,
    field_id: Option<&'static str>,
    field_label: &'static str,
    message: &'static str,
    severity: StarterValidationSeverity,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct StarterReviewFieldRow {
    field_id: &'static str,
    label: &'static str,
    value: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct StarterMileageStatus {
    label: &'static str,
    detail: &'static str,
    ready_for_estimate: bool,
    uses_fake_mileage: bool,
}

fn starter_tms_feature_library_source() -> &'static Feature {
    FEATURES
        .iter()
        .find(|feature| feature.id == STARTER_BUILD_LOAD_FEATURE_ID)
        .expect("starter TMS Build load must be backed by the Loads registry entry")
}

fn starter_rates_feature_library_source() -> &'static Feature {
    FEATURES
        .iter()
        .find(|feature| feature.id == STARTER_RATES_FEATURE_ID)
        .expect("starter TMS Rates must be backed by the Rates registry entry")
}

fn starter_tms_nav_items() -> Vec<StarterTmsNavItem> {
    let source = starter_tms_feature_library_source();

    vec![
        StarterTmsNavItem {
            section: StarterTmsSection::BuildLoad,
            label: "Customer",
            summary: "Customer and reference",
            source_feature_id: source.id,
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterTmsNavItem {
            section: StarterTmsSection::Route,
            label: "Route",
            summary: "Pickup and delivery",
            source_feature_id: source.id,
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterTmsNavItem {
            section: StarterTmsSection::Freight,
            label: "Freight",
            summary: "Equipment and cargo",
            source_feature_id: source.id,
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterTmsNavItem {
            section: StarterTmsSection::Docs,
            label: "Documents",
            summary: "Required paperwork",
            source_feature_id: source.id,
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterTmsNavItem {
            section: StarterTmsSection::Rate,
            label: "Rate",
            summary: "Broker pricing",
            source_feature_id: starter_rates_feature_library_source().id,
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterTmsNavItem {
            section: StarterTmsSection::Review,
            label: "Review & Create",
            summary: "Check the draft",
            source_feature_id: source.id,
            customer_route: TMS_CUSTOMER_ROUTE,
        },
    ]
}

fn starter_nav_button_class(active: bool) -> &'static str {
    if active {
        "starter-nav-button starter-nav-button-active"
    } else {
        "starter-nav-button"
    }
}

fn starter_tms_shell_area_nav_items() -> Vec<StarterShellAreaNavItem> {
    vec![
        StarterShellAreaNavItem {
            area: StarterTmsWorkspaceArea::Home,
            label: "Start here",
            summary: "Current work",
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterShellAreaNavItem {
            area: StarterTmsWorkspaceArea::Build,
            label: "Build load",
            summary: "New load",
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterShellAreaNavItem {
            area: StarterTmsWorkspaceArea::Loads,
            label: "Loads",
            summary: "Created loads",
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterShellAreaNavItem {
            area: StarterTmsWorkspaceArea::Push,
            label: "Push",
            summary: "STLoads",
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterShellAreaNavItem {
            area: StarterTmsWorkspaceArea::Tracking,
            label: "Track",
            summary: "Status",
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterShellAreaNavItem {
            area: StarterTmsWorkspaceArea::Retention,
            label: "Documents",
            summary: "Packet",
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterShellAreaNavItem {
            area: StarterTmsWorkspaceArea::FollowUps,
            label: "Follow-ups",
            summary: "Open items",
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterShellAreaNavItem {
            area: StarterTmsWorkspaceArea::Rates,
            label: "Rates",
            summary: "Broker setup",
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterShellAreaNavItem {
            area: StarterTmsWorkspaceArea::Settings,
            label: "Settings",
            summary: "Account",
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterShellAreaNavItem {
            area: StarterTmsWorkspaceArea::Plan,
            label: "Plan",
            summary: "Usage",
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterShellAreaNavItem {
            area: StarterTmsWorkspaceArea::Support,
            label: "Support",
            summary: "Help",
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterShellAreaNavItem {
            area: StarterTmsWorkspaceArea::HowTo,
            label: "How to use",
            summary: "Guide",
            customer_route: TMS_CUSTOMER_ROUTE,
        },
    ]
}

fn unified_tms_shell_modules() -> Vec<UnifiedTmsShellModule> {
    vec![
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Dashboard,
            group: "Command",
            label: "Dashboard",
            summary: "Operating summary",
            readiness: "Open review panel with company-scoped operating summary.",
            gating_keys: &["dashboard"],
            open_for_review: true,
            routes: &["/operations/dashboard"],
            child_actions: &["Summary", "Load console", "Activity"],
            area: Some(StarterTmsWorkspaceArea::Home),
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Operations,
            group: "Command",
            label: "Command Center",
            summary: "Operations control",
            readiness: "Customer-safe operations readiness without internal controls.",
            gating_keys: &["operations"],
            open_for_review: true,
            routes: &["/operations"],
            child_actions: &["Workload", "Exceptions", "Shift closeout"],
            area: None,
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Search,
            group: "Command",
            label: "Search",
            summary: "Find work",
            readiness: "Search workspace readiness with customer-safe result handling.",
            gating_keys: &["search"],
            open_for_review: true,
            routes: &["/search"],
            child_actions: &["Loads", "Customers", "Carriers", "Documents"],
            area: None,
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::SearchQuality,
            group: "Command",
            label: "Search Quality",
            summary: "Quality checks",
            readiness: "Search quality review with customer-safe feedback and coverage details.",
            gating_keys: &["search_quality"],
            open_for_review: true,
            routes: &["/search-quality"],
            child_actions: &["Feedback", "Coverage", "Recovery queue"],
            area: None,
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::NewLoad,
            group: "Loads",
            label: "New Load",
            summary: "Create load",
            readiness: "Guided load creation wizard using the production Loads workflow.",
            gating_keys: &["load_creation"],
            open_for_review: true,
            routes: &["/loads/new"],
            child_actions: &[
                "Customer",
                "Route",
                "Freight",
                "Documents",
                "Rate",
                "Review & Create",
            ],
            area: Some(StarterTmsWorkspaceArea::Build),
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Loads,
            group: "Loads",
            label: "Loads",
            summary: "Current loads",
            readiness: "Created-load workspace with customer-safe lifecycle and actions.",
            gating_keys: &["loads", "load_detail"],
            open_for_review: true,
            routes: &["/loads", "/loads/:load_id"],
            child_actions: &[
                "Current Loads",
                "Load Detail",
                "Generate Packet",
                "Track Status",
            ],
            area: Some(StarterTmsWorkspaceArea::Loads),
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Tasks,
            group: "Loads",
            label: "Tasks",
            summary: "Follow-ups",
            readiness: "Tasks Lite follow-up panel for open items and safe completion actions.",
            gating_keys: &["tasks", "task_detail"],
            open_for_review: true,
            routes: &["/tasks", "/tasks/:task_id"],
            child_actions: &["Open Items", "Task Detail", "Mark Done"],
            area: Some(StarterTmsWorkspaceArea::FollowUps),
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::LoadBoards,
            group: "Loads",
            label: "Load Boards",
            summary: "STLoads",
            readiness: "STLoads handoff panel with broker review and fail-closed target checks.",
            gating_keys: &["load_boards", "load_board_detail"],
            open_for_review: true,
            routes: &["/load-boards", "/load-boards/:post_id"],
            child_actions: &[
                "Load Board Detail",
                "Push to STLoads",
                "Queue",
                "Withdraw",
                "Close",
            ],
            area: Some(StarterTmsWorkspaceArea::Push),
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Tracking,
            group: "Loads",
            label: "Tracking",
            summary: "Status",
            readiness: "Tracking panel with safe ETA, check-call, and next-action labels.",
            gating_keys: &["tracking"],
            open_for_review: true,
            routes: &["/tracking"],
            child_actions: &["ETA", "Check Call", "Refresh Status"],
            area: Some(StarterTmsWorkspaceArea::Tracking),
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::LtlOrders,
            group: "Freight",
            label: "LTL Orders",
            summary: "LTL intake",
            readiness: "LTL order workspace readiness for intake, rating, and detail review.",
            gating_keys: &["ltl_orders", "ltl_order_detail", "ltl_order_intake"],
            open_for_review: true,
            routes: &["/ltl-orders", "/ltl-orders/:order_id", "/ltl-orders/new"],
            child_actions: &["Order List", "LTL Intake", "LTL Detail", "Rating"],
            area: None,
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Edi,
            group: "Freight",
            label: "EDI / Tenders",
            summary: "Tender intake",
            readiness: "Tender review panel with customer-safe connection details.",
            gating_keys: &["edi"],
            open_for_review: true,
            routes: &["/edi"],
            child_actions: &["Tenders", "Acknowledgments", "Partner Mapping"],
            area: None,
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Customers,
            group: "Network",
            label: "Customers",
            summary: "Customer master",
            readiness: "Customer workspace readiness with contacts and preferences.",
            gating_keys: &["customers", "customer_detail"],
            open_for_review: true,
            routes: &["/customers", "/customers/:customer_id"],
            child_actions: &["Customer List", "Customer Detail", "Contacts"],
            area: None,
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Shippers,
            group: "Network",
            label: "Shippers",
            summary: "Facilities",
            readiness: "Shipper and facility workspace readiness.",
            gating_keys: &["shippers"],
            open_for_review: true,
            routes: &["/shippers"],
            child_actions: &["Shipper List", "Pickup Rules", "Appointments"],
            area: None,
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Assets,
            group: "Network",
            label: "Assets",
            summary: "Equipment",
            readiness: "Asset workspace readiness for maintenance and assignments.",
            gating_keys: &[
                "assets",
                "asset_maintenance",
                "asset_shop_appointments",
                "asset_assignments",
            ],
            open_for_review: true,
            routes: &[
                "/assets",
                "/assets/:asset_id/maintenance",
                "/assets/:asset_id/shop-appointments",
                "/assets/:asset_id/assignments",
            ],
            child_actions: &[
                "Asset List",
                "Maintenance",
                "Shop Appointments",
                "Assignments",
            ],
            area: None,
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Carriers,
            group: "Network",
            label: "Carriers",
            summary: "Carrier network",
            readiness: "Carrier workspace readiness for verification and performance.",
            gating_keys: &["carriers", "carrier_performance", "carrier_detail"],
            open_for_review: true,
            routes: &[
                "/carriers",
                "/carriers/:carrier_id/performance",
                "/carriers/:carrier_id",
            ],
            child_actions: &[
                "Carrier List",
                "Performance",
                "Carrier Detail",
                "Compliance",
            ],
            area: None,
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Locations,
            group: "Network",
            label: "Locations",
            summary: "Places",
            readiness: "Location workspace readiness for facilities, yards, and geocoding.",
            gating_keys: &["locations", "location_detail"],
            open_for_review: true,
            routes: &["/locations", "/locations/:location_id"],
            child_actions: &["Location List", "Location Detail", "Facility Rules"],
            area: None,
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Rates,
            group: "Finance",
            label: "Rates",
            summary: "Broker rates",
            readiness: "Broker rate configuration is available for read and write review.",
            gating_keys: &["rates"],
            open_for_review: true,
            routes: &["/rates"],
            child_actions: &["Linehaul", "Fuel", "Accessorials", "Save Rates"],
            area: Some(StarterTmsWorkspaceArea::Rates),
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Documents,
            group: "Freight",
            label: "Documents",
            summary: "Packet and files",
            readiness: "Documents panel with packet export and upload readiness.",
            gating_keys: &["documents", "document_detail"],
            open_for_review: true,
            routes: &["/documents", "/documents/:document_id"],
            child_actions: &[
                "Document List",
                "Document Detail",
                "Upload",
                "Export Packet",
            ],
            area: Some(StarterTmsWorkspaceArea::Retention),
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::DocumentTemplates,
            group: "Freight",
            label: "Document Templates",
            summary: "Template library",
            readiness: "Template workspace readiness for generated document governance.",
            gating_keys: &["document_templates"],
            open_for_review: true,
            routes: &["/document-templates"],
            child_actions: &["Templates", "Preview", "Release"],
            area: None,
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Reporting,
            group: "Finance",
            label: "Reporting",
            summary: "Reports",
            readiness: "Reporting workspace readiness for saved views and controlled exports.",
            gating_keys: &["reporting"],
            open_for_review: true,
            routes: &["/reporting"],
            child_actions: &["Reports", "Saved Views", "Exports"],
            area: None,
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Accounting,
            group: "Finance",
            label: "Accounting",
            summary: "Invoices",
            readiness: "Accounting readiness with billing holds and invoice review.",
            gating_keys: &["accounting", "invoice_detail"],
            open_for_review: true,
            routes: &["/accounting", "/accounting/invoices/:invoice_id"],
            child_actions: &["Billing Holds", "Invoices", "Invoice Detail"],
            area: None,
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Factoring,
            group: "Finance",
            label: "Factoring",
            summary: "Funding",
            readiness: "Factoring workspace readiness for carrier/payment setup.",
            gating_keys: &["factoring"],
            open_for_review: true,
            routes: &["/factoring"],
            child_actions: &["Funding Status", "Exceptions", "Funding Setup"],
            area: None,
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::CarrierPayments,
            group: "Finance",
            label: "Carrier Payments",
            summary: "Payables",
            readiness: "Carrier payment review without private remittance exposure.",
            gating_keys: &["carrier_payments"],
            open_for_review: true,
            routes: &["/carrier-payments"],
            child_actions: &["Payment Holds", "Approvals", "Releases"],
            area: None,
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Ifta,
            group: "Finance",
            label: "IFTA",
            summary: "Tax",
            readiness: "IFTA workspace readiness for jurisdiction and fuel review.",
            gating_keys: &["ifta"],
            open_for_review: true,
            routes: &["/ifta"],
            child_actions: &["Jurisdictions", "Recalculate", "Close Period"],
            area: None,
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Fuel,
            group: "Finance",
            label: "Fuel",
            summary: "Fuel data",
            readiness: "Fuel workspace readiness without credential exposure.",
            gating_keys: &["fuel"],
            open_for_review: true,
            routes: &["/fuel"],
            child_actions: &["Imports", "Reconciliation", "Exceptions"],
            area: None,
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Settings,
            group: "Account",
            label: "Settings",
            summary: "Account setup",
            readiness: "Account, company, broker validation, and notification settings.",
            gating_keys: &["settings"],
            open_for_review: true,
            routes: &["/settings"],
            child_actions: &[
                "Account",
                "Broker Validation",
                "Notifications",
                "Save Settings",
            ],
            area: Some(StarterTmsWorkspaceArea::Settings),
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Integrations,
            group: "Account",
            label: "Integrations",
            summary: "Connections",
            readiness: "Integration health readiness with customer-safe connection status.",
            gating_keys: &["integrations"],
            open_for_review: true,
            routes: &["/integrations"],
            child_actions: &["Health", "Connection Status", "Support"],
            area: None,
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Compliance,
            group: "Account",
            label: "Compliance",
            summary: "Evidence",
            readiness: "Compliance readiness with customer-safe evidence status.",
            gating_keys: &["compliance"],
            open_for_review: true,
            routes: &["/compliance"],
            child_actions: &["Broker KYC", "MC Authority", "BOC-3", "FMCSA"],
            area: None,
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Audit,
            group: "Account",
            label: "Audit",
            summary: "History",
            readiness: "Customer-safe audit history and activity review.",
            gating_keys: &["audit"],
            open_for_review: true,
            routes: &["/audit"],
            child_actions: &["Activity", "Exports", "Retention"],
            area: None,
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Help,
            group: "Support",
            label: "Help",
            summary: "Support",
            readiness: "Support panel routes production questions to Saber TMS support.",
            gating_keys: &["help"],
            open_for_review: true,
            routes: &["/help"],
            child_actions: &["Guide", "Contact Support", "Blocked State Help"],
            area: Some(StarterTmsWorkspaceArea::Support),
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::Messages,
            group: "Support",
            label: "Messages",
            summary: "Inbox",
            readiness: "Messages workspace readiness with customer-safe conversation labels.",
            gating_keys: &["messages", "message_detail"],
            open_for_review: true,
            routes: &["/messages", "/messages/:message_id"],
            child_actions: &["Inbox", "Message Detail", "Follow Up"],
            area: None,
        },
        UnifiedTmsShellModule {
            id: UnifiedTmsModuleId::ContactLog,
            group: "Support",
            label: "Contact Log",
            summary: "Contacts",
            readiness: "Contact log readiness for customer-safe communication history.",
            gating_keys: &["contact_log", "contact_detail"],
            open_for_review: true,
            routes: &["/contact-log", "/contact-log/:contact_id"],
            child_actions: &["Contact List", "Contact Detail", "Notes"],
            area: None,
        },
    ]
}

fn unified_tms_module_button_class(active: bool) -> &'static str {
    if active {
        "unified-tms-module-button unified-tms-module-button-active"
    } else {
        "unified-tms-module-button"
    }
}

fn unified_tms_module_browser_destination(id: UnifiedTmsModuleId) -> Option<&'static str> {
    match id {
        UnifiedTmsModuleId::Dashboard => Some("/operations/dashboard"),
        UnifiedTmsModuleId::Operations => Some("/operations"),
        UnifiedTmsModuleId::Search => Some("/search"),
        UnifiedTmsModuleId::SearchQuality => Some("/search-quality"),
        UnifiedTmsModuleId::NewLoad => Some("/loads/new"),
        UnifiedTmsModuleId::Loads => Some("/loads"),
        UnifiedTmsModuleId::Tasks => Some("/tasks"),
        UnifiedTmsModuleId::LoadBoards => Some("/load-boards"),
        UnifiedTmsModuleId::Tracking => Some("/tracking"),
        UnifiedTmsModuleId::LtlOrders => Some("/ltl-orders"),
        UnifiedTmsModuleId::Edi => Some("/edi"),
        UnifiedTmsModuleId::Customers => Some("/customers"),
        UnifiedTmsModuleId::Locations => Some("/locations"),
        UnifiedTmsModuleId::Documents => Some("/documents"),
        UnifiedTmsModuleId::DocumentTemplates => Some("/document-templates"),
        UnifiedTmsModuleId::Reporting => Some("/reporting"),
        UnifiedTmsModuleId::Accounting => Some("/accounting"),
        UnifiedTmsModuleId::Factoring => Some("/factoring"),
        UnifiedTmsModuleId::CarrierPayments => Some("/carrier-payments"),
        UnifiedTmsModuleId::Ifta => Some("/ifta"),
        UnifiedTmsModuleId::Fuel => Some("/fuel"),
        UnifiedTmsModuleId::Integrations => Some("/integrations"),
        UnifiedTmsModuleId::Compliance => Some("/compliance"),
        UnifiedTmsModuleId::Audit => Some("/audit"),
        UnifiedTmsModuleId::Messages => Some("/messages"),
        UnifiedTmsModuleId::ContactLog => Some("/contact-log"),
        _ => None,
    }
}

fn unified_tms_module_has_in_shell_panel(id: UnifiedTmsModuleId) -> bool {
    matches!(
        id,
        UnifiedTmsModuleId::Shippers
            | UnifiedTmsModuleId::Carriers
            | UnifiedTmsModuleId::Assets
            | UnifiedTmsModuleId::Rates
            | UnifiedTmsModuleId::Settings
            | UnifiedTmsModuleId::Help
    )
}

fn unified_tms_module_for_id(id: UnifiedTmsModuleId) -> UnifiedTmsShellModule {
    unified_tms_shell_modules()
        .into_iter()
        .find(|module| module.id == id)
        .expect("unified TMS module id must exist")
}

fn unified_tms_route_inventory() -> Vec<&'static str> {
    unified_tms_shell_modules()
        .into_iter()
        .flat_map(|module| module.routes.iter().copied())
        .collect()
}

fn unified_tms_route_sample(route: &str) -> String {
    route
        .split('/')
        .map(|segment| {
            if segment.starts_with(':') {
                "sample-id"
            } else {
                segment
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn unified_tms_source_feature_for_module(module: &UnifiedTmsShellModule) -> &'static Feature {
    let route = module
        .routes
        .first()
        .copied()
        .expect("unified module route required");
    let sample = unified_tms_route_sample(route);
    crate::features::feature_for_browser_path(&sample)
        .unwrap_or_else(|| panic!("registered feature required for route {route}"))
}

fn unified_tms_customer_boundary_copy() -> &'static str {
    "Authenticated Saber session, company-scoped data, permission-safe direct route protection, and redacted customer errors."
}

fn unified_tms_customer_forbidden_terms() -> &'static [&'static str] {
    &[
        "feature library",
        "provider",
        "raw payload",
        "raw stloads",
        "webhook",
        "sql",
        "stack trace",
        "stripe",
        "checkout",
        "price id",
        "secret",
        "margin",
        "cost",
        "ibm",
        "docker",
        "deploy",
        "commit",
        "git push",
        "admin",
    ]
}

fn unified_tms_open_module_contracts() -> Vec<UnifiedTmsOpenModuleContract> {
    unified_tms_shell_modules()
        .into_iter()
        .map(|module| {
            let feature = unified_tms_source_feature_for_module(&module);
            UnifiedTmsOpenModuleContract {
                module_id: module.id,
                label: module.label,
                summary: module.summary,
                readiness_state: module.readiness,
                customer_boundary: unified_tms_customer_boundary_copy(),
                customer_destination: TMS_CUSTOMER_ROUTE,
                routes: module.routes.to_vec(),
                actions: module.child_actions.to_vec(),
                source_feature_id: feature.id,
                read_api_route: feature.read_api_route,
                open_for_review: module.open_for_review,
            }
        })
        .collect()
}

fn unified_tms_future_gating_keys() -> Vec<&'static str> {
    vec![
        "dashboard",
        "operations",
        "search",
        "search_quality",
        "loads",
        "load_creation",
        "load_detail",
        "tasks",
        "task_detail",
        "load_boards",
        "load_board_detail",
        "tracking",
        "ltl_orders",
        "ltl_order_detail",
        "ltl_order_intake",
        "edi",
        "customers",
        "customer_detail",
        "shippers",
        "assets",
        "asset_maintenance",
        "asset_shop_appointments",
        "asset_assignments",
        "carriers",
        "carrier_performance",
        "carrier_detail",
        "locations",
        "location_detail",
        "rates",
        "documents",
        "document_detail",
        "document_templates",
        "reporting",
        "accounting",
        "invoice_detail",
        "factoring",
        "carrier_payments",
        "ifta",
        "fuel",
        "settings",
        "integrations",
        "compliance",
        "audit",
        "help",
        "messages",
        "message_detail",
        "contact_log",
        "contact_detail",
    ]
}

fn unified_tms_network_module_specs() -> Vec<UnifiedTmsNetworkSpec> {
    let forbidden_terms = vec![
        "provider",
        "accounting",
        "banking",
        "tax_id",
        "raw",
        "Feature Library",
        "margin",
        "cost",
    ];

    vec![
        UnifiedTmsNetworkSpec {
            kind: UnifiedTmsNetworkKind::Shippers,
            label: "Shippers",
            read_route: UNIFIED_TMS_SHIPPERS_ROUTE,
            write_route: UNIFIED_TMS_SHIPPERS_WRITE_ROUTE,
            fields: vec![
                UnifiedTmsNetworkFieldSpec {
                    label: "Shipper name",
                    payload_key: "name",
                },
                UnifiedTmsNetworkFieldSpec {
                    label: "Facility/location",
                    payload_key: "primary_pickup_location",
                },
                UnifiedTmsNetworkFieldSpec {
                    label: "Contact",
                    payload_key: "primary_contact",
                },
                UnifiedTmsNetworkFieldSpec {
                    label: "Phone/email",
                    payload_key: "after_hours_contact",
                },
                UnifiedTmsNetworkFieldSpec {
                    label: "Pickup instructions",
                    payload_key: "pickup_instructions",
                },
                UnifiedTmsNetworkFieldSpec {
                    label: "Delivery instructions",
                    payload_key: "driver_facing_instructions",
                },
                UnifiedTmsNetworkFieldSpec {
                    label: "Account-safe Notes",
                    payload_key: "driver_facing_instructions",
                },
            ],
            forbidden_terms: forbidden_terms.clone(),
        },
        UnifiedTmsNetworkSpec {
            kind: UnifiedTmsNetworkKind::Carriers,
            label: "Carriers",
            read_route: UNIFIED_TMS_CARRIERS_ROUTE,
            write_route: UNIFIED_TMS_CARRIERS_WRITE_ROUTE,
            fields: vec![
                UnifiedTmsNetworkFieldSpec {
                    label: "Carrier name",
                    payload_key: "legal_name",
                },
                UnifiedTmsNetworkFieldSpec {
                    label: "Contact",
                    payload_key: "dispatch_contact",
                },
                UnifiedTmsNetworkFieldSpec {
                    label: "Phone/email",
                    payload_key: "after_hours_contact",
                },
                UnifiedTmsNetworkFieldSpec {
                    label: "MC/DOT",
                    payload_key: "mc_number",
                },
                UnifiedTmsNetworkFieldSpec {
                    label: "Authority readiness",
                    payload_key: "status",
                },
                UnifiedTmsNetworkFieldSpec {
                    label: "Insurance readiness",
                    payload_key: "status_reason",
                },
                UnifiedTmsNetworkFieldSpec {
                    label: "Preferred lanes",
                    payload_key: "preferred_regions",
                },
                UnifiedTmsNetworkFieldSpec {
                    label: "Assignment Notes",
                    payload_key: "capacity_notes",
                },
            ],
            forbidden_terms: forbidden_terms.clone(),
        },
        UnifiedTmsNetworkSpec {
            kind: UnifiedTmsNetworkKind::Assets,
            label: "Assets",
            read_route: UNIFIED_TMS_ASSETS_ROUTE,
            write_route: UNIFIED_TMS_ASSETS_WRITE_ROUTE,
            fields: vec![
                UnifiedTmsNetworkFieldSpec {
                    label: "Asset identifier",
                    payload_key: "unit_number",
                },
                UnifiedTmsNetworkFieldSpec {
                    label: "Asset type",
                    payload_key: "asset_type",
                },
                UnifiedTmsNetworkFieldSpec {
                    label: "Availability state",
                    payload_key: "status",
                },
                UnifiedTmsNetworkFieldSpec {
                    label: "Equipment category",
                    payload_key: "equipment_class",
                },
                UnifiedTmsNetworkFieldSpec {
                    label: "Capacity notes",
                    payload_key: "weight_capacity_lbs",
                },
                UnifiedTmsNetworkFieldSpec {
                    label: "Compliance readiness",
                    payload_key: "compliance_hold",
                },
                UnifiedTmsNetworkFieldSpec {
                    label: "Load assignment Notes",
                    payload_key: "next_planned_load",
                },
            ],
            forbidden_terms,
        },
    ]
}

fn unified_tms_network_spec(kind: UnifiedTmsNetworkKind) -> UnifiedTmsNetworkSpec {
    unified_tms_network_module_specs()
        .into_iter()
        .find(|spec| spec.kind == kind)
        .expect("unified network kind must have a spec")
}

fn unified_tms_network_state_label(state: UnifiedTmsNetworkState) -> &'static str {
    match state {
        UnifiedTmsNetworkState::Loading => "Checking",
        UnifiedTmsNetworkState::Ready => "Ready",
        UnifiedTmsNetworkState::Saving => "Saving",
        UnifiedTmsNetworkState::Failed => "Try again",
    }
}

fn unified_tms_network_optional(value: &str) -> Option<String> {
    trimmed_or_none(Some(value))
}

fn unified_tms_network_authority_parts(authority: &str) -> (Option<String>, Option<String>) {
    let mut mc = None;
    let mut dot = None;
    for token in authority
        .split(|ch: char| ch == '/' || ch == ',' || ch == ';')
        .map(str::trim)
        .filter(|token| !token.is_empty())
    {
        let lower = token.to_ascii_lowercase();
        if lower.starts_with("mc") {
            mc = Some(token.to_string());
        } else if lower.starts_with("dot") {
            dot = Some(token.to_string());
        }
    }
    (mc, dot)
}

fn unified_tms_network_payload(
    kind: UnifiedTmsNetworkKind,
    draft: &UnifiedTmsNetworkDraft,
) -> Value {
    let mut payload = Map::new();
    match kind {
        UnifiedTmsNetworkKind::Shippers => {
            payload.insert(
                "name".to_string(),
                json!(unified_tms_network_optional(&draft.primary)),
            );
            payload.insert(
                "primary_pickup_location".to_string(),
                json!(unified_tms_network_optional(&draft.location)),
            );
            payload.insert(
                "pickup_location".to_string(),
                json!(unified_tms_network_optional(&draft.location)),
            );
            payload.insert(
                "primary_contact".to_string(),
                json!(unified_tms_network_optional(&draft.contact)),
            );
            payload.insert(
                "after_hours_contact".to_string(),
                json!(unified_tms_network_optional(&draft.phone_email)),
            );
            payload.insert(
                "pickup_instructions".to_string(),
                json!(unified_tms_network_optional(&draft.notes)),
            );
            payload.insert(
                "driver_facing_instructions".to_string(),
                json!(unified_tms_network_optional(&draft.notes)),
            );
        }
        UnifiedTmsNetworkKind::Carriers => {
            let (mc_number, dot_number) = unified_tms_network_authority_parts(&draft.authority);
            payload.insert(
                "legal_name".to_string(),
                json!(unified_tms_network_optional(&draft.primary)),
            );
            payload.insert("status".to_string(), json!(Some("active")));
            payload.insert(
                "dispatch_contact".to_string(),
                json!(unified_tms_network_optional(&draft.contact)),
            );
            payload.insert(
                "after_hours_contact".to_string(),
                json!(unified_tms_network_optional(&draft.phone_email)),
            );
            payload.insert("mc_number".to_string(), json!(mc_number));
            payload.insert("dot_number".to_string(), json!(dot_number));
            payload.insert(
                "equipment_offered".to_string(),
                json!(unified_tms_network_optional(&draft.equipment)),
            );
            payload.insert(
                "preferred_regions".to_string(),
                json!(unified_tms_network_optional(&draft.location)),
            );
            payload.insert(
                "capacity_notes".to_string(),
                json!(unified_tms_network_optional(&draft.notes)),
            );
            payload.insert(
                "notes".to_string(),
                json!(unified_tms_network_optional(&draft.notes)),
            );
        }
        UnifiedTmsNetworkKind::Assets => {
            payload.insert(
                "unit_number".to_string(),
                json!(unified_tms_network_optional(&draft.primary)),
            );
            payload.insert(
                "asset_type".to_string(),
                json!(unified_tms_network_optional(&draft.equipment)),
            );
            payload.insert(
                "equipment_class".to_string(),
                json!(unified_tms_network_optional(&draft.equipment)),
            );
            payload.insert(
                "status".to_string(),
                json!(unified_tms_network_optional(&draft.readiness)
                    .or_else(|| Some("available".to_string()))),
            );
            payload.insert(
                "current_location".to_string(),
                json!(unified_tms_network_optional(&draft.location)),
            );
            payload.insert(
                "assigned_carrier".to_string(),
                json!(unified_tms_network_optional(&draft.contact)),
            );
            payload.insert(
                "owner".to_string(),
                json!(unified_tms_network_optional(&draft.phone_email)),
            );
            payload.insert(
                "next_planned_load".to_string(),
                json!(unified_tms_network_optional(&draft.notes)),
            );
            payload.insert(
                "ownership_notes".to_string(),
                json!(unified_tms_network_optional(&draft.notes)),
            );
        }
    }
    Value::Object(payload)
}

fn unified_tms_network_clean(value: Option<&str>, fallback: &str) -> String {
    trimmed_or_none(value).unwrap_or_else(|| fallback.to_string())
}

fn unified_tms_shipper_record(record: UnifiedTmsShipperApiRecord) -> UnifiedTmsNetworkRecord {
    UnifiedTmsNetworkRecord {
        kind: "shipper".to_string(),
        id: unified_tms_network_clean(Some(&record.id), "shipper"),
        primary: unified_tms_network_clean(Some(&record.name), "Unnamed shipper"),
        location: unified_tms_network_clean(
            record.primary_pickup_location.as_deref(),
            "Location not set",
        ),
        contact: unified_tms_network_clean(record.primary_contact.as_deref(), "Contact not set"),
        phone_email: unified_tms_network_clean(
            record.after_hours_contact.as_deref(),
            "Phone/email not set",
        ),
        authority: unified_tms_network_clean(Some(&record.status), "Open"),
        equipment: "Shipper facility".to_string(),
        readiness: unified_tms_network_clean(Some(&record.status), "Open"),
        notes: unified_tms_network_clean(
            record
                .pickup_instructions
                .as_deref()
                .or(record.driver_facing_instructions.as_deref())
                .or(record.notes.as_deref()),
            "No safe notes yet",
        ),
        updated_at: unified_tms_network_clean(
            record.updated_at.as_deref(),
            "Update time unavailable",
        ),
    }
}

fn unified_tms_carrier_record(record: UnifiedTmsCarrierApiRecord) -> UnifiedTmsNetworkRecord {
    let name = record
        .legal_name
        .as_deref()
        .and_then(|value| trimmed_or_none(Some(value)))
        .unwrap_or_else(|| unified_tms_network_clean(Some(&record.name), "Unnamed carrier"));
    let authority = [record.mc_number.as_deref(), record.dot_number.as_deref()]
        .into_iter()
        .flatten()
        .filter_map(|value| trimmed_or_none(Some(value)))
        .collect::<Vec<_>>()
        .join(" / ");
    let readiness = format!(
        "{} / {}",
        unified_tms_network_clean(record.authority_state.as_deref(), "Authority open"),
        unified_tms_network_clean(record.insurance_state.as_deref(), "Insurance open")
    );
    UnifiedTmsNetworkRecord {
        kind: "carrier".to_string(),
        id: record.id.to_string(),
        primary: name,
        location: unified_tms_network_clean(record.preferred_lanes.as_deref(), "Lane not set"),
        contact: unified_tms_network_clean(
            record.dispatch_contact.as_deref(),
            "Dispatch contact not set",
        ),
        phone_email: unified_tms_network_clean(
            record.after_hours_contact.as_deref(),
            "Phone/email not set",
        ),
        authority: if authority.is_empty() {
            "MC/DOT not set".to_string()
        } else {
            authority
        },
        equipment: unified_tms_network_clean(
            record
                .equipment_offered
                .as_deref()
                .or(record.equipment_types.as_deref()),
            "Equipment not set",
        ),
        readiness,
        notes: unified_tms_network_clean(
            record.capacity_notes.as_deref().or(record.notes.as_deref()),
            "No safe notes yet",
        ),
        updated_at: "Update time unavailable".to_string(),
    }
}

fn unified_tms_asset_record(record: UnifiedTmsAssetApiRecord) -> UnifiedTmsNetworkRecord {
    let readiness = if record.available_now.unwrap_or(false) {
        "Available".to_string()
    } else {
        unified_tms_network_clean(record.status.as_deref(), "Availability open")
    };
    UnifiedTmsNetworkRecord {
        kind: "asset".to_string(),
        id: unified_tms_network_clean(Some(&record.id), "asset"),
        primary: unified_tms_network_clean(Some(&record.unit_number), "Unnamed asset"),
        location: unified_tms_network_clean(record.current_location.as_deref(), "Location not set"),
        contact: unified_tms_network_clean(
            record.assigned_carrier.as_deref(),
            "Carrier not assigned",
        ),
        phone_email: "Assignment owner not set".to_string(),
        authority: if record.compliance_hold.unwrap_or(false)
            || record.dispatch_hold.unwrap_or(false)
        {
            "Hold active".to_string()
        } else {
            "Compliance ready".to_string()
        },
        equipment: unified_tms_network_clean(
            record
                .equipment_class
                .as_deref()
                .or(record.equipment_type.as_deref())
                .or(record.asset_type.as_deref()),
            "Equipment not set",
        ),
        readiness,
        notes: unified_tms_network_clean(
            record
                .next_planned_load
                .as_deref()
                .or(record.current_load.as_deref())
                .or(record.ownership_notes.as_deref()),
            "No assignment notes yet",
        ),
        updated_at: unified_tms_network_clean(
            record.updated_at.as_deref(),
            "Update time unavailable",
        ),
    }
}

fn unified_tms_network_record_to_draft(record: &UnifiedTmsNetworkRecord) -> UnifiedTmsNetworkDraft {
    UnifiedTmsNetworkDraft {
        primary: record.primary.clone(),
        location: record.location.clone(),
        contact: record.contact.clone(),
        phone_email: record.phone_email.clone(),
        authority: record.authority.clone(),
        equipment: record.equipment.clone(),
        readiness: record.readiness.clone(),
        notes: record.notes.clone(),
    }
}

fn unified_tms_network_selection_from_record(
    kind: UnifiedTmsNetworkKind,
    record: &UnifiedTmsNetworkRecord,
) -> UnifiedTmsNetworkSelection {
    UnifiedTmsNetworkSelection {
        kind,
        name: record.primary.clone(),
        location: record.location.clone(),
        contact: record.contact.clone(),
        equipment: record.equipment.clone(),
        readiness: record.readiness.clone(),
        notes: record.notes.clone(),
    }
}

fn apply_unified_tms_network_selection_to_draft(
    draft: &mut StarterTmsDraft,
    selection: &UnifiedTmsNetworkSelection,
) {
    match selection.kind {
        UnifiedTmsNetworkKind::Shippers => {
            if draft.customer_name.trim().is_empty() {
                draft.customer_name = selection.name.clone();
            }
            if draft.pickup_location.trim().is_empty() {
                draft.pickup_location = selection.location.clone();
                starter_update_mileage_state(draft);
            }
            if draft.customer_contact.trim().is_empty() {
                draft.customer_contact = selection.contact.clone();
            }
        }
        UnifiedTmsNetworkKind::Carriers | UnifiedTmsNetworkKind::Assets => {
            if selection.kind == UnifiedTmsNetworkKind::Carriers
                && draft.carrier_name.trim().is_empty()
                && !selection.name.trim().is_empty()
            {
                draft.carrier_name = selection.name.clone();
            }
            if draft.equipment.trim().is_empty() && !selection.equipment.trim().is_empty() {
                draft.equipment = selection.equipment.clone();
            }
        }
    }
}

fn unified_tms_network_load_context(selections: &[UnifiedTmsNetworkSelection]) -> String {
    selections
        .iter()
        .map(|selection| {
            format!(
                "{}: {} ({})",
                selection.kind.label(),
                selection.name,
                unified_tms_network_clean(Some(&selection.readiness), "Open")
            )
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

fn unified_tms_network_idempotency_key(
    kind: UnifiedTmsNetworkKind,
    selected_id: Option<&str>,
    draft: &UnifiedTmsNetworkDraft,
) -> String {
    let mode = if selected_id.is_some() {
        "update"
    } else {
        "create"
    };
    let id = selected_id.unwrap_or("new");
    format!(
        "tms-network:{}:{}:{}:{}",
        starter_observability_safe_code(kind.label()),
        mode,
        starter_observability_safe_code(id),
        starter_observability_safe_code(&draft.primary)
    )
}

fn starter_shell_area_button_class(active: bool) -> &'static str {
    if active {
        "starter-shell-tab starter-shell-tab-active"
    } else {
        "starter-shell-tab"
    }
}

fn starter_build_load_cta_target() -> (StarterTmsWorkspaceArea, StarterTmsSection) {
    (StarterTmsWorkspaceArea::Build, StarterTmsSection::BuildLoad)
}

fn starter_tms_shell_area_url(
    area: StarterTmsWorkspaceArea,
    section: Option<StarterTmsSection>,
) -> String {
    let mut url = format!("{TMS_CUSTOMER_ROUTE}?area={}", area.id());
    if area == StarterTmsWorkspaceArea::Build {
        if let Some(section) = section {
            url.push_str("&section=");
            url.push_str(section.id());
        }
    }
    url
}

fn starter_tms_shell_query_value<'a>(query: &'a str, key: &str) -> Option<&'a str> {
    query.trim_start_matches('?').split('&').find_map(|pair| {
        let (name, value) = pair.split_once('=')?;
        if name == key && !value.is_empty() {
            Some(value)
        } else {
            None
        }
    })
}

fn starter_tms_shell_area_from_query(query: &str) -> Option<StarterTmsWorkspaceArea> {
    starter_tms_shell_query_value(query, "area").and_then(StarterTmsWorkspaceArea::from_id)
}

fn starter_tms_shell_section_from_query(query: &str) -> Option<StarterTmsSection> {
    starter_tms_shell_query_value(query, "section").and_then(StarterTmsSection::from_id)
}

fn starter_go_to_build_load(
    active_area: RwSignal<StarterTmsWorkspaceArea>,
    active_section: RwSignal<StarterTmsSection>,
    navigate: impl Fn(&str, NavigateOptions),
) {
    let (area, section) = starter_build_load_cta_target();
    active_area.set(area);
    active_section.set(section);
    navigate(
        &starter_tms_shell_area_url(area, Some(section)),
        Default::default(),
    );
}

fn starter_go_to_plan(
    active_area: RwSignal<StarterTmsWorkspaceArea>,
    navigate: impl Fn(&str, NavigateOptions),
) {
    active_area.set(StarterTmsWorkspaceArea::Plan);
    navigate(
        &starter_tms_shell_area_url(StarterTmsWorkspaceArea::Plan, None),
        Default::default(),
    );
}

fn starter_action_destination_allowed(destination: &str) -> bool {
    matches!(
        destination,
        "panel:start_here"
            | "panel:build_load"
            | "panel:loads"
            | "panel:push"
            | "panel:track"
            | "panel:documents"
            | "panel:follow_ups"
            | "panel:rates"
            | "panel:settings"
            | "panel:plan"
            | "panel:support"
            | "panel:how_to_use"
            | "build-section:build_load"
            | "build-section:route"
            | "build-section:freight"
            | "build-section:docs"
            | "build-section:documents"
            | "build-section:rate"
            | "build-section:review"
            | "build-section:review-create"
            | "api:load-create"
            | "api:settings-save"
            | "api:rates-save"
            | "api:stloads-push"
            | "api:stloads-queue"
            | "api:stloads-requeue"
            | "api:stloads-withdraw"
            | "api:stloads-close"
            | "api:mileage-estimate"
            | "api:tracking-refresh"
            | "api:documents-refresh"
            | "api:document-upload"
            | "api:follow-up-complete"
            | "api:follow-up-dismiss"
            | "api:plan-refresh"
            | "browser:packet-export"
            | "browser:local-draft-save"
            | "browser:local-draft-clear"
            | "browser:logout"
            | "support:email"
            | "billing:checkout"
            | "in-shell:confirmation"
    )
}

fn starter_tms_action_audit_items() -> Vec<StarterActionAuditItem> {
    vec![
        StarterActionAuditItem {
            id: "tab-start-here",
            label: "Start here",
            surface: "shell tabs",
            allowed_destination: "panel:start_here",
            disabled_next_action: "Navigation tabs remain available when signed in.",
            post_action_destination: "Start here panel",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "tab-build-load",
            label: "Build load",
            surface: "shell tabs",
            allowed_destination: "panel:build_load",
            disabled_next_action: "Navigation tabs remain available when signed in.",
            post_action_destination: "Build load panel",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "tab-loads",
            label: "Loads",
            surface: "shell tabs",
            allowed_destination: "panel:loads",
            disabled_next_action: "Navigation tabs remain available when signed in.",
            post_action_destination: "Loads panel",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "tab-push",
            label: "Push",
            surface: "shell tabs",
            allowed_destination: "panel:push",
            disabled_next_action: "Navigation tabs remain available when signed in.",
            post_action_destination: "Push panel",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "tab-track",
            label: "Track",
            surface: "shell tabs",
            allowed_destination: "panel:track",
            disabled_next_action: "Navigation tabs remain available when signed in.",
            post_action_destination: "Track panel",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "tab-documents",
            label: "Documents",
            surface: "shell tabs",
            allowed_destination: "panel:documents",
            disabled_next_action: "Navigation tabs remain available when signed in.",
            post_action_destination: "Documents panel",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "tab-follow-ups",
            label: "Follow-ups",
            surface: "shell tabs",
            allowed_destination: "panel:follow_ups",
            disabled_next_action: "Navigation tabs remain available when signed in.",
            post_action_destination: "Follow-ups panel",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "tab-rates",
            label: "Rates",
            surface: "shell tabs",
            allowed_destination: "panel:rates",
            disabled_next_action: "Navigation tabs remain available when signed in.",
            post_action_destination: "Rates panel",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "tab-settings",
            label: "Settings",
            surface: "shell tabs",
            allowed_destination: "panel:settings",
            disabled_next_action: "Navigation tabs remain available when signed in.",
            post_action_destination: "Settings panel",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "tab-plan",
            label: "Plan",
            surface: "shell tabs",
            allowed_destination: "panel:plan",
            disabled_next_action: "Navigation tabs remain available when signed in.",
            post_action_destination: "Plan panel",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "tab-support",
            label: "Support",
            surface: "shell tabs",
            allowed_destination: "panel:support",
            disabled_next_action: "Navigation tabs remain available when signed in.",
            post_action_destination: "Support panel",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "tab-how-to-use",
            label: "How to use",
            surface: "shell tabs",
            allowed_destination: "panel:how_to_use",
            disabled_next_action: "Navigation tabs remain available when signed in.",
            post_action_destination: "How to use panel",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "rail-build-load",
            label: "Build load",
            surface: "build rail",
            allowed_destination: "build-section:build_load",
            disabled_next_action: "Build rail buttons remain available when signed in.",
            post_action_destination: "Build load step",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "home-build-load",
            label: "Build load",
            surface: "start here",
            allowed_destination: "panel:build_load",
            disabled_next_action: "Complete settings if the build button is blocked.",
            post_action_destination: "Build load panel",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "home-manage-plan",
            label: "Manage plan",
            surface: "start here",
            allowed_destination: "panel:plan",
            disabled_next_action: "Contact support if plan status is unavailable.",
            post_action_destination: "Plan panel",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "workspace-create-load",
            label: "Create a load",
            surface: "load workspace",
            allowed_destination: "panel:build_load",
            disabled_next_action:
                "Create a Saber Launch load before workspace actions are available.",
            post_action_destination: "Build load panel",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "workspace-open-rates",
            label: "Open Rates",
            surface: "load workspace",
            allowed_destination: "panel:rates",
            disabled_next_action: "Create a load or save rates before reviewing the workspace.",
            post_action_destination: "Rates panel",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "workspace-open-push",
            label: "Open Push",
            surface: "load workspace",
            allowed_destination: "panel:push",
            disabled_next_action: "Create a load and add broker posting details first.",
            post_action_destination: "Push panel",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "workspace-open-track",
            label: "Open Track",
            surface: "load workspace",
            allowed_destination: "panel:track",
            disabled_next_action: "Create a load before tracking updates are available.",
            post_action_destination: "Track panel",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "workspace-open-documents",
            label: "Open Documents",
            surface: "load workspace",
            allowed_destination: "panel:documents",
            disabled_next_action: "Create a load before attaching documents.",
            post_action_destination: "Documents panel",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "workspace-open-follow-ups",
            label: "Open Follow-ups",
            surface: "load workspace",
            allowed_destination: "panel:follow_ups",
            disabled_next_action: "Create a load before follow-ups can be generated.",
            post_action_destination: "Follow-ups panel",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "workspace-download-packet",
            label: "Download packet",
            surface: "load workspace",
            allowed_destination: "browser:packet-export",
            disabled_next_action:
                "Select required documents or attach a document before exporting.",
            post_action_destination: "Browser packet export",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "workspace-open-support",
            label: "Open Support",
            surface: "load workspace",
            allowed_destination: "panel:support",
            disabled_next_action: "Use support email if the support panel is unavailable.",
            post_action_destination: "Support panel",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "build-create-load",
            label: "Create load",
            surface: "build load",
            allowed_destination: "api:load-create",
            disabled_next_action: "Complete settings, estimate mileage, and fix required fields.",
            post_action_destination: "Starter load workspace",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "build-save-draft",
            label: "Save draft",
            surface: "build load",
            allowed_destination: "browser:local-draft-save",
            disabled_next_action: "Edit the draft or create a new load when save is disabled.",
            post_action_destination: "Build load panel saved state",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "build-clear",
            label: "Clear",
            surface: "build load",
            allowed_destination: "browser:local-draft-clear",
            disabled_next_action: "No draft data is available to clear.",
            post_action_destination: "Build load panel empty draft",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "route-estimate-mileage",
            label: "Estimate mileage",
            surface: "route step",
            allowed_destination: "api:mileage-estimate",
            disabled_next_action: "Choose pickup and drop-off addresses or manage plan.",
            post_action_destination: "Route step mileage state",
            retry_operation: true,
        },
        StarterActionAuditItem {
            id: "settings-save",
            label: "Save settings",
            surface: "settings",
            allowed_destination: "api:settings-save",
            disabled_next_action: "Fix required account and broker readiness fields.",
            post_action_destination: "Settings panel saved state",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "rates-save",
            label: "Save rates",
            surface: "rates",
            allowed_destination: "api:rates-save",
            disabled_next_action: "Fix rate fields before saving.",
            post_action_destination: "Rates panel saved state",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "push-submit",
            label: "Push to STLoads",
            surface: "push",
            allowed_destination: "api:stloads-push",
            disabled_next_action: "Add broker contact, bid number, rate, and created load.",
            post_action_destination: "Push status",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "push-queue",
            label: "Queue to STLoads",
            surface: "push",
            allowed_destination: "api:stloads-queue",
            disabled_next_action: "Add broker contact, bid number, rate, and created load.",
            post_action_destination: "Push status",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "push-retry",
            label: "Retry",
            surface: "push",
            allowed_destination: "api:stloads-requeue",
            disabled_next_action: "Retry later or contact support if the push remains unavailable.",
            post_action_destination: "Push status",
            retry_operation: true,
        },
        StarterActionAuditItem {
            id: "push-withdraw",
            label: "Withdraw",
            surface: "push",
            allowed_destination: "api:stloads-withdraw",
            disabled_next_action: "Choose a posted load before withdrawing.",
            post_action_destination: "Push status",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "push-close",
            label: "Close",
            surface: "push",
            allowed_destination: "api:stloads-close",
            disabled_next_action: "Choose a posted load before closing.",
            post_action_destination: "Push status",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "track-retry",
            label: "Retry",
            surface: "track",
            allowed_destination: "api:tracking-refresh",
            disabled_next_action: "Retry later or contact support with the load reference.",
            post_action_destination: "Track panel",
            retry_operation: true,
        },
        StarterActionAuditItem {
            id: "documents-upload",
            label: "Upload document",
            surface: "documents",
            allowed_destination: "api:document-upload",
            disabled_next_action: "Create a load and choose a supported document.",
            post_action_destination: "Documents panel",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "documents-download-packet",
            label: "Download packet",
            surface: "documents",
            allowed_destination: "browser:packet-export",
            disabled_next_action: "Select required documents or attach a document first.",
            post_action_destination: "Browser packet export",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "follow-up-mark-done",
            label: "Mark done",
            surface: "follow-ups",
            allowed_destination: "api:follow-up-complete",
            disabled_next_action: "Choose an open follow-up first.",
            post_action_destination: "Follow-ups panel",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "follow-up-dismiss",
            label: "Dismiss",
            surface: "follow-ups",
            allowed_destination: "api:follow-up-dismiss",
            disabled_next_action: "Choose an open follow-up first.",
            post_action_destination: "Follow-ups panel",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "plan-manage",
            label: "Manage plan",
            surface: "plan",
            allowed_destination: "billing:checkout",
            disabled_next_action: "Retry later or contact support if billing is unavailable.",
            post_action_destination: "Plan panel refresh",
            retry_operation: true,
        },
        StarterActionAuditItem {
            id: "support-contact",
            label: "Contact support",
            surface: "support",
            allowed_destination: "support:email",
            disabled_next_action: "Add a load reference or category if support needs context.",
            post_action_destination: "Support contact confirmation",
            retry_operation: false,
        },
        StarterActionAuditItem {
            id: "sign-out",
            label: "Sign out",
            surface: "top bar",
            allowed_destination: "browser:logout",
            disabled_next_action: "Sign out is available for authenticated users.",
            post_action_destination: "Login screen",
            retry_operation: false,
        },
    ]
}

fn starter_end_to_end_route_map() -> Vec<StarterEndToEndRouteMapItem> {
    vec![
        StarterEndToEndRouteMapItem {
            key: "readiness_setup",
            label: "Readiness setup",
            customer_route: TMS_CUSTOMER_ROUTE,
            api_route: "GET/PATCH /api/starter-tms/settings",
            mutation: true,
            csrf: true,
            idempotent: true,
            recovery: "settings save retry and support fallback",
        },
        StarterEndToEndRouteMapItem {
            key: "rates_setup",
            label: "Rates setup",
            customer_route: TMS_CUSTOMER_ROUTE,
            api_route: "GET/PATCH /api/starter-tms/rates",
            mutation: true,
            csrf: true,
            idempotent: true,
            recovery: "rates save retry",
        },
        StarterEndToEndRouteMapItem {
            key: "build_load",
            label: "Build load",
            customer_route: TMS_CUSTOMER_ROUTE,
            api_route: "browser:local-draft",
            mutation: false,
            csrf: false,
            idempotent: false,
            recovery: "browser draft recovery before create",
        },
        StarterEndToEndRouteMapItem {
            key: "create_load",
            label: "Create load",
            customer_route: TMS_CUSTOMER_ROUTE,
            api_route: "POST /api/starter-tms/load",
            mutation: true,
            csrf: true,
            idempotent: true,
            recovery: "idempotent create retry",
        },
        StarterEndToEndRouteMapItem {
            key: "push_or_queue",
            label: "Push or queue",
            customer_route: TMS_CUSTOMER_ROUTE,
            api_route: "GET /api/starter-tms/stloads + POST /api/starter-tms/stloads/push|queue|requeue",
            mutation: true,
            csrf: true,
            idempotent: true,
            recovery: "push retry or requeue",
        },
        StarterEndToEndRouteMapItem {
            key: "tracking",
            label: "Track",
            customer_route: TMS_CUSTOMER_ROUTE,
            api_route: "GET /api/starter-tms/tracking",
            mutation: false,
            csrf: false,
            idempotent: false,
            recovery: "tracking refresh retry",
        },
        StarterEndToEndRouteMapItem {
            key: "documents",
            label: "Documents",
            customer_route: TMS_CUSTOMER_ROUTE,
            api_route: "GET/POST /api/starter-tms/documents",
            mutation: true,
            csrf: true,
            idempotent: true,
            recovery: "upload retry and document refresh",
        },
        StarterEndToEndRouteMapItem {
            key: "follow_ups",
            label: "Follow-ups",
            customer_route: TMS_CUSTOMER_ROUTE,
            api_route: "GET /api/starter-tms/follow-ups + POST /api/starter-tms/follow-ups/:follow_up_id/complete|dismiss",
            mutation: true,
            csrf: true,
            idempotent: true,
            recovery: "follow-up action retry",
        },
        StarterEndToEndRouteMapItem {
            key: "packet_export",
            label: "Packet export",
            customer_route: TMS_CUSTOMER_ROUTE,
            api_route: "browser:packet-export",
            mutation: false,
            csrf: false,
            idempotent: false,
            recovery: "reopen Documents and export again",
        },
        StarterEndToEndRouteMapItem {
            key: "close_or_withdraw",
            label: "Close or withdraw",
            customer_route: TMS_CUSTOMER_ROUTE,
            api_route: "POST /api/starter-tms/stloads/close|withdraw",
            mutation: true,
            csrf: true,
            idempotent: true,
            recovery: "safe close or withdraw retry",
        },
        StarterEndToEndRouteMapItem {
            key: "plan",
            label: "Manage plan",
            customer_route: TMS_CUSTOMER_ROUTE,
            api_route: "GET /api/starter-tms/usage + POST /api/starter-tms/billing/checkout|portal",
            mutation: true,
            csrf: true,
            idempotent: true,
            recovery: "checkout retry and plan refresh",
        },
        StarterEndToEndRouteMapItem {
            key: "support",
            label: "Support",
            customer_route: TMS_CUSTOMER_ROUTE,
            api_route: "GET /api/starter-tms/support + mailto:development@sabertechlogistics.com",
            mutation: false,
            csrf: false,
            idempotent: false,
            recovery: "support fallback",
        },
    ]
}

fn starter_end_to_end_observability_events() -> Vec<StarterWorkflowObservabilityEvent> {
    vec![
        StarterWorkflowObservabilityEvent {
            semantic_key: "guide_viewed",
            emitted_event: "guide_viewed",
            operation: "guide",
        },
        StarterWorkflowObservabilityEvent {
            semantic_key: "readiness_completed",
            emitted_event: "readiness_completed",
            operation: "settings",
        },
        StarterWorkflowObservabilityEvent {
            semantic_key: "rate_saved",
            emitted_event: "rate_saved",
            operation: "rates",
        },
        StarterWorkflowObservabilityEvent {
            semantic_key: "mileage_estimated",
            emitted_event: "mileage_estimated",
            operation: "mileage_estimate",
        },
        StarterWorkflowObservabilityEvent {
            semantic_key: "load_created",
            emitted_event: "load_created",
            operation: "create_load",
        },
        StarterWorkflowObservabilityEvent {
            semantic_key: "push_queued",
            emitted_event: "push_queued",
            operation: "stloads",
        },
        StarterWorkflowObservabilityEvent {
            semantic_key: "push_posted",
            emitted_event: "push_posted",
            operation: "stloads",
        },
        StarterWorkflowObservabilityEvent {
            semantic_key: "push_failed",
            emitted_event: "push_failed",
            operation: "stloads",
        },
        StarterWorkflowObservabilityEvent {
            semantic_key: "tracking_viewed",
            emitted_event: "tracking_viewed",
            operation: "tracking",
        },
        StarterWorkflowObservabilityEvent {
            semantic_key: "document_uploaded",
            emitted_event: "document_uploaded",
            operation: "documents",
        },
        StarterWorkflowObservabilityEvent {
            semantic_key: "packet_exported",
            emitted_event: "packet_exported",
            operation: "documents",
        },
        StarterWorkflowObservabilityEvent {
            semantic_key: "follow_up_completed",
            emitted_event: "follow_up_completed",
            operation: "follow_ups",
        },
        StarterWorkflowObservabilityEvent {
            semantic_key: "support_opened",
            emitted_event: "support_opened",
            operation: "support",
        },
        StarterWorkflowObservabilityEvent {
            semantic_key: "checkout_started",
            emitted_event: "checkout_started",
            operation: "billing",
        },
    ]
}

fn starter_how_to_steps() -> Vec<StarterHowToStep> {
    vec![
        StarterHowToStep {
            key: "settings",
            title: "Confirm broker readiness",
            state: "Needs attention",
            summary: "Enter the broker legal name, MC number, authority confirmation, BOC-3, FMCSA profile confirmation, and KYC certification before sending a load.",
            detail: "Saber Launch checks readiness before a load can move forward so a new broker starts from a complete account record.",
            action_label: "Open Settings",
        },
        StarterHowToStep {
            key: "rates",
            title: "Configure rates",
            state: "Ready",
            summary: "Set rate settings, fuel notes, quote defaults, and the broker contact carriers should use for questions.",
            detail: "Rates can be saved and reviewed before load creation so the packet and carrier view stay consistent.",
            action_label: "Open Rates",
        },
        StarterHowToStep {
            key: "build_load",
            title: "Build a load",
            state: "Not started",
            summary: "Add pickup and delivery addresses, customer reference, equipment, commodity, weight, dates, and contact details.",
            detail: "The Build step keeps the draft inside Saber Launch until the required fields are ready.",
            action_label: "Build load",
        },
        StarterHowToStep {
            key: "mileage",
            title: "Estimate mileage",
            state: "Ready",
            summary: "Select pickup and delivery addresses from suggestions, then estimate mileage from the route step.",
            detail: "If mileage unavailable appears, keep the draft and contact support or retry once the route can be checked.",
            action_label: "Estimate mileage",
        },
        StarterHowToStep {
            key: "documents",
            title: "Review required documents",
            state: "Ready",
            summary: "Choose BOL, rate confirmation, POD, lumper receipt, scale ticket, hazmat certification, or other required paperwork.",
            detail: "The document choices carry into the load packet so the subscribed company name appears with the required paperwork list.",
            action_label: "Open Documents",
        },
        StarterHowToStep {
            key: "create_load",
            title: "Create the load",
            state: "Not started",
            summary: "Review the draft, fix blockers, then create the Starter load when the checklist is complete.",
            detail: "A created load becomes available in the Saber Launch load workspace and can be reviewed before any push action.",
            action_label: "Create load",
        },
        StarterHowToStep {
            key: "push",
            title: "Push or queue to STLoads",
            state: "Unavailable",
            summary: "Use Push when the load has a broker contact, bid number, rate details, and required customer-safe load information.",
            detail: "If missing broker contact, missing bid number, or failed push appears, complete the next action shown in the Push panel.",
            action_label: "Open Push",
        },
        StarterHowToStep {
            key: "tracking",
            title: "Track status",
            state: "Ready",
            summary: "Watch posted, booked, in progress, delivered, document packet ready, and closed states from the tracking view.",
            detail: "If stale tracking appears, refresh the panel and contact support if the state still looks out of date.",
            action_label: "Open Tracking",
        },
        StarterHowToStep {
            key: "documents_upload",
            title: "Upload or attach documents",
            state: "Ready",
            summary: "Attach the checked paperwork for the created load and resolve missing document or upload scan issue messages.",
            detail: "The Documents panel keeps upload status and packet readiness in one customer-safe place.",
            action_label: "Upload document",
        },
        StarterHowToStep {
            key: "follow_ups",
            title: "Resolve follow-ups",
            state: "Not started",
            summary: "Use Follow-ups for missing document, check call, push failed, customer update, and carrier follow-up reminders.",
            detail: "Mark items done only after the action is complete; dismiss only when the item no longer applies.",
            action_label: "Open Follow-ups",
        },
        StarterHowToStep {
            key: "packet",
            title: "Download or export the packet",
            state: "Ready",
            summary: "Download the freight packet after route, rate, required documents, and subscribed company details are ready.",
            detail: "The packet should include the selected documents and the subscribed company name for the broker account.",
            action_label: "Download packet",
        },
        StarterHowToStep {
            key: "support",
            title: "Contact support",
            state: "Complete",
            summary: "Email development@sabertechlogistics.com with the load reference and the blocked state you see.",
            detail: "Support can help with trial expired, billing unavailable, settings unavailable, mileage unavailable, push, tracking, and document questions.",
            action_label: "Contact support",
        },
    ]
}

fn starter_how_to_starting_requirements() -> &'static [&'static str] {
    &[
        "broker legal name",
        "MC number",
        "broker authority confirmation",
        "BOC-3",
        "FMCSA profile confirmation",
        "KYC certification",
        "pickup and delivery addresses",
        "customer reference",
        "equipment",
        "commodity",
        "weight",
        "dates",
        "rate settings",
        "broker contact",
    ]
}

fn starter_how_to_lifecycle_example() -> &'static [&'static str] {
    &[
        "draft",
        "posted",
        "booked",
        "in progress",
        "delivered",
        "document packet ready",
        "closed",
    ]
}

fn starter_how_to_blocked_states() -> &'static [(&'static str, &'static str)] {
    &[
        (
            "missing broker contact",
            "Open Settings or Rates and add the broker contact carriers should use.",
        ),
        (
            "missing bid number",
            "Open Push and add the bid number before sending the load.",
        ),
        (
            "failed push",
            "Review Push status, fix the listed blocker, then retry or queue once.",
        ),
        (
            "stale tracking",
            "Refresh Tracking and email support if the status does not update.",
        ),
        (
            "missing document",
            "Open Documents and attach the required paperwork for the selected load.",
        ),
        (
            "upload scan issue",
            "Use Documents to retry the upload or contact support with the load reference.",
        ),
        (
            "trial expired",
            "Open Plan and manage the subscription before creating or pushing more loads.",
        ),
        (
            "billing unavailable",
            "Open Plan again later or email support with the account name.",
        ),
        (
            "mileage unavailable",
            "Confirm both selected addresses, retry the estimate, or contact support.",
        ),
        (
            "settings unavailable",
            "Retry Settings before sending a load; support can verify the account if needed.",
        ),
    ]
}

fn starter_how_to_context_for_step(step_key: &'static str) -> StarterHowToContext {
    match step_key {
        "build_load" => StarterHowToContext {
            step_key: "build_load",
            label: "Build guide",
            detail: "Use the guide for the full first-load checklist before creating the load.",
        },
        "loads" => StarterHowToContext {
            step_key: "create_load",
            label: "Load workspace guide",
            detail: "Review where created loads appear and what to do after creation.",
        },
        "push" => StarterHowToContext {
            step_key: "push",
            label: "Push guide",
            detail: "Check broker contact, bid number, rates, and queue status before sending.",
        },
        "tracking" => StarterHowToContext {
            step_key: "tracking",
            label: "Tracking guide",
            detail: "Use the lifecycle example to understand each customer-safe status.",
        },
        "documents" => StarterHowToContext {
            step_key: "documents_upload",
            label: "Document guide",
            detail: "See what paperwork is needed and how packet readiness works.",
        },
        "follow_ups" => StarterHowToContext {
            step_key: "follow_ups",
            label: "Follow-up guide",
            detail: "Resolve open items without leaving Saber Launch.",
        },
        "rates" => StarterHowToContext {
            step_key: "rates",
            label: "Rate guide",
            detail: "Set rate defaults before creating and sending the load.",
        },
        "settings" => StarterHowToContext {
            step_key: "settings",
            label: "Readiness guide",
            detail: "Confirm broker readiness before the first load can be sent.",
        },
        "plan" => StarterHowToContext {
            step_key: "support",
            label: "Plan guide",
            detail: "Use the support step for trial expired or billing unavailable states.",
        },
        "support" => StarterHowToContext {
            step_key: "support",
            label: "Support guide",
            detail: "Send the load reference and visible blocked state to support.",
        },
        _ => StarterHowToContext {
            step_key: "build_load",
            label: "Saber Launch guide",
            detail: "Open the guide for the next safe Starter step.",
        },
    }
}

fn starter_how_to_step_target(step_key: &str) -> (StarterTmsWorkspaceArea, StarterTmsSection) {
    match step_key {
        "settings" => (
            StarterTmsWorkspaceArea::Settings,
            StarterTmsSection::BuildLoad,
        ),
        "rates" => (StarterTmsWorkspaceArea::Build, StarterTmsSection::Rate),
        "build_load" => (StarterTmsWorkspaceArea::Build, StarterTmsSection::BuildLoad),
        "mileage" => (StarterTmsWorkspaceArea::Build, StarterTmsSection::Route),
        "documents" => (StarterTmsWorkspaceArea::Build, StarterTmsSection::Docs),
        "create_load" => (StarterTmsWorkspaceArea::Build, StarterTmsSection::Review),
        "push" => (StarterTmsWorkspaceArea::Push, StarterTmsSection::Review),
        "tracking" => (StarterTmsWorkspaceArea::Tracking, StarterTmsSection::Review),
        "documents_upload" | "packet" => {
            (StarterTmsWorkspaceArea::Retention, StarterTmsSection::Docs)
        }
        "follow_ups" => (
            StarterTmsWorkspaceArea::FollowUps,
            StarterTmsSection::Review,
        ),
        "support" => (StarterTmsWorkspaceArea::Support, StarterTmsSection::Review),
        _ => (StarterTmsWorkspaceArea::HowTo, StarterTmsSection::BuildLoad),
    }
}

fn starter_how_to_state_class(state: &str) -> &'static str {
    match state {
        "Ready" => "starter-how-to-state starter-how-to-state-ready",
        "Needs attention" => "starter-how-to-state starter-how-to-state-attention",
        "Complete" => "starter-how-to-state starter-how-to-state-complete",
        "Unavailable" => "starter-how-to-state starter-how-to-state-unavailable",
        _ => "starter-how-to-state starter-how-to-state-not-started",
    }
}

fn emit_starter_how_to_viewed(step_key: &str) {
    let safe_step = starter_observability_safe_code(step_key);
    emit_starter_observability_event(starter_observability_payload(
        "guide_viewed",
        "open_how_to",
        None,
        starter_observability_correlation_id("guide_viewed", &safe_step),
        starter_observability_metadata(&[("guide_step", json!(safe_step))]),
    ));
}

fn starter_how_to_context_view(
    step_key: &'static str,
    active_area: RwSignal<StarterTmsWorkspaceArea>,
    how_to_focus: RwSignal<String>,
) -> View {
    let context = starter_how_to_context_for_step(step_key);
    let focus_step = context.step_key;

    view! {
        <aside
            class="starter-how-to-context"
            data-how-to-step=focus_step
            aria-label="Saber Launch guide link"
        >
            <div>
                <span>{context.label}</span>
                <p>{context.detail}</p>
            </div>
            <button
                type="button"
                aria-controls="starter-how-to-guide"
                on:click=move |_| {
                    how_to_focus.set(focus_step.to_string());
                    emit_starter_how_to_viewed(focus_step);
                    active_area.set(StarterTmsWorkspaceArea::HowTo);
                }
            >
                "Open guide"
            </button>
        </aside>
    }
    .into_view()
}

fn starter_nav_aria_label(item: &StarterTmsNavItem) -> String {
    format!("{} step, {}", item.label, item.summary)
}

fn starter_build_load_fields() -> Vec<StarterBuildLoadField> {
    vec![
        StarterBuildLoadField {
            section: StarterTmsSection::BuildLoad,
            id: "customer_name",
            label: "Customer",
            input_type: "text",
            placeholder: "Customer name",
            customer_route: TMS_CUSTOMER_ROUTE,
            autocomplete_kind: StarterAutocompleteKind::None,
            lookup_route: None,
        },
        StarterBuildLoadField {
            section: StarterTmsSection::BuildLoad,
            id: "customer_contact",
            label: "Customer contact",
            input_type: "text",
            placeholder: "Name, phone, or email",
            customer_route: TMS_CUSTOMER_ROUTE,
            autocomplete_kind: StarterAutocompleteKind::None,
            lookup_route: None,
        },
        StarterBuildLoadField {
            section: StarterTmsSection::BuildLoad,
            id: "load_reference",
            label: "Reference",
            input_type: "text",
            placeholder: "PO, BOL, or load reference",
            customer_route: TMS_CUSTOMER_ROUTE,
            autocomplete_kind: StarterAutocompleteKind::None,
            lookup_route: None,
        },
        StarterBuildLoadField {
            section: StarterTmsSection::Route,
            id: "pickup_location",
            label: "Pickup",
            input_type: "text",
            placeholder: "City, state, or facility",
            customer_route: TMS_CUSTOMER_ROUTE,
            autocomplete_kind: StarterAutocompleteKind::Place,
            lookup_route: Some(STARTER_PLACE_AUTOCOMPLETE_ROUTE),
        },
        StarterBuildLoadField {
            section: StarterTmsSection::Route,
            id: "pickup_date",
            label: "Pickup date",
            input_type: "date",
            placeholder: "",
            customer_route: TMS_CUSTOMER_ROUTE,
            autocomplete_kind: StarterAutocompleteKind::None,
            lookup_route: None,
        },
        StarterBuildLoadField {
            section: StarterTmsSection::Route,
            id: "dropoff_location",
            label: "Drop-off",
            input_type: "text",
            placeholder: "City, state, or facility",
            customer_route: TMS_CUSTOMER_ROUTE,
            autocomplete_kind: StarterAutocompleteKind::Place,
            lookup_route: Some(STARTER_PLACE_AUTOCOMPLETE_ROUTE),
        },
        StarterBuildLoadField {
            section: StarterTmsSection::Route,
            id: "delivery_date",
            label: "Delivery date",
            input_type: "date",
            placeholder: "",
            customer_route: TMS_CUSTOMER_ROUTE,
            autocomplete_kind: StarterAutocompleteKind::None,
            lookup_route: None,
        },
        StarterBuildLoadField {
            section: StarterTmsSection::Freight,
            id: "equipment",
            label: "Equipment",
            input_type: "text",
            placeholder: "Van, reefer, flatbed",
            customer_route: TMS_CUSTOMER_ROUTE,
            autocomplete_kind: StarterAutocompleteKind::None,
            lookup_route: None,
        },
        StarterBuildLoadField {
            section: StarterTmsSection::Freight,
            id: "commodity",
            label: "Commodity",
            input_type: "text",
            placeholder: "What is moving",
            customer_route: TMS_CUSTOMER_ROUTE,
            autocomplete_kind: StarterAutocompleteKind::None,
            lookup_route: None,
        },
        StarterBuildLoadField {
            section: StarterTmsSection::Freight,
            id: "weight",
            label: "Weight",
            input_type: "text",
            placeholder: "Total weight",
            customer_route: TMS_CUSTOMER_ROUTE,
            autocomplete_kind: StarterAutocompleteKind::None,
            lookup_route: None,
        },
    ]
}

fn starter_section_heading(section: StarterTmsSection) -> &'static str {
    match section {
        StarterTmsSection::BuildLoad => "Customer",
        StarterTmsSection::Route => "Route",
        StarterTmsSection::Freight => "Freight",
        StarterTmsSection::Docs => "Documents",
        StarterTmsSection::Rate => "Rate",
        StarterTmsSection::Review => "Review & Create",
    }
}

fn starter_section_summary(section: StarterTmsSection) -> &'static str {
    match section {
        StarterTmsSection::BuildLoad => {
            "Identify the customer, contact, and reference for this load."
        }
        StarterTmsSection::Route => "Add pickup and drop-off details with place lookup.",
        StarterTmsSection::Freight => "Capture the equipment and freight basics.",
        StarterTmsSection::Docs => {
            "Select checklist paperwork, packet requirements, and upload expectations."
        }
        StarterTmsSection::Rate => {
            "Review broker rate readiness before packet generation or STLoads handoff."
        }
        StarterTmsSection::Review => "Check required fields before creating the load.",
    }
}

fn starter_section_cards(section: StarterTmsSection) -> Vec<StarterSectionCard> {
    let source = starter_tms_feature_library_source();
    let card = |label, detail| StarterSectionCard {
        section,
        label,
        detail,
        source_feature_id: source.id,
        customer_route: TMS_CUSTOMER_ROUTE,
    };

    match section {
        StarterTmsSection::BuildLoad => vec![
            card("Customer", "Who this shipment belongs to."),
            card("Contact", "Who can answer load questions."),
            card("Reference", "PO, BOL, or load reference."),
            card("Launch draft", "Customer-safe load intake only."),
        ],
        StarterTmsSection::Route => vec![
            card(
                "Pickup autocomplete",
                "Type two characters to find a place.",
            ),
            card(
                "Drop-off autocomplete",
                "Use the same lookup for destination.",
            ),
            card("Mileage readiness", "Prepare selected locations for miles."),
        ],
        StarterTmsSection::Freight => vec![
            card("Equipment", "Capture the trailer need."),
            card("Cargo", "Record commodity and weight."),
        ],
        StarterTmsSection::Docs => vec![
            card("Required docs", "Choose from a controlled checklist."),
            card(
                "Upload documents",
                "Documents can be uploaded after a load exists.",
            ),
            card(
                "Packet ready",
                "Checked and attached docs support the browser-exportable freight packet.",
            ),
        ],
        StarterTmsSection::Rate => vec![
            card("Linehaul", "Use saved broker rate defaults for this draft."),
            card("Fuel", "Fuel surcharge is included in the quote preview."),
            card(
                "Rate confirmation",
                "Carrier-facing rate confirmation values stay customer-safe.",
            ),
        ],
        StarterTmsSection::Review => vec![card(
            "Final check",
            "Confirm basics before creating the load.",
        )],
    }
}

fn starter_place_autocomplete_route(query: &str) -> Option<String> {
    let query = query.trim();
    if query.chars().count() < 2 {
        return None;
    }
    Some(format!(
        "{STARTER_PLACE_AUTOCOMPLETE_ROUTE}?input={}&limit={STARTER_PLACE_AUTOCOMPLETE_LIMIT}",
        urlencoding::encode(query)
    ))
}

fn starter_place_distance_route(draft: &StarterTmsDraft) -> Option<String> {
    let origin = draft.pickup_location.trim();
    let destination = draft.dropoff_location.trim();
    if origin.chars().count() < 2 || destination.chars().count() < 2 {
        return None;
    }

    let mut params = vec![
        format!("origin={}", urlencoding::encode(origin)),
        format!("destination={}", urlencoding::encode(destination)),
    ];

    if let Some(place_id) = draft
        .pickup_selection
        .as_ref()
        .map(|selection| selection.place_id.trim())
        .filter(|place_id| !place_id.is_empty())
    {
        params.push(format!("origin_place_id={}", urlencoding::encode(place_id)));
    }
    if let Some(place_id) = draft
        .dropoff_selection
        .as_ref()
        .map(|selection| selection.place_id.trim())
        .filter(|place_id| !place_id.is_empty())
    {
        params.push(format!(
            "destination_place_id={}",
            urlencoding::encode(place_id)
        ));
    }

    Some(format!(
        "{STARTER_PLACE_DISTANCE_ROUTE}?{}",
        params.join("&")
    ))
}

fn starter_place_suggestion_label(suggestion: &StarterPlaceSuggestion) -> String {
    let main = suggestion.main_text.trim();
    let secondary = suggestion.secondary_text.trim();

    if !main.is_empty() && !secondary.is_empty() {
        format!("{main} - {secondary}")
    } else if !main.is_empty() {
        main.to_string()
    } else {
        suggestion.description.trim().to_string()
    }
}

fn starter_mileage_estimating_draft() -> StarterMileageDraft {
    StarterMileageDraft {
        state: StarterMileageEstimateState::Estimating,
        label: "Estimating mileage".to_string(),
        detail: "Checking the route distance now.".to_string(),
        ready_for_estimate: false,
        uses_fake_mileage: false,
        estimated_miles: None,
        distance_text: None,
        duration_text: None,
    }
}

fn starter_mileage_unavailable_draft() -> StarterMileageDraft {
    StarterMileageDraft {
        state: StarterMileageEstimateState::Unavailable,
        label: "Mileage unavailable".to_string(),
        detail: "Mileage could not be estimated. Check the route and try again.".to_string(),
        ready_for_estimate: true,
        uses_fake_mileage: false,
        estimated_miles: None,
        distance_text: None,
        duration_text: None,
    }
}

fn starter_mileage_success_draft(
    response: &StarterPlaceDistanceResponse,
) -> Option<StarterMileageDraft> {
    if response.miles <= 0.0 || response.meters == 0 {
        return None;
    }

    let estimated_miles = format!("{:.1}", response.miles);
    Some(StarterMileageDraft {
        state: StarterMileageEstimateState::Ready,
        label: "Mileage estimated".to_string(),
        detail: format!("{estimated_miles} miles estimated from the selected route."),
        ready_for_estimate: true,
        uses_fake_mileage: false,
        estimated_miles: Some(estimated_miles),
        distance_text: (!response.distance_text.trim().is_empty())
            .then(|| response.distance_text.trim().to_string()),
        duration_text: response
            .duration_text
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string),
    })
}

fn estimate_starter_mileage(
    draft: RwSignal<StarterTmsDraft>,
    draft_notice: RwSignal<Option<StarterDraftNotice>>,
) {
    let current_draft = draft.get_untracked();
    let correlation_id = starter_observability_correlation_id(
        "mileage_estimate",
        &starter_draft_observability_seed(&current_draft, "mileage_estimate"),
    );
    let attempt_metadata = starter_draft_observability_metadata(&current_draft);
    let Some(route) = starter_place_distance_route(&current_draft) else {
        emit_starter_observability_event(starter_observability_payload(
            "mileage_estimate_failure",
            "mileage_estimate",
            Some("missing_route_values"),
            correlation_id,
            starter_observability_metadata(&[
                ("route_family", json!("places_distance")),
                ("request_ready", json!(false)),
            ]),
        ));
        draft.update(|draft| {
            draft.mileage = starter_mileage_unavailable_draft();
        });
        draft_notice.set(Some(starter_draft_notice_message(
            StarterDraftNoticeKind::Error,
            "Add pickup and drop-off before estimating mileage.",
        )));
        return;
    };

    emit_starter_observability_event(starter_observability_payload(
        "mileage_estimate_attempt",
        "mileage_estimate",
        None,
        correlation_id.clone(),
        attempt_metadata,
    ));
    draft.update(|draft| {
        draft.mileage = starter_mileage_estimating_draft();
    });

    spawn_local(async move {
        let response = Request::get(&route).send().await;
        match response {
            Ok(response) => {
                let status = response.status();
                if response.ok() {
                    let distance = response.json::<StarterPlaceDistanceResponse>().await;
                    match distance
                        .ok()
                        .and_then(|distance| starter_mileage_success_draft(&distance))
                    {
                        Some(mileage) => {
                            draft.update(|draft| {
                                draft.mileage = mileage;
                            });
                            emit_starter_observability_event(starter_observability_payload(
                                "mileage_estimate_success",
                                "mileage_estimate",
                                None,
                                correlation_id.clone(),
                                starter_observability_metadata(&[
                                    ("route_family", json!("places_distance")),
                                    ("status_code", json!(status)),
                                    (
                                        "status_class",
                                        json!(starter_observability_status_class(status)),
                                    ),
                                    ("has_mileage", json!(true)),
                                ]),
                            ));
                            emit_starter_workflow_event(
                                "mileage_estimated",
                                "mileage_estimate",
                                None,
                            );
                        }
                        None => {
                            draft.update(|draft| {
                                draft.mileage = starter_mileage_unavailable_draft();
                            });
                            let metadata = starter_observability_metadata(&[
                                ("route_family", json!("places_distance")),
                                ("status_code", json!(status)),
                                (
                                    "status_class",
                                    json!(starter_observability_status_class(status)),
                                ),
                                ("has_mileage", json!(false)),
                            ]);
                            emit_starter_observability_event(starter_observability_payload(
                                "mileage_provider_failure",
                                "mileage_estimate",
                                Some("provider_response_invalid"),
                                correlation_id.clone(),
                                metadata.clone(),
                            ));
                            emit_starter_observability_event(starter_observability_payload(
                                "mileage_estimate_failure",
                                "mileage_estimate",
                                Some("provider_response_invalid"),
                                correlation_id.clone(),
                                metadata,
                            ));
                        }
                    }
                } else {
                    draft.update(|draft| {
                        draft.mileage = starter_mileage_unavailable_draft();
                    });
                    let failure_category = starter_observability_failure_for_status(status);
                    let metadata = starter_observability_metadata(&[
                        ("route_family", json!("places_distance")),
                        ("status_code", json!(status)),
                        (
                            "status_class",
                            json!(starter_observability_status_class(status)),
                        ),
                        ("has_mileage", json!(false)),
                    ]);
                    if status == 402 {
                        emit_starter_observability_event(starter_observability_payload(
                            "subscription_denial",
                            "mileage_estimate",
                            Some(failure_category),
                            correlation_id.clone(),
                            metadata.clone(),
                        ));
                        draft_notice.set(Some(starter_draft_notice_message(
                            StarterDraftNoticeKind::Error,
                            "Saber Launch access is required before estimating mileage.",
                        )));
                    }
                    emit_starter_observability_event(starter_observability_payload(
                        "mileage_provider_failure",
                        "mileage_estimate",
                        Some(failure_category),
                        correlation_id.clone(),
                        metadata.clone(),
                    ));
                    emit_starter_observability_event(starter_observability_payload(
                        "mileage_estimate_failure",
                        "mileage_estimate",
                        Some(failure_category),
                        correlation_id.clone(),
                        metadata,
                    ));
                }
            }
            _ => {
                draft.update(|draft| {
                    draft.mileage = starter_mileage_unavailable_draft();
                });
                let metadata = starter_observability_metadata(&[
                    ("route_family", json!("places_distance")),
                    ("status_class", json!("request_error")),
                    ("has_mileage", json!(false)),
                ]);
                emit_starter_observability_event(starter_observability_payload(
                    "mileage_provider_failure",
                    "mileage_estimate",
                    Some("network_error"),
                    correlation_id.clone(),
                    metadata.clone(),
                ));
                emit_starter_observability_event(starter_observability_payload(
                    "mileage_estimate_failure",
                    "mileage_estimate",
                    Some("network_error"),
                    correlation_id,
                    metadata,
                ));
            }
        }
    });
}

fn fetch_starter_place_suggestions(
    query: String,
    suggestions: RwSignal<Vec<StarterPlaceSuggestion>>,
    draft: RwSignal<StarterTmsDraft>,
    field_id: &'static str,
) {
    spawn_local(async move {
        let correlation_id = starter_observability_correlation_id(
            "place_autocomplete_failure",
            &format!("{field_id}:{:016x}", starter_hash_token(&query)),
        );
        let Some(route) = starter_place_autocomplete_route(&query) else {
            suggestions.set(Vec::new());
            draft.update(|draft| starter_update_place_selection(draft, field_id, &[]));
            return;
        };
        let Ok(response) = Request::get(&route).send().await else {
            suggestions.set(Vec::new());
            draft.update(|draft| starter_update_place_selection(draft, field_id, &[]));
            emit_starter_observability_event(starter_observability_payload(
                "place_autocomplete_failure",
                "place_autocomplete",
                Some("network_error"),
                correlation_id.clone(),
                starter_observability_metadata(&[
                    ("field_id", json!(field_id)),
                    ("route_family", json!("places_autocomplete")),
                    ("status_class", json!("request_error")),
                ]),
            ));
            return;
        };
        if !response.ok() {
            let status = response.status();
            suggestions.set(Vec::new());
            draft.update(|draft| starter_update_place_selection(draft, field_id, &[]));
            emit_starter_observability_event(starter_observability_payload(
                "place_autocomplete_failure",
                "place_autocomplete",
                Some(starter_observability_failure_for_status(status)),
                correlation_id.clone(),
                starter_observability_metadata(&[
                    ("field_id", json!(field_id)),
                    ("route_family", json!("places_autocomplete")),
                    ("status_code", json!(status)),
                    (
                        "status_class",
                        json!(starter_observability_status_class(status)),
                    ),
                ]),
            ));
            return;
        }
        let Ok(body) = response.json::<StarterPlaceAutocompleteResponse>().await else {
            suggestions.set(Vec::new());
            draft.update(|draft| starter_update_place_selection(draft, field_id, &[]));
            emit_starter_observability_event(starter_observability_payload(
                "place_autocomplete_failure",
                "place_autocomplete",
                Some("provider_response_invalid"),
                correlation_id,
                starter_observability_metadata(&[
                    ("field_id", json!(field_id)),
                    ("route_family", json!("places_autocomplete")),
                    ("status_class", json!("success")),
                ]),
            ));
            return;
        };
        let next_suggestions = body.suggestions;
        suggestions.set(next_suggestions.clone());
        draft.update(|draft| starter_update_place_selection(draft, field_id, &next_suggestions));
    });
}

fn starter_mileage_status(pickup: &str, dropoff: &str) -> StarterMileageStatus {
    if pickup.trim().is_empty() || dropoff.trim().is_empty() {
        StarterMileageStatus {
            label: "Mileage pending",
            detail: "Choose pickup and drop-off to prepare mileage.",
            ready_for_estimate: false,
            uses_fake_mileage: false,
        }
    } else {
        StarterMileageStatus {
            label: "Ready for mileage estimate",
            detail: "Selected pickup and drop-off are ready for mileage estimation when the distance service is connected.",
            ready_for_estimate: true,
            uses_fake_mileage: false,
        }
    }
}

fn starter_mileage_draft(pickup: &str, dropoff: &str) -> StarterMileageDraft {
    let status = starter_mileage_status(pickup, dropoff);
    let state = if status.ready_for_estimate {
        StarterMileageEstimateState::ReadyForEstimate
    } else {
        StarterMileageEstimateState::Pending
    };
    StarterMileageDraft {
        state,
        label: status.label.to_string(),
        detail: status.detail.to_string(),
        ready_for_estimate: status.ready_for_estimate,
        uses_fake_mileage: status.uses_fake_mileage,
        estimated_miles: None,
        distance_text: None,
        duration_text: None,
    }
}

fn starter_update_mileage_state(draft: &mut StarterTmsDraft) {
    draft.mileage = starter_mileage_draft(&draft.pickup_location, &draft.dropoff_location);
}

fn starter_place_selection_from_value(
    value: &str,
    suggestions: &[StarterPlaceSuggestion],
) -> Option<StarterPlaceSelection> {
    let normalized = value.trim();
    if normalized.is_empty() {
        return None;
    }

    suggestions
        .iter()
        .find(|suggestion| {
            suggestion
                .description
                .trim()
                .eq_ignore_ascii_case(normalized)
                || starter_place_suggestion_label(suggestion).eq_ignore_ascii_case(normalized)
        })
        .map(|suggestion| StarterPlaceSelection {
            place_id: suggestion.place_id.trim().to_string(),
            description: suggestion.description.trim().to_string(),
            label: starter_place_suggestion_label(suggestion),
        })
}

fn starter_update_place_selection(
    draft: &mut StarterTmsDraft,
    field_id: &'static str,
    suggestions: &[StarterPlaceSuggestion],
) {
    match field_id {
        "pickup_location" => {
            draft.pickup_selection =
                starter_place_selection_from_value(&draft.pickup_location, suggestions);
        }
        "dropoff_location" => {
            draft.dropoff_selection =
                starter_place_selection_from_value(&draft.dropoff_location, suggestions);
        }
        _ => {}
    }
}

fn starter_update_draft_field(
    draft: &mut StarterTmsDraft,
    field_id: &'static str,
    value: String,
    suggestions: &[StarterPlaceSuggestion],
) {
    match field_id {
        "customer_name" => draft.customer_name = value,
        "customer_contact" => draft.customer_contact = value,
        "load_reference" => draft.load_reference = value,
        "carrier_name" => draft.carrier_name = value,
        "pickup_location" => {
            draft.pickup_location = value;
            starter_update_place_selection(draft, field_id, suggestions);
            starter_update_mileage_state(draft);
        }
        "pickup_date" => draft.pickup_date = value,
        "dropoff_location" => {
            draft.dropoff_location = value;
            starter_update_place_selection(draft, field_id, suggestions);
            starter_update_mileage_state(draft);
        }
        "delivery_date" => draft.delivery_date = value,
        "mode" => draft.mode = value,
        "equipment" => draft.equipment = value,
        "service_level" => draft.service_level = value,
        "commodity" => draft.commodity = value,
        "hazmat" => draft.hazmat = matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "true" | "yes" | "1" | "hazmat"
        ),
        "weight" => draft.weight = value,
        "required_docs" => draft.required_docs = starter_document_checklist_from_text(&value),
        _ => {}
    }
}

fn starter_draft_field_value(draft: &StarterTmsDraft, field_id: &'static str) -> String {
    match field_id {
        "customer_name" => draft.customer_name.clone(),
        "customer_contact" => draft.customer_contact.clone(),
        "load_reference" => draft.load_reference.clone(),
        "carrier_name" => draft.carrier_name.clone(),
        "pickup_location" => draft.pickup_location.clone(),
        "pickup_date" => draft.pickup_date.clone(),
        "dropoff_location" => draft.dropoff_location.clone(),
        "delivery_date" => draft.delivery_date.clone(),
        "mode" => draft.mode.clone(),
        "equipment" => draft.equipment.clone(),
        "service_level" => draft.service_level.clone(),
        "commodity" => draft.commodity.clone(),
        "hazmat" => draft.hazmat.to_string(),
        "weight" => draft.weight.clone(),
        "required_docs" => starter_document_checklist_field_value(&draft.required_docs),
        _ => String::new(),
    }
}

fn starter_tms_draft_has_data(draft: &StarterTmsDraft) -> bool {
    [
        &draft.customer_name,
        &draft.customer_contact,
        &draft.load_reference,
        &draft.carrier_name,
        &draft.pickup_location,
        &draft.pickup_date,
        &draft.dropoff_location,
        &draft.delivery_date,
        &draft.mode,
        &draft.equipment,
        &draft.service_level,
        &draft.commodity,
        &draft.weight,
    ]
    .iter()
    .any(|value| !value.trim().is_empty())
        || draft.required_docs.has_selection()
        || draft.hazmat
        || draft.pickup_selection.is_some()
        || draft.dropoff_selection.is_some()
        || draft.selected_rate_snapshot.is_some()
}

fn starter_field_label(field_id: &'static str) -> &'static str {
    if field_id == "required_docs" {
        return "Required docs";
    }

    starter_build_load_fields()
        .into_iter()
        .find(|field| field.id == field_id)
        .map(|field| field.label)
        .unwrap_or("Field")
}

fn starter_field_section(field_id: &'static str) -> StarterTmsSection {
    if field_id == "required_docs" {
        return StarterTmsSection::Docs;
    }

    starter_build_load_fields()
        .into_iter()
        .find(|field| field.id == field_id)
        .map(|field| field.section)
        .unwrap_or(StarterTmsSection::BuildLoad)
}

fn starter_required_blocker(
    draft: &StarterTmsDraft,
    field_id: &'static str,
    message: &'static str,
) -> Option<StarterValidationIssue> {
    starter_draft_field_value(draft, field_id)
        .trim()
        .is_empty()
        .then(|| StarterValidationIssue {
            section: starter_field_section(field_id),
            field_id: Some(field_id),
            field_label: starter_field_label(field_id),
            message,
            severity: StarterValidationSeverity::Blocker,
        })
}

fn starter_date_has_iso_shape(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| matches!(index, 4 | 7) || byte.is_ascii_digit())
}

fn starter_weight_value(value: &str) -> Option<f64> {
    let mut normalized = value.trim().to_lowercase().replace(',', "");
    for suffix in ["pounds", "pound", "lbs", "lb"] {
        if let Some(stripped) = normalized.strip_suffix(suffix) {
            normalized = stripped.trim().to_string();
            break;
        }
    }

    if normalized.is_empty()
        || normalized
            .chars()
            .any(|character| !character.is_ascii_digit() && character != '.')
        || normalized.matches('.').count() > 1
    {
        return None;
    }

    normalized
        .parse::<f64>()
        .ok()
        .filter(|weight| *weight > 0.0)
}

fn starter_weight_lbs(value: &str) -> Option<i32> {
    starter_weight_value(value).map(|weight| weight.round().clamp(1.0, i32::MAX as f64) as i32)
}

fn starter_load_window(value: &str) -> Option<String> {
    starter_date_has_iso_shape(value).then(|| format!("{}T00:00:00Z", value.trim()))
}

fn starter_document_kind(value: &str) -> Option<String> {
    let normalized = value
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '_'
            }
        })
        .collect::<String>()
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_");

    let kind = match normalized.as_str() {
        "bill_of_lading" | "bol" => "bol",
        "proof_of_delivery" | "pod" => "pod",
        "rate_confirmation" | "rate_confirm" | "rate_con" | "ratecon" => "rate_confirmation",
        "lumper" | "lumper_receipt" => "lumper_receipt",
        "scale" | "scale_ticket" | "weight_ticket" => "scale_ticket",
        "hazmat" | "hazmat_certificate" | "hazmat_certification" => "hazmat_certification",
        value => value,
    };

    (!kind.is_empty() && kind.len() <= 64).then(|| kind.to_string())
}

fn starter_document_checklist_from_text(value: &str) -> StarterDocumentChecklist {
    let mut checklist = StarterDocumentChecklist::default();
    for document in value.split([',', ';', '\n']) {
        if let Some(kind) = starter_document_kind(document) {
            checklist.set(&kind, true);
        }
    }
    checklist
}

fn starter_required_documents(checklist: &StarterDocumentChecklist) -> Vec<String> {
    STARTER_DOCUMENT_OPTIONS
        .iter()
        .filter(|option| checklist.selected(option.kind))
        .map(|option| option.kind.to_string())
        .collect()
}

fn starter_selected_document_labels(checklist: &StarterDocumentChecklist) -> Vec<&'static str> {
    STARTER_DOCUMENT_OPTIONS
        .iter()
        .filter(|option| checklist.selected(option.kind))
        .map(|option| option.label)
        .collect()
}

fn starter_document_checklist_field_value(checklist: &StarterDocumentChecklist) -> String {
    starter_selected_document_labels(checklist).join(", ")
}

fn starter_document_checklist_review_value(checklist: &StarterDocumentChecklist) -> String {
    let value = starter_document_checklist_field_value(checklist);
    if value.is_empty() {
        "Not selected".to_string()
    } else {
        value
    }
}

fn starter_freight_packet_documents(
    checklist: &StarterDocumentChecklist,
) -> Vec<StarterFreightPacketDocument> {
    STARTER_DOCUMENT_OPTIONS
        .iter()
        .filter(|option| checklist.selected(option.kind))
        .map(|option| StarterFreightPacketDocument {
            kind: option.kind,
            title: option.label,
            requirement: option.detail,
            subscribed_company_required: true,
            completion_state: "required",
            legal_reference: "",
            sections: Vec::new(),
        })
        .collect()
}

fn starter_packet_field(
    label: &'static str,
    value: impl Into<String>,
) -> StarterFreightPacketField {
    StarterFreightPacketField {
        label,
        value: value.into(),
    }
}

fn starter_packet_section(
    title: &'static str,
    fields: Vec<StarterFreightPacketField>,
    notes: Vec<String>,
) -> StarterFreightPacketSection {
    StarterFreightPacketSection {
        title,
        fields,
        notes,
    }
}

fn starter_packet_value(value: &str, fallback: &str) -> String {
    trimmed_or_none(Some(value)).unwrap_or_else(|| fallback.to_string())
}

fn starter_packet_optional_value(value: Option<&str>, fallback: &str) -> String {
    trimmed_or_none(value).unwrap_or_else(|| fallback.to_string())
}

fn starter_packet_yes_no(value: bool) -> String {
    if value {
        "Confirmed".to_string()
    } else {
        "Not confirmed".to_string()
    }
}

fn starter_packet_broker_legal_name(company: &str, settings: &StarterSettingsResponse) -> String {
    starter_packet_optional_value(
        settings.broker_compliance.legal_business_name.as_deref(),
        &starter_packet_optional_value(
            Some(&settings.company.company_display_name),
            &starter_freight_packet_company_name(company),
        ),
    )
}

fn starter_packet_broker_contact(settings: &StarterSettingsResponse) -> String {
    let name = starter_packet_optional_value(
        settings.company.primary_contact_name.as_deref(),
        &starter_packet_value(
            &settings.account.display_name,
            "Broker contact to be confirmed",
        ),
    );
    let email = starter_packet_optional_value(
        settings.company.primary_contact_email.as_deref(),
        &starter_packet_value(&settings.account.email, STARTER_SUPPORT_PRODUCTION_EMAIL),
    );
    let phone = starter_packet_optional_value(
        settings.company.primary_contact_phone.as_deref(),
        settings
            .account
            .phone
            .as_deref()
            .unwrap_or("Phone to be confirmed"),
    );
    format!("{name} | {email} | {phone}")
}

fn starter_packet_mileage_value(draft: &StarterTmsDraft) -> String {
    draft
        .mileage
        .estimated_miles
        .as_deref()
        .map(|miles| format!("{miles} miles"))
        .unwrap_or_else(|| "Mileage not estimated".to_string())
}

fn starter_packet_rate_amount(draft: &StarterTmsDraft, rates: &StarterRatesResponse) -> String {
    let config = &rates.configuration;
    match starter_rates_quote_miles(draft)
        .and_then(|miles| starter_rates_quote_total_cents(config, miles))
    {
        Some(total) => starter_money_label(total, &config.currency),
        None if config.pricing_mode == "manual_quote" => "Manual broker quote".to_string(),
        None => "Rate to be confirmed".to_string(),
    }
}

fn starter_packet_linehaul_basis(rates: &StarterRatesResponse) -> String {
    let config = &rates.configuration;
    if config.pricing_mode == "manual_quote" {
        "Manual quote".to_string()
    } else {
        format!(
            "{} per mile, {} minimum",
            starter_money_label(config.linehaul_rate_cents_per_mile, &config.currency),
            starter_money_label(config.minimum_charge_cents, &config.currency)
        )
    }
}

fn starter_packet_fuel_basis(rates: &StarterRatesResponse) -> String {
    format!(
        "{:.2}% fuel surcharge",
        f64::from(rates.configuration.fuel_surcharge_basis_points) / 100.0
    )
}

fn starter_packet_terms(rates: &StarterRatesResponse) -> String {
    starter_packet_optional_value(
        rates.configuration.customer_quote_terms.as_deref(),
        "Carrier acceptance required before dispatch.",
    )
}

fn starter_packet_accessorial_policy(rates: &StarterRatesResponse) -> String {
    starter_accessorial_policy_label(&rates.configuration.accessorial_policy).to_string()
}

fn starter_packet_country_canada(value: &str) -> bool {
    let normalized = value.to_ascii_lowercase();
    normalized.contains("canada")
        || normalized.contains(", ab")
        || normalized.contains(", bc")
        || normalized.contains(", mb")
        || normalized.contains(", nb")
        || normalized.contains(", nl")
        || normalized.contains(", ns")
        || normalized.contains(", nt")
        || normalized.contains(", nu")
        || normalized.contains(", on")
        || normalized.contains(", pe")
        || normalized.contains(", qc")
        || normalized.contains(", sk")
        || normalized.contains(", yt")
}

fn starter_packet_cross_border_canada(draft: &StarterTmsDraft) -> bool {
    starter_packet_country_canada(&draft.pickup_location)
        || starter_packet_country_canada(&draft.dropoff_location)
}

fn starter_freight_packet_cover_sections(
    draft: &StarterTmsDraft,
    company: &str,
    settings: &StarterSettingsResponse,
    rates: &StarterRatesResponse,
    documents: &[StarterFreightPacketDocument],
) -> Vec<StarterFreightPacketSection> {
    let mut sections = vec![
        starter_packet_section(
            "Broker and readiness",
            vec![
                starter_packet_field(
                    "Subscribed company",
                    starter_freight_packet_company_name(company),
                ),
                starter_packet_field(
                    "Broker legal name",
                    starter_packet_broker_legal_name(company, settings),
                ),
                starter_packet_field(
                    "Broker MC number",
                    starter_packet_optional_value(
                        settings.broker_compliance.mc_number.as_deref(),
                        "MC number required before dispatch",
                    ),
                ),
                starter_packet_field(
                    "Broker authority",
                    starter_title_case(&settings.broker_compliance.broker_authority_status),
                ),
                starter_packet_field(
                    "BOC-3 filing",
                    starter_packet_yes_no(settings.broker_compliance.boc3_filing_confirmed),
                ),
                starter_packet_field(
                    "FMCSA profile",
                    starter_packet_yes_no(settings.broker_compliance.fmcsa_profile_confirmed),
                ),
                starter_packet_field(
                    "KYC certification",
                    starter_packet_yes_no(settings.broker_compliance.kyc_certification_confirmed),
                ),
                starter_packet_field("Broker contact", starter_packet_broker_contact(settings)),
            ],
            vec!["Broker readiness must be confirmed before the load is sent.".to_string()],
        ),
        starter_packet_section(
            "Load summary",
            vec![
                starter_packet_field("Load reference", starter_freight_packet_reference(draft)),
                starter_packet_field(
                    "Customer",
                    starter_packet_value(&draft.customer_name, "Customer not added"),
                ),
                starter_packet_field(
                    "Pickup",
                    starter_packet_value(&draft.pickup_location, "Pickup not added"),
                ),
                starter_packet_field(
                    "Pickup date",
                    starter_packet_value(&draft.pickup_date, "Pickup date not added"),
                ),
                starter_packet_field(
                    "Delivery",
                    starter_packet_value(&draft.dropoff_location, "Drop-off not added"),
                ),
                starter_packet_field(
                    "Delivery date",
                    starter_packet_value(&draft.delivery_date, "Delivery date not added"),
                ),
                starter_packet_field(
                    "Equipment",
                    starter_packet_value(&draft.equipment, "Equipment not added"),
                ),
                starter_packet_field(
                    "Commodity",
                    starter_packet_value(&draft.commodity, "Commodity not added"),
                ),
                starter_packet_field(
                    "Weight",
                    starter_packet_value(&draft.weight, "Weight not added"),
                ),
                starter_packet_field("Mileage", starter_packet_mileage_value(draft)),
                starter_packet_field(
                    "Quoted broker rate",
                    starter_packet_rate_amount(draft, rates),
                ),
            ],
            vec!["Verify all load details before carrier acceptance.".to_string()],
        ),
        starter_packet_section(
            "Required document index",
            vec![
                starter_packet_field("Selected documents", documents.len().to_string()),
                starter_packet_field(
                    "Packet documents",
                    documents
                        .iter()
                        .map(|document| document.title)
                        .collect::<Vec<_>>()
                        .join(", "),
                ),
            ],
            vec!["Upload or collect each selected document before closeout.".to_string()],
        ),
    ];

    if starter_packet_cross_border_canada(draft) {
        sections.push(starter_packet_section(
            "Cross-border readiness",
            vec![
                starter_packet_field("Lane", "United States / Canada review required"),
                starter_packet_field("Commercial invoice", "Required when goods cross the border"),
                starter_packet_field("Customs broker", "Customs broker contact required"),
                starter_packet_field("PARS/PAPS or entry reference", "Required when assigned by customs broker"),
                starter_packet_field("Canada", "Confirm Canadian customs paperwork before dispatch"),
            ],
            vec![
                "Do not treat the freight packet as customs clearance by itself.".to_string(),
                "Confirm shipper, importer, customs broker, value, currency, and country-of-origin details before movement.".to_string(),
            ],
        ));
    }

    sections
}

fn starter_legal_freight_packet_documents(
    draft: &StarterTmsDraft,
    company: &str,
    settings: &StarterSettingsResponse,
    rates: &StarterRatesResponse,
) -> Vec<StarterFreightPacketDocument> {
    STARTER_DOCUMENT_OPTIONS
        .iter()
        .filter(|option| draft.required_docs.selected(option.kind))
        .map(|option| {
            starter_legal_freight_packet_document(option, draft, company, settings, rates)
        })
        .collect()
}

fn starter_legal_freight_packet_document(
    option: &StarterDocumentOption,
    draft: &StarterTmsDraft,
    company: &str,
    settings: &StarterSettingsResponse,
    rates: &StarterRatesResponse,
) -> StarterFreightPacketDocument {
    let (title, completion_state, legal_reference, sections) = match option.kind {
        "bol" => (
            "Bill of Lading",
            "ready_for_signature",
            "49 CFR 373.101 bill of lading fields",
            starter_bol_packet_sections(draft, company),
        ),
        "rate_confirmation" => (
            "Carrier Rate Confirmation",
            "ready_for_carrier_acceptance",
            "Broker-carrier rate confirmation template",
            starter_rate_confirmation_packet_sections(draft, company, settings, rates),
        ),
        "pod" => (
            "Proof of Delivery",
            "collect_after_delivery",
            "Delivery receipt and exception evidence",
            starter_pod_packet_sections(draft),
        ),
        "lumper_receipt" => (
            "Lumper Receipt",
            "collect_when_applicable",
            "Accessorial reimbursement evidence",
            starter_lumper_packet_sections(draft, rates),
        ),
        "scale_ticket" => (
            "Scale Ticket",
            "collect_when_required",
            "Weight verification evidence",
            starter_scale_ticket_packet_sections(draft),
        ),
        "hazmat_certification" => (
            "Hazmat Certification",
            "blocked_until_completed",
            "49 CFR 172 Subpart C shipping paper checklist",
            starter_hazmat_packet_sections(draft),
        ),
        _ => (
            option.label,
            "required",
            "Customer-required paperwork",
            vec![starter_packet_section(
                "Requirement",
                vec![starter_packet_field("Requirement", option.detail)],
                vec!["Collect this document before closeout.".to_string()],
            )],
        ),
    };

    StarterFreightPacketDocument {
        kind: option.kind,
        title,
        requirement: option.detail,
        subscribed_company_required: true,
        completion_state,
        legal_reference,
        sections,
    }
}

fn starter_bol_packet_sections(
    draft: &StarterTmsDraft,
    company: &str,
) -> Vec<StarterFreightPacketSection> {
    vec![
        starter_packet_section(
            "Shipment parties",
            vec![
                starter_packet_field("Bill of Lading", starter_freight_packet_reference(draft)),
                starter_packet_field(
                    "Subscribed company",
                    starter_freight_packet_company_name(company),
                ),
                starter_packet_field(
                    "Customer",
                    starter_packet_value(&draft.customer_name, "Customer not added"),
                ),
                starter_packet_field(
                    "Shipper / pickup",
                    starter_packet_value(&draft.pickup_location, "Pickup not added"),
                ),
                starter_packet_field(
                    "Consignee / delivery",
                    starter_packet_value(&draft.dropoff_location, "Drop-off not added"),
                ),
            ],
            vec!["Confirm shipper and consignee names before tendering freight.".to_string()],
        ),
        starter_packet_section(
            "Freight description",
            vec![
                starter_packet_field(
                    "Commodity",
                    starter_packet_value(&draft.commodity, "Commodity not added"),
                ),
                starter_packet_field(
                    "Weight",
                    starter_packet_value(&draft.weight, "Weight not added"),
                ),
                starter_packet_field(
                    "Equipment",
                    starter_packet_value(&draft.equipment, "Equipment not added"),
                ),
                starter_packet_field("Packages / pieces", "To be completed at pickup"),
                starter_packet_field("Seal number", "To be completed at pickup"),
            ],
            vec!["Carrier should verify count, condition, weight, and seal at pickup.".to_string()],
        ),
        starter_packet_section(
            "Receipt and delivery signatures",
            vec![
                starter_packet_field("Carrier / driver signature", "Required at pickup"),
                starter_packet_field("Shipper signature", "Required at pickup"),
                starter_packet_field("Receiver signature", "Required at delivery"),
                starter_packet_field(
                    "OS&D / exceptions",
                    "Note shortage, damage, overage, or refusal here",
                ),
            ],
            vec![
                "Unsigned or exception-marked BOLs should be reviewed before closeout.".to_string(),
            ],
        ),
    ]
}

fn starter_rate_confirmation_packet_sections(
    draft: &StarterTmsDraft,
    company: &str,
    settings: &StarterSettingsResponse,
    rates: &StarterRatesResponse,
) -> Vec<StarterFreightPacketSection> {
    vec![
        starter_packet_section(
            "Broker",
            vec![
                starter_packet_field("Broker legal name", starter_packet_broker_legal_name(company, settings)),
                starter_packet_field("Subscribed company", starter_freight_packet_company_name(company)),
                starter_packet_field(
                    "MC number",
                    starter_packet_optional_value(settings.broker_compliance.mc_number.as_deref(), "MC number required"),
                ),
                starter_packet_field(
                    "DOT number",
                    starter_packet_optional_value(settings.broker_compliance.dot_number.as_deref(), "Not provided"),
                ),
                starter_packet_field("Broker contact", starter_packet_broker_contact(settings)),
            ],
            vec!["Broker information must match the account settings before dispatch.".to_string()],
        ),
        starter_packet_section(
            "Load and lane",
            vec![
                starter_packet_field("Load reference", starter_freight_packet_reference(draft)),
                starter_packet_field("Pickup", starter_packet_value(&draft.pickup_location, "Pickup not added")),
                starter_packet_field("Pickup date", starter_packet_value(&draft.pickup_date, "Pickup date not added")),
                starter_packet_field("Delivery", starter_packet_value(&draft.dropoff_location, "Drop-off not added")),
                starter_packet_field("Delivery date", starter_packet_value(&draft.delivery_date, "Delivery date not added")),
                starter_packet_field("Equipment", starter_packet_value(&draft.equipment, "Equipment not added")),
                starter_packet_field("Commodity", starter_packet_value(&draft.commodity, "Commodity not added")),
                starter_packet_field("Weight", starter_packet_value(&draft.weight, "Weight not added")),
            ],
            vec!["Carrier must confirm equipment, timing, and lane before acceptance.".to_string()],
        ),
        starter_packet_section(
            "Rate terms",
            vec![
                starter_packet_field("Agreed broker rate", starter_packet_rate_amount(draft, rates)),
                starter_packet_field("Linehaul basis", starter_packet_linehaul_basis(rates)),
                starter_packet_field("Fuel", starter_packet_fuel_basis(rates)),
                starter_packet_field("Accessorial policy", starter_packet_accessorial_policy(rates)),
                starter_packet_field("Quote expiration", format!("{} days", rates.configuration.quote_expiration_days)),
                starter_packet_field("Terms", starter_packet_terms(rates)),
            ],
            vec![
                "No double brokering.".to_string(),
                "Accessorials require broker approval before billing unless the written terms say otherwise.".to_string(),
                "Final paperwork must include signed BOL/POD and any selected receipts.".to_string(),
            ],
        ),
        starter_packet_section(
            "Carrier acceptance",
            vec![
                starter_packet_field("Carrier legal name", "Carrier to be confirmed"),
                starter_packet_field("Carrier MC/DOT", "Carrier authority to be confirmed"),
                starter_packet_field("Dispatcher contact", "Carrier contact to be confirmed"),
                starter_packet_field("Driver contact", "Driver contact to be confirmed"),
                starter_packet_field("Authorized carrier signature", "Required before dispatch"),
            ],
            vec!["Carrier acceptance confirms the rate, lane, equipment, and document requirements.".to_string()],
        ),
    ]
}

fn starter_pod_packet_sections(draft: &StarterTmsDraft) -> Vec<StarterFreightPacketSection> {
    vec![starter_packet_section(
        "Delivery confirmation",
        vec![
            starter_packet_field("Load reference", starter_freight_packet_reference(draft)),
            starter_packet_field(
                "Consignee / delivery",
                starter_packet_value(&draft.dropoff_location, "Drop-off not added"),
            ),
            starter_packet_field(
                "Delivery date",
                starter_packet_value(&draft.delivery_date, "Delivery date not added"),
            ),
            starter_packet_field("Receiver printed name", "Required at delivery"),
            starter_packet_field("Receiver signature", "Required at delivery"),
            starter_packet_field(
                "OS&D / exceptions",
                "Note shortage, damage, overage, or refusal here",
            ),
        ],
        vec!["POD should be collected after delivery before closeout.".to_string()],
    )]
}

fn starter_lumper_packet_sections(
    draft: &StarterTmsDraft,
    rates: &StarterRatesResponse,
) -> Vec<StarterFreightPacketSection> {
    vec![starter_packet_section(
        "Lumper details",
        vec![
            starter_packet_field("Load reference", starter_freight_packet_reference(draft)),
            starter_packet_field(
                "Facility",
                starter_packet_value(&draft.dropoff_location, "Facility not added"),
            ),
            starter_packet_field("Amount", "Receipt amount required"),
            starter_packet_field("Paid by", "Carrier, broker, or customer to be confirmed"),
            starter_packet_field("Receipt number", "Receipt number required"),
            starter_packet_field("Approval policy", starter_packet_accessorial_policy(rates)),
        ],
        vec!["Collect when unloading fees apply and attach receipt before closeout.".to_string()],
    )]
}

fn starter_scale_ticket_packet_sections(
    draft: &StarterTmsDraft,
) -> Vec<StarterFreightPacketSection> {
    vec![starter_packet_section(
        "Scale details",
        vec![
            starter_packet_field("Load reference", starter_freight_packet_reference(draft)),
            starter_packet_field("Commodity", starter_packet_value(&draft.commodity, "Commodity not added")),
            starter_packet_field("Declared weight", starter_packet_value(&draft.weight, "Weight not added")),
            starter_packet_field("Gross weight", "Required from scale ticket"),
            starter_packet_field("Tare weight", "Required from scale ticket"),
            starter_packet_field("Net weight", "Required from scale ticket"),
            starter_packet_field("Scale ticket number", "Required from scale ticket"),
        ],
        vec!["Collect when shipper, receiver, customer, or weight-sensitive cargo requires scale evidence.".to_string()],
    )]
}

fn starter_hazmat_packet_sections(draft: &StarterTmsDraft) -> Vec<StarterFreightPacketSection> {
    vec![
        starter_packet_section(
            "Hazmat shipping paper checklist",
            vec![
                starter_packet_field("Load reference", starter_freight_packet_reference(draft)),
                starter_packet_field("Commodity", starter_packet_value(&draft.commodity, "Commodity not added")),
                starter_packet_field("UN/NA number", "Required before dispatch"),
                starter_packet_field("Proper shipping name", "Required before dispatch"),
                starter_packet_field("Hazard class", "Required before dispatch"),
                starter_packet_field("Packing group", "Required when applicable"),
                starter_packet_field("Quantity and package type", "Required before dispatch"),
                starter_packet_field("Emergency response phone", "Required before dispatch"),
                starter_packet_field("Shipper certification", "Required before dispatch"),
            ],
            vec![
                "Fail closed: regulated freight cannot move from this packet until hazmat details are completed by the responsible party.".to_string(),
                "Confirm any Canada dangerous-goods paperwork before cross-border movement.".to_string(),
            ],
        ),
    ]
}

fn starter_packet_sections_text(sections: &[StarterFreightPacketSection]) -> String {
    let mut parts = Vec::new();
    for section in sections {
        parts.push(section.title.to_string());
        for field in &section.fields {
            parts.push(field.label.to_string());
            parts.push(field.value.clone());
        }
        parts.extend(section.notes.iter().cloned());
    }
    parts.join(" | ")
}

fn starter_packet_document_text(document: &StarterFreightPacketDocument) -> String {
    [
        document.title.to_string(),
        document.requirement.to_string(),
        document.legal_reference.to_string(),
        starter_packet_sections_text(&document.sections),
    ]
    .join(" | ")
}

fn starter_freight_packet_company_name(company: &str) -> String {
    trimmed_or_none(Some(company)).unwrap_or_else(|| "Subscribed company".to_string())
}

fn starter_freight_packet_reference(draft: &StarterTmsDraft) -> String {
    trimmed_or_none(Some(&draft.load_reference)).unwrap_or_else(|| "Draft reference".to_string())
}

fn starter_freight_packet_export_disabled(draft: &StarterTmsDraft) -> bool {
    starter_freight_packet_documents(&draft.required_docs).is_empty()
}

fn starter_freight_packet_empty_copy(checklist: &StarterDocumentChecklist) -> &'static str {
    if starter_freight_packet_documents(checklist).is_empty() {
        "Select required documents to build the freight packet."
    } else {
        "Freight packet is ready to export."
    }
}

#[cfg(target_arch = "wasm32")]
fn print_starter_freight_packet() {
    emit_starter_workflow_event("packet_exported", "documents", None);
    if let Some(window) = web_sys::window() {
        let _ = window.print();
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn print_starter_freight_packet() {
    emit_starter_workflow_event("packet_exported", "documents", None);
}

fn starter_special_requirements(draft: &StarterTmsDraft) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(commodity) = trimmed_or_none(Some(&draft.commodity)) {
        parts.push(format!("Commodity: {commodity}"));
    }
    if let Some(miles) = draft
        .mileage
        .estimated_miles
        .as_deref()
        .and_then(|value| trimmed_or_none(Some(value)))
    {
        parts.push(format!("Estimated miles: {miles}"));
    }

    (!parts.is_empty()).then(|| parts.join(" | "))
}

fn starter_load_create_payload(draft: &StarterTmsDraft) -> Option<StarterLoadCreatePayload> {
    starter_draft_can_submit(draft).then(|| {
        let references =
            trimmed_or_none(Some(&draft.load_reference)).map(|reference| vec![reference]);
        let required_documents = starter_required_documents(&draft.required_docs);

        StarterLoadCreatePayload {
            load_number: draft.load_reference.trim().to_string(),
            status: "entered".to_string(),
            customer: trimmed_or_none(Some(&draft.customer_name)),
            customer_contact: trimmed_or_none(Some(&draft.customer_contact)),
            origin: trimmed_or_none(Some(&draft.pickup_location)),
            destination: trimmed_or_none(Some(&draft.dropoff_location)),
            pickup_at: starter_load_window(&draft.pickup_date),
            delivery_at: starter_load_window(&draft.delivery_date),
            references,
            equipment_type: trimmed_or_none(Some(&draft.equipment)),
            weight_lbs: starter_weight_lbs(&draft.weight),
            special_requirements: starter_special_requirements(draft),
            required_documents: (!required_documents.is_empty()).then_some(required_documents),
            document_upload_required: Some(false),
            source_mode: Some("blank".to_string()),
            source_label: Some("Starter TMS /tms".to_string()),
            source_already_created: Some(false),
            selected_rate_snapshot: draft.selected_rate_snapshot.clone(),
        }
    })
}

fn starter_hash_token(value: &str) -> u64 {
    let mut hash = 0xcbf29ce484222325_u64;
    for byte in value.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn starter_load_create_idempotency_key(draft: &StarterTmsDraft) -> String {
    let fingerprint = [
        draft.customer_name.trim(),
        draft.customer_contact.trim(),
        draft.load_reference.trim(),
        draft.pickup_location.trim(),
        draft.pickup_date.trim(),
        draft.dropoff_location.trim(),
        draft.delivery_date.trim(),
        draft.equipment.trim(),
        draft.commodity.trim(),
        draft.weight.trim(),
        &starter_required_documents(&draft.required_docs).join(","),
        draft.mileage.estimated_miles.as_deref().unwrap_or_default(),
        &draft
            .selected_rate_snapshot
            .as_ref()
            .map(|snapshot| {
                format!(
                    "{}:{}:{}",
                    snapshot.immutable_rate_id,
                    snapshot.version.unwrap_or_default(),
                    snapshot.selected_at
                )
            })
            .unwrap_or_default(),
    ]
    .join("|");

    format!(
        "starter-tms-create:{:016x}",
        starter_hash_token(&fingerprint)
    )
}

fn starter_load_create_headers(draft: &StarterTmsDraft) -> Vec<(&'static str, String)> {
    vec![
        (
            STARTER_LOAD_CREATE_CSRF_HEADER,
            STARTER_LOAD_CREATE_CSRF_TOKEN.to_string(),
        ),
        (
            STARTER_LOAD_CREATE_IDEMPOTENCY_HEADER,
            starter_load_create_idempotency_key(draft),
        ),
    ]
}

fn starter_observability_event_names() -> &'static [&'static str] {
    &[
        "draft_save",
        "draft_save_failure",
        "draft_clear",
        "draft_discard_cancelled",
        "validation_summary",
        "validation_blocked",
        "mileage_estimate_attempt",
        "mileage_estimate_success",
        "mileage_estimate_failure",
        "create_load_attempt",
        "create_load_success",
        "create_load_failure",
        "guide_viewed",
        "subscription_denial",
        "place_autocomplete_failure",
        "mileage_provider_failure",
        "readiness_completed",
        "rate_saved",
        "mileage_estimated",
        "load_created",
        "push_queued",
        "push_posted",
        "push_failed",
        "tracking_viewed",
        "document_uploaded",
        "packet_exported",
        "follow_up_completed",
        "support_opened",
        "checkout_started",
    ]
}

fn starter_observability_metadata_key_allowed(key: &str) -> bool {
    matches!(
        key,
        "action"
            | "blocker_count"
            | "create_state"
            | "created_load_identity_present"
            | "docs_selected_count"
            | "draft_field_count"
            | "draft_has_data"
            | "failure_category"
            | "field_id"
            | "guide_step"
            | "has_dropoff_selection"
            | "has_mileage"
            | "has_pickup_selection"
            | "idempotency_hash"
            | "operation"
            | "request_ready"
            | "route_family"
            | "section"
            | "status_class"
            | "status_code"
            | "storage_state"
            | "suggestion_count"
            | "warning_count"
    )
}

fn starter_observability_safe_code(value: &str) -> String {
    let normalized = value
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '_'
            }
        })
        .collect::<String>()
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_");

    if normalized.is_empty() {
        "unknown".to_string()
    } else {
        normalized.chars().take(64).collect()
    }
}

fn starter_observability_safe_value(value: &Value) -> Value {
    match value {
        Value::String(value) => Value::String(starter_observability_safe_code(value)),
        Value::Array(values) => Value::Array(
            values
                .iter()
                .take(10)
                .map(starter_observability_safe_value)
                .collect(),
        ),
        Value::Bool(_) | Value::Number(_) | Value::Null => value.clone(),
        Value::Object(_) => Value::Null,
    }
}

fn starter_observability_metadata(entries: &[(&str, Value)]) -> Value {
    let mut metadata = Map::new();
    for (key, value) in entries {
        if starter_observability_metadata_key_allowed(key) {
            metadata.insert((*key).to_string(), starter_observability_safe_value(value));
        }
    }
    Value::Object(metadata)
}

fn starter_observability_status_class(status: u16) -> &'static str {
    match status {
        200..=299 => "success",
        400..=499 => "client_error",
        500..=599 => "server_error",
        _ => "request_error",
    }
}

fn starter_observability_failure_for_status(status: u16) -> &'static str {
    match status {
        400 => "validation_failed",
        401 => "authentication_required",
        402 => "subscription_required",
        403 => "permission_denied",
        409 => "duplicate_or_conflict",
        429 => "rate_limited",
        500..=599 => "server_unavailable",
        _ => "request_failed",
    }
}

fn starter_draft_field_completion_count(draft: &StarterTmsDraft) -> usize {
    [
        &draft.customer_name,
        &draft.customer_contact,
        &draft.load_reference,
        &draft.pickup_location,
        &draft.pickup_date,
        &draft.dropoff_location,
        &draft.delivery_date,
        &draft.equipment,
        &draft.commodity,
        &draft.weight,
    ]
    .iter()
    .filter(|value| !value.trim().is_empty())
    .count()
}

fn starter_draft_observability_seed(draft: &StarterTmsDraft, operation: &str) -> String {
    format!(
        "{operation}:{:016x}",
        starter_hash_token(&starter_load_create_idempotency_key(draft))
    )
}

fn starter_draft_observability_metadata(draft: &StarterTmsDraft) -> Value {
    let issues = starter_validation_issues(draft);
    starter_observability_metadata(&[
        (
            "blocker_count",
            json!(starter_issue_count_by_severity(
                &issues,
                StarterValidationSeverity::Blocker,
            )),
        ),
        (
            "warning_count",
            json!(starter_issue_count_by_severity(
                &issues,
                StarterValidationSeverity::Warning,
            )),
        ),
        (
            "docs_selected_count",
            json!(starter_required_documents(&draft.required_docs).len()),
        ),
        (
            "draft_field_count",
            json!(starter_draft_field_completion_count(draft)),
        ),
        ("draft_has_data", json!(starter_tms_draft_has_data(draft))),
        (
            "has_mileage",
            json!(draft.mileage.estimated_miles.is_some()),
        ),
        (
            "has_pickup_selection",
            json!(draft.pickup_selection.is_some()),
        ),
        (
            "has_dropoff_selection",
            json!(draft.dropoff_selection.is_some()),
        ),
    ])
}

fn starter_observability_correlation_id(event_name: &str, seed: &str) -> String {
    format!("starter-tms:{event_name}:{:016x}", starter_hash_token(seed))
}

fn starter_observability_idempotency_key(payload: &StarterObservabilityEventPayload) -> String {
    let seed = payload
        .correlation_id
        .as_deref()
        .unwrap_or(payload.event_name.as_str());
    format!(
        "starter-observability:{}:{:016x}",
        payload.event_name,
        starter_hash_token(seed)
    )
}

fn starter_observability_payload(
    event_name: &str,
    operation: &str,
    failure_category: Option<&str>,
    correlation_id: String,
    metadata: Value,
) -> StarterObservabilityEventPayload {
    StarterObservabilityEventPayload {
        event_name: event_name.to_string(),
        operation: starter_observability_safe_code(operation),
        severity: if failure_category.is_some() {
            "warning".to_string()
        } else {
            "info".to_string()
        },
        failure_category: failure_category.map(starter_observability_safe_code),
        correlation_id: Some(correlation_id),
        metadata: Some(metadata),
    }
}

fn emit_starter_observability_event(payload: StarterObservabilityEventPayload) {
    let idempotency_key = starter_observability_idempotency_key(&payload);
    spawn_local(async move {
        let request = Request::post(STARTER_TMS_OBSERVABILITY_ROUTE)
            .header(
                STARTER_TMS_OBSERVABILITY_CSRF_HEADER,
                STARTER_TMS_OBSERVABILITY_CSRF_TOKEN,
            )
            .header(
                STARTER_TMS_OBSERVABILITY_IDEMPOTENCY_HEADER,
                &idempotency_key,
            )
            .json(&payload);
        if let Ok(request) = request {
            let _ = request.send().await;
        }
    });
}

fn emit_starter_workflow_event(
    event_name: &'static str,
    operation: &'static str,
    failure_category: Option<&'static str>,
) {
    emit_starter_observability_event(starter_observability_payload(
        event_name,
        operation,
        failure_category,
        starter_observability_correlation_id(event_name, operation),
        starter_observability_metadata(&[("route_family", json!("starter_end_to_end_workflow"))]),
    ));
}

fn emit_starter_validation_blocked(draft: &StarterTmsDraft) {
    let issues = starter_validation_issues(draft);
    let first_field = starter_first_blocker(&issues)
        .and_then(|issue| issue.field_id)
        .unwrap_or("draft");
    let metadata = starter_observability_metadata(&[
        (
            "blocker_count",
            json!(starter_issue_count_by_severity(
                &issues,
                StarterValidationSeverity::Blocker,
            )),
        ),
        (
            "warning_count",
            json!(starter_issue_count_by_severity(
                &issues,
                StarterValidationSeverity::Warning,
            )),
        ),
        ("field_id", json!(first_field)),
        ("request_ready", json!(false)),
    ]);

    emit_starter_observability_event(starter_observability_payload(
        "validation_blocked",
        "validate_draft",
        Some("missing_required_fields"),
        starter_observability_correlation_id(
            "validation_blocked",
            &starter_draft_observability_seed(draft, "validation_blocked"),
        ),
        metadata,
    ));
}

fn emit_starter_validation_summary(draft: &StarterTmsDraft) {
    emit_starter_observability_event(starter_observability_payload(
        "validation_summary",
        "validate_draft",
        None,
        starter_observability_correlation_id(
            "validation_summary",
            &starter_draft_observability_seed(draft, "validation_summary"),
        ),
        starter_draft_observability_metadata(draft),
    ));
}

fn starter_validation_issues(draft: &StarterTmsDraft) -> Vec<StarterValidationIssue> {
    let mut issues = Vec::new();

    for issue in [
        starter_required_blocker(draft, "customer_name", "Add the customer name."),
        starter_required_blocker(draft, "customer_contact", "Add the customer contact."),
        starter_required_blocker(draft, "load_reference", "Add a load reference."),
        starter_required_blocker(draft, "pickup_location", "Add the pickup location."),
        starter_required_blocker(draft, "pickup_date", "Add the pickup date."),
        starter_required_blocker(draft, "dropoff_location", "Add the drop-off location."),
        starter_required_blocker(draft, "delivery_date", "Add the delivery date."),
        starter_required_blocker(draft, "equipment", "Add the equipment type."),
        starter_required_blocker(draft, "commodity", "Add the commodity."),
        starter_required_blocker(draft, "weight", "Add the total weight."),
        starter_required_blocker(draft, "required_docs", "Add the required documents."),
    ]
    .into_iter()
    .flatten()
    {
        issues.push(issue);
    }

    if !draft.pickup_date.trim().is_empty() && !starter_date_has_iso_shape(&draft.pickup_date) {
        issues.push(StarterValidationIssue {
            section: StarterTmsSection::Route,
            field_id: Some("pickup_date"),
            field_label: "Pickup date",
            message: "Use a valid pickup date.",
            severity: StarterValidationSeverity::Blocker,
        });
    }

    if !draft.delivery_date.trim().is_empty() && !starter_date_has_iso_shape(&draft.delivery_date) {
        issues.push(StarterValidationIssue {
            section: StarterTmsSection::Route,
            field_id: Some("delivery_date"),
            field_label: "Delivery date",
            message: "Use a valid delivery date.",
            severity: StarterValidationSeverity::Blocker,
        });
    }

    if starter_date_has_iso_shape(&draft.pickup_date)
        && starter_date_has_iso_shape(&draft.delivery_date)
        && draft.delivery_date.as_str() < draft.pickup_date.as_str()
    {
        issues.push(StarterValidationIssue {
            section: StarterTmsSection::Route,
            field_id: Some("delivery_date"),
            field_label: "Delivery date",
            message: "Delivery date must be on or after pickup date.",
            severity: StarterValidationSeverity::Blocker,
        });
    }

    if !draft.weight.trim().is_empty() && starter_weight_value(&draft.weight).is_none() {
        issues.push(StarterValidationIssue {
            section: StarterTmsSection::Freight,
            field_id: Some("weight"),
            field_label: "Weight",
            message: "Use a positive weight, such as 41000 or 41,000 lb.",
            severity: StarterValidationSeverity::Blocker,
        });
    }

    if !draft.pickup_location.trim().is_empty()
        && !draft.dropoff_location.trim().is_empty()
        && draft.mileage.estimated_miles.is_none()
    {
        issues.push(StarterValidationIssue {
            section: StarterTmsSection::Route,
            field_id: Some("dropoff_location"),
            field_label: "Drop-off",
            message: "Estimate mileage before final submit.",
            severity: StarterValidationSeverity::Blocker,
        });
    }

    if !draft.pickup_location.trim().is_empty() && draft.pickup_selection.is_none() {
        issues.push(StarterValidationIssue {
            section: StarterTmsSection::Route,
            field_id: Some("pickup_location"),
            field_label: "Pickup",
            message: "Pickup was typed manually; confirm the place before final submit.",
            severity: StarterValidationSeverity::Warning,
        });
    }

    if !draft.dropoff_location.trim().is_empty() && draft.dropoff_selection.is_none() {
        issues.push(StarterValidationIssue {
            section: StarterTmsSection::Route,
            field_id: Some("dropoff_location"),
            field_label: "Drop-off",
            message: "Drop-off was typed manually; confirm the place before final submit.",
            severity: StarterValidationSeverity::Warning,
        });
    }

    if let Some(message) = starter_selected_rate_submission_blocker(draft) {
        issues.push(StarterValidationIssue {
            section: StarterTmsSection::Rate,
            field_id: Some("selected_rate_snapshot"),
            field_label: "Selected rate",
            message,
            severity: StarterValidationSeverity::Blocker,
        });
    }

    issues
}

fn starter_issue_count_by_severity(
    issues: &[StarterValidationIssue],
    severity: StarterValidationSeverity,
) -> usize {
    issues
        .iter()
        .filter(|issue| issue.severity == severity)
        .count()
}

fn starter_section_issue_count(
    issues: &[StarterValidationIssue],
    section: StarterTmsSection,
    severity: StarterValidationSeverity,
) -> usize {
    issues
        .iter()
        .filter(|issue| issue.section == section && issue.severity == severity)
        .count()
}

fn starter_field_primary_issue(
    issues: &[StarterValidationIssue],
    field_id: &'static str,
) -> Option<StarterValidationIssue> {
    issues
        .iter()
        .find(|issue| {
            issue.field_id == Some(field_id) && issue.severity == StarterValidationSeverity::Blocker
        })
        .or_else(|| issues.iter().find(|issue| issue.field_id == Some(field_id)))
        .cloned()
}

fn starter_first_blocker(issues: &[StarterValidationIssue]) -> Option<StarterValidationIssue> {
    issues
        .iter()
        .find(|issue| issue.severity == StarterValidationSeverity::Blocker)
        .cloned()
}

fn starter_draft_can_submit(draft: &StarterTmsDraft) -> bool {
    starter_first_blocker(&starter_validation_issues(draft)).is_none()
}

fn starter_load_create_action_disabled(
    draft: &StarterTmsDraft,
    create_state: StarterLoadCreateState,
    settings: &StarterSettingsResponse,
    settings_state: StarterSettingsState,
) -> bool {
    !starter_draft_can_submit(draft)
        || !starter_broker_readiness_ready(settings, settings_state)
        || matches!(
            create_state,
            StarterLoadCreateState::Submitting | StarterLoadCreateState::Created
        )
}

fn starter_submit_label(
    draft: &StarterTmsDraft,
    create_state: StarterLoadCreateState,
    settings: &StarterSettingsResponse,
    settings_state: StarterSettingsState,
) -> &'static str {
    match create_state {
        StarterLoadCreateState::Submitting => "Creating load",
        StarterLoadCreateState::Created => "Load created",
        StarterLoadCreateState::Idle | StarterLoadCreateState::Failed => {
            if !starter_broker_readiness_ready(settings, settings_state) {
                "Complete broker validation"
            } else if starter_draft_can_submit(draft) {
                "Create load"
            } else {
                "Complete required fields"
            }
        }
    }
}

fn starter_submit_readiness_message(
    draft: &StarterTmsDraft,
    settings: &StarterSettingsResponse,
    settings_state: StarterSettingsState,
) -> String {
    if !starter_broker_readiness_ready(settings, settings_state) {
        return "Broker validation needs attention before this load can be created.".to_string();
    }
    if let Some(message) = starter_selected_rate_submission_blocker(draft) {
        return message.to_string();
    }

    let issues = starter_validation_issues(draft);
    let blockers = starter_issue_count_by_severity(&issues, StarterValidationSeverity::Blocker);
    let warnings = starter_issue_count_by_severity(&issues, StarterValidationSeverity::Warning);

    match (blockers, warnings) {
        (0, 0) => "Ready to create a customer-safe load.".to_string(),
        (0, 1) => "Ready with 1 item to review.".to_string(),
        (0, count) => format!("Ready with {count} items to review."),
        (1, _) => "Needs 1 required item before create load is available.".to_string(),
        (count, _) => format!("Needs {count} required items before create load is available."),
    }
}

fn starter_submit_disabled_reason(
    draft: &StarterTmsDraft,
    create_state: StarterLoadCreateState,
    settings: &StarterSettingsResponse,
    settings_state: StarterSettingsState,
) -> String {
    match create_state {
        StarterLoadCreateState::Submitting => "Creating load now.".to_string(),
        StarterLoadCreateState::Created => {
            "Load created. Start another load when ready.".to_string()
        }
        StarterLoadCreateState::Idle | StarterLoadCreateState::Failed => {
            if !starter_broker_readiness_ready(settings, settings_state) {
                "Complete broker validation in Settings.".to_string()
            } else if let Some(issue) = starter_first_blocker(&starter_validation_issues(draft)) {
                format!("Next required item: {}.", issue.field_label)
            } else {
                "All required items are complete.".to_string()
            }
        }
    }
}

fn starter_issue_class(severity: StarterValidationSeverity) -> &'static str {
    match severity {
        StarterValidationSeverity::Blocker => "starter-field-issue starter-field-issue-blocker",
        StarterValidationSeverity::Warning => "starter-field-issue starter-field-issue-warning",
    }
}

fn starter_review_status(draft: &StarterTmsDraft, field_id: &'static str) -> &'static str {
    let issues = starter_validation_issues(draft);
    match starter_field_primary_issue(&issues, field_id).map(|issue| issue.severity) {
        Some(StarterValidationSeverity::Blocker) => "Missing",
        Some(StarterValidationSeverity::Warning) => "Check",
        None => "Ready",
    }
}

#[cfg(target_arch = "wasm32")]
fn focus_starter_tms_field(field_id: &'static str) {
    use wasm_bindgen::JsCast;

    let field_id = field_id.to_string();
    gloo_timers::callback::Timeout::new(0, move || {
        if let Some(element) = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id(&field_id))
            .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let _ = element.focus();
        }
    })
    .forget();
}

#[cfg(not(target_arch = "wasm32"))]
fn focus_starter_tms_field(_field_id: &'static str) {}

fn starter_storage_token(value: &str) -> String {
    let normalized = value
        .trim()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect::<String>();
    let trimmed = normalized.trim_matches('_');

    if trimmed.is_empty() {
        "unknown".to_string()
    } else {
        trimmed.to_string()
    }
}

fn starter_tms_draft_storage_key(user: Option<&TmsShellUser>) -> String {
    let company = user
        .and_then(|user| trimmed_or_none(user.company_name.as_deref()))
        .unwrap_or_else(|| "Workspace".to_string());
    let account = user
        .and_then(|user| {
            trimmed_or_none(user.id.as_deref())
                .or_else(|| trimmed_or_none(user.email.as_deref()))
                .or_else(|| trimmed_or_none(user.display_name.as_deref()))
        })
        .unwrap_or_else(|| "signed-in".to_string());

    format!(
        "sabertms:starter-tms:draft:v1:{}:{}",
        starter_storage_token(&company),
        starter_storage_token(&account)
    )
}

fn starter_review_value(value: &str) -> String {
    let value = value.trim();
    if value.is_empty() {
        "Not added".to_string()
    } else {
        value.to_string()
    }
}

fn starter_review_field_rows(draft: &StarterTmsDraft) -> Vec<StarterReviewFieldRow> {
    vec![
        StarterReviewFieldRow {
            field_id: "customer_name",
            label: "Customer",
            value: starter_review_value(&draft.customer_name),
        },
        StarterReviewFieldRow {
            field_id: "customer_contact",
            label: "Customer contact",
            value: starter_review_value(&draft.customer_contact),
        },
        StarterReviewFieldRow {
            field_id: "load_reference",
            label: "Reference",
            value: starter_review_value(&draft.load_reference),
        },
        StarterReviewFieldRow {
            field_id: "pickup_location",
            label: "Pickup",
            value: starter_review_value(&draft.pickup_location),
        },
        StarterReviewFieldRow {
            field_id: "pickup_date",
            label: "Pickup date",
            value: starter_review_value(&draft.pickup_date),
        },
        StarterReviewFieldRow {
            field_id: "dropoff_location",
            label: "Drop-off",
            value: starter_review_value(&draft.dropoff_location),
        },
        StarterReviewFieldRow {
            field_id: "delivery_date",
            label: "Delivery date",
            value: starter_review_value(&draft.delivery_date),
        },
        StarterReviewFieldRow {
            field_id: "equipment",
            label: "Equipment",
            value: starter_review_value(&draft.equipment),
        },
        StarterReviewFieldRow {
            field_id: "commodity",
            label: "Commodity",
            value: starter_review_value(&draft.commodity),
        },
        StarterReviewFieldRow {
            field_id: "weight",
            label: "Weight",
            value: starter_review_value(&draft.weight),
        },
        StarterReviewFieldRow {
            field_id: "required_docs",
            label: "Required docs",
            value: starter_document_checklist_review_value(&draft.required_docs),
        },
        StarterReviewFieldRow {
            field_id: "dropoff_location",
            label: "Mileage",
            value: draft.mileage.label.clone(),
        },
    ]
}

fn starter_review_rows(draft: &StarterTmsDraft) -> Vec<(&'static str, String)> {
    starter_review_field_rows(draft)
        .into_iter()
        .map(|row| (row.label, row.value))
        .collect()
}

fn starter_validation_summary_copy(blocker_count: usize, warning_count: usize) -> &'static str {
    if blocker_count > 0 {
        "Complete the required items before the draft can be submitted."
    } else if warning_count > 0 {
        "The draft can move forward, but review the warnings first."
    } else {
        "The draft is ready to create through the production load workflow."
    }
}

fn starter_section_badge_label(
    issues: &[StarterValidationIssue],
    section: StarterTmsSection,
) -> Option<String> {
    let blockers = starter_section_issue_count(issues, section, StarterValidationSeverity::Blocker);
    let warnings = starter_section_issue_count(issues, section, StarterValidationSeverity::Warning);

    if blockers > 0 {
        Some(format!("{blockers} required"))
    } else if warnings > 0 {
        Some(format!("{warnings} check"))
    } else {
        None
    }
}

fn starter_submit_ready_notice() -> StarterDraftNotice {
    starter_draft_notice_message(
        StarterDraftNoticeKind::Success,
        "Draft is ready. Create load will use the production Loads workflow.",
    )
}

fn starter_blocked_submit_notice() -> StarterDraftNotice {
    starter_draft_notice_message(
        StarterDraftNoticeKind::Error,
        "Complete the required items before submitting the draft.",
    )
}

fn starter_broker_validation_blocked_notice() -> StarterDraftNotice {
    starter_draft_notice_message(
        StarterDraftNoticeKind::Error,
        "Enter broker validation, KYC, and MC requirements before creating your first Saber Launch load.",
    )
}

fn starter_load_create_submitting_notice() -> StarterDraftNotice {
    starter_draft_notice_message(
        StarterDraftNoticeKind::Info,
        "Creating the load in your company workspace.",
    )
}

fn starter_load_create_failure_notice(status: u16) -> StarterDraftNotice {
    let message = match status {
        400 => "Check the highlighted draft values and try again.",
        401 => "Your session expired. Sign in again before creating the load.",
        402 => "Saber Launch access is required before creating a load.",
        403 => "Complete broker validation, KYC, and MC requirements before creating a load.",
        409 => {
            "A load with this reference already exists. Update the reference before trying again."
        }
        429 => "Too many create attempts. Wait a moment and try again.",
        500..=599 => "Load creation is temporarily unavailable. Your draft is still here.",
        _ => "Load creation could not finish. Your draft is still here.",
    };

    starter_draft_notice_message(StarterDraftNoticeKind::Error, message)
}

fn starter_customer_safe_load_status(status: &str) -> &'static str {
    match starter_customer_safe_lifecycle_state(status) {
        "draft" => "Draft",
        "submitted" => "Submitted",
        "booked" => "Booked",
        "in_progress" => "In progress",
        "delivered" => "Delivered",
        "canceled" => "Canceled",
        _ => "Created",
    }
}

fn starter_customer_safe_lifecycle_state(status: &str) -> &'static str {
    match status
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "draft" => "draft",
        "submitted" | "queued" | "accepted" | "tendered" => "submitted",
        "booked" | "assigned" | "covered" => "booked",
        "in_progress" | "in_transit" | "picked_up" | "dispatched" | "en_route" | "loading" => {
            "in_progress"
        }
        "delivered" | "completed" | "closed" => "delivered",
        "canceled" | "cancelled" | "voided" => "canceled",
        _ => "created",
    }
}

fn starter_load_statuses_state_for_response(
    response: &StarterLoadStatusesResponse,
) -> StarterLoadStatusesState {
    if response.empty || response.statuses.is_empty() {
        StarterLoadStatusesState::Empty
    } else {
        StarterLoadStatusesState::Ready
    }
}

fn starter_load_statuses_count_label(count: usize) -> String {
    match count {
        0 => "No status records".to_string(),
        1 => "1 status record".to_string(),
        count => format!("{count} status records"),
    }
}

fn starter_status_lifecycle_badge(state: &str) -> &'static str {
    match state.trim() {
        "draft" => "Draft",
        "submitted" => "Submitted",
        "booked" => "Booked",
        "in_progress" => "In progress",
        "delivered" => "Delivered",
        "canceled" => "Canceled",
        _ => "Created",
    }
}

fn starter_load_summary_state_for_response(
    response: &StarterLoadSummaryResponse,
) -> StarterLoadSummaryState {
    if response.empty || response.loads.is_empty() {
        StarterLoadSummaryState::Empty
    } else {
        StarterLoadSummaryState::Ready
    }
}

fn starter_home_summary_state_for_response(
    response: &StarterHomeSummaryResponse,
) -> StarterHomeSummaryState {
    if response.partial_failure {
        StarterHomeSummaryState::Degraded
    } else if response.empty && response.recent_loads.is_empty() && response.created_load_count == 0
    {
        StarterHomeSummaryState::Empty
    } else {
        StarterHomeSummaryState::Ready
    }
}

fn starter_home_summary_state_label(state: StarterHomeSummaryState) -> &'static str {
    match state {
        StarterHomeSummaryState::Loading => "Checking",
        StarterHomeSummaryState::Empty => "Start here",
        StarterHomeSummaryState::Ready => "Ready",
        StarterHomeSummaryState::Degraded => "Needs attention",
        StarterHomeSummaryState::Failed => "Try again",
    }
}

fn starter_home_summary_count_label(response: &StarterHomeSummaryResponse) -> String {
    match response.created_load_count {
        0 => "No created loads".to_string(),
        1 => "1 created load".to_string(),
        count => format!("{count} created loads"),
    }
}

fn starter_load_summary_count_label(count: usize) -> String {
    match count {
        0 => "No created loads".to_string(),
        1 => "1 created load".to_string(),
        count => format!("{count} created loads"),
    }
}

fn starter_load_summary_state_label(state: StarterLoadSummaryState) -> &'static str {
    match state {
        StarterLoadSummaryState::Loading => "Checking",
        StarterLoadSummaryState::Empty => "No loads yet",
        StarterLoadSummaryState::Ready => "Ready",
        StarterLoadSummaryState::Failed => "Try again",
    }
}

fn unified_current_load_actions() -> Vec<&'static str> {
    vec![
        "Open",
        "Edit draft",
        "Generate packet",
        "Push to STLoads",
        "Track status",
    ]
}

fn unified_current_load_status<'a>(
    load: &StarterLoadSummaryItem,
    statuses: &'a StarterLoadStatusesResponse,
) -> Option<&'a StarterLoadStatusItem> {
    let load_id = load.id.trim();
    let load_number = load.load_number.trim();
    statuses.statuses.iter().find(|status| {
        (!load_id.is_empty() && status.id.trim() == load_id)
            || (!load_number.is_empty() && status.load_number.trim() == load_number)
    })
}

fn unified_current_load_mileage_label(draft: &StarterTmsDraft) -> String {
    draft
        .mileage
        .estimated_miles
        .as_deref()
        .and_then(|miles| trimmed_or_none(Some(miles)))
        .map(|miles| format!("{miles} mi"))
        .unwrap_or_else(|| "Mileage pending".to_string())
}

fn unified_current_load_rate_readiness(
    draft: &StarterTmsDraft,
    rates: &StarterRatesResponse,
) -> String {
    let requirement = if rates.configuration.rate_confirmation_required {
        "Required"
    } else {
        "Optional"
    };

    match starter_rates_quote_miles(draft)
        .and_then(|miles| starter_rates_quote_total_cents(&rates.configuration, miles))
    {
        Some(total) => format!(
            "{requirement} - {} quote ready",
            starter_money_label(total, &rates.configuration.currency)
        ),
        None => format!("{requirement} - mileage needed"),
    }
}

fn unified_current_load_document_readiness(
    load_id: &str,
    draft: &StarterTmsDraft,
    documents: &StarterDocumentsResponse,
) -> String {
    let selected = starter_freight_packet_documents(&draft.required_docs).len();
    let uploaded = documents
        .documents
        .iter()
        .filter(|document| document.load_id.trim() == load_id.trim())
        .count();

    match (selected, uploaded) {
        (0, 0) => "No documents selected".to_string(),
        (selected, 0) => format!("Selected {selected}, none uploaded"),
        (selected, uploaded) => format!("Selected {selected}, uploaded {uploaded}"),
    }
}

fn unified_current_load_rows(
    summary: &StarterLoadSummaryResponse,
    statuses: &StarterLoadStatusesResponse,
    draft: &StarterTmsDraft,
    rates: &StarterRatesResponse,
    documents: &StarterDocumentsResponse,
) -> Vec<UnifiedCurrentLoadRow> {
    summary
        .loads
        .iter()
        .map(|load| {
            let status = unified_current_load_status(load, statuses);
            let load_number = starter_home_text(&load.load_number, "Created load");
            let reference = starter_home_text(&load.customer_reference, &load_number);
            let id = starter_home_text(&load.id, &load_number);
            UnifiedCurrentLoadRow {
                id: id.clone(),
                load_number,
                reference,
                origin: starter_home_text(&load.pickup_summary, "Pickup pending"),
                destination: starter_home_text(&load.dropoff_summary, "Drop-off pending"),
                equipment: starter_home_text(&draft.equipment, "Equipment pending"),
                status: status
                    .map(|status| starter_home_text(&status.status, "Created"))
                    .unwrap_or_else(|| starter_home_text(&load.status, "Created")),
                mileage: unified_current_load_mileage_label(draft),
                rate_readiness: unified_current_load_rate_readiness(draft, rates),
                document_readiness: unified_current_load_document_readiness(&id, draft, documents),
                last_updated: status
                    .map(|status| starter_home_text(&status.updated_at, "Update time unavailable"))
                    .unwrap_or_else(|| {
                        starter_home_text(&load.created_at, "Update time unavailable")
                    }),
                next_action: starter_home_text(
                    &load.next_action,
                    "Continue from this Saber TMS shell.",
                ),
            }
        })
        .collect()
}

fn unified_current_load_action_target(
    action: &str,
) -> (
    UnifiedTmsModuleId,
    StarterTmsWorkspaceArea,
    StarterTmsSection,
) {
    match action {
        "Edit draft" => (
            UnifiedTmsModuleId::NewLoad,
            StarterTmsWorkspaceArea::Build,
            StarterTmsSection::BuildLoad,
        ),
        "Generate packet" => (
            UnifiedTmsModuleId::Documents,
            StarterTmsWorkspaceArea::Retention,
            StarterTmsSection::Docs,
        ),
        "Push to STLoads" => (
            UnifiedTmsModuleId::LoadBoards,
            StarterTmsWorkspaceArea::Push,
            StarterTmsSection::Review,
        ),
        "Track status" => (
            UnifiedTmsModuleId::Tracking,
            StarterTmsWorkspaceArea::Tracking,
            StarterTmsSection::Review,
        ),
        _ => (
            UnifiedTmsModuleId::Loads,
            StarterTmsWorkspaceArea::Loads,
            StarterTmsSection::Review,
        ),
    }
}

fn starter_status_lifecycle_state_label(state: StarterLoadStatusesState) -> &'static str {
    match state {
        StarterLoadStatusesState::Loading => "Checking",
        StarterLoadStatusesState::Empty => "No status records",
        StarterLoadStatusesState::Ready => "Ready",
        StarterLoadStatusesState::Failed => "Try again",
    }
}

fn starter_status_lifecycle_mode_label(mutation_allowed: bool) -> &'static str {
    if mutation_allowed {
        "Customer updates"
    } else {
        "Support managed"
    }
}

fn starter_settings_text_value(value: Option<&str>) -> String {
    value.unwrap_or_default().trim().to_string()
}

fn starter_settings_optional_value(value: &str) -> Option<String> {
    trimmed_or_none(Some(value))
}

fn starter_settings_state_label(state: StarterSettingsState) -> &'static str {
    match state {
        StarterSettingsState::Loading => "Checking",
        StarterSettingsState::Ready => "Ready",
        StarterSettingsState::Saving => "Saving",
        StarterSettingsState::Saved => "Saved",
        StarterSettingsState::Failed => "Try again",
    }
}

fn starter_rates_state_label(state: StarterRatesState) -> &'static str {
    match state {
        StarterRatesState::Loading => "Checking",
        StarterRatesState::Ready => "Ready",
        StarterRatesState::Saving => "Saving",
        StarterRatesState::Saved => "Saved",
        StarterRatesState::Failed => "Try again",
    }
}

fn starter_new_load_rate_selector_state_label(state: NewLoadRateSelectorState) -> &'static str {
    match state {
        NewLoadRateSelectorState::Loading => "Loading rates",
        NewLoadRateSelectorState::Ready => "Matching rates",
        NewLoadRateSelectorState::NoMatch => "No matching rates",
        NewLoadRateSelectorState::Denied => "Rate access denied",
        NewLoadRateSelectorState::Stale => "Refresh rates",
        NewLoadRateSelectorState::Unavailable => "Rates unavailable",
    }
}

fn starter_new_load_rate_keyboard_hint() -> &'static str {
    "Type to search rates. Use Arrow Up and Arrow Down to move through results, Enter to choose, and Escape to clear."
}

fn starter_new_load_rate_disposition_label(disposition: NewLoadRateDisposition) -> &'static str {
    match disposition {
        NewLoadRateDisposition::SelectedRate => "Use selected rate",
        NewLoadRateDisposition::NoMatchingRate => "No matching rate",
        NewLoadRateDisposition::SpotRateRequest => "Request/enter spot rate",
    }
}

fn starter_new_load_rate_disposition_audit_key(
    disposition: NewLoadRateDisposition,
) -> &'static str {
    match disposition {
        NewLoadRateDisposition::SelectedRate => "new_load_rate_use_selected",
        NewLoadRateDisposition::NoMatchingRate => "new_load_rate_no_match",
        NewLoadRateDisposition::SpotRateRequest => "new_load_rate_spot_request",
    }
}

fn starter_new_load_rate_can_use_selected(
    state: NewLoadRateSelectorState,
    selected_rate_id: Option<&str>,
) -> bool {
    state == NewLoadRateSelectorState::Ready && selected_rate_id.is_some()
}

fn starter_new_load_rate_can_mark_no_match(state: NewLoadRateSelectorState) -> bool {
    matches!(
        state,
        NewLoadRateSelectorState::Ready | NewLoadRateSelectorState::NoMatch
    )
}

fn starter_new_load_rate_spot_entry_allowed(rates: &StarterRatesResponse) -> bool {
    let _manual_rate_permission_available = rates.write_enabled;
    false
}

fn starter_new_load_rate_disposition_status(
    disposition: Option<NewLoadRateDisposition>,
    selected_rate_id: Option<&str>,
    spot_allowed: bool,
) -> String {
    match disposition {
        Some(NewLoadRateDisposition::SelectedRate) => selected_rate_id
            .map(|rate_id| format!("Selected saved rate {rate_id}."))
            .unwrap_or_else(|| "Choose a saved approved active rate first.".to_string()),
        Some(NewLoadRateDisposition::NoMatchingRate) => {
            "This load is marked as having no matching saved master rate.".to_string()
        }
        Some(NewLoadRateDisposition::SpotRateRequest) if spot_allowed => {
            "Spot rate request is available through the audited spot workflow.".to_string()
        }
        Some(NewLoadRateDisposition::SpotRateRequest) => {
            "Spot rate entry requires a permissioned audited backend route before manual pricing can be entered.".to_string()
        }
        None => "Choose how this load should proceed when matching rates are reviewed.".to_string(),
    }
}

fn starter_new_load_rate_draft_handoff_state_label(
    state: NewLoadRateDraftHandoffState,
) -> &'static str {
    match state {
        NewLoadRateDraftHandoffState::Idle => "Ready for draft handoff",
        NewLoadRateDraftHandoffState::Saving => "Saving draft rate",
        NewLoadRateDraftHandoffState::Saved => "Draft rate saved",
        NewLoadRateDraftHandoffState::Denied => "Rate draft permission required",
        NewLoadRateDraftHandoffState::Failed => "Draft rate save failed",
    }
}

fn starter_new_load_rate_draft_handoff_allowed(rates: &StarterRatesResponse) -> bool {
    rates.write_enabled
}

fn starter_new_load_rate_handoff_sell_amount(
    draft: &StarterTmsDraft,
    rates: &StarterRatesResponse,
) -> Option<String> {
    draft
        .selected_rate_snapshot
        .as_ref()
        .and_then(|snapshot| snapshot.pricing_snapshot.sell_amount.clone())
        .or_else(|| {
            starter_rates_quote_miles(draft)
                .and_then(|miles| starter_rates_quote_total_cents(&rates.configuration, miles))
                .map(|cents| format!("{}.{:02}", cents / 100, cents % 100))
        })
}

fn starter_new_load_rate_handoff_currency(
    draft: &StarterTmsDraft,
    rates: &StarterRatesResponse,
) -> Option<String> {
    draft
        .selected_rate_snapshot
        .as_ref()
        .and_then(|snapshot| snapshot.pricing_snapshot.currency.clone())
        .or_else(|| trimmed_or_none(Some(&rates.configuration.currency)))
}

fn starter_new_load_rate_draft_handoff_payload(
    draft: &StarterTmsDraft,
    rates: &StarterRatesResponse,
    actor: &str,
) -> Option<NewLoadRateDraftHandoffPayload> {
    let customer_name = trimmed_or_none(Some(&draft.customer_name))?;
    let origin = trimmed_or_none(Some(&draft.pickup_location))?;
    let destination = trimmed_or_none(Some(&draft.dropoff_location))?;
    let equipment = trimmed_or_none(Some(&draft.equipment))?;
    let sell_amount = starter_new_load_rate_handoff_sell_amount(draft, rates)?;
    let evidence = draft
        .selected_rate_snapshot
        .as_ref()
        .map(|snapshot| {
            format!(
                "New Load draft handoff from selected rate {} v{} by {} at {}",
                snapshot.immutable_rate_id,
                snapshot.version.unwrap_or_default(),
                snapshot.selected_actor,
                snapshot.selected_at
            )
        })
        .unwrap_or_else(|| {
            format!(
                "New Load draft handoff from load {} by {}",
                draft.load_reference.trim(),
                actor.trim()
            )
        });
    Some(NewLoadRateDraftHandoffPayload {
        customer_name: Some(customer_name),
        carrier_name: trimmed_or_none(Some(&draft.carrier_name)).or_else(|| {
            draft
                .selected_rate_snapshot
                .as_ref()
                .and_then(|snapshot| snapshot.carrier_name.clone())
        }),
        origin: Some(origin),
        destination: Some(destination),
        equipment: Some(equipment),
        mode: trimmed_or_none(Some(&draft.mode)),
        service_level: trimmed_or_none(Some(&draft.service_level)),
        currency: starter_new_load_rate_handoff_currency(draft, rates),
        sell_amount: Some(sell_amount),
        cost_amount: draft
            .selected_rate_snapshot
            .as_ref()
            .and_then(|snapshot| snapshot.pricing_snapshot.cost_amount.clone()),
        effective_date: trimmed_or_none(Some(&draft.pickup_date)).or_else(|| {
            draft
                .selected_rate_snapshot
                .as_ref()
                .and_then(|snapshot| snapshot.effective_window.effective_date.clone())
        }),
        expiration_date: draft
            .selected_rate_snapshot
            .as_ref()
            .and_then(|snapshot| snapshot.effective_window.expiration_date.clone()),
        approval_state: "draft".to_string(),
        effective_status: "draft".to_string(),
        notes: Some(format!(
            "{evidence}; carrier={}; service={}; commodity={}; source=New Load Rate Task 7",
            draft.carrier_name.trim(),
            draft.service_level.trim(),
            draft.commodity.trim()
        )),
        reason: Some("new_load_rate_draft_handoff".to_string()),
    })
}

fn starter_new_load_rate_draft_handoff_blocker(
    draft: &StarterTmsDraft,
    rates: &StarterRatesResponse,
) -> Option<&'static str> {
    if !starter_new_load_rate_draft_handoff_allowed(rates) {
        return Some("Finance rate write permission is required.");
    }
    if starter_new_load_rate_draft_handoff_payload(draft, rates, "Signed in").is_none() {
        return Some("Add customer, lane, equipment, pricing, and effective date before saving a draft rate.");
    }
    None
}

fn starter_new_load_rate_draft_handoff_idempotency_key(
    payload: &NewLoadRateDraftHandoffPayload,
) -> String {
    let seed = serde_json::to_string(payload).unwrap_or_default();
    format!(
        "new-load-rate-draft:{:016x}",
        starter_hash_token(&seed)
    )
}

fn starter_team_state_label(state: StarterTeamState) -> &'static str {
    match state {
        StarterTeamState::Loading => "Checking",
        StarterTeamState::Ready => "Ready",
        StarterTeamState::Failed => "Try again",
    }
}

fn starter_support_state_label(state: StarterSupportState) -> &'static str {
    match state {
        StarterSupportState::Loading => "Checking",
        StarterSupportState::Ready => "Ready",
        StarterSupportState::Failed => "Try again",
    }
}

fn starter_plan_usage_state_label(state: StarterPlanUsageState) -> &'static str {
    match state {
        StarterPlanUsageState::Loading => "Checking",
        StarterPlanUsageState::Ready => "Ready",
        StarterPlanUsageState::Failed => "Try again",
    }
}

fn starter_document_retention_state_label(state: StarterDocumentRetentionState) -> &'static str {
    match state {
        StarterDocumentRetentionState::Loading => "Checking",
        StarterDocumentRetentionState::Ready => "Ready",
        StarterDocumentRetentionState::Failed => "Try again",
    }
}

fn starter_plan_limit_value(limit: &StarterPlanLimit) -> String {
    if !limit.enabled {
        return "Not included".to_string();
    }
    format!("{} of {}", limit.used.max(0), limit.limit.max(0))
}

fn starter_plan_limit_state_label(limit: &StarterPlanLimit) -> &'static str {
    match limit.state.as_str() {
        "ok" => "Available",
        "near_limit" => "Near limit",
        "at_limit" => "At limit",
        "not_enabled" => "Not included",
        _ if !limit.enabled => "Not included",
        _ => "Managed",
    }
}

fn starter_plan_entitlement_label(usage: &StarterPlanUsageResponse) -> &'static str {
    if usage.admin_build_access {
        return "Internal preview";
    }

    match usage.entitlement_state.trim().to_ascii_lowercase().as_str() {
        "active" => "Active",
        "trialing" => "Trial active",
        "inactive" | "expired" | "none" | "" => "Plan needed",
        _ => "Plan needed",
    }
}

fn starter_plan_trial_label(usage: &StarterPlanUsageResponse) -> String {
    if usage.admin_build_access {
        return "Internal preview".to_string();
    }

    match usage.trial.status.trim().to_ascii_lowercase().as_str() {
        "active" => {
            let remaining = usage.trial.days_remaining.max(0);
            if remaining == 1 {
                "Trial ends today".to_string()
            } else {
                format!("{remaining} days left")
            }
        }
        "expired" => "Trial expired".to_string(),
        "subscribed" => "Subscribed".to_string(),
        "upgrade_required" => "Upgrade required".to_string(),
        _ => {
            let days = if usage.trial.days > 0 {
                usage.trial.days
            } else {
                7
            };
            format!("{days}-day trial")
        }
    }
}

fn starter_plan_upgrade_required(usage: &StarterPlanUsageResponse) -> bool {
    usage.upgrade_required || usage.trial.upgrade_required
}

fn starter_plan_upgrade_message(usage: &StarterPlanUsageResponse) -> &'static str {
    if starter_plan_upgrade_required(usage) {
        "Your 7-day Saber Launch trial has ended. Upgrade to continue creating loads and estimating mileage."
    } else if usage.trial.status.trim().eq_ignore_ascii_case("active") {
        "Saber Launch is active during the 7-day trial. Checkout is ready when you want to keep access after day 7."
    } else {
        "Saber Launch billing is ready for this account."
    }
}

fn starter_plan_upgrade_action_label(
    usage: &StarterPlanUsageResponse,
    checkout_state: StarterBillingCheckoutState,
) -> &'static str {
    match checkout_state {
        StarterBillingCheckoutState::Starting => "Opening checkout",
        StarterBillingCheckoutState::Failed => "Retry",
        StarterBillingCheckoutState::Idle if starter_plan_upgrade_required(usage) => "Manage plan",
        StarterBillingCheckoutState::Idle => "Manage plan",
    }
}

fn starter_plan_upgrade_disabled(
    usage: &StarterPlanUsageResponse,
    checkout_state: StarterBillingCheckoutState,
) -> bool {
    checkout_state == StarterBillingCheckoutState::Starting || !usage.billing_available
}

fn starter_plan_tier_state_label(tier: &StarterPlanTier) -> &'static str {
    if tier.active && tier.enabled {
        return "Active";
    }
    match tier.state.trim().to_ascii_lowercase().as_str() {
        "locked" => "Locked",
        "coming_soon" => "Coming soon",
        "active" if tier.enabled => "Active",
        _ if !tier.enabled => "Locked",
        _ => "Managed",
    }
}

fn starter_plan_reset_label(reset: &str) -> &'static str {
    match reset.trim().to_ascii_lowercase().as_str() {
        "monthly" => "Renews monthly",
        "subscription_period" => "Renews with plan",
        "not_applicable" | "" => "Starter detail",
        _ => "Managed",
    }
}

fn starter_plan_usage_heading(usage: &StarterPlanUsageResponse) -> String {
    if usage.admin_build_access {
        return "Internal preview".to_string();
    }
    if let Some(label) = trimmed_or_none(Some(&usage.plan_label)) {
        return format!("{label} plan");
    }
    match usage
        .plan
        .as_deref()
        .and_then(|plan| trimmed_or_none(Some(plan)))
    {
        Some(plan) => format!("{} plan", starter_title_case(&plan)),
        None => "Starter plan".to_string(),
    }
}

fn starter_clear_label(create_state: StarterLoadCreateState) -> &'static str {
    match create_state {
        StarterLoadCreateState::Created => "Build another load",
        _ => "Clear",
    }
}

fn starter_title_case(value: &str) -> String {
    let mut chars = value.trim().chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    format!(
        "{}{}",
        first.to_uppercase().collect::<String>(),
        chars.as_str().to_lowercase()
    )
}

fn starter_plan_policy_value(policy: &StarterPlanPolicy) -> String {
    let value = policy.value.trim();
    if value.is_empty() {
        "Plan managed".to_string()
    } else {
        value.to_string()
    }
}

fn starter_document_retention_window(retention: &StarterDocumentRetentionResponse) -> String {
    let value = retention.retention.retention_window.trim();
    if value.is_empty() {
        STARTER_DOCUMENT_RETENTION_WINDOW_FALLBACK.to_string()
    } else {
        value.to_string()
    }
}

fn starter_document_policy_state(value: &str) -> String {
    let value = value.trim();
    if value.is_empty() {
        "Not included".to_string()
    } else if value.contains("not_applicable") {
        "Not part of Starter".to_string()
    } else if value.contains("not_enabled") {
        "Not included".to_string()
    } else if value.contains("no_stored") {
        "No stored files".to_string()
    } else {
        starter_title_case(&value.replace('_', " "))
    }
}

fn starter_rates_update_payload(rates: &StarterRatesResponse) -> StarterRatesUpdatePayload {
    let mut configuration = rates.configuration.clone();
    configuration.pricing_mode = configuration.pricing_mode.trim().to_string();
    configuration.currency = configuration.currency.trim().to_ascii_uppercase();
    configuration.accessorial_policy = configuration.accessorial_policy.trim().to_string();
    let quote_terms = configuration.customer_quote_terms.clone();
    configuration.customer_quote_terms = quote_terms
        .as_deref()
        .and_then(starter_settings_optional_value);
    StarterRatesUpdatePayload { configuration }
}

fn starter_rates_update_blocker(payload: &StarterRatesUpdatePayload) -> Option<&'static str> {
    let config = &payload.configuration;
    if !matches!(
        config.pricing_mode.as_str(),
        "manual_quote" | "per_mile" | "minimum_plus_mileage"
    ) {
        return Some("Choose a rate mode.");
    }
    if !matches!(config.currency.as_str(), "USD" | "CAD") {
        return Some("Choose USD or CAD.");
    }
    if config.pricing_mode != "manual_quote" && config.linehaul_rate_cents_per_mile <= 0 {
        return Some("Add a per-mile linehaul rate.");
    }
    if config.linehaul_rate_cents_per_mile < 0 || config.linehaul_rate_cents_per_mile > 100_000 {
        return Some("Linehaul rate is outside the allowed range.");
    }
    if config.minimum_charge_cents < 0 || config.minimum_charge_cents > 100_000_000 {
        return Some("Minimum charge is outside the allowed range.");
    }
    if config.fuel_surcharge_basis_points < 0 || config.fuel_surcharge_basis_points > 10_000 {
        return Some("Fuel surcharge must be between 0% and 100%.");
    }
    if !matches!(
        config.accessorial_policy.as_str(),
        "approval_required" | "pass_through" | "included"
    ) {
        return Some("Choose an accessorial policy.");
    }
    if !(1..=90).contains(&config.quote_expiration_days) {
        return Some("Quote expiration must be 1 to 90 days.");
    }
    if config
        .customer_quote_terms
        .as_deref()
        .is_some_and(|terms| terms.len() > 500 || terms.contains('<') || terms.contains('>'))
    {
        return Some("Quote terms are too long.");
    }
    None
}

fn starter_rates_idempotency_key(payload: &StarterRatesUpdatePayload) -> String {
    let seed = serde_json::to_string(payload).unwrap_or_default();
    format!("starter-rates:{:016x}", starter_hash_token(&seed))
}

fn starter_new_load_rate_lookup_route(draft: &StarterTmsDraft, query: &str) -> String {
    let mut params = vec![
        ("effective_status", "active".to_string()),
        ("approval_state", "approved".to_string()),
        ("limit", "25".to_string()),
    ];
    starter_push_rate_lookup_param(&mut params, "customer", Some(&draft.customer_name));
    starter_push_rate_lookup_param(&mut params, "carrier", Some(&draft.carrier_name));
    starter_push_rate_lookup_param(
        &mut params,
        "origin",
        Some(&draft.pickup_location),
    );
    starter_push_rate_lookup_param(
        &mut params,
        "destination",
        Some(&draft.dropoff_location),
    );
    starter_push_rate_lookup_param(
        &mut params,
        "lane",
        starter_new_load_rate_lane(draft).as_deref(),
    );
    starter_push_rate_lookup_param(
        &mut params,
        "lane_direction",
        starter_new_load_rate_lane_direction(draft).as_deref(),
    );
    starter_push_rate_lookup_param(&mut params, "mode", Some(&draft.mode));
    starter_push_rate_lookup_param(&mut params, "equipment", Some(&draft.equipment));
    starter_push_rate_lookup_param(&mut params, "service_level", Some(&draft.service_level));
    starter_push_rate_lookup_param(&mut params, "commodity", Some(&draft.commodity));
    if starter_new_load_rate_hazmat_context(draft) {
        params.push(("hazmat", "true".to_string()));
    }
    starter_push_rate_lookup_param(&mut params, "pickup_date", Some(&draft.pickup_date));
    starter_push_rate_lookup_param(&mut params, "delivery_date", Some(&draft.delivery_date));
    starter_push_rate_lookup_param(
        &mut params,
        "effective_on",
        starter_new_load_rate_effective_on(draft).as_deref(),
    );
    starter_push_rate_lookup_param(&mut params, "q", Some(query));
    let query = params
        .into_iter()
        .map(|(key, value)| format!("{key}={}", urlencoding::encode(&value)))
        .collect::<Vec<_>>()
        .join("&");
    format!("{NEW_LOAD_RATE_LOOKUP_ROUTE}?{query}")
}

fn starter_quote_rate_lookup_route(draft: &StarterTmsDraft, query: &str) -> String {
    let mut params = vec![
        ("effective_status", "active".to_string()),
        ("approval_state", "approved".to_string()),
        ("limit", "25".to_string()),
    ];
    starter_push_rate_lookup_param(&mut params, "customer", Some(&draft.customer_name));
    starter_push_rate_lookup_param(
        &mut params,
        "lane",
        starter_new_load_rate_lane(draft).as_deref(),
    );
    starter_push_rate_lookup_param(&mut params, "mode", Some(&draft.mode));
    starter_push_rate_lookup_param(&mut params, "equipment", Some(&draft.equipment));
    starter_push_rate_lookup_param(&mut params, "service_level", Some(&draft.service_level));
    starter_push_rate_lookup_param(
        &mut params,
        "effective_on",
        starter_new_load_rate_effective_on(draft).as_deref(),
    );
    starter_push_rate_lookup_param(&mut params, "q", Some(query));
    let query = params
        .into_iter()
        .map(|(key, value)| format!("{key}={}", urlencoding::encode(&value)))
        .collect::<Vec<_>>()
        .join("&");
    format!("{QUOTE_RATE_LOOKUP_ROUTE}?{query}")
}

fn starter_quote_selected_rate_snapshot(
    rate: &NewLoadRateOption,
    selected_actor: &str,
    selected_at: &str,
) -> Option<StarterSelectedRateSnapshot> {
    starter_selected_rate_snapshot(rate, selected_actor, selected_at)
}

fn quote_rate_selection_context() -> &'static [&'static str] {
    &[
        "Quote builder rate selector",
        "route-backed eligible active approved rates",
        "selected_rate_version_preserved",
        "no_match",
        "multi_match",
        "expired_match",
        "stale_version",
        "permission_redacted",
    ]
}

fn starter_push_rate_lookup_param(
    params: &mut Vec<(&'static str, String)>,
    key: &'static str,
    value: Option<&str>,
) {
    if let Some(value) = value.and_then(|value| trimmed_or_none(Some(value))) {
        params.push((key, value));
    }
}

fn starter_new_load_rate_lane(draft: &StarterTmsDraft) -> Option<String> {
    let origin = trimmed_or_none(Some(&draft.pickup_location))?;
    let destination = trimmed_or_none(Some(&draft.dropoff_location))?;
    Some(format!("{origin} {destination}"))
}

fn starter_new_load_rate_lane_direction(draft: &StarterTmsDraft) -> Option<String> {
    let origin = trimmed_or_none(Some(&draft.pickup_location))?;
    let destination = trimmed_or_none(Some(&draft.dropoff_location))?;
    Some(format!("{origin}->{destination}"))
}

fn starter_new_load_rate_effective_on(draft: &StarterTmsDraft) -> Option<String> {
    trimmed_or_none(Some(&draft.pickup_date))
        .or_else(|| trimmed_or_none(Some(&draft.delivery_date)))
}

fn starter_new_load_rate_hazmat_context(draft: &StarterTmsDraft) -> bool {
    draft.hazmat || draft.required_docs.selected("hazmat_certification")
}

fn starter_new_load_rate_matches_context(rate: &NewLoadRateOption, draft: &StarterTmsDraft) -> bool {
    starter_optional_text_matches(Some(rate.customer_name.as_str()), Some(draft.customer_name.as_str()))
        && starter_optional_text_matches(rate.carrier_name.as_deref(), Some(draft.carrier_name.as_str()))
        && starter_rate_lane_matches(rate, draft)
        && starter_optional_text_matches(rate.mode.as_deref(), Some(draft.mode.as_str()))
        && starter_optional_text_matches(rate.equipment.as_deref(), Some(draft.equipment.as_str()))
        && starter_optional_text_matches(rate.service_level.as_deref(), Some(draft.service_level.as_str()))
        && starter_optional_text_matches(rate.commodity.as_deref(), Some(draft.commodity.as_str()))
        && starter_rate_hazmat_matches(rate, draft)
        && starter_rate_effective_window_matches(rate, draft)
        && rate
            .effective_status
            .as_deref()
            .map(|status| status.eq_ignore_ascii_case("active"))
            .unwrap_or(true)
        && rate
            .approval_state
            .as_deref()
            .map(|state| state.eq_ignore_ascii_case("approved"))
            .unwrap_or(true)
}

fn starter_optional_text_matches(candidate: Option<&str>, expected: Option<&str>) -> bool {
    let Some(expected) = expected.and_then(|value| trimmed_or_none(Some(value))) else {
        return true;
    };
    candidate
        .and_then(|value| trimmed_or_none(Some(value)))
        .map(|candidate| candidate.eq_ignore_ascii_case(&expected))
        .unwrap_or(false)
}

fn starter_rate_text_matches(candidate: &str, expected: &str) -> bool {
    trimmed_or_none(Some(candidate))
        .zip(trimmed_or_none(Some(expected)))
        .map(|(candidate, expected)| candidate.eq_ignore_ascii_case(&expected))
        .unwrap_or(false)
}

fn starter_rate_lane_matches(rate: &NewLoadRateOption, draft: &StarterTmsDraft) -> bool {
    let origin_matches = trimmed_or_none(Some(&draft.pickup_location))
        .map(|origin| rate.origin.eq_ignore_ascii_case(&origin))
        .unwrap_or(true);
    let destination_matches = trimmed_or_none(Some(&draft.dropoff_location))
        .map(|destination| rate.destination.eq_ignore_ascii_case(&destination))
        .unwrap_or(true);
    origin_matches && destination_matches
}

fn starter_rate_hazmat_matches(rate: &NewLoadRateOption, draft: &StarterTmsDraft) -> bool {
    !starter_new_load_rate_hazmat_context(draft) || rate.hazmat_allowed.unwrap_or(true)
}

fn starter_rate_effective_window_matches(rate: &NewLoadRateOption, draft: &StarterTmsDraft) -> bool {
    starter_rate_effective_window_covers(
        rate.effective_date.as_deref(),
        rate.expiration_date.as_deref(),
        starter_new_load_rate_effective_on(draft).as_deref(),
    )
}

fn starter_rate_effective_window_covers(
    effective_date: Option<&str>,
    expiration_date: Option<&str>,
    effective_on: Option<&str>,
) -> bool {
    let Some(effective_on) = effective_on else {
        return true;
    };
    let starts_before = effective_date
        .map(|effective_date| effective_date <= effective_on)
        .unwrap_or(true);
    let expires_after = expiration_date
        .map(|expiration_date| expiration_date >= effective_on)
        .unwrap_or(true);
    starts_before && expires_after
}

fn starter_new_load_rate_option_title(rate: &NewLoadRateOption) -> String {
    let carrier = rate
        .carrier_name
        .as_deref()
        .and_then(|value| trimmed_or_none(Some(value)))
        .unwrap_or_else(|| "Carrier open".to_string());
    format!("{} to {} with {carrier}", rate.origin, rate.destination)
}

fn starter_new_load_rate_option_detail(rate: &NewLoadRateOption) -> String {
    let equipment = rate
        .equipment
        .as_deref()
        .and_then(|value| trimmed_or_none(Some(value)))
        .unwrap_or_else(|| "Equipment open".to_string());
    let mode = rate
        .mode
        .as_deref()
        .and_then(|value| trimmed_or_none(Some(value)))
        .unwrap_or_else(|| "Mode open".to_string());
    let rate_type = rate
        .rate_type
        .as_deref()
        .and_then(|value| trimmed_or_none(Some(value)))
        .unwrap_or_else(|| "Saved rate".to_string());
    let service_level = rate
        .service_level
        .as_deref()
        .and_then(|value| trimmed_or_none(Some(value)))
        .unwrap_or_else(|| "Service open".to_string());
    format!("{rate_type} | {equipment} | {mode} | {service_level}")
}

fn starter_new_load_rate_pricing_context(rate: &NewLoadRateOption) -> String {
    let price = rate
        .sell_amount
        .as_deref()
        .and_then(|value| trimmed_or_none(Some(value)))
        .unwrap_or_else(|| "Sell amount pending".to_string());
    let currency = rate.currency.as_deref().unwrap_or("USD");
    format!(
        "Sell {price} {currency} | {}",
        starter_new_load_rate_restricted_financial_label(rate)
    )
}

fn starter_new_load_rate_restricted_financial_label(rate: &NewLoadRateOption) -> String {
    let cost = rate
        .cost_amount
        .as_deref()
        .and_then(|value| trimmed_or_none(Some(value)));
    let margin_percent = rate
        .margin_percent
        .as_deref()
        .and_then(|value| trimmed_or_none(Some(value)));
    let margin_amount = rate
        .margin_amount
        .as_deref()
        .and_then(|value| trimmed_or_none(Some(value)));
    match (cost, margin_percent, margin_amount) {
        (Some(cost), Some(margin_percent), _) => format!("Cost {cost} | Margin {margin_percent}%"),
        (Some(cost), None, Some(margin_amount)) => format!("Cost {cost} | Margin {margin_amount}"),
        (Some(cost), None, None) => format!("Cost {cost} | Margin restricted"),
        (None, Some(margin_percent), _) => format!("Cost restricted | Margin {margin_percent}%"),
        (None, None, Some(margin_amount)) => format!("Cost restricted | Margin {margin_amount}"),
        (None, None, None) => "Cost/margin restricted".to_string(),
    }
}

fn starter_new_load_rate_option_window(rate: &NewLoadRateOption) -> String {
    let effective = rate.effective_date.as_deref().unwrap_or("effective date open");
    let expiration = rate.expiration_date.as_deref().unwrap_or("expiration open");
    let version = rate
        .version
        .map(|version| format!("v{version}"))
        .unwrap_or_else(|| "version pending".to_string());
    format!("{effective} to {expiration} | {version}")
}

fn starter_new_load_rate_source_context(rate: &NewLoadRateOption) -> String {
    let source = rate
        .source
        .as_deref()
        .and_then(|value| trimmed_or_none(Some(value)))
        .unwrap_or_else(|| "Source not provided".to_string());
    format!("Source {source}")
}

fn starter_new_load_rate_indicators(rate: &NewLoadRateOption) -> String {
    let accessorial = rate
        .accessorial_indicator
        .as_deref()
        .and_then(|value| trimmed_or_none(Some(value)))
        .unwrap_or_else(|| "Accessorials not linked".to_string());
    let fuel = rate
        .fuel_indicator
        .as_deref()
        .and_then(|value| trimmed_or_none(Some(value)))
        .unwrap_or_else(|| "Fuel not linked".to_string());
    format!("{accessorial} | {fuel}")
}

fn starter_new_load_rate_warning_context(rate: &NewLoadRateOption) -> String {
    let conflict = rate
        .conflict_warning
        .as_deref()
        .and_then(|value| trimmed_or_none(Some(value)))
        .unwrap_or_else(|| "No conflict warning".to_string());
    let replacement = rate
        .replacement_warning
        .as_deref()
        .and_then(|value| trimmed_or_none(Some(value)))
        .or_else(|| {
            rate.expiration_date
                .as_deref()
                .and_then(|expiration| trimmed_or_none(Some(expiration)))
                .map(|expiration| format!("Expires {expiration}"))
        })
        .unwrap_or_else(|| "No replacement warning".to_string());
    format!("{conflict} | {replacement}")
}

#[cfg(target_arch = "wasm32")]
fn starter_new_load_rate_selected_timestamp() -> String {
    format!("{}", js_sys::Date::now() as u64)
}

#[cfg(not(target_arch = "wasm32"))]
fn starter_new_load_rate_selected_timestamp() -> String {
    "0".to_string()
}

fn starter_selected_rate_snapshot(
    rate: &NewLoadRateOption,
    selected_actor: &str,
    selected_at: &str,
) -> Option<StarterSelectedRateSnapshot> {
    let immutable_rate_id = trimmed_or_none(Some(&rate.id))?;
    Some(StarterSelectedRateSnapshot {
        immutable_rate_id,
        version: rate.version,
        pricing_snapshot: StarterSelectedRatePricingSnapshot {
            sell_amount: rate
                .sell_amount
                .as_deref()
                .and_then(|value| trimmed_or_none(Some(value))),
            currency: rate
                .currency
                .as_deref()
                .and_then(|value| trimmed_or_none(Some(value))),
            cost_amount: rate
                .cost_amount
                .as_deref()
                .and_then(|value| trimmed_or_none(Some(value))),
            margin_amount: rate
                .margin_amount
                .as_deref()
                .and_then(|value| trimmed_or_none(Some(value))),
            margin_percent: rate
                .margin_percent
                .as_deref()
                .and_then(|value| trimmed_or_none(Some(value))),
        },
        effective_window: StarterSelectedRateEffectiveWindow {
            effective_date: rate
                .effective_date
                .as_deref()
                .and_then(|value| trimmed_or_none(Some(value))),
            expiration_date: rate
                .expiration_date
                .as_deref()
                .and_then(|value| trimmed_or_none(Some(value))),
        },
        accessorial_reference: rate
            .accessorial_indicator
            .as_deref()
            .and_then(|value| trimmed_or_none(Some(value))),
        fuel_reference: rate
            .fuel_indicator
            .as_deref()
            .and_then(|value| trimmed_or_none(Some(value))),
        selected_actor: trimmed_or_none(Some(selected_actor)).unwrap_or_else(|| "Signed in".to_string()),
        selected_at: trimmed_or_none(Some(selected_at)).unwrap_or_else(starter_new_load_rate_selected_timestamp),
        source: rate
            .source
            .as_deref()
            .and_then(|value| trimmed_or_none(Some(value))),
        rate_type: rate
            .rate_type
            .as_deref()
            .and_then(|value| trimmed_or_none(Some(value))),
        carrier_name: rate
            .carrier_name
            .as_deref()
            .and_then(|value| trimmed_or_none(Some(value))),
        effective_status: rate
            .effective_status
            .as_deref()
            .and_then(|value| trimmed_or_none(Some(value))),
        approval_state: rate
            .approval_state
            .as_deref()
            .and_then(|value| trimmed_or_none(Some(value))),
        conflict_warning: rate
            .conflict_warning
            .as_deref()
            .and_then(|value| trimmed_or_none(Some(value))),
        replacement_warning: rate
            .replacement_warning
            .as_deref()
            .and_then(|value| trimmed_or_none(Some(value))),
        origin: rate.origin.trim().to_string(),
        destination: rate.destination.trim().to_string(),
    })
}

fn starter_apply_selected_rate_snapshot(
    draft: &mut StarterTmsDraft,
    rate: &NewLoadRateOption,
    selected_actor: &str,
) -> bool {
    let Some(snapshot) = starter_selected_rate_snapshot(
        rate,
        selected_actor,
        &starter_new_load_rate_selected_timestamp(),
    ) else {
        return false;
    };
    draft.selected_rate_snapshot = Some(snapshot);
    true
}

fn starter_new_load_selected_rate(
    rate_matches: &[NewLoadRateOption],
    selected_rate_id: Option<&str>,
) -> Option<NewLoadRateOption> {
    let selected_rate_id = selected_rate_id?;
    rate_matches
        .iter()
        .find(|rate| rate.id == selected_rate_id)
        .cloned()
}

fn starter_selected_rate_warning_is_clear(value: Option<&str>) -> bool {
    value
        .and_then(|value| trimmed_or_none(Some(value)))
        .map(|value| {
            let value = value.to_ascii_lowercase();
            value.contains("no conflict")
                || value.contains("not scheduled")
                || value.contains("none")
                || value.contains("clear")
        })
        .unwrap_or(true)
}

fn starter_selected_rate_snapshot_matches_draft(
    snapshot: &StarterSelectedRateSnapshot,
    draft: &StarterTmsDraft,
) -> bool {
    trimmed_or_none(Some(&draft.pickup_location))
        .map(|pickup| starter_rate_text_matches(&snapshot.origin, &pickup))
        .unwrap_or(true)
        && trimmed_or_none(Some(&draft.dropoff_location))
            .map(|dropoff| starter_rate_text_matches(&snapshot.destination, &dropoff))
            .unwrap_or(true)
}

fn starter_selected_rate_submission_blocker(draft: &StarterTmsDraft) -> Option<&'static str> {
    let snapshot = draft.selected_rate_snapshot.as_ref()?;
    if snapshot
        .effective_status
        .as_deref()
        .map(|status| !status.eq_ignore_ascii_case("active"))
        .unwrap_or(false)
    {
        return Some("Refresh rates before creating the load; the selected rate is no longer active.");
    }
    if snapshot
        .approval_state
        .as_deref()
        .map(|state| !state.eq_ignore_ascii_case("approved"))
        .unwrap_or(false)
    {
        return Some("Choose another rate before creating the load; the selected rate is no longer approved for this user.");
    }
    if !starter_selected_rate_snapshot_matches_draft(snapshot, draft) {
        return Some("Choose another rate before creating the load; the selected rate no longer matches this load draft.");
    }
    if !starter_rate_effective_window_covers(
        snapshot.effective_window.effective_date.as_deref(),
        snapshot.effective_window.expiration_date.as_deref(),
        starter_new_load_rate_effective_on(draft).as_deref(),
    ) {
        return Some("Refresh rates before creating the load; the selected rate is expired or outside the load dates.");
    }
    if !starter_selected_rate_warning_is_clear(snapshot.replacement_warning.as_deref()) {
        return Some("Refresh rates before creating the load; the selected rate has a replacement or superseded warning.");
    }
    if !starter_selected_rate_warning_is_clear(snapshot.conflict_warning.as_deref()) {
        return Some("Choose another rate before creating the load; the selected rate has a conflict warning.");
    }
    None
}

fn starter_selected_rate_safe_actions(spot_allowed: bool) -> Vec<&'static str> {
    let mut actions = vec!["Refresh rates", "Choose another rate", "Save draft"];
    if spot_allowed {
        actions.push("Duplicate as spot request");
    }
    actions
}

fn starter_money_label(cents: i64, currency: &str) -> String {
    let prefix = match currency.trim().to_ascii_uppercase().as_str() {
        "CAD" => "CAD ",
        _ => "$",
    };
    let cents = cents.max(0);
    format!("{prefix}{}.{:02}", cents / 100, cents % 100)
}

fn starter_cents_input_value(cents: i64) -> String {
    let cents = cents.max(0);
    format!("{}.{:02}", cents / 100, cents % 100)
}

fn starter_basis_points_input_value(basis_points: i32) -> String {
    let basis_points = basis_points.max(0);
    format!("{}.{:02}", basis_points / 100, basis_points % 100)
}

fn starter_decimal_to_cents(value: &str) -> Option<i64> {
    let value = value.trim().replace(',', "");
    if value.is_empty() || value.starts_with('-') {
        return None;
    }
    value
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite() && *value >= 0.0)
        .map(|value| (value * 100.0).round() as i64)
}

fn starter_percent_to_basis_points(value: &str) -> Option<i32> {
    let value = value.trim().replace('%', "");
    if value.is_empty() || value.starts_with('-') {
        return None;
    }
    value
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite() && *value >= 0.0)
        .map(|value| (value * 100.0).round() as i32)
}

fn starter_pricing_mode_label(mode: &str) -> &'static str {
    match mode.trim() {
        "manual_quote" => "Manual quote",
        "minimum_plus_mileage" => "Minimum plus mileage",
        _ => "Per mile",
    }
}

fn starter_accessorial_policy_label(policy: &str) -> &'static str {
    match policy.trim() {
        "pass_through" => "Pass through",
        "included" => "Included",
        _ => "Approval required",
    }
}

fn starter_broker_authority_status_value(status: &str) -> &'static str {
    match status.trim().to_ascii_lowercase().as_str() {
        "active" => "active",
        "pending" => "pending",
        "inactive" => "inactive",
        "not_confirmed" | "not confirmed" => "not_confirmed",
        _ => "not_confirmed",
    }
}

fn starter_broker_authority_status_label(status: &str) -> &'static str {
    match starter_broker_authority_status_value(status) {
        "active" => "Active",
        "pending" => "Pending",
        "inactive" => "Inactive",
        _ => "Not confirmed",
    }
}

fn starter_broker_authority_status_allowed(status: &str) -> bool {
    matches!(
        status.trim().to_ascii_lowercase().as_str(),
        "active" | "pending" | "inactive" | "not_confirmed" | "not confirmed"
    )
}

fn starter_mc_number_valid(value: &str) -> bool {
    let normalized = value.trim().to_ascii_uppercase().replace(' ', "");
    (2..=20).contains(&normalized.len())
        && normalized.chars().any(|ch| ch.is_ascii_digit())
        && normalized
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
}

fn starter_dot_number_valid(value: &str) -> bool {
    let normalized = value.trim().replace([' ', '-'], "");
    (2..=12).contains(&normalized.len()) && normalized.chars().all(|ch| ch.is_ascii_digit())
}

fn starter_broker_readiness_ready(
    settings: &StarterSettingsResponse,
    state: StarterSettingsState,
) -> bool {
    matches!(
        state,
        StarterSettingsState::Ready | StarterSettingsState::Saved
    ) && settings.readiness.can_create_load
}

fn starter_broker_readiness_blocker_label(code: &str) -> &'static str {
    match code {
        "legal_business_name_required" => "Enter legal business name",
        "mc_number_required" => "Enter MC number",
        "active_broker_authority_required" => "Confirm active broker authority",
        "boc3_filing_required" => "Confirm BOC-3 filing",
        "fmcsa_profile_required" => "Confirm FMCSA profile",
        "kyc_certification_required" => "Certify KYC validation",
        _ => "Complete broker validation",
    }
}

fn starter_broker_readiness_blockers(settings: &StarterSettingsResponse) -> Vec<String> {
    if settings.readiness.blockers.is_empty() && !settings.readiness.can_create_load {
        vec![
            "legal_business_name_required".to_string(),
            "mc_number_required".to_string(),
            "active_broker_authority_required".to_string(),
            "boc3_filing_required".to_string(),
            "fmcsa_profile_required".to_string(),
            "kyc_certification_required".to_string(),
        ]
    } else {
        settings.readiness.blockers.clone()
    }
}

fn starter_rates_quote_miles(draft: &StarterTmsDraft) -> Option<f64> {
    draft
        .mileage
        .estimated_miles
        .as_deref()
        .and_then(|miles| miles.trim().parse::<f64>().ok())
        .filter(|miles| miles.is_finite() && *miles > 0.0)
}

fn starter_rates_quote_linehaul_cents(
    config: &StarterBrokerRateConfiguration,
    miles: f64,
) -> Option<i64> {
    if config.pricing_mode == "manual_quote" || miles <= 0.0 {
        return None;
    }
    let mileage_amount = (miles * config.linehaul_rate_cents_per_mile.max(0) as f64).round() as i64;
    Some(match config.pricing_mode.as_str() {
        "minimum_plus_mileage" => mileage_amount.max(config.minimum_charge_cents.max(0)),
        _ => mileage_amount.max(config.minimum_charge_cents.max(0)),
    })
}

fn starter_rates_quote_fuel_cents(
    config: &StarterBrokerRateConfiguration,
    linehaul_cents: i64,
) -> i64 {
    (linehaul_cents.max(0) * i64::from(config.fuel_surcharge_basis_points.max(0)) + 5_000) / 10_000
}

fn starter_rates_quote_total_cents(
    config: &StarterBrokerRateConfiguration,
    miles: f64,
) -> Option<i64> {
    starter_rates_quote_linehaul_cents(config, miles)
        .map(|linehaul| linehaul + starter_rates_quote_fuel_cents(config, linehaul))
}

fn starter_settings_update_payload(
    settings: &StarterSettingsResponse,
) -> StarterSettingsUpdatePayload {
    StarterSettingsUpdatePayload {
        account: StarterSettingsAccountUpdate {
            display_name: starter_settings_text_value(Some(&settings.account.display_name)),
            phone: settings
                .account
                .phone
                .as_deref()
                .and_then(|phone| starter_settings_optional_value(phone).or(Some(String::new()))),
        },
        company: StarterCompanySettings {
            company_display_name: starter_settings_text_value(Some(
                &settings.company.company_display_name,
            )),
            primary_contact_name: settings
                .company
                .primary_contact_name
                .as_deref()
                .and_then(starter_settings_optional_value),
            primary_contact_email: settings
                .company
                .primary_contact_email
                .as_deref()
                .and_then(starter_settings_optional_value),
            primary_contact_phone: settings
                .company
                .primary_contact_phone
                .as_deref()
                .and_then(starter_settings_optional_value),
            billing_contact_name: settings
                .company
                .billing_contact_name
                .as_deref()
                .and_then(starter_settings_optional_value),
            billing_contact_email: settings
                .company
                .billing_contact_email
                .as_deref()
                .and_then(starter_settings_optional_value),
            billing_contact_phone: settings
                .company
                .billing_contact_phone
                .as_deref()
                .and_then(starter_settings_optional_value),
        },
        broker_compliance: StarterBrokerComplianceSettings {
            legal_business_name: settings
                .broker_compliance
                .legal_business_name
                .as_deref()
                .and_then(starter_settings_optional_value),
            mc_number: settings
                .broker_compliance
                .mc_number
                .as_deref()
                .and_then(starter_settings_optional_value),
            dot_number: settings
                .broker_compliance
                .dot_number
                .as_deref()
                .and_then(starter_settings_optional_value),
            broker_authority_status: starter_broker_authority_status_value(
                &settings.broker_compliance.broker_authority_status,
            )
            .to_string(),
            boc3_filing_confirmed: settings.broker_compliance.boc3_filing_confirmed,
            fmcsa_profile_confirmed: settings.broker_compliance.fmcsa_profile_confirmed,
            kyc_certification_confirmed: settings.broker_compliance.kyc_certification_confirmed,
        },
        notifications: settings.notifications.clone(),
    }
}

fn starter_settings_update_blocker(payload: &StarterSettingsUpdatePayload) -> Option<&'static str> {
    if payload.account.display_name.trim().is_empty() {
        return Some("Account name is required.");
    }
    if payload.company.company_display_name.trim().is_empty() {
        return Some("Company display name is required.");
    }
    for email in [
        payload.company.primary_contact_email.as_deref(),
        payload.company.billing_contact_email.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        if !email.contains('@') || email.contains(char::is_whitespace) {
            return Some("Contact emails must be valid email addresses.");
        }
    }
    if payload
        .broker_compliance
        .mc_number
        .as_deref()
        .is_some_and(|value| !starter_mc_number_valid(value))
    {
        return Some("MC number can use letters, numbers, or dashes.");
    }
    if payload
        .broker_compliance
        .dot_number
        .as_deref()
        .is_some_and(|value| !starter_dot_number_valid(value))
    {
        return Some("DOT number must use digits only.");
    }
    if !starter_broker_authority_status_allowed(&payload.broker_compliance.broker_authority_status)
    {
        return Some("Broker authority status must be one of the listed choices.");
    }
    None
}

fn starter_settings_idempotency_key(payload: &StarterSettingsUpdatePayload) -> String {
    let seed = serde_json::to_string(payload).unwrap_or_default();
    format!("starter-settings:{:016x}", starter_hash_token(&seed))
}

fn starter_load_create_success_notice(load: &StarterCreatedLoad) -> StarterDraftNotice {
    let load_number = load.load_number.trim();
    let load_id = load.id.trim();
    let status = starter_customer_safe_load_status(&load.status);
    let identity = if load_number.is_empty() {
        "Load created".to_string()
    } else {
        format!("Load {load_number} created")
    };
    let suffix = if load_id.is_empty() {
        String::new()
    } else {
        format!(" ID {load_id}.")
    };
    let status = format!(" Status: {status}.");

    starter_draft_notice_message(
        StarterDraftNoticeKind::Success,
        format!("{identity}.{suffix}{status} Next step: continue from this Saber Launch shell."),
    )
}

fn starter_draft_notice_class(kind: StarterDraftNoticeKind) -> &'static str {
    match kind {
        StarterDraftNoticeKind::Info => "starter-draft-notice",
        StarterDraftNoticeKind::Success => "starter-draft-notice starter-draft-notice-success",
        StarterDraftNoticeKind::Error => "starter-draft-notice starter-draft-notice-error",
    }
}

fn starter_draft_notice_message(
    kind: StarterDraftNoticeKind,
    message: impl Into<String>,
) -> StarterDraftNotice {
    StarterDraftNotice {
        kind,
        message: message.into(),
    }
}

#[cfg(target_arch = "wasm32")]
fn read_starter_tms_draft(storage_key: &str) -> Result<Option<StarterTmsDraft>, String> {
    let Some(storage) = web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    else {
        return Ok(None);
    };

    let Some(raw) = storage
        .get_item(storage_key)
        .map_err(|_| "Saved draft cannot be read in this browser.".to_string())?
    else {
        return Ok(None);
    };

    let mut draft = serde_json::from_str::<StarterTmsDraft>(&raw)
        .map_err(|_| "Saved draft could not be recovered.".to_string())?;
    starter_update_mileage_state(&mut draft);
    Ok(Some(draft))
}

#[cfg(not(target_arch = "wasm32"))]
fn read_starter_tms_draft(_storage_key: &str) -> Result<Option<StarterTmsDraft>, String> {
    Ok(None)
}

#[cfg(target_arch = "wasm32")]
fn write_starter_tms_draft(storage_key: &str, draft: &StarterTmsDraft) -> Result<(), String> {
    let Some(storage) = web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    else {
        return Err("Draft save is unavailable in this browser.".to_string());
    };
    let body = serde_json::to_string(draft)
        .map_err(|_| "Draft save could not prepare the draft.".to_string())?;

    storage
        .set_item(storage_key, &body)
        .map_err(|_| "Draft save is unavailable in this browser.".to_string())
}

#[cfg(not(target_arch = "wasm32"))]
fn write_starter_tms_draft(_storage_key: &str, _draft: &StarterTmsDraft) -> Result<(), String> {
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn remove_starter_tms_draft(storage_key: &str) -> Result<(), String> {
    let Some(storage) = web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    else {
        return Ok(());
    };

    storage
        .remove_item(storage_key)
        .map_err(|_| "Draft clear is unavailable in this browser.".to_string())
}

#[cfg(not(target_arch = "wasm32"))]
fn remove_starter_tms_draft(_storage_key: &str) -> Result<(), String> {
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn confirm_starter_tms_discard() -> bool {
    web_sys::window()
        .and_then(|window| {
            window
                .confirm_with_message("Clear this Saber Launch draft?")
                .ok()
        })
        .unwrap_or(true)
}

#[cfg(not(target_arch = "wasm32"))]
fn confirm_starter_tms_discard() -> bool {
    true
}

fn save_starter_tms_draft(
    draft_storage_key: RwSignal<Option<String>>,
    draft: RwSignal<StarterTmsDraft>,
    draft_notice: RwSignal<Option<StarterDraftNotice>>,
) {
    let current_draft = draft.get_untracked();
    let correlation_id = starter_observability_correlation_id(
        "draft_save",
        &starter_draft_observability_seed(&current_draft, "draft_save"),
    );
    let Some(storage_key) = draft_storage_key.get_untracked() else {
        emit_starter_observability_event(starter_observability_payload(
            "draft_save_failure",
            "draft_save",
            Some("session_not_ready"),
            correlation_id,
            starter_observability_metadata(&[
                ("storage_state", json!("missing_key")),
                (
                    "draft_has_data",
                    json!(starter_tms_draft_has_data(&current_draft)),
                ),
            ]),
        ));
        draft_notice.set(Some(starter_draft_notice_message(
            StarterDraftNoticeKind::Error,
            "Draft can be saved after your session opens.",
        )));
        return;
    };

    if !starter_tms_draft_has_data(&current_draft) {
        emit_starter_observability_event(starter_observability_payload(
            "draft_save_failure",
            "draft_save",
            Some("empty_draft"),
            correlation_id,
            starter_observability_metadata(&[
                ("storage_state", json!("ready")),
                ("draft_has_data", json!(false)),
            ]),
        ));
        draft_notice.set(Some(starter_draft_notice_message(
            StarterDraftNoticeKind::Error,
            "Add at least one value before saving the draft.",
        )));
        return;
    }

    match write_starter_tms_draft(&storage_key, &current_draft) {
        Ok(()) => {
            emit_starter_observability_event(starter_observability_payload(
                "draft_save",
                "draft_save",
                None,
                correlation_id,
                starter_draft_observability_metadata(&current_draft),
            ));
            draft_notice.set(Some(starter_draft_notice_message(
                StarterDraftNoticeKind::Success,
                "Draft saved on this device.",
            )));
        }
        Err(message) => {
            emit_starter_observability_event(starter_observability_payload(
                "draft_save_failure",
                "draft_save",
                Some("storage_unavailable"),
                correlation_id,
                starter_observability_metadata(&[
                    ("storage_state", json!("unavailable")),
                    ("draft_has_data", json!(true)),
                ]),
            ));
            draft_notice.set(Some(starter_draft_notice_message(
                StarterDraftNoticeKind::Error,
                message,
            )));
        }
    }
}

fn reset_unified_active_load_draft(
    draft: &mut StarterTmsDraft,
    suggestions: &mut Vec<StarterPlaceSuggestion>,
    create_state: &mut StarterLoadCreateState,
    created_load: &mut Option<StarterCreatedLoad>,
) -> StarterDraftNotice {
    *draft = StarterTmsDraft::default();
    suggestions.clear();
    *create_state = StarterLoadCreateState::Idle;
    *created_load = None;
    starter_draft_notice_message(
        StarterDraftNoticeKind::Info,
        "New load draft started. Company setup, rates, documents, and load history stay in place.",
    )
}

fn start_unified_new_load_draft(
    draft_storage_key: RwSignal<Option<String>>,
    draft: RwSignal<StarterTmsDraft>,
    pickup_suggestions: RwSignal<Vec<StarterPlaceSuggestion>>,
    dropoff_suggestions: RwSignal<Vec<StarterPlaceSuggestion>>,
    draft_notice: RwSignal<Option<StarterDraftNotice>>,
    create_state: RwSignal<StarterLoadCreateState>,
    created_load: RwSignal<Option<StarterCreatedLoad>>,
    active_module: RwSignal<UnifiedTmsModuleId>,
    active_area: RwSignal<StarterTmsWorkspaceArea>,
    active_section: RwSignal<StarterTmsSection>,
) {
    let mut current_draft = draft.get_untracked();
    let mut pickup = pickup_suggestions.get_untracked();
    let mut current_state = create_state.get_untracked();
    let mut current_created_load = created_load.get_untracked();
    let notice = reset_unified_active_load_draft(
        &mut current_draft,
        &mut pickup,
        &mut current_state,
        &mut current_created_load,
    );

    if let Some(storage_key) = draft_storage_key.get_untracked() {
        let _ = remove_starter_tms_draft(&storage_key);
    }

    draft.set(current_draft);
    pickup_suggestions.set(pickup);
    dropoff_suggestions.set(Vec::new());
    create_state.set(current_state);
    created_load.set(current_created_load);
    draft_notice.set(Some(notice));
    active_module.set(UnifiedTmsModuleId::NewLoad);
    active_area.set(StarterTmsWorkspaceArea::Build);
    active_section.set(StarterTmsSection::BuildLoad);
}

fn clear_starter_tms_draft(
    draft_storage_key: RwSignal<Option<String>>,
    draft: RwSignal<StarterTmsDraft>,
    pickup_suggestions: RwSignal<Vec<StarterPlaceSuggestion>>,
    dropoff_suggestions: RwSignal<Vec<StarterPlaceSuggestion>>,
    draft_notice: RwSignal<Option<StarterDraftNotice>>,
    create_state: RwSignal<StarterLoadCreateState>,
    created_load: RwSignal<Option<StarterCreatedLoad>>,
) {
    let current_draft = draft.get_untracked();
    let correlation_id = starter_observability_correlation_id(
        "draft_clear",
        &starter_draft_observability_seed(&current_draft, "draft_clear"),
    );
    if starter_tms_draft_has_data(&current_draft) && !confirm_starter_tms_discard() {
        emit_starter_observability_event(starter_observability_payload(
            "draft_discard_cancelled",
            "draft_clear",
            None,
            correlation_id,
            starter_observability_metadata(&[
                ("draft_has_data", json!(true)),
                ("storage_state", json!("unchanged")),
            ]),
        ));
        draft_notice.set(Some(starter_draft_notice_message(
            StarterDraftNoticeKind::Info,
            "Draft was not cleared.",
        )));
        return;
    }

    if let Some(storage_key) = draft_storage_key.get_untracked() {
        if let Err(message) = remove_starter_tms_draft(&storage_key) {
            emit_starter_observability_event(starter_observability_payload(
                "draft_clear",
                "draft_clear",
                Some("storage_unavailable"),
                correlation_id,
                starter_observability_metadata(&[
                    (
                        "draft_has_data",
                        json!(starter_tms_draft_has_data(&current_draft)),
                    ),
                    ("storage_state", json!("unavailable")),
                ]),
            ));
            draft_notice.set(Some(starter_draft_notice_message(
                StarterDraftNoticeKind::Error,
                message,
            )));
            return;
        }
    }

    draft.set(StarterTmsDraft::default());
    pickup_suggestions.set(Vec::new());
    dropoff_suggestions.set(Vec::new());
    create_state.set(StarterLoadCreateState::Idle);
    created_load.set(None);
    emit_starter_observability_event(starter_observability_payload(
        "draft_clear",
        "draft_clear",
        None,
        correlation_id,
        starter_observability_metadata(&[
            (
                "draft_has_data",
                json!(starter_tms_draft_has_data(&current_draft)),
            ),
            ("storage_state", json!("cleared")),
        ]),
    ));
    draft_notice.set(Some(starter_draft_notice_message(
        StarterDraftNoticeKind::Success,
        "Draft cleared.",
    )));
}

fn fetch_unified_tms_network(
    kind: UnifiedTmsNetworkKind,
    records: RwSignal<Vec<UnifiedTmsNetworkRecord>>,
    state: RwSignal<UnifiedTmsNetworkState>,
) {
    state.set(UnifiedTmsNetworkState::Loading);
    spawn_local(async move {
        let response = Request::get(kind.read_route()).send().await;
        match response {
            Ok(response) if response.ok() => {
                let parsed = match kind {
                    UnifiedTmsNetworkKind::Shippers => response
                        .json::<UnifiedTmsShipperListResponse>()
                        .await
                        .map(|payload| {
                            payload
                                .shippers
                                .into_iter()
                                .map(unified_tms_shipper_record)
                                .collect::<Vec<_>>()
                        }),
                    UnifiedTmsNetworkKind::Carriers => response
                        .json::<UnifiedTmsCarrierListResponse>()
                        .await
                        .map(|payload| {
                            payload
                                .carriers
                                .into_iter()
                                .map(unified_tms_carrier_record)
                                .collect::<Vec<_>>()
                        }),
                    UnifiedTmsNetworkKind::Assets => response
                        .json::<UnifiedTmsAssetListResponse>()
                        .await
                        .map(|payload| {
                            payload
                                .assets
                                .into_iter()
                                .map(unified_tms_asset_record)
                                .collect::<Vec<_>>()
                        }),
                };
                match parsed {
                    Ok(items) => {
                        records.set(items);
                        state.set(UnifiedTmsNetworkState::Ready);
                    }
                    Err(_) => state.set(UnifiedTmsNetworkState::Failed),
                }
            }
            Ok(_) | Err(_) => state.set(UnifiedTmsNetworkState::Failed),
        }
    });
}

fn starter_fetch_unified_tms_network_for_module(
    module: UnifiedTmsModuleId,
    shippers: UnifiedTmsNetworkSignals,
    carriers: UnifiedTmsNetworkSignals,
    assets: UnifiedTmsNetworkSignals,
) {
    match module {
        UnifiedTmsModuleId::Shippers => fetch_unified_tms_network(
            UnifiedTmsNetworkKind::Shippers,
            shippers.records,
            shippers.state,
        ),
        UnifiedTmsModuleId::Carriers => fetch_unified_tms_network(
            UnifiedTmsNetworkKind::Carriers,
            carriers.records,
            carriers.state,
        ),
        UnifiedTmsModuleId::Assets => {
            fetch_unified_tms_network(UnifiedTmsNetworkKind::Assets, assets.records, assets.state)
        }
        _ => {}
    }
}

fn save_unified_tms_network_record(
    kind: UnifiedTmsNetworkKind,
    records: RwSignal<Vec<UnifiedTmsNetworkRecord>>,
    state: RwSignal<UnifiedTmsNetworkState>,
    draft: RwSignal<UnifiedTmsNetworkDraft>,
    selected_id: RwSignal<Option<String>>,
    notice: RwSignal<Option<String>>,
) {
    let current = draft.get_untracked();
    if current.primary.trim().is_empty() {
        notice.set(Some(format!("Add a {} name before saving.", kind.label())));
        return;
    }
    let selected = selected_id.get_untracked();
    let route = selected
        .as_deref()
        .map(|id| format!("{}/{}", kind.write_route(), urlencoding::encode(id)))
        .unwrap_or_else(|| kind.write_route().to_string());
    let idempotency_key = unified_tms_network_idempotency_key(kind, selected.as_deref(), &current);
    let payload = unified_tms_network_payload(kind, &current);
    state.set(UnifiedTmsNetworkState::Saving);
    notice.set(Some(format!("Saving {}.", kind.label())));

    spawn_local(async move {
        let request = if selected.is_some() {
            Request::patch(&route)
        } else {
            Request::post(&route)
        }
        .header(UNIFIED_TMS_NETWORK_CSRF_HEADER, kind.csrf_token())
        .header(UNIFIED_TMS_NETWORK_IDEMPOTENCY_HEADER, &idempotency_key)
        .json(&payload);

        match request {
            Ok(request) => match request.send().await {
                Ok(response) if response.ok() => {
                    notice.set(Some(format!("{} saved.", kind.label())));
                    selected_id.set(None);
                    draft.set(UnifiedTmsNetworkDraft::default());
                    fetch_unified_tms_network(kind, records, state);
                }
                Ok(_) | Err(_) => {
                    state.set(UnifiedTmsNetworkState::Failed);
                    notice.set(Some(format!(
                        "{} could not be saved. Check the visible fields or contact support.",
                        kind.label()
                    )));
                }
            },
            Err(_) => {
                state.set(UnifiedTmsNetworkState::Failed);
                notice.set(Some(format!(
                    "{} could not be prepared for saving.",
                    kind.label()
                )));
            }
        }
    });
}

fn fetch_starter_load_summary(
    load_summary: RwSignal<StarterLoadSummaryResponse>,
    load_summary_state: RwSignal<StarterLoadSummaryState>,
) {
    load_summary_state.set(StarterLoadSummaryState::Loading);
    spawn_local(async move {
        let response = Request::get(STARTER_LOAD_SUMMARY_ROUTE).send().await;
        match response {
            Ok(response) if response.ok() => {
                match response.json::<StarterLoadSummaryResponse>().await {
                    Ok(summary) => {
                        let state = starter_load_summary_state_for_response(&summary);
                        load_summary.set(summary);
                        load_summary_state.set(state);
                    }
                    Err(_) => load_summary_state.set(StarterLoadSummaryState::Failed),
                }
            }
            Ok(response) if response.status() == 401 || response.status() == 403 => {
                load_summary.set(StarterLoadSummaryResponse::default());
                load_summary_state.set(StarterLoadSummaryState::Failed);
            }
            Ok(_) | Err(_) => load_summary_state.set(StarterLoadSummaryState::Failed),
        }
    });
}

fn fetch_starter_home_summary(
    home_summary: RwSignal<StarterHomeSummaryResponse>,
    home_summary_state: RwSignal<StarterHomeSummaryState>,
) {
    home_summary_state.set(StarterHomeSummaryState::Loading);
    spawn_local(async move {
        let response = Request::get(STARTER_HOME_SUMMARY_ROUTE).send().await;
        match response {
            Ok(response) if response.ok() => {
                match response.json::<StarterHomeSummaryResponse>().await {
                    Ok(summary)
                        if summary.source == "starter_tms"
                            && summary.customer_route == TMS_CUSTOMER_ROUTE =>
                    {
                        let state = starter_home_summary_state_for_response(&summary);
                        home_summary.set(summary);
                        home_summary_state.set(state);
                    }
                    Ok(_) | Err(_) => home_summary_state.set(StarterHomeSummaryState::Failed),
                }
            }
            Ok(response) if response.status() == 401 || response.status() == 403 => {
                home_summary.set(StarterHomeSummaryResponse::default());
                home_summary_state.set(StarterHomeSummaryState::Failed);
            }
            Ok(_) | Err(_) => home_summary_state.set(StarterHomeSummaryState::Failed),
        }
    });
}

fn fetch_starter_load_statuses(
    load_statuses: RwSignal<StarterLoadStatusesResponse>,
    load_statuses_state: RwSignal<StarterLoadStatusesState>,
) {
    load_statuses_state.set(StarterLoadStatusesState::Loading);
    spawn_local(async move {
        let response = Request::get(STARTER_LOAD_STATUSES_ROUTE).send().await;
        match response {
            Ok(response) if response.ok() => {
                match response.json::<StarterLoadStatusesResponse>().await {
                    Ok(statuses) => {
                        let state = starter_load_statuses_state_for_response(&statuses);
                        load_statuses.set(statuses);
                        load_statuses_state.set(state);
                    }
                    Err(_) => load_statuses_state.set(StarterLoadStatusesState::Failed),
                }
            }
            Ok(response) if response.status() == 401 || response.status() == 403 => {
                load_statuses.set(StarterLoadStatusesResponse::default());
                load_statuses_state.set(StarterLoadStatusesState::Failed);
            }
            Ok(_) | Err(_) => load_statuses_state.set(StarterLoadStatusesState::Failed),
        }
    });
}

fn fetch_starter_tracking(
    starter_tracking: RwSignal<StarterTrackingResponse>,
    starter_tracking_state: RwSignal<StarterTrackingState>,
) {
    starter_tracking_state.set(StarterTrackingState::Loading);
    spawn_local(async move {
        let response = Request::get(STARTER_TRACKING_ROUTE).send().await;
        match response {
            Ok(response) if response.ok() => match response.json::<StarterTrackingResponse>().await
            {
                Ok(tracking)
                    if tracking.source == "starter_tms"
                        && tracking.customer_route == TMS_CUSTOMER_ROUTE =>
                {
                    let state = starter_tracking_state_for_response(&tracking);
                    starter_tracking.set(tracking);
                    starter_tracking_state.set(state);
                    emit_starter_workflow_event("tracking_viewed", "tracking", None);
                }
                Ok(_) | Err(_) => starter_tracking_state.set(StarterTrackingState::Failed),
            },
            Ok(response) if response.status() == 401 || response.status() == 403 => {
                starter_tracking.set(StarterTrackingResponse::default());
                starter_tracking_state.set(StarterTrackingState::Failed);
            }
            Ok(_) | Err(_) => starter_tracking_state.set(StarterTrackingState::Failed),
        }
    });
}

fn starter_tracking_state_for_response(response: &StarterTrackingResponse) -> StarterTrackingState {
    if response.tracking.is_empty() || response.empty {
        StarterTrackingState::Empty
    } else {
        StarterTrackingState::Ready
    }
}

fn fetch_starter_stloads(
    starter_stloads: RwSignal<StarterStloadsResponse>,
    starter_stloads_state: RwSignal<StarterStloadsState>,
) {
    starter_stloads_state.set(StarterStloadsState::Loading);
    spawn_local(async move {
        let response = Request::get(STARTER_STLOADS_ROUTE).send().await;
        match response {
            Ok(response) if response.ok() => {
                match response.json::<StarterStloadsResponse>().await {
                    Ok(snapshot)
                        if snapshot.source == "starter_tms"
                            && snapshot.customer_route == TMS_CUSTOMER_ROUTE =>
                    {
                        let state = starter_stloads_state_for_response(&snapshot);
                        starter_stloads.set(snapshot);
                        starter_stloads_state.set(state);
                    }
                    Ok(_) | Err(_) => starter_stloads_state.set(StarterStloadsState::Failed),
                }
            }
            Ok(response) if response.status() == 401 || response.status() == 403 => {
                starter_stloads.set(StarterStloadsResponse::default());
                starter_stloads_state.set(StarterStloadsState::Failed);
            }
            Ok(_) | Err(_) => starter_stloads_state.set(StarterStloadsState::Failed),
        }
    });
}

fn submit_starter_stloads_action(
    route: &'static str,
    load_id: String,
    starter_stloads: RwSignal<StarterStloadsResponse>,
    starter_stloads_state: RwSignal<StarterStloadsState>,
    action_state: RwSignal<StarterStloadsActionState>,
    action_notice: RwSignal<Option<String>>,
) {
    let load_id = load_id.trim().to_string();
    if load_id.is_empty() || action_state.get_untracked() == StarterStloadsActionState::Running {
        return;
    }
    let payload = StarterStloadsActionRequest {
        load_id: load_id.clone(),
    };
    let idempotency_key = starter_stloads_idempotency_key(route, &load_id);
    let success_event = if route == STARTER_STLOADS_PUSH_ROUTE {
        "push_posted"
    } else {
        "push_queued"
    };

    action_state.set(StarterStloadsActionState::Running);
    action_notice.set(Some("Sending STLoads action.".to_string()));
    spawn_local(async move {
        let request = Request::post(route)
            .header(STARTER_STLOADS_CSRF_HEADER, STARTER_STLOADS_CSRF_TOKEN)
            .header(STARTER_STLOADS_IDEMPOTENCY_HEADER, &idempotency_key)
            .json(&payload);
        let Ok(request) = request else {
            action_state.set(StarterStloadsActionState::Failed);
            action_notice.set(Some("Push failed".to_string()));
            emit_starter_workflow_event("push_failed", "stloads", Some("request_build_failed"));
            return;
        };

        match request.send().await {
            Ok(response) if response.ok() || response.status() == 202 => {
                match response.json::<StarterStloadsActionResponse>().await {
                    Ok(action)
                        if action.source == "starter_tms"
                            && action.customer_route == TMS_CUSTOMER_ROUTE =>
                    {
                        action_state.set(StarterStloadsActionState::Succeeded);
                        let message = trimmed_or_none(Some(&action.message))
                            .or_else(|| trimmed_or_none(Some(&action.label)))
                            .unwrap_or_else(|| "Queue to STLoads".to_string());
                        action_notice.set(Some(message));
                        fetch_starter_stloads(starter_stloads, starter_stloads_state);
                        emit_starter_workflow_event(success_event, "stloads", None);
                    }
                    Ok(_) | Err(_) => {
                        action_state.set(StarterStloadsActionState::Failed);
                        action_notice.set(Some("Push failed".to_string()));
                        emit_starter_workflow_event(
                            "push_failed",
                            "stloads",
                            Some("response_invalid"),
                        );
                    }
                }
            }
            Ok(response) if response.status() == 409 => {
                action_state.set(StarterStloadsActionState::Failed);
                action_notice.set(Some("Needs update".to_string()));
                fetch_starter_stloads(starter_stloads, starter_stloads_state);
                emit_starter_workflow_event("push_failed", "stloads", Some("conflict"));
            }
            Ok(_) | Err(_) => {
                action_state.set(StarterStloadsActionState::Failed);
                action_notice.set(Some("Push failed".to_string()));
                emit_starter_workflow_event("push_failed", "stloads", Some("request_error"));
            }
        }
    });
}

fn starter_stloads_state_for_response(response: &StarterStloadsResponse) -> StarterStloadsState {
    if response.loads.is_empty() || response.empty {
        StarterStloadsState::Empty
    } else {
        StarterStloadsState::Ready
    }
}

fn starter_stloads_idempotency_key(route: &str, load_id: &str) -> String {
    format!(
        "starter-stloads:{:016x}:{}",
        starter_hash_token(&format!("{route}:{load_id}")),
        starter_checkout_timestamp()
    )
}

fn fetch_starter_settings(
    starter_settings: RwSignal<StarterSettingsResponse>,
    starter_settings_state: RwSignal<StarterSettingsState>,
) {
    starter_settings_state.set(StarterSettingsState::Loading);
    spawn_local(async move {
        let response = Request::get(STARTER_SETTINGS_ROUTE).send().await;
        match response {
            Ok(response) if response.ok() => {
                match response.json::<StarterSettingsResponse>().await {
                    Ok(settings) => {
                        starter_settings.set(settings);
                        starter_settings_state.set(StarterSettingsState::Ready);
                    }
                    Err(_) => starter_settings_state.set(StarterSettingsState::Failed),
                }
            }
            Ok(response) if response.status() == 401 || response.status() == 403 => {
                starter_settings.set(StarterSettingsResponse::default());
                starter_settings_state.set(StarterSettingsState::Failed);
            }
            Ok(_) | Err(_) => starter_settings_state.set(StarterSettingsState::Failed),
        }
    });
}

fn fetch_starter_rates(
    starter_rates: RwSignal<StarterRatesResponse>,
    starter_rates_state: RwSignal<StarterRatesState>,
) {
    starter_rates_state.set(StarterRatesState::Loading);
    spawn_local(async move {
        let response = Request::get(STARTER_RATES_ROUTE).send().await;
        match response {
            Ok(response) if response.ok() => match response.json::<StarterRatesResponse>().await {
                Ok(rates)
                    if rates.source == "starter_tms"
                        && rates.customer_route == TMS_CUSTOMER_ROUTE =>
                {
                    starter_rates.set(rates);
                    starter_rates_state.set(StarterRatesState::Ready);
                }
                Ok(_) | Err(_) => starter_rates_state.set(StarterRatesState::Failed),
            },
            Ok(response) if response.status() == 401 || response.status() == 403 => {
                starter_rates.set(StarterRatesResponse::default());
                starter_rates_state.set(StarterRatesState::Failed);
            }
            Ok(_) | Err(_) => starter_rates_state.set(StarterRatesState::Failed),
        }
    });
}

fn fetch_new_load_rate_matches(
    draft: StarterTmsDraft,
    query: String,
    rate_matches: RwSignal<Vec<NewLoadRateOption>>,
    selector_state: RwSignal<NewLoadRateSelectorState>,
) {
    selector_state.set(NewLoadRateSelectorState::Loading);
    spawn_local(async move {
        let route = starter_new_load_rate_lookup_route(&draft, &query);
        match Request::get(&route).send().await {
            Ok(response) if response.ok() => {
                match response.json::<NewLoadRateLookupResponse>().await {
                    Ok(payload) => {
                        let records = payload
                            .records
                            .into_iter()
                            .filter(|rate| starter_new_load_rate_matches_context(rate, &draft))
                            .collect::<Vec<_>>();
                        let state = if records.is_empty() {
                            NewLoadRateSelectorState::NoMatch
                        } else {
                            NewLoadRateSelectorState::Ready
                        };
                        rate_matches.set(records);
                        selector_state.set(state);
                    }
                    Err(_) => {
                        rate_matches.set(Vec::new());
                        selector_state.set(NewLoadRateSelectorState::Unavailable);
                    }
                }
            }
            Ok(response) if response.status() == 401 || response.status() == 403 => {
                rate_matches.set(Vec::new());
                selector_state.set(NewLoadRateSelectorState::Denied);
            }
            Ok(response) if response.status() == 409 || response.status() == 412 => {
                rate_matches.set(Vec::new());
                selector_state.set(NewLoadRateSelectorState::Stale);
            }
            Ok(_) | Err(_) => {
                rate_matches.set(Vec::new());
                selector_state.set(NewLoadRateSelectorState::Unavailable);
            }
        }
    });
}

fn save_new_load_rate_draft_handoff(
    draft: StarterTmsDraft,
    rates: StarterRatesResponse,
    actor: String,
    handoff_state: RwSignal<NewLoadRateDraftHandoffState>,
    handoff_notice: RwSignal<Option<String>>,
) {
    if handoff_state.get_untracked() == NewLoadRateDraftHandoffState::Saving {
        return;
    }
    if let Some(message) = starter_new_load_rate_draft_handoff_blocker(&draft, &rates) {
        handoff_state.set(NewLoadRateDraftHandoffState::Denied);
        handoff_notice.set(Some(message.to_string()));
        return;
    }
    let Some(payload) = starter_new_load_rate_draft_handoff_payload(&draft, &rates, &actor) else {
        handoff_state.set(NewLoadRateDraftHandoffState::Failed);
        handoff_notice.set(Some("Draft rate handoff could not prepare the route payload.".to_string()));
        return;
    };
    let idempotency_key = starter_new_load_rate_draft_handoff_idempotency_key(&payload);
    handoff_state.set(NewLoadRateDraftHandoffState::Saving);
    handoff_notice.set(Some("Saving draft rate through Finance Rates.".to_string()));
    spawn_local(async move {
        let request = Request::post(NEW_LOAD_RATE_DRAFT_HANDOFF_ROUTE)
            .header("x-sabertms-csrf", NEW_LOAD_RATE_DRAFT_HANDOFF_CSRF_TOKEN)
            .header("idempotency-key", &idempotency_key)
            .json(&payload);
        let Ok(request) = request else {
            handoff_state.set(NewLoadRateDraftHandoffState::Failed);
            handoff_notice.set(Some("Draft rate handoff payload was rejected before send.".to_string()));
            return;
        };
        match request.send().await {
            Ok(response) if response.ok() => {
                handoff_state.set(NewLoadRateDraftHandoffState::Saved);
                handoff_notice.set(Some("Draft rate saved in Rates for review; it was not activated or approved.".to_string()));
            }
            Ok(response) if response.status() == 401 || response.status() == 403 => {
                handoff_state.set(NewLoadRateDraftHandoffState::Denied);
                handoff_notice.set(Some("Finance rate write permission is required.".to_string()));
            }
            Ok(_) | Err(_) => {
                handoff_state.set(NewLoadRateDraftHandoffState::Failed);
                handoff_notice.set(Some("Draft rate handoff failed; no active approved rate was created.".to_string()));
            }
        }
    });
}

fn save_starter_rates(
    starter_rates: RwSignal<StarterRatesResponse>,
    starter_rates_state: RwSignal<StarterRatesState>,
    draft_notice: RwSignal<Option<StarterDraftNotice>>,
) {
    if starter_rates_state.get_untracked() == StarterRatesState::Saving {
        return;
    }
    let payload = starter_rates_update_payload(&starter_rates.get_untracked());
    if let Some(message) = starter_rates_update_blocker(&payload) {
        draft_notice.set(Some(starter_draft_notice_message(
            StarterDraftNoticeKind::Error,
            message,
        )));
        starter_rates_state.set(StarterRatesState::Failed);
        return;
    }

    let idempotency_key = starter_rates_idempotency_key(&payload);
    starter_rates_state.set(StarterRatesState::Saving);
    spawn_local(async move {
        let request = Request::patch(STARTER_RATES_ROUTE)
            .header(STARTER_RATES_CSRF_HEADER, STARTER_RATES_CSRF_TOKEN)
            .header(STARTER_RATES_IDEMPOTENCY_HEADER, &idempotency_key)
            .json(&payload);
        let Ok(request) = request else {
            starter_rates_state.set(StarterRatesState::Failed);
            draft_notice.set(Some(starter_draft_notice_message(
                StarterDraftNoticeKind::Error,
                "Rates could not be prepared for saving.",
            )));
            return;
        };
        match request.send().await {
            Ok(response) if response.ok() => match response.json::<StarterRatesResponse>().await {
                Ok(rates)
                    if rates.source == "starter_tms"
                        && rates.customer_route == TMS_CUSTOMER_ROUTE =>
                {
                    starter_rates.set(rates);
                    starter_rates_state.set(StarterRatesState::Saved);
                    draft_notice.set(Some(starter_draft_notice_message(
                        StarterDraftNoticeKind::Success,
                        "Broker rate configuration saved.",
                    )));
                    emit_starter_workflow_event("rate_saved", "rates", None);
                }
                Ok(_) | Err(_) => {
                    starter_rates_state.set(StarterRatesState::Failed);
                    draft_notice.set(Some(starter_draft_notice_message(
                        StarterDraftNoticeKind::Error,
                        "Rates saved response could not be read.",
                    )));
                }
            },
            Ok(response) if response.status() == 401 || response.status() == 403 => {
                starter_rates_state.set(StarterRatesState::Failed);
                draft_notice.set(Some(starter_draft_notice_message(
                    StarterDraftNoticeKind::Error,
                    "Your account cannot save rates yet.",
                )));
            }
            Ok(_) | Err(_) => {
                starter_rates_state.set(StarterRatesState::Failed);
                draft_notice.set(Some(starter_draft_notice_message(
                    StarterDraftNoticeKind::Error,
                    "Rates could not be saved. Try again.",
                )));
            }
        }
    });
}

fn fetch_starter_team(
    starter_team: RwSignal<StarterTeamResponse>,
    starter_team_state: RwSignal<StarterTeamState>,
) {
    starter_team_state.set(StarterTeamState::Loading);
    spawn_local(async move {
        let response = Request::get(STARTER_TEAM_ROUTE).send().await;
        match response {
            Ok(response) if response.ok() => match response.json::<StarterTeamResponse>().await {
                Ok(team) if team.model == "single_user" && !team.invite_enabled => {
                    starter_team.set(team);
                    starter_team_state.set(StarterTeamState::Ready);
                }
                Ok(_) | Err(_) => starter_team_state.set(StarterTeamState::Failed),
            },
            Ok(response) if response.status() == 401 || response.status() == 403 => {
                starter_team.set(StarterTeamResponse::default());
                starter_team_state.set(StarterTeamState::Failed);
            }
            Ok(_) | Err(_) => starter_team_state.set(StarterTeamState::Failed),
        }
    });
}

fn fetch_starter_support(
    starter_support: RwSignal<StarterSupportResponse>,
    starter_support_state: RwSignal<StarterSupportState>,
) {
    starter_support_state.set(StarterSupportState::Loading);
    spawn_local(async move {
        let response = Request::get(STARTER_SUPPORT_ROUTE).send().await;
        match response {
            Ok(response) if response.ok() => {
                match response.json::<StarterSupportResponse>().await {
                    Ok(support)
                        if support.storage_state == "contact_instructions_only"
                            && !support.message_create_enabled =>
                    {
                        starter_support.set(support);
                        starter_support_state.set(StarterSupportState::Ready);
                    }
                    Ok(_) | Err(_) => starter_support_state.set(StarterSupportState::Failed),
                }
            }
            Ok(response) if response.status() == 401 || response.status() == 403 => {
                starter_support.set(StarterSupportResponse::default());
                starter_support_state.set(StarterSupportState::Failed);
            }
            Ok(_) | Err(_) => starter_support_state.set(StarterSupportState::Failed),
        }
    });
}

fn fetch_starter_plan_usage(
    starter_plan_usage: RwSignal<StarterPlanUsageResponse>,
    starter_plan_usage_state: RwSignal<StarterPlanUsageState>,
) {
    starter_plan_usage_state.set(StarterPlanUsageState::Loading);
    spawn_local(async move {
        let response = Request::get(STARTER_TMS_USAGE_ROUTE).send().await;
        match response {
            Ok(response) if response.ok() => {
                match response.json::<StarterPlanUsageResponse>().await {
                    Ok(usage)
                        if usage.source == "starter_tms"
                            && usage.customer_route == TMS_CUSTOMER_ROUTE =>
                    {
                        starter_plan_usage.set(usage);
                        starter_plan_usage_state.set(StarterPlanUsageState::Ready);
                    }
                    Ok(_) | Err(_) => starter_plan_usage_state.set(StarterPlanUsageState::Failed),
                }
            }
            Ok(response) if response.status() == 401 || response.status() == 403 => {
                starter_plan_usage.set(StarterPlanUsageResponse::default());
                starter_plan_usage_state.set(StarterPlanUsageState::Failed);
            }
            Ok(_) | Err(_) => starter_plan_usage_state.set(StarterPlanUsageState::Failed),
        }
    });
}

fn start_starter_tms_checkout(
    starter_plan_usage: RwSignal<StarterPlanUsageResponse>,
    checkout_state: RwSignal<StarterBillingCheckoutState>,
) {
    if checkout_state.get_untracked() == StarterBillingCheckoutState::Starting {
        return;
    }
    let usage = starter_plan_usage.get_untracked();
    if !usage.billing_available {
        checkout_state.set(StarterBillingCheckoutState::Failed);
        return;
    }

    let idempotency_key = starter_tms_checkout_idempotency_key(&usage);
    let payload = StarterBillingSessionRequest {
        return_path: TMS_CUSTOMER_ROUTE.to_string(),
    };
    checkout_state.set(StarterBillingCheckoutState::Starting);
    emit_starter_workflow_event("checkout_started", "billing", None);

    spawn_local(async move {
        let request = Request::post(STARTER_TMS_CHECKOUT_ROUTE)
            .header(
                STARTER_TMS_BILLING_CSRF_HEADER,
                STARTER_TMS_BILLING_CSRF_TOKEN,
            )
            .header(STARTER_TMS_BILLING_IDEMPOTENCY_HEADER, &idempotency_key)
            .json(&payload);
        let Ok(request) = request else {
            checkout_state.set(StarterBillingCheckoutState::Failed);
            return;
        };

        match request.send().await {
            Ok(response) if response.ok() => {
                match response.json::<StarterBillingSessionResponse>().await {
                    Ok(session)
                        if session.state == "checkout_created"
                            && starter_redirect_to_billing(&session.url) => {}
                    _ => checkout_state.set(StarterBillingCheckoutState::Failed),
                }
            }
            _ => checkout_state.set(StarterBillingCheckoutState::Failed),
        }
    });
}

fn starter_tms_checkout_idempotency_key(usage: &StarterPlanUsageResponse) -> String {
    let tier = trimmed_or_none(Some(&usage.active_tier)).unwrap_or_else(|| {
        trimmed_or_none(usage.plan.as_deref()).unwrap_or_else(|| "saber_launch".to_string())
    });
    format!("starter-checkout:{tier}:{}", starter_checkout_timestamp())
}

#[cfg(target_arch = "wasm32")]
fn starter_checkout_timestamp() -> u64 {
    js_sys::Date::now() as u64
}

#[cfg(not(target_arch = "wasm32"))]
fn starter_checkout_timestamp() -> u64 {
    1
}

fn starter_redirect_to_billing(url: &str) -> bool {
    let safe_url = url.trim();
    if !safe_url.starts_with("https://") {
        return false;
    }

    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .map(|window| window.location().assign(safe_url).is_ok())
            .unwrap_or(false)
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

fn fetch_starter_document_retention(
    starter_document_retention: RwSignal<StarterDocumentRetentionResponse>,
    starter_document_retention_state: RwSignal<StarterDocumentRetentionState>,
) {
    starter_document_retention_state.set(StarterDocumentRetentionState::Loading);
    spawn_local(async move {
        let response = Request::get(STARTER_DOCUMENT_RETENTION_ROUTE).send().await;
        match response {
            Ok(response) if response.ok() => {
                match response.json::<StarterDocumentRetentionResponse>().await {
                    Ok(retention)
                        if retention.source == "starter_tms"
                            && retention.customer_route == TMS_CUSTOMER_ROUTE
                            && retention.mode == "documents_lite"
                            && retention.uploads.uploads_enabled
                            && !retention.cleanup.cleanup_job_enabled =>
                    {
                        starter_document_retention.set(retention);
                        starter_document_retention_state.set(StarterDocumentRetentionState::Ready);
                    }
                    Ok(_) | Err(_) => {
                        starter_document_retention_state.set(StarterDocumentRetentionState::Failed)
                    }
                }
            }
            Ok(response) if response.status() == 401 || response.status() == 403 => {
                starter_document_retention.set(StarterDocumentRetentionResponse::default());
                starter_document_retention_state.set(StarterDocumentRetentionState::Failed);
            }
            Ok(_) | Err(_) => {
                starter_document_retention_state.set(StarterDocumentRetentionState::Failed)
            }
        }
    });
}

fn fetch_starter_documents(
    starter_documents: RwSignal<StarterDocumentsResponse>,
    starter_documents_state: RwSignal<StarterDocumentsState>,
    load_id: Option<String>,
) {
    starter_documents_state.set(StarterDocumentsState::Loading);
    spawn_local(async move {
        let route = load_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| format!("{STARTER_DOCUMENTS_ROUTE}?load_id={value}"))
            .unwrap_or_else(|| STARTER_DOCUMENTS_ROUTE.to_string());
        let response = Request::get(&route).send().await;
        match response {
            Ok(response) if response.ok() => {
                match response.json::<StarterDocumentsResponse>().await {
                    Ok(documents)
                        if documents.source == "starter_tms"
                            && documents.customer_route == TMS_CUSTOMER_ROUTE =>
                    {
                        let state = starter_documents_state_for_response(&documents);
                        starter_documents.set(documents);
                        starter_documents_state.set(state);
                    }
                    Ok(_) | Err(_) => starter_documents_state.set(StarterDocumentsState::Failed),
                }
            }
            Ok(response) if response.status() == 401 || response.status() == 403 => {
                starter_documents.set(StarterDocumentsResponse::default());
                starter_documents_state.set(StarterDocumentsState::Failed);
            }
            Ok(_) | Err(_) => starter_documents_state.set(StarterDocumentsState::Failed),
        }
    });
}

fn starter_documents_state_for_response(
    response: &StarterDocumentsResponse,
) -> StarterDocumentsState {
    if response.empty || response.documents.is_empty() {
        StarterDocumentsState::Empty
    } else {
        StarterDocumentsState::Ready
    }
}

fn upload_starter_document(
    payload: StarterDocumentUploadPayload,
    starter_documents: RwSignal<StarterDocumentsResponse>,
    starter_documents_state: RwSignal<StarterDocumentsState>,
    starter_document_upload_state: RwSignal<StarterDocumentUploadState>,
    starter_document_notice: RwSignal<Option<String>>,
) {
    if starter_document_upload_state.get_untracked() == StarterDocumentUploadState::Uploading {
        return;
    }
    let idempotency_key = starter_document_upload_idempotency_key(&payload);
    let load_id = payload.load_id.clone();
    starter_document_upload_state.set(StarterDocumentUploadState::Uploading);
    starter_document_notice.set(Some("Uploading document metadata.".to_string()));

    spawn_local(async move {
        let request = Request::post(STARTER_DOCUMENTS_ROUTE)
            .header(STARTER_DOCUMENTS_CSRF_HEADER, STARTER_DOCUMENTS_CSRF_TOKEN)
            .header(STARTER_DOCUMENTS_IDEMPOTENCY_HEADER, &idempotency_key)
            .json(&payload);
        let Ok(request) = request else {
            starter_document_upload_state.set(StarterDocumentUploadState::Failed);
            starter_document_notice.set(Some("Upload could not be prepared.".to_string()));
            return;
        };

        match request.send().await {
            Ok(response) if response.ok() => {
                match response.json::<StarterDocumentUploadResponse>().await {
                    Ok(upload)
                        if upload.source == "starter_tms"
                            && upload.customer_route == TMS_CUSTOMER_ROUTE =>
                    {
                        starter_document_upload_state.set(StarterDocumentUploadState::Succeeded);
                        starter_document_notice
                            .set(Some("Document attached to the Starter load.".to_string()));
                        emit_starter_workflow_event("document_uploaded", "documents", None);
                        fetch_starter_documents(
                            starter_documents,
                            starter_documents_state,
                            Some(load_id),
                        );
                    }
                    Ok(_) | Err(_) => {
                        starter_document_upload_state.set(StarterDocumentUploadState::Failed);
                        starter_document_notice
                            .set(Some("Upload response could not be read.".to_string()));
                    }
                }
            }
            Ok(response) if response.status() == 400 || response.status() == 413 => {
                starter_document_upload_state.set(StarterDocumentUploadState::Failed);
                starter_document_notice.set(Some(
                    "Choose a supported PDF, image, or text document.".to_string(),
                ));
            }
            Ok(response) if response.status() == 401 || response.status() == 403 => {
                starter_document_upload_state.set(StarterDocumentUploadState::Failed);
                starter_document_notice.set(Some(
                    "Saber Launch access is needed for document upload.".to_string(),
                ));
            }
            Ok(response) if response.status() == 404 => {
                starter_document_upload_state.set(StarterDocumentUploadState::Failed);
                starter_document_notice.set(Some(
                    "Create a Starter load before attaching documents.".to_string(),
                ));
            }
            Ok(_) | Err(_) => {
                starter_document_upload_state.set(StarterDocumentUploadState::Failed);
                starter_document_notice.set(Some(
                    "Document upload is temporarily unavailable.".to_string(),
                ));
            }
        }
    });
}

fn starter_document_upload_payload_from_file_name(
    load_id: &str,
    intent: &str,
    file_value: &str,
) -> Option<StarterDocumentUploadPayload> {
    let file_name = starter_document_file_name_from_input(file_value)?;
    let content_type = starter_document_content_type_from_name(&file_name)?;
    if load_id.trim().is_empty() || intent.trim().is_empty() || file_name.is_empty() {
        return None;
    }
    Some(StarterDocumentUploadPayload {
        load_id: load_id.trim().to_string(),
        intent: intent.trim().to_string(),
        file_name,
        content_type,
        file_size_bytes: 1,
    })
}

fn starter_document_file_name_from_input(value: &str) -> Option<String> {
    value
        .trim()
        .rsplit(['\\', '/'])
        .next()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn starter_document_content_type_from_name(file_name: &str) -> Option<String> {
    match file_name.rsplit('.').next()?.to_ascii_lowercase().as_str() {
        "pdf" => Some("application/pdf".to_string()),
        "png" => Some("image/png".to_string()),
        "jpg" | "jpeg" => Some("image/jpeg".to_string()),
        "txt" => Some("text/plain".to_string()),
        _ => None,
    }
}

fn starter_document_upload_idempotency_key(payload: &StarterDocumentUploadPayload) -> String {
    format!(
        "starter-doc-upload:{}:{}:{}:{}",
        payload.load_id,
        payload.intent,
        payload.file_size_bytes,
        starter_document_name_fingerprint(&payload.file_name)
    )
}

fn starter_document_name_fingerprint(value: &str) -> u32 {
    value.bytes().fold(0u32, |acc, byte| {
        acc.wrapping_mul(31).wrapping_add(byte as u32)
    })
}

fn save_starter_settings(
    starter_settings: RwSignal<StarterSettingsResponse>,
    starter_settings_state: RwSignal<StarterSettingsState>,
    draft_notice: RwSignal<Option<StarterDraftNotice>>,
) {
    if starter_settings_state.get_untracked() == StarterSettingsState::Saving {
        return;
    }

    let payload = starter_settings_update_payload(&starter_settings.get_untracked());
    if let Some(message) = starter_settings_update_blocker(&payload) {
        draft_notice.set(Some(starter_draft_notice_message(
            StarterDraftNoticeKind::Error,
            message,
        )));
        return;
    }

    let idempotency_key = starter_settings_idempotency_key(&payload);
    starter_settings_state.set(StarterSettingsState::Saving);
    draft_notice.set(Some(starter_draft_notice_message(
        StarterDraftNoticeKind::Info,
        "Saving Saber Launch account settings.",
    )));

    spawn_local(async move {
        let request = Request::patch(STARTER_SETTINGS_ROUTE)
            .header(STARTER_SETTINGS_CSRF_HEADER, STARTER_SETTINGS_CSRF_TOKEN)
            .header(STARTER_SETTINGS_IDEMPOTENCY_HEADER, &idempotency_key)
            .json(&payload);
        let Ok(request) = request else {
            starter_settings_state.set(StarterSettingsState::Failed);
            draft_notice.set(Some(starter_draft_notice_message(
                StarterDraftNoticeKind::Error,
                "Settings could not be saved. Check the fields and try again.",
            )));
            return;
        };

        match request.send().await {
            Ok(response) if response.ok() => {
                match response.json::<StarterSettingsResponse>().await {
                    Ok(settings) => {
                        starter_settings.set(settings);
                        starter_settings_state.set(StarterSettingsState::Saved);
                        draft_notice.set(Some(starter_draft_notice_message(
                            StarterDraftNoticeKind::Success,
                            "Saber Launch account settings saved.",
                        )));
                        emit_starter_workflow_event("readiness_completed", "settings", None);
                    }
                    Err(_) => {
                        starter_settings_state.set(StarterSettingsState::Failed);
                        draft_notice.set(Some(starter_draft_notice_message(
                            StarterDraftNoticeKind::Error,
                            "Settings saved response was not available. Refresh and check again.",
                        )));
                    }
                }
            }
            Ok(response) => {
                starter_settings_state.set(StarterSettingsState::Failed);
                let message = match response.status() {
                    400 => "Check the settings fields and try again.",
                    401 => "Your session expired. Sign in again before saving settings.",
                    403 => "Your account cannot update Saber Launch settings yet.",
                    409 => "These settings were already saved. Refresh and check again.",
                    500..=599 => "Settings are temporarily unavailable. Try again shortly.",
                    _ => "Settings could not be saved. Try again shortly.",
                };
                draft_notice.set(Some(starter_draft_notice_message(
                    StarterDraftNoticeKind::Error,
                    message,
                )));
            }
            Err(_) => {
                starter_settings_state.set(StarterSettingsState::Failed);
                draft_notice.set(Some(starter_draft_notice_message(
                    StarterDraftNoticeKind::Error,
                    "Settings are temporarily unavailable. Try again shortly.",
                )));
            }
        }
    });
}

fn create_starter_tms_load(
    draft_storage_key: RwSignal<Option<String>>,
    draft: RwSignal<StarterTmsDraft>,
    draft_notice: RwSignal<Option<StarterDraftNotice>>,
    create_state: RwSignal<StarterLoadCreateState>,
    created_load: RwSignal<Option<StarterCreatedLoad>>,
    home_summary: RwSignal<StarterHomeSummaryResponse>,
    home_summary_state: RwSignal<StarterHomeSummaryState>,
    load_summary: RwSignal<StarterLoadSummaryResponse>,
    load_summary_state: RwSignal<StarterLoadSummaryState>,
    load_statuses: RwSignal<StarterLoadStatusesResponse>,
    load_statuses_state: RwSignal<StarterLoadStatusesState>,
) {
    if matches!(
        create_state.get_untracked(),
        StarterLoadCreateState::Submitting | StarterLoadCreateState::Created
    ) {
        return;
    }

    let current_draft = draft.get_untracked();
    let Some(payload) = starter_load_create_payload(&current_draft) else {
        emit_starter_validation_blocked(&current_draft);
        draft_notice.set(Some(starter_blocked_submit_notice()));
        return;
    };
    let idempotency_key = starter_load_create_idempotency_key(&current_draft);
    let idempotency_hash = format!("{:016x}", starter_hash_token(&idempotency_key));
    let correlation_id = starter_observability_correlation_id("create_load", &idempotency_key);
    let issues = starter_validation_issues(&current_draft);

    emit_starter_validation_summary(&current_draft);
    emit_starter_observability_event(starter_observability_payload(
        "create_load_attempt",
        "create_load",
        None,
        correlation_id.clone(),
        starter_observability_metadata(&[
            (
                "blocker_count",
                json!(starter_issue_count_by_severity(
                    &issues,
                    StarterValidationSeverity::Blocker,
                )),
            ),
            (
                "warning_count",
                json!(starter_issue_count_by_severity(
                    &issues,
                    StarterValidationSeverity::Warning,
                )),
            ),
            ("idempotency_hash", json!(idempotency_hash)),
            ("request_ready", json!(true)),
            ("route_family", json!("load_create")),
        ]),
    ));
    create_state.set(StarterLoadCreateState::Submitting);
    created_load.set(None);
    draft_notice.set(Some(starter_load_create_submitting_notice()));

    spawn_local(async move {
        let request = Request::post(STARTER_LOAD_CREATE_ROUTE)
            .header(
                STARTER_LOAD_CREATE_CSRF_HEADER,
                STARTER_LOAD_CREATE_CSRF_TOKEN,
            )
            .header(STARTER_LOAD_CREATE_IDEMPOTENCY_HEADER, &idempotency_key)
            .json(&payload);
        let Ok(request) = request else {
            create_state.set(StarterLoadCreateState::Failed);
            draft_notice.set(Some(starter_load_create_failure_notice(400)));
            emit_starter_observability_event(starter_observability_payload(
                "create_load_failure",
                "create_load",
                Some("request_build_failed"),
                correlation_id.clone(),
                starter_observability_metadata(&[
                    ("route_family", json!("load_create")),
                    ("status_code", json!(400)),
                    ("status_class", json!("client_error")),
                ]),
            ));
            return;
        };

        let response = request.send().await;
        match response {
            Ok(response) if response.status() == 201 || response.ok() => {
                let status = response.status();
                match response.json::<StarterCreatedLoad>().await {
                    Ok(load)
                        if !load.id.trim().is_empty() || !load.load_number.trim().is_empty() =>
                    {
                        if let Some(storage_key) = draft_storage_key.get_untracked() {
                            let _ = remove_starter_tms_draft(&storage_key);
                        }
                        create_state.set(StarterLoadCreateState::Created);
                        created_load.set(Some(load.clone()));
                        draft_notice.set(Some(starter_load_create_success_notice(&load)));
                        fetch_starter_home_summary(home_summary, home_summary_state);
                        fetch_starter_load_summary(load_summary, load_summary_state);
                        fetch_starter_load_statuses(load_statuses, load_statuses_state);
                        emit_starter_observability_event(starter_observability_payload(
                            "create_load_success",
                            "create_load",
                            None,
                            correlation_id.clone(),
                            starter_observability_metadata(&[
                                ("route_family", json!("load_create")),
                                ("status_code", json!(status)),
                                (
                                    "status_class",
                                    json!(starter_observability_status_class(status)),
                                ),
                                ("created_load_identity_present", json!(true)),
                            ]),
                        ));
                        emit_starter_workflow_event("load_created", "create_load", None);
                    }
                    _ => {
                        create_state.set(StarterLoadCreateState::Failed);
                        draft_notice.set(Some(starter_load_create_failure_notice(500)));
                        emit_starter_observability_event(starter_observability_payload(
                            "create_load_failure",
                            "create_load",
                            Some("response_invalid"),
                            correlation_id.clone(),
                            starter_observability_metadata(&[
                                ("route_family", json!("load_create")),
                                ("status_code", json!(status)),
                                (
                                    "status_class",
                                    json!(starter_observability_status_class(status)),
                                ),
                                ("created_load_identity_present", json!(false)),
                            ]),
                        ));
                    }
                }
            }
            Ok(response) => {
                let status = response.status();
                let failure_category = starter_observability_failure_for_status(status);
                let metadata = starter_observability_metadata(&[
                    ("route_family", json!("load_create")),
                    ("status_code", json!(status)),
                    (
                        "status_class",
                        json!(starter_observability_status_class(status)),
                    ),
                ]);
                create_state.set(StarterLoadCreateState::Failed);
                draft_notice.set(Some(starter_load_create_failure_notice(status)));
                if status == 402 {
                    emit_starter_observability_event(starter_observability_payload(
                        "subscription_denial",
                        "create_load",
                        Some(failure_category),
                        correlation_id.clone(),
                        metadata.clone(),
                    ));
                }
                emit_starter_observability_event(starter_observability_payload(
                    "create_load_failure",
                    "create_load",
                    Some(failure_category),
                    correlation_id.clone(),
                    metadata,
                ));
            }
            Err(_) => {
                create_state.set(StarterLoadCreateState::Failed);
                draft_notice.set(Some(starter_load_create_failure_notice(503)));
                emit_starter_observability_event(starter_observability_payload(
                    "create_load_failure",
                    "create_load",
                    Some("network_error"),
                    correlation_id,
                    starter_observability_metadata(&[
                        ("route_family", json!("load_create")),
                        ("status_class", json!("request_error")),
                    ]),
                ));
            }
        }
    });
}

fn starter_fields_for_section(section: StarterTmsSection) -> Vec<StarterBuildLoadField> {
    starter_build_load_fields()
        .into_iter()
        .filter(|field| field.section == section)
        .collect()
}

fn starter_place_datalist_view(
    datalist_id: &'static str,
    suggestions: RwSignal<Vec<StarterPlaceSuggestion>>,
) -> View {
    view! {
        <datalist id=datalist_id>
            {move || suggestions
                .get()
                .into_iter()
                .filter(|suggestion| !suggestion.description.trim().is_empty())
                .map(|suggestion| {
                    let label = starter_place_suggestion_label(&suggestion);
                    view! {
                        <option value=suggestion.description>{label}</option>
                    }
                })
                .collect_view()}
        </datalist>
    }
    .into_view()
}

fn starter_field_issue_id(field_id: &'static str) -> String {
    format!("{field_id}-validation")
}

fn starter_field_help_id(field_id: &'static str) -> String {
    format!("{field_id}-help")
}

fn starter_field_help_text(field_id: &'static str) -> &'static str {
    match field_id {
        "customer_name" => "Use the customer name that should appear on the load record.",
        "customer_contact" => "Add the person, phone, or email your team can use for updates.",
        "load_reference" => "Enter the customer PO, order, or internal reference if available.",
        "pickup_location" => "Search and select the pickup city, facility, or full address.",
        "pickup_date" => "Choose the pickup date promised to the customer.",
        "dropoff_location" => "Search and select the delivery city, facility, or full address.",
        "delivery_date" => "Choose the delivery date expected for this lane.",
        "equipment" => "Enter the equipment type or requirements for dispatch.",
        "commodity" => "Describe the freight in customer-safe language.",
        "weight" => "Use pounds and keep the value within legal load limits.",
        _ => "Enter the value needed for this load.",
    }
}

fn starter_field_width_class(field_id: &'static str) -> &'static str {
    match field_id {
        "pickup_location" | "dropoff_location" | "customer_name" | "customer_contact"
        | "commodity" => "starter-field-width-wide",
        "pickup_date" | "delivery_date" | "weight" => "starter-field-width-short",
        _ => "starter-field-width-standard",
    }
}

fn starter_field_class(draft: &StarterTmsDraft, field_id: &'static str) -> &'static str {
    let issues = starter_validation_issues(draft);
    match starter_field_primary_issue(&issues, field_id).map(|issue| issue.severity) {
        Some(StarterValidationSeverity::Blocker) => "starter-field starter-field-blocked",
        Some(StarterValidationSeverity::Warning) => "starter-field starter-field-warning",
        None => "starter-field",
    }
}

fn starter_field_is_blocked(draft: &StarterTmsDraft, field_id: &'static str) -> bool {
    let issues = starter_validation_issues(draft);
    starter_field_primary_issue(&issues, field_id)
        .map(|issue| issue.severity == StarterValidationSeverity::Blocker)
        .unwrap_or(false)
}

fn starter_field_issue_view(draft: RwSignal<StarterTmsDraft>, field_id: &'static str) -> View {
    view! {
        {move || {
            let issues = starter_validation_issues(&draft.get());
            starter_field_primary_issue(&issues, field_id)
                .map(|issue| {
                    view! {
                        <p
                            id=starter_field_issue_id(field_id)
                            class=starter_issue_class(issue.severity)
                        >
                            {issue.message}
                        </p>
                    }
                })
        }}
    }
    .into_view()
}

fn starter_field_view(
    field: StarterBuildLoadField,
    draft: RwSignal<StarterTmsDraft>,
    pickup_suggestions: RwSignal<Vec<StarterPlaceSuggestion>>,
    dropoff_suggestions: RwSignal<Vec<StarterPlaceSuggestion>>,
) -> View {
    let field_id = field.id;
    match field.autocomplete_kind {
        StarterAutocompleteKind::Place if field.id == "pickup_location" => view! {
            <label
                class=move || format!(
                    "{} {}",
                    starter_field_class(&draft.get(), field_id),
                    starter_field_width_class(field_id),
                )
                for=field.id
            >
                <span>{field.label}</span>
                <input
                    id=field.id
                    name=field.id
                    type=field.input_type
                    placeholder=field.placeholder
                    autocomplete="off"
                    list=STARTER_PICKUP_DATALIST_ID
                    aria-invalid=move || starter_field_is_blocked(&draft.get(), field_id).to_string()
                    aria-describedby=format!("{} {}", starter_field_help_id(field_id), starter_field_issue_id(field_id))
                    prop:value=move || starter_draft_field_value(&draft.get(), field_id)
                    on:input=move |event| {
                        let value = event_target_value(&event);
                        let current_suggestions = pickup_suggestions.get_untracked();
                        draft.update(|draft| {
                            starter_update_draft_field(
                                draft,
                                field_id,
                                value.clone(),
                                &current_suggestions,
                            );
                        });
                        fetch_starter_place_suggestions(
                            value,
                            pickup_suggestions,
                            draft,
                            field_id,
                        );
                    }
                />
                <p id=starter_field_help_id(field_id) class="starter-build-load-field-help">
                    {starter_field_help_text(field_id)}
                </p>
                {starter_place_datalist_view(STARTER_PICKUP_DATALIST_ID, pickup_suggestions)}
                {starter_field_issue_view(draft, field_id)}
            </label>
        }
        .into_view(),
        StarterAutocompleteKind::Place if field.id == "dropoff_location" => view! {
            <label
                class=move || format!(
                    "{} {}",
                    starter_field_class(&draft.get(), field_id),
                    starter_field_width_class(field_id),
                )
                for=field.id
            >
                <span>{field.label}</span>
                <input
                    id=field.id
                    name=field.id
                    type=field.input_type
                    placeholder=field.placeholder
                    autocomplete="off"
                    list=STARTER_DROPOFF_DATALIST_ID
                    aria-invalid=move || starter_field_is_blocked(&draft.get(), field_id).to_string()
                    aria-describedby=format!("{} {}", starter_field_help_id(field_id), starter_field_issue_id(field_id))
                    prop:value=move || starter_draft_field_value(&draft.get(), field_id)
                    on:input=move |event| {
                        let value = event_target_value(&event);
                        let current_suggestions = dropoff_suggestions.get_untracked();
                        draft.update(|draft| {
                            starter_update_draft_field(
                                draft,
                                field_id,
                                value.clone(),
                                &current_suggestions,
                            );
                        });
                        fetch_starter_place_suggestions(
                            value,
                            dropoff_suggestions,
                            draft,
                            field_id,
                        );
                    }
                />
                <p id=starter_field_help_id(field_id) class="starter-build-load-field-help">
                    {starter_field_help_text(field_id)}
                </p>
                {starter_place_datalist_view(STARTER_DROPOFF_DATALIST_ID, dropoff_suggestions)}
                {starter_field_issue_view(draft, field_id)}
            </label>
        }
        .into_view(),
        _ => view! {
            <label
                class=move || format!(
                    "{} {}",
                    starter_field_class(&draft.get(), field_id),
                    starter_field_width_class(field_id),
                )
                for=field.id
            >
                <span>{field.label}</span>
                <input
                    id=field.id
                    name=field.id
                    type=field.input_type
                    placeholder=field.placeholder
                    autocomplete="off"
                    aria-invalid=move || starter_field_is_blocked(&draft.get(), field_id).to_string()
                    aria-describedby=format!("{} {}", starter_field_help_id(field_id), starter_field_issue_id(field_id))
                    prop:value=move || starter_draft_field_value(&draft.get(), field_id)
                    on:input=move |event| {
                        let value = event_target_value(&event);
                        draft.update(|draft| {
                            starter_update_draft_field(draft, field_id, value, &[]);
                        });
                    }
                />
                <p id=starter_field_help_id(field_id) class="starter-build-load-field-help">
                    {starter_field_help_text(field_id)}
                </p>
                {starter_field_issue_view(draft, field_id)}
            </label>
        }
        .into_view(),
    }
}

fn starter_event_target_checked(event: &leptos::ev::Event) -> bool {
    event_target::<web_sys::HtmlInputElement>(event).checked()
}

fn starter_document_checklist_class(draft: &StarterTmsDraft) -> &'static str {
    let issues = starter_validation_issues(draft);
    match starter_field_primary_issue(&issues, "required_docs").map(|issue| issue.severity) {
        Some(StarterValidationSeverity::Blocker) => {
            "starter-doc-checklist starter-doc-checklist-blocked"
        }
        Some(StarterValidationSeverity::Warning) => {
            "starter-doc-checklist starter-doc-checklist-warning"
        }
        None => "starter-doc-checklist",
    }
}

fn starter_document_readiness_state(checklist: &StarterDocumentChecklist) -> &'static str {
    if checklist.has_selection() {
        "ready"
    } else {
        "missing"
    }
}

fn unified_tms_rate_document_route_contracts() -> Vec<UnifiedTmsRateDocumentRouteContract> {
    vec![
        UnifiedTmsRateDocumentRouteContract {
            module: UnifiedTmsModuleId::Rates,
            browser_route: TMS_CUSTOMER_ROUTE,
            read_route: "GET /api/starter-tms/rates",
            write_route: Some("PATCH /api/starter-tms/rates"),
            upload_route: None,
            preview_route: Some("panel:rates"),
            export_route: None,
            customer_safe_fields: &[
                "linehaul",
                "fuel",
                "accessorial_policy",
                "cargo_equipment_rate_notes",
                "carrier_facing_rate_confirmation_values",
                "load_specific_overrides",
            ],
        },
        UnifiedTmsRateDocumentRouteContract {
            module: UnifiedTmsModuleId::Documents,
            browser_route: TMS_CUSTOMER_ROUTE,
            read_route: "GET /api/starter-tms/documents",
            write_route: Some("POST /api/starter-tms/documents"),
            upload_route: Some("POST /api/starter-tms/documents"),
            preview_route: Some("panel:documents"),
            export_route: Some("browser:packet-export-pdf"),
            customer_safe_fields: &[
                "selected_legal_documents",
                "packet_preview",
                "pdf_export",
                "documents_lite_upload",
                "scan_state",
                "retention_state",
            ],
        },
    ]
}

fn unified_tms_load_rate_context(
    draft: &StarterTmsDraft,
    rates: &StarterRatesResponse,
) -> UnifiedTmsLoadRateContext {
    let config = &rates.configuration;
    let carrier_facing_total_cents = starter_rates_quote_miles(draft)
        .and_then(|miles| starter_rates_quote_total_cents(config, miles));

    UnifiedTmsLoadRateContext {
        load_reference: starter_freight_packet_reference(draft),
        source_route: "GET /api/starter-tms/rates",
        write_route: "PATCH /api/starter-tms/rates",
        pricing_mode: config.pricing_mode.clone(),
        currency: config.currency.clone(),
        linehaul_rate_cents_per_mile: config.linehaul_rate_cents_per_mile,
        minimum_charge_cents: config.minimum_charge_cents,
        fuel_surcharge_basis_points: config.fuel_surcharge_basis_points,
        accessorial_policy: config.accessorial_policy.clone(),
        quote_expiration_days: config.quote_expiration_days,
        rate_confirmation_required: config.rate_confirmation_required,
        carrier_facing_total_cents,
        load_specific_override_state: "draft_rate_context",
        customer_quote_terms: config.customer_quote_terms.clone(),
    }
}

fn starter_document_response_has_rate_confirmation(documents: &StarterDocumentsResponse) -> bool {
    documents.documents.iter().any(|document| {
        document
            .intent
            .eq_ignore_ascii_case("upload_rate_confirmation")
            || document.label.eq_ignore_ascii_case("Rate confirmation")
            || document.file_name.to_ascii_lowercase().contains("rate")
    })
}

fn unified_tms_packet_blocker(
    code: &'static str,
    label: &'static str,
    fix_module: UnifiedTmsModuleId,
    fix_area: StarterTmsWorkspaceArea,
    fix_section: StarterTmsSection,
    fix_route: &'static str,
) -> UnifiedTmsPacketBlocker {
    UnifiedTmsPacketBlocker {
        code,
        label,
        fix_module,
        fix_area,
        fix_section,
        fix_route,
    }
}

fn unified_tms_packet_blockers(
    draft: &StarterTmsDraft,
    rates: &StarterRatesResponse,
    rates_state: StarterRatesState,
    documents: &StarterDocumentsResponse,
) -> Vec<UnifiedTmsPacketBlocker> {
    let mut blockers = Vec::new();
    if starter_freight_packet_documents(&draft.required_docs).is_empty()
        && documents.documents.is_empty()
    {
        blockers.push(unified_tms_packet_blocker(
            "required_documents_missing",
            "Select required documents or attach a load document before exporting the packet.",
            UnifiedTmsModuleId::Documents,
            StarterTmsWorkspaceArea::Retention,
            StarterTmsSection::Docs,
            "panel:documents",
        ));
    }

    if rates_state == StarterRatesState::Failed {
        blockers.push(unified_tms_packet_blocker(
            "rates_unavailable",
            "Rates are temporarily unavailable.",
            UnifiedTmsModuleId::Rates,
            StarterTmsWorkspaceArea::Rates,
            StarterTmsSection::Rate,
            "panel:rates",
        ));
    }

    let payload = starter_rates_update_payload(rates);
    if starter_rates_update_blocker(&payload).is_some() {
        blockers.push(unified_tms_packet_blocker(
            "rate_configuration_invalid",
            "Complete rate configuration before packet export or STLoads handoff.",
            UnifiedTmsModuleId::Rates,
            StarterTmsWorkspaceArea::Rates,
            StarterTmsSection::Rate,
            "panel:rates",
        ));
    }

    if rates.configuration.pricing_mode != "manual_quote"
        && starter_rates_quote_miles(draft).is_none()
    {
        blockers.push(unified_tms_packet_blocker(
            "mileage_required",
            "Estimate mileage before packet export or STLoads handoff.",
            UnifiedTmsModuleId::NewLoad,
            StarterTmsWorkspaceArea::Build,
            StarterTmsSection::Route,
            "build-section:route",
        ));
    }

    if rates.configuration.rate_confirmation_required
        && !draft.required_docs.rate_confirmation
        && !starter_document_response_has_rate_confirmation(documents)
    {
        blockers.push(unified_tms_packet_blocker(
            "rate_confirmation_required",
            "Select or attach the carrier rate confirmation before packet export.",
            UnifiedTmsModuleId::Documents,
            StarterTmsWorkspaceArea::Retention,
            StarterTmsSection::Docs,
            "panel:documents",
        ));
    }

    blockers
}

fn unified_tms_packet_export_disabled(
    draft: &StarterTmsDraft,
    rates: &StarterRatesResponse,
    rates_state: StarterRatesState,
    documents: &StarterDocumentsResponse,
) -> bool {
    !unified_tms_packet_blockers(draft, rates, rates_state, documents).is_empty()
}

fn unified_tms_stloads_handoff_blockers(
    draft: &StarterTmsDraft,
    rates: &StarterRatesResponse,
    rates_state: StarterRatesState,
    documents: &StarterDocumentsResponse,
) -> Vec<UnifiedTmsPacketBlocker> {
    unified_tms_packet_blockers(draft, rates, rates_state, documents)
}

fn unified_tms_freight_packet_manifest(
    draft: &StarterTmsDraft,
    company: &str,
    settings: &StarterSettingsResponse,
    rates: &StarterRatesResponse,
    rates_state: StarterRatesState,
    documents: &StarterDocumentsResponse,
) -> UnifiedTmsFreightPacketManifest {
    let selected_documents = starter_legal_freight_packet_documents(
        draft,
        &starter_freight_packet_company_name(company),
        settings,
        rates,
    )
    .into_iter()
    .map(|document| document.title.to_string())
    .collect::<Vec<_>>();
    let blockers = unified_tms_packet_blockers(draft, rates, rates_state, documents);
    let cross_border_readiness = if starter_packet_cross_border_canada(draft) {
        "Review required for United States / Canada movement.".to_string()
    } else {
        "Review not required for this domestic lane.".to_string()
    };

    UnifiedTmsFreightPacketManifest {
        subscribed_company: starter_freight_packet_company_name(company),
        export_label: "Export PDF",
        pdf_export_available: blockers.is_empty() && documents.packet_export_enabled,
        preview_route: "panel:documents",
        export_route: "browser:packet-export-pdf",
        upload_route: STARTER_DOCUMENTS_ROUTE,
        selected_documents,
        attached_document_count: documents.documents.len(),
        cross_border_readiness,
        blocker_codes: blockers.into_iter().map(|blocker| blocker.code).collect(),
    }
}

fn starter_freight_packet_view(
    draft: RwSignal<StarterTmsDraft>,
    company: RwSignal<String>,
    starter_settings: RwSignal<StarterSettingsResponse>,
    starter_rates: RwSignal<StarterRatesResponse>,
    starter_rates_state: RwSignal<StarterRatesState>,
    starter_documents: RwSignal<StarterDocumentsResponse>,
) -> View {
    view! {
        <section class="starter-freight-packet" aria-label="Freight packet">
            <div class="starter-freight-packet-header">
                <div>
                    <span>"Freight packet"</span>
                    <strong>{move || {
                        let current = draft.get();
                        let company_name = starter_freight_packet_company_name(&company.get());
                        let settings = starter_settings.get();
                        let rates = starter_rates.get();
                        let count = starter_legal_freight_packet_documents(
                            &current,
                            &company_name,
                            &settings,
                            &rates,
                        ).len();
                        match count {
                            0 => "No documents selected".to_string(),
                            1 => "1 document selected".to_string(),
                            count => format!("{count} documents selected"),
                        }
                    }}</strong>
                </div>
                <button
                    type="button"
                    prop:disabled=move || unified_tms_packet_export_disabled(
                        &draft.get(),
                        &starter_rates.get(),
                        starter_rates_state.get(),
                        &starter_documents.get(),
                    )
                    on:click=move |_| print_starter_freight_packet()
                >
                    "Export PDF"
                </button>
            </div>
            {move || {
                let blockers = unified_tms_packet_blockers(
                    &draft.get(),
                    &starter_rates.get(),
                    starter_rates_state.get(),
                    &starter_documents.get(),
                );
                if blockers.is_empty() {
                    view! {
                        <p>{starter_freight_packet_empty_copy(&draft.get().required_docs)}</p>
                    }.into_view()
                } else {
                    view! {
                        <div class="starter-packet-blocker-list" role="status">
                            {blockers
                                .into_iter()
                                .map(|blocker| view! {
                                    <div data-blocker=blocker.code data-fix-route=blocker.fix_route>
                                        <span>{blocker.label}</span>
                                        <small>{format!(
                                            "Fix in {}",
                                            unified_tms_module_for_id(blocker.fix_module).label,
                                        )}</small>
                                    </div>
                                })
                                .collect_view()}
                        </div>
                    }.into_view()
                }
            }}
            <div class="starter-freight-packet-print" aria-label="Printable freight packet">
                {move || {
                    let current = draft.get();
                    let company_name = starter_freight_packet_company_name(&company.get());
                    let reference = starter_freight_packet_reference(&current);
                    let settings = starter_settings.get();
                    let rates = starter_rates.get();
                    let documents = starter_legal_freight_packet_documents(
                        &current,
                        &company_name,
                        &settings,
                        &rates,
                    );
                    let cover_sections = starter_freight_packet_cover_sections(
                        &current,
                        &company_name,
                        &settings,
                        &rates,
                        &documents,
                    );

                    view! {
                        <article class="starter-freight-packet-cover">
                            <header>
                                <span>"Saber TMS freight packet"</span>
                                <h2>{reference.clone()}</h2>
                                <p>{format!("Subscribed company: {company_name}")}</p>
                            </header>
                            <div class="starter-freight-packet-sections">
                                {cover_sections
                                    .into_iter()
                                    .map(starter_packet_section_view)
                                    .collect_view()}
                            </div>
                        </article>
                        <div class="starter-freight-packet-documents">
                            {documents
                                .into_iter()
                                .map(|document| {
                                    view! {
                                        <article
                                            class="starter-freight-packet-document"
                                            data-document=document.kind
                                            data-state=document.completion_state
                                        >
                                            <header>
                                                <span>"Required document"</span>
                                                <h3>{document.title}</h3>
                                                <p>{format!("Subscribed company: {company_name}")}</p>
                                                <small>{document.legal_reference}</small>
                                            </header>
                                            <div class="starter-freight-packet-sections">
                                                {document
                                                    .sections
                                                    .into_iter()
                                                    .map(starter_packet_section_view)
                                                    .collect_view()}
                                            </div>
                                            <footer>
                                                {format!(
                                                    "Requirement: {} Status: {}",
                                                    document.requirement,
                                                    starter_title_case(document.completion_state),
                                                )}
                                            </footer>
                                        </article>
                                    }
                                })
                                .collect_view()}
                        </div>
                    }
                }}
            </div>
        </section>
    }
    .into_view()
}

fn starter_packet_section_view(section: StarterFreightPacketSection) -> View {
    view! {
        <section class="starter-freight-packet-section">
            <h4>{section.title}</h4>
            <dl>
                {section
                    .fields
                    .into_iter()
                    .map(|field| view! {
                        <div>
                            <dt>{field.label}</dt>
                            <dd>{field.value}</dd>
                        </div>
                    })
                    .collect_view()}
            </dl>
            {if section.notes.is_empty() {
                view! {}.into_view()
            } else {
                view! {
                    <ul>
                        {section
                            .notes
                            .into_iter()
                            .map(|note| view! { <li>{note}</li> })
                            .collect_view()}
                    </ul>
                }.into_view()
            }}
        </section>
    }
    .into_view()
}

fn starter_document_readiness_view(
    draft: RwSignal<StarterTmsDraft>,
    company: RwSignal<String>,
    starter_settings: RwSignal<StarterSettingsResponse>,
    starter_rates: RwSignal<StarterRatesResponse>,
    starter_rates_state: RwSignal<StarterRatesState>,
    starter_documents: RwSignal<StarterDocumentsResponse>,
) -> View {
    view! {
        <div class="starter-doc-readiness">
            <fieldset
                class=move || starter_document_checklist_class(&draft.get())
                aria-describedby=starter_field_issue_id("required_docs")
                data-state=move || starter_document_readiness_state(&draft.get().required_docs)
            >
                <legend>"Required documents"</legend>
                <p>"Select the paperwork your team expects for this load."</p>
                <div class="starter-doc-option-grid">
                    {STARTER_DOCUMENT_OPTIONS
                        .iter()
                        .copied()
                        .map(|option| {
                            let kind = option.kind;
                            let input_id = format!("starter-doc-{kind}");
                            view! {
                                <label class="starter-doc-option" for=input_id.clone()>
                                    <input
                                        id=input_id
                                        type="checkbox"
                                        prop:checked=move || draft.get().required_docs.selected(kind)
                                        on:change=move |event| {
                                            let checked = starter_event_target_checked(&event);
                                            draft.update(|draft| {
                                                draft.required_docs.set(kind, checked);
                                            });
                                        }
                                    />
                                    <span>{option.label}</span>
                                    <small>{option.detail}</small>
                                </label>
                            }
                        })
                        .collect_view()}
                </div>
                {starter_field_issue_view(draft, "required_docs")}
            </fieldset>
            <div
                class="starter-doc-upload-boundary"
                data-enabled=STARTER_DOCUMENT_UPLOADS_ENABLED.to_string()
            >
                <span>"Documents"</span>
                <p>{STARTER_DOCUMENT_CHECKLIST_ONLY_COPY}</p>
                <p>"Selected requirements are saved with Create load; use the Documents tab to upload files after the Starter-created load exists."</p>
            </div>
            {starter_freight_packet_view(
                draft,
                company,
                starter_settings,
                starter_rates,
                starter_rates_state,
                starter_documents,
            )}
        </div>
    }
    .into_view()
}

fn starter_mileage_action_label(state: StarterMileageEstimateState) -> &'static str {
    match state {
        StarterMileageEstimateState::Unavailable => "Retry mileage",
        StarterMileageEstimateState::Estimating => "Estimating",
        StarterMileageEstimateState::Ready => "Refresh mileage",
        StarterMileageEstimateState::Pending | StarterMileageEstimateState::ReadyForEstimate => {
            "Estimate mileage"
        }
    }
}

fn starter_mileage_access_allows_estimate(_usage: &StarterPlanUsageResponse) -> bool {
    true
}

fn starter_mileage_limit_allows_estimate(_usage: &StarterPlanUsageResponse) -> bool {
    true
}

fn starter_mileage_usage_allows_estimate(_usage: &StarterPlanUsageResponse) -> bool {
    true
}

fn starter_mileage_access_notice(
    _usage: &StarterPlanUsageResponse,
    _usage_state: StarterPlanUsageState,
) -> Option<&'static str> {
    None
}

fn starter_mileage_access_cta_label(
    _usage: &StarterPlanUsageResponse,
    _usage_state: StarterPlanUsageState,
) -> Option<&'static str> {
    None
}

fn starter_mileage_action_disabled(
    draft: &StarterTmsDraft,
    _usage: &StarterPlanUsageResponse,
    _usage_state: StarterPlanUsageState,
) -> bool {
    draft.mileage.state == StarterMileageEstimateState::Estimating
        || starter_place_distance_route(draft).is_none()
}

fn starter_mileage_card_view(
    draft: RwSignal<StarterTmsDraft>,
    draft_notice: RwSignal<Option<StarterDraftNotice>>,
    starter_plan_usage: RwSignal<StarterPlanUsageResponse>,
    starter_plan_usage_state: RwSignal<StarterPlanUsageState>,
) -> View {
    view! {
        <section
            class="starter-mileage-card"
            aria-describedby=STARTER_TMS_MILEAGE_STATUS_ID
            aria-busy=move || {
                (draft.get().mileage.state == StarterMileageEstimateState::Estimating).to_string()
            }
            data-ready=move || {
                (draft.get().mileage.state == StarterMileageEstimateState::Ready).to_string()
            }
            data-state=move || format!("{:?}", draft.get().mileage.state).to_lowercase()
        >
            <div>
                <span>"Mileage"</span>
                <strong id=STARTER_TMS_MILEAGE_STATUS_ID aria-live="polite">
                    {move || draft.get().mileage.label}
                </strong>
            </div>
            <p>{move || draft.get().mileage.detail}</p>
            {move || {
                starter_mileage_access_notice(
                    &starter_plan_usage.get(),
                    starter_plan_usage_state.get(),
                )
                .map(|message| {
                    view! {
                        <div class="starter-mileage-access-note" role="status">
                            <p>{message}</p>
                            {starter_mileage_access_cta_label(
                                &starter_plan_usage.get(),
                                starter_plan_usage_state.get(),
                            )
                                .map(|label| view! {
                                    <span class="starter-mileage-access-cta">{label}</span>
                                })}
                        </div>
                    }
                })
            }}
            {move || {
                let current = draft.get();
                current
                    .mileage
                    .estimated_miles
                    .clone()
                    .map(|miles| {
                        let distance_text = current.mileage.distance_text.clone().unwrap_or_else(|| format!("{miles} mi"));
                        view! {
                            <dl class="starter-mileage-result">
                                <div>
                                    <dt>"Miles"</dt>
                                    <dd>{miles}</dd>
                                </div>
                                <div>
                                    <dt>"Distance"</dt>
                                    <dd>{distance_text}</dd>
                                </div>
                                {current.mileage.duration_text.clone().map(|duration| view! {
                                    <div>
                                        <dt>"Drive time"</dt>
                                        <dd>{duration}</dd>
                                    </div>
                                })}
                            </dl>
                        }
                    })
            }}
            <button
                type="button"
                class="starter-mileage-action"
                aria-label=move || starter_mileage_action_label(draft.get().mileage.state)
                prop:disabled=move || {
                    starter_mileage_action_disabled(
                        &draft.get(),
                        &starter_plan_usage.get(),
                        starter_plan_usage_state.get(),
                    )
                }
                on:click=move |_| estimate_starter_mileage(draft, draft_notice)
            >
                {move || starter_mileage_action_label(draft.get().mileage.state)}
            </button>
        </section>
    }
    .into_view()
}

fn starter_issue_severity_label(severity: StarterValidationSeverity) -> &'static str {
    match severity {
        StarterValidationSeverity::Blocker => "Required",
        StarterValidationSeverity::Warning => "Check",
    }
}

fn starter_issue_severity_key(severity: StarterValidationSeverity) -> &'static str {
    match severity {
        StarterValidationSeverity::Blocker => "blocker",
        StarterValidationSeverity::Warning => "warning",
    }
}

fn starter_focus_issue(issue: StarterValidationIssue, active_section: RwSignal<StarterTmsSection>) {
    active_section.set(issue.section);
    if let Some(field_id) = issue.field_id {
        focus_starter_tms_field(field_id);
    }
}

fn starter_validation_summary_view(
    draft: RwSignal<StarterTmsDraft>,
    active_section: RwSignal<StarterTmsSection>,
) -> View {
    view! {
        {move || {
            let current_draft = draft.get();
            let issues = starter_validation_issues(&current_draft);
            let blocker_count = starter_issue_count_by_severity(
                &issues,
                StarterValidationSeverity::Blocker,
            );
            let warning_count = starter_issue_count_by_severity(
                &issues,
                StarterValidationSeverity::Warning,
            );
            let first_issue = starter_first_blocker(&issues)
                .or_else(|| issues.first().cloned());
            let summary_role = if blocker_count > 0 { "alert" } else { "status" };

            view! {
                <div
                    id=STARTER_TMS_VALIDATION_SUMMARY_ID
                    class="starter-validation-summary"
                    data-ready=(blocker_count == 0).to_string()
                    role=summary_role
                    aria-live={if blocker_count > 0 { "assertive" } else { "polite" }}
                >
                    <div class="starter-validation-summary-header">
                        <div>
                            <span>"Draft check"</span>
                            <strong>{format!("{blocker_count} required, {warning_count} checks")}</strong>
                        </div>
                        {first_issue.map(|issue| {
                            view! {
                                <button
                                    type="button"
                                    on:click=move |_| starter_focus_issue(issue.clone(), active_section)
                                >
                                    "Fix first issue"
                                </button>
                            }
                        })}
                    </div>
                    <p>{starter_validation_summary_copy(blocker_count, warning_count)}</p>
                    {(!issues.is_empty()).then(|| view! {
                        <ul class="starter-validation-list">
                            {issues
                                .into_iter()
                                .map(|issue| {
                                    let target_issue = issue.clone();
                                    view! {
                                        <li data-severity=starter_issue_severity_key(issue.severity)>
                                            <div>
                                                <span>{starter_issue_severity_label(issue.severity)}</span>
                                                <strong>{issue.field_label}</strong>
                                            </div>
                                            <p>{issue.message}</p>
                                            {issue.field_id.map(|_| view! {
                                                <button
                                                    type="button"
                                                    on:click=move |_| starter_focus_issue(target_issue.clone(), active_section)
                                                >
                                                    "Fix"
                                                </button>
                                            })}
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                    })}
                </div>
            }
        }}
    }
    .into_view()
}

fn starter_review_card_view(draft: RwSignal<StarterTmsDraft>) -> View {
    view! {
        <div class="starter-review-card">
            <div>
                <span>"Ready"</span>
                <strong>"Customer, route, and freight basics"</strong>
            </div>
            <p>"Create load sends this draft through the production Loads workflow while keeping the customer shell simple."</p>
            <dl class="starter-review-list">
                {move || starter_review_field_rows(&draft.get())
                    .into_iter()
                    .map(|row| {
                        view! {
                            <div>
                                <dt>{row.label}</dt>
                                <dd>{row.value}</dd>
                                <span data-status=starter_review_status(&draft.get(), row.field_id)>
                                    {starter_review_status(&draft.get(), row.field_id)}
                                </span>
                            </div>
                        }
                    })
                    .collect_view()}
            </dl>
        </div>
    }
    .into_view()
}

fn starter_build_step_tabs_view(
    active_section: RwSignal<StarterTmsSection>,
    draft: RwSignal<StarterTmsDraft>,
) -> View {
    view! {
        <nav class="starter-build-step-tabs" aria-label="New load wizard steps">
            {starter_tms_nav_items()
                .into_iter()
                .map(|item| {
                    let section = item.section;
                    let aria_label = starter_nav_aria_label(&item);
                    view! {
                        <button
                            type="button"
                            class=move || starter_nav_button_class(active_section.get() == section)
                            aria-label=aria_label.clone()
                            aria-pressed=move || (active_section.get() == section).to_string()
                            aria-current=move || if active_section.get() == section { "step" } else { "false" }
                            data-section=section.id()
                            on:click=move |_| active_section.set(section)
                        >
                            <strong>{item.label}</strong>
                            <span>{item.summary}</span>
                            {move || {
                                let issues = starter_validation_issues(&draft.get());
                                starter_section_badge_label(&issues, section)
                                    .map(|label| view! {
                                        <em class="starter-nav-issue-badge">{label}</em>
                                    })
                            }}
                        </button>
                    }
                })
                .collect_view()}
        </nav>
    }
    .into_view()
}

fn starter_created_load_card_view(created_load: RwSignal<Option<StarterCreatedLoad>>) -> View {
    view! {
        {move || created_load
            .get()
            .map(|load| {
                let load_number = if load.load_number.trim().is_empty() {
                    "Created load".to_string()
                } else {
                    load.load_number.trim().to_string()
                };
                let status = if load.status.trim().is_empty() {
                    "Created".to_string()
                } else {
                    starter_customer_safe_load_status(&load.status).to_string()
                };
                let load_id = if load.id.trim().is_empty() {
                    "Assigned by Saber TMS".to_string()
                } else {
                    load.id.trim().to_string()
                };

                view! {
                    <div
                        id=STARTER_TMS_CREATED_LOAD_STATUS_ID
                        class="starter-created-load-card"
                        role="status"
                        aria-live="polite"
                    >
                        <div>
                            <span>"Load created"</span>
                            <strong>{load_number}</strong>
                        </div>
                        <p>"Your Saber Launch load has been created successfully."</p>
                        <dl>
                            <div>
                                <dt>"Load ID"</dt>
                                <dd>{load_id}</dd>
                            </div>
                            <div>
                                <dt>"Status"</dt>
                                <dd>{status}</dd>
                            </div>
                        </dl>
                        <div class="starter-created-load-next-steps">
                            <span>"Next steps"</span>
                            <p>"Review the load summary below or build another load from this same guided shell."</p>
                        </div>
                    </div>
                }
            })}
    }
    .into_view()
}

fn starter_home_text(value: &str, fallback: &str) -> String {
    let value = value.trim();
    if value.is_empty() {
        fallback.to_string()
    } else {
        value.to_string()
    }
}

fn starter_home_state_text(value: &str, fallback: &str) -> String {
    let value = value.trim();
    if value.is_empty() {
        fallback.to_string()
    } else {
        starter_title_case(&value.replace('_', " "))
    }
}

fn starter_home_summary_panel_view(
    home_summary: RwSignal<StarterHomeSummaryResponse>,
    home_summary_state: RwSignal<StarterHomeSummaryState>,
    active_area: RwSignal<StarterTmsWorkspaceArea>,
    active_section: RwSignal<StarterTmsSection>,
) -> View {
    let navigate = use_navigate();
    let build_load_navigate = navigate.clone();
    let plan_navigate = navigate.clone();

    view! {
        <section
            class="starter-home-summary"
            aria-label="Saber Launch home summary"
            aria-live="polite"
            aria-busy=move || (home_summary_state.get() == StarterHomeSummaryState::Loading).to_string()
        >
            <div class="starter-home-summary-header">
                <div>
                    <span>"Operations cockpit"</span>
                    <strong>{move || starter_home_summary_count_label(&home_summary.get())}</strong>
                </div>
                <em>{move || starter_home_summary_state_label(home_summary_state.get())}</em>
            </div>
            <div class="starter-home-cockpit" aria-label="Saber TMS operations cockpit">
                <div class="starter-home-cockpit-main">
                    <div class="starter-home-cockpit-kpis" aria-label="Operational summary">
                        <article class="starter-home-cockpit-kpi">
                            <span>"Created loads"</span>
                            <strong>{move || home_summary.get().created_load_count.to_string()}</strong>
                            <em>{move || starter_home_state_text(&home_summary.get().draft_state, "Ready")}</em>
                        </article>
                        <article class="starter-home-cockpit-kpi">
                            <span>"Priority work"</span>
                            <strong>{move || home_summary.get().open_actions.len().to_string()}</strong>
                            <em>{move || if home_summary.get().open_actions.is_empty() { "Clear".to_string() } else { "Needs review".to_string() }}</em>
                        </article>
                        <article class="starter-home-cockpit-kpi">
                            <span>"Drafts"</span>
                            <strong>{move || home_summary.get().draft_count.to_string()}</strong>
                            <em>{move || starter_home_state_text(&home_summary.get().draft_state, "Browser local")}</em>
                        </article>
                        <article class="starter-home-cockpit-kpi">
                            <span>"Ready sources"</span>
                            <strong>{move || {
                                let summary = home_summary.get();
                                let ready = [
                                    summary.billing.available,
                                    summary.mileage.available,
                                    summary.documents.available,
                                ].into_iter().filter(|available| *available).count();
                                format!("{ready}/3")
                            }}</strong>
                            <em>"Billing, mileage, docs"</em>
                        </article>
                    </div>
                    <div class="starter-home-cockpit-panels">
                        <section class="starter-home-cockpit-panel starter-home-priority-panel" aria-label="Priority work">
                            <div class="starter-home-summary-subhead">
                                <span>"Priority work"</span>
                                <strong>{move || if home_summary.get().open_actions.is_empty() {
                                    "Ready".to_string()
                                } else {
                                    format!("{} open", home_summary.get().open_actions.len())
                                }}</strong>
                            </div>
                            <div class="starter-home-priority-list" role="list">
                                {move || {
                                    let actions = home_summary.get().open_actions;
                                    if actions.is_empty() {
                                        return view! {
                                            <div class="starter-home-cockpit-empty" role="listitem">
                                                <strong>"No priority work is open"</strong>
                                                <p>"Build a load or use the product rail when operations work appears."</p>
                                            </div>
                                        }.into_view();
                                    }
                                    actions
                                        .into_iter()
                                        .take(4)
                                        .map(|action| {
                                            let label = starter_home_text(&action.label, "Operational action");
                                            let detail = starter_home_text(&action.detail, "Review the next required action.");
                                            let state = starter_home_state_text(&action.state, "Open");
                                            view! {
                                                <article class="starter-home-priority-row" role="listitem" data-state=action.state>
                                                    <div>
                                                        <strong>{label}</strong>
                                                        <span>{state}</span>
                                                    </div>
                                                    <p>{detail}</p>
                                                </article>
                                            }
                                        })
                                        .collect_view()
                                        .into_view()
                                }}
                            </div>
                        </section>
                        <section class="starter-home-cockpit-panel" aria-label="Recent loads">
                            <div class="starter-home-summary-subhead">
                                <span>"Recent loads"</span>
                                <strong>{move || home_summary.get().recent_loads.len().to_string()}</strong>
                            </div>
                            {move || if home_summary.get().recent_loads.is_empty() {
                                view! {
                                    <div class="starter-home-cockpit-empty">
                                        <strong>"No recent loads yet"</strong>
                                        <p>"Created loads appear here after your first load is submitted."</p>
                                    </div>
                                }.into_view()
                            } else {
                                view! {
                                    <div class="starter-home-load-list" role="list">
                                        {move || home_summary
                                            .get()
                                            .recent_loads
                                            .into_iter()
                                            .take(4)
                                            .map(|load| {
                                                let reference = starter_home_text(&load.customer_reference, "Created load");
                                                let number = starter_home_text(&load.load_number, "Created load");
                                                let status = starter_home_text(&load.status, "Created");
                                                view! {
                                                    <article class="starter-home-load-row" role="listitem">
                                                        <div>
                                                            <span>{reference}</span>
                                                            <strong>{number}</strong>
                                                        </div>
                                                        <em>{status}</em>
                                                    </article>
                                                }
                                            })
                                            .collect_view()}
                                    </div>
                                }.into_view()
                            }}
                        </section>
                    </div>
                </div>
                <aside class="starter-home-cockpit-inspector" aria-label="Dashboard inspector">
                    <div>
                        <span>"Next best action"</span>
                        <strong>{move || home_summary
                            .get()
                            .open_actions
                            .first()
                            .map(|action| starter_home_text(&action.label, "Build load"))
                            .unwrap_or_else(|| "Build load".to_string())}</strong>
                        <p>{move || home_summary
                            .get()
                            .open_actions
                            .first()
                            .map(|action| starter_home_text(&action.detail, "Create the first customer-safe load draft."))
                            .unwrap_or_else(|| "Create a load draft with route, freight, documents, and mileage in one guided flow.".to_string())}</p>
                    </div>
                    <button
                        type="button"
                        class="starter-empty-state-action starter-home-primary-action"
                        on:click=move |_| starter_go_to_build_load(
                            active_area,
                            active_section,
                            build_load_navigate.clone(),
                        )
                    >
                        "Build load"
                    </button>
                    <dl class="starter-home-readiness-list">
                        <div>
                            <dt>"Account"</dt>
                            <dd>{move || starter_home_text(&home_summary.get().account.label, "Signed in")}</dd>
                        </div>
                        <div>
                            <dt>{move || starter_home_text(&home_summary.get().billing.label, "Billing")}</dt>
                            <dd>{move || if home_summary.get().billing.available { "Ready" } else { "Needs plan review" }}</dd>
                        </div>
                        <div>
                            <dt>{move || starter_home_text(&home_summary.get().mileage.label, "Mileage")}</dt>
                            <dd>{move || if home_summary.get().mileage.available { "Ready" } else { "Plan required" }}</dd>
                        </div>
                        <div>
                            <dt>{move || starter_home_text(&home_summary.get().documents.label, "Documents")}</dt>
                            <dd>{move || if home_summary.get().documents.available { "Ready" } else { "Unavailable" }}</dd>
                        </div>
                    </dl>
                    <button
                        type="button"
                        class="starter-home-secondary-action"
                        on:click=move |_| starter_go_to_plan(active_area, plan_navigate.clone())
                    >
                        "Manage plan"
                    </button>
                </aside>
            </div>
            {move || match home_summary_state.get() {
                StarterHomeSummaryState::Loading => view! {
                    <p class="starter-home-summary-message">"Checking Saber Launch workspace summary."</p>
                }.into_view(),
                StarterHomeSummaryState::Failed => view! {
                    <div class="starter-home-summary-message starter-home-summary-error" role="status">
                        <p>"Start here is temporarily unavailable."</p>
                        <button
                            type="button"
                            on:click=move |_| fetch_starter_home_summary(home_summary, home_summary_state)
                        >
                            "Retry"
                        </button>
                    </div>
                }.into_view(),
                StarterHomeSummaryState::Empty => view! {
                    <div class="starter-home-summary-empty starter-home-cockpit-empty">
                        <strong>"Ready for first operations work"</strong>
                        <p>"The cockpit is clear because no loads have been created yet. Start with Build load when you are ready."</p>
                    </div>
                }.into_view(),
                StarterHomeSummaryState::Ready | StarterHomeSummaryState::Degraded => view! {
                    {move || if home_summary.get().partial_failure {
                        view! {
                            <p class="starter-home-summary-message starter-home-summary-warning">
                                "Some details are temporarily unavailable; recent load data is still shown."
                            </p>
                        }.into_view()
                    } else {
                        view! {}.into_view()
                    }}
                    <div class="starter-home-summary-message starter-home-cockpit-source">
                        "Showing route-backed home summary, priority work, recent loads, and readiness state."
                    </div>
                }.into_view(),
            }}
        </section>
    }
    .into_view()
}

fn starter_load_workspace_current_load(
    created_load: &Option<StarterCreatedLoad>,
    load_summary: &StarterLoadSummaryResponse,
) -> Option<StarterLoadSummaryItem> {
    if let Some(created) = created_load {
        let created_id = created.id.trim();
        if !created_id.is_empty() {
            if let Some(item) = load_summary
                .loads
                .iter()
                .find(|item| item.id.trim() == created_id)
            {
                return Some(item.clone());
            }
        }
        return Some(StarterLoadSummaryItem {
            id: created.id.trim().to_string(),
            load_number: trimmed_or_none(Some(&created.load_number))
                .unwrap_or_else(|| "Created load".to_string()),
            status: starter_customer_safe_load_status(&created.status).to_string(),
            draft_status: "created".to_string(),
            pickup_summary: String::new(),
            dropoff_summary: String::new(),
            customer_reference: trimmed_or_none(Some(&created.load_number))
                .unwrap_or_else(|| "Created load".to_string()),
            created_at: String::new(),
            next_action: "Review this Saber Launch load workspace before sending.".to_string(),
        });
    }

    load_summary.loads.first().cloned()
}

fn starter_loads_area_has_created_loads(
    created_load: &Option<StarterCreatedLoad>,
    load_summary: &StarterLoadSummaryResponse,
    load_statuses: &StarterLoadStatusesResponse,
) -> bool {
    created_load.is_some() || !load_summary.loads.is_empty() || !load_statuses.statuses.is_empty()
}

fn starter_load_workspace_count(count: usize, singular: &str, plural: &str) -> String {
    match count {
        0 => format!("No {plural}"),
        1 => format!("1 {singular}"),
        count => format!("{count} {plural}"),
    }
}

fn starter_load_workspace_rate_summary(
    rates: &StarterRatesResponse,
    draft: &StarterTmsDraft,
) -> String {
    let config = &rates.configuration;
    let mode = starter_pricing_mode_label(&config.pricing_mode);
    starter_rates_quote_miles(draft)
        .and_then(|miles| starter_rates_quote_total_cents(config, miles))
        .map(|total| format!("{mode}, {}", starter_money_label(total, &config.currency)))
        .unwrap_or_else(|| format!("{mode}, estimate mileage for quote preview"))
}

fn starter_load_workspace_push_summary(load_id: &str, stloads: &StarterStloadsResponse) -> String {
    stloads
        .loads
        .iter()
        .find(|load| load.load_id.trim() == load_id.trim())
        .map(|load| starter_stloads_next_action(load))
        .unwrap_or_else(|| "Open Push to prepare STLoads posting.".to_string())
}

fn starter_load_workspace_tracking_summary(
    load_id: &str,
    tracking: &StarterTrackingResponse,
) -> String {
    tracking
        .tracking
        .iter()
        .find(|item| item.load_id.trim() == load_id.trim())
        .map(|item| {
            trimmed_or_none(Some(&item.lifecycle_label))
                .unwrap_or_else(|| "Tracking update available".to_string())
        })
        .unwrap_or_else(|| "Open Track to refresh customer-safe status.".to_string())
}

fn starter_load_workspace_document_count(
    load_id: &str,
    documents: &StarterDocumentsResponse,
) -> usize {
    documents
        .documents
        .iter()
        .filter(|document| document.load_id.trim() == load_id.trim())
        .count()
}

fn starter_load_workspace_followup_count(
    load_id: &str,
    followups: &StarterFollowUpsResponse,
) -> usize {
    followups
        .follow_ups
        .iter()
        .filter(|followup| followup.load_id.trim() == load_id.trim())
        .count()
}

fn starter_load_workspace_lifecycle_count(
    load_id: &str,
    statuses: &StarterLoadStatusesResponse,
) -> usize {
    statuses
        .statuses
        .iter()
        .filter(|status| status.id.trim() == load_id.trim())
        .count()
}

fn unified_current_loads_panel_view(
    load_summary: RwSignal<StarterLoadSummaryResponse>,
    load_summary_state: RwSignal<StarterLoadSummaryState>,
    load_statuses: RwSignal<StarterLoadStatusesResponse>,
    starter_rates: RwSignal<StarterRatesResponse>,
    starter_documents: RwSignal<StarterDocumentsResponse>,
    draft: RwSignal<StarterTmsDraft>,
    draft_storage_key: RwSignal<Option<String>>,
    pickup_suggestions: RwSignal<Vec<StarterPlaceSuggestion>>,
    dropoff_suggestions: RwSignal<Vec<StarterPlaceSuggestion>>,
    draft_notice: RwSignal<Option<StarterDraftNotice>>,
    create_state: RwSignal<StarterLoadCreateState>,
    created_load: RwSignal<Option<StarterCreatedLoad>>,
    active_module: RwSignal<UnifiedTmsModuleId>,
    active_area: RwSignal<StarterTmsWorkspaceArea>,
    active_section: RwSignal<StarterTmsSection>,
) -> View {
    view! {
        <section
            class="unified-current-loads-panel"
            aria-label="Current Loads"
            aria-live="polite"
            aria-busy=move || (load_summary_state.get() == StarterLoadSummaryState::Loading).to_string()
        >
            <div class="starter-load-summary-header">
                <div>
                    <span>"Current Loads"</span>
                    <strong>{move || starter_load_summary_count_label(load_summary.get().loads.len())}</strong>
                </div>
                <div class="unified-current-loads-header-actions">
                    <em>{move || starter_load_summary_state_label(load_summary_state.get())}</em>
                    <button
                        type="button"
                        class="starter-empty-state-action"
                        on:click=move |_| {
                            start_unified_new_load_draft(
                                draft_storage_key,
                                draft,
                                pickup_suggestions,
                                dropoff_suggestions,
                                draft_notice,
                                create_state,
                                created_load,
                                active_module,
                                active_area,
                                active_section,
                            );
                        }
                    >
                        "New Load"
                    </button>
                </div>
            </div>
            {move || match load_summary_state.get() {
                StarterLoadSummaryState::Loading => view! {
                    <p class="starter-load-summary-message">
                        "Checking current loads for this company."
                    </p>
                }.into_view(),
                StarterLoadSummaryState::Failed => view! {
                    <p class="starter-load-summary-message starter-load-summary-error" role="status">
                        "Current loads are temporarily unavailable. You can still start a new load from this shell."
                    </p>
                }.into_view(),
                StarterLoadSummaryState::Empty => view! {
                    <div class="starter-load-summary-message starter-empty-state">
                        <strong>"No loads yet"</strong>
                        <p>"Create your first load to open the workspace, status, tracking, documents, and billing readiness."</p>
                        <button
                            type="button"
                            class="starter-empty-state-action"
                            on:click=move |_| {
                                start_unified_new_load_draft(
                                    draft_storage_key,
                                    draft,
                                    pickup_suggestions,
                                    dropoff_suggestions,
                                    draft_notice,
                                    create_state,
                                    created_load,
                                    active_module,
                                    active_area,
                                    active_section,
                            );
                        }
                    >
                            "New Load"
                        </button>
                    </div>
                }.into_view(),
                StarterLoadSummaryState::Ready => view! {
                    <div class="unified-current-loads-list" role="list">
                        {unified_current_load_rows(
                            &load_summary.get(),
                            &load_statuses.get(),
                            &draft.get(),
                            &starter_rates.get(),
                            &starter_documents.get(),
                        )
                            .into_iter()
                            .map(|row| {
                                view! {
                                    <article class="unified-current-load-row" role="listitem" data-load-id=row.id.clone()>
                                        <div class="unified-current-load-main">
                                            <span>{row.reference}</span>
                                            <strong>{row.load_number}</strong>
                                            <em>{row.status}</em>
                                        </div>
                                        <dl>
                                            <div>
                                                <dt>"Origin"</dt>
                                                <dd>{row.origin}</dd>
                                            </div>
                                            <div>
                                                <dt>"Destination"</dt>
                                                <dd>{row.destination}</dd>
                                            </div>
                                            <div>
                                                <dt>"Equipment"</dt>
                                                <dd>{row.equipment}</dd>
                                            </div>
                                            <div>
                                                <dt>"Mileage"</dt>
                                                <dd>{row.mileage}</dd>
                                            </div>
                                            <div>
                                                <dt>"Rate"</dt>
                                                <dd>{row.rate_readiness}</dd>
                                            </div>
                                            <div>
                                                <dt>"Documents"</dt>
                                                <dd>{row.document_readiness}</dd>
                                            </div>
                                            <div>
                                                <dt>"Updated"</dt>
                                                <dd>{row.last_updated}</dd>
                                            </div>
                                        </dl>
                                        <p>{row.next_action}</p>
                                        <div class="unified-current-load-actions">
                                            {unified_current_load_actions()
                                                .into_iter()
                                                .map(|action| {
                                                    view! {
                                                        <button
                                                            type="button"
                                                            on:click=move |_| {
                                                                let (module, area, section) =
                                                                    unified_current_load_action_target(action);
                                                                active_module.set(module);
                                                                active_area.set(area);
                                                                active_section.set(section);
                                                            }
                                                        >
                                                            {action}
                                                        </button>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>
                                    </article>
                                }
                            })
                            .collect_view()}
                    </div>
                }.into_view(),
            }}
        </section>
    }
    .into_view()
}

fn unified_tms_network_primary_label(kind: UnifiedTmsNetworkKind) -> &'static str {
    match kind {
        UnifiedTmsNetworkKind::Shippers => "Shipper",
        UnifiedTmsNetworkKind::Carriers => "Carrier",
        UnifiedTmsNetworkKind::Assets => "Asset identifier",
    }
}

fn unified_tms_network_location_label(kind: UnifiedTmsNetworkKind) -> &'static str {
    match kind {
        UnifiedTmsNetworkKind::Shippers => "Facility/location",
        UnifiedTmsNetworkKind::Carriers => "Preferred lanes",
        UnifiedTmsNetworkKind::Assets => "Current location",
    }
}

fn unified_tms_network_authority_label(kind: UnifiedTmsNetworkKind) -> &'static str {
    match kind {
        UnifiedTmsNetworkKind::Shippers => "Status",
        UnifiedTmsNetworkKind::Carriers => "MC/DOT",
        UnifiedTmsNetworkKind::Assets => "Compliance",
    }
}

fn unified_tms_network_panel_view(
    kind: UnifiedTmsNetworkKind,
    records: RwSignal<Vec<UnifiedTmsNetworkRecord>>,
    state: RwSignal<UnifiedTmsNetworkState>,
    draft: RwSignal<UnifiedTmsNetworkDraft>,
    selected_id: RwSignal<Option<String>>,
    notice: RwSignal<Option<String>>,
    starter_draft: RwSignal<StarterTmsDraft>,
    active_module: RwSignal<UnifiedTmsModuleId>,
    active_area: RwSignal<StarterTmsWorkspaceArea>,
    active_section: RwSignal<StarterTmsSection>,
) -> View {
    let spec = unified_tms_network_spec(kind);
    let label = spec.label;
    view! {
        <section
            class="unified-tms-network-panel"
            aria-label=format!("{label} module")
            aria-live="polite"
            aria-busy=move || (state.get() == UnifiedTmsNetworkState::Loading
                || state.get() == UnifiedTmsNetworkState::Saving).to_string()
        >
            <header class="starter-load-summary-header">
                <div>
                    <span>{label}</span>
                    <strong>{move || format!(
                        "{} records",
                        records.get().len(),
                    )}</strong>
                </div>
                <div class="unified-current-loads-header-actions">
                    <em>{move || unified_tms_network_state_label(state.get())}</em>
                    <button
                        type="button"
                        on:click=move |_| fetch_unified_tms_network(kind, records, state)
                    >
                        "Refresh"
                    </button>
                </div>
            </header>
            {move || notice
                .get()
                .map(|message| view! {
                    <p class="starter-settings-message" role="status">{message}</p>
                })}
            <div class="unified-tms-network-layout">
                <form
                    class="unified-tms-network-form"
                    on:submit=move |event: leptos::ev::SubmitEvent| {
                        event.prevent_default();
                        save_unified_tms_network_record(
                            kind,
                            records,
                            state,
                            draft,
                            selected_id,
                            notice,
                        );
                    }
                >
                    <label>
                        <span>{unified_tms_network_primary_label(kind)}</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().primary
                            on:input=move |event| {
                                let value = event_target_value(&event);
                                draft.update(|draft| draft.primary = value);
                            }
                        />
                    </label>
                    <label>
                        <span>{unified_tms_network_location_label(kind)}</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().location
                            on:input=move |event| {
                                let value = event_target_value(&event);
                                draft.update(|draft| draft.location = value);
                            }
                        />
                    </label>
                    <label>
                        <span>"Contact"</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().contact
                            on:input=move |event| {
                                let value = event_target_value(&event);
                                draft.update(|draft| draft.contact = value);
                            }
                        />
                    </label>
                    <label>
                        <span>"Phone/email"</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().phone_email
                            on:input=move |event| {
                                let value = event_target_value(&event);
                                draft.update(|draft| draft.phone_email = value);
                            }
                        />
                    </label>
                    <label>
                        <span>{unified_tms_network_authority_label(kind)}</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().authority
                            on:input=move |event| {
                                let value = event_target_value(&event);
                                draft.update(|draft| draft.authority = value);
                            }
                        />
                    </label>
                    <label>
                        <span>"Equipment"</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().equipment
                            on:input=move |event| {
                                let value = event_target_value(&event);
                                draft.update(|draft| draft.equipment = value);
                            }
                        />
                    </label>
                    <label>
                        <span>"Readiness"</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().readiness
                            on:input=move |event| {
                                let value = event_target_value(&event);
                                draft.update(|draft| draft.readiness = value);
                            }
                        />
                    </label>
                    <label>
                        <span>"Account-safe notes"</span>
                        <textarea
                            rows="4"
                            prop:value=move || draft.get().notes
                            on:input=move |event| {
                                let value = event_target_value(&event);
                                draft.update(|draft| draft.notes = value);
                            }
                        />
                    </label>
                    <div class="starter-settings-actions">
                        <button
                            type="submit"
                            prop:disabled=move || state.get() == UnifiedTmsNetworkState::Saving
                        >
                            {move || if selected_id.get().is_some() {
                                "Update"
                            } else {
                                "Create"
                            }}
                        </button>
                        <button
                            type="button"
                            on:click=move |_| {
                                selected_id.set(None);
                                draft.set(UnifiedTmsNetworkDraft::default());
                                notice.set(None);
                            }
                        >
                            "Clear"
                        </button>
                    </div>
                </form>
                <div class="unified-tms-network-list" role="list">
                    {move || {
                        let items = records.get();
                        if items.is_empty() {
                            view! {
                                <div class="starter-empty-state" role="status">
                                    <strong>{format!("No {} yet", label.to_ascii_lowercase())}</strong>
                                    <p>"Create the first record from the form."</p>
                                </div>
                            }.into_view()
                        } else {
                            view! {
                                {items
                                    .into_iter()
                                    .map(|record| {
                                        let edit_record = record.clone();
                                        let select_record = record.clone();
                                        view! {
                                            <article class="unified-tms-network-row" role="listitem">
                                                <div class="unified-current-load-main">
                                                    <span>{record.kind}</span>
                                                    <strong>{record.primary}</strong>
                                                    <em>{record.readiness}</em>
                                                </div>
                                                <dl>
                                                    <div>
                                                        <dt>{unified_tms_network_location_label(kind)}</dt>
                                                        <dd>{record.location}</dd>
                                                    </div>
                                                    <div>
                                                        <dt>"Contact"</dt>
                                                        <dd>{record.contact}</dd>
                                                    </div>
                                                    <div>
                                                        <dt>{unified_tms_network_authority_label(kind)}</dt>
                                                        <dd>{record.authority}</dd>
                                                    </div>
                                                    <div>
                                                        <dt>"Equipment"</dt>
                                                        <dd>{record.equipment}</dd>
                                                    </div>
                                                    <div>
                                                        <dt>"Notes"</dt>
                                                        <dd>{record.notes}</dd>
                                                    </div>
                                                    <div>
                                                        <dt>"Updated"</dt>
                                                        <dd>{record.updated_at}</dd>
                                                    </div>
                                                </dl>
                                                <div class="unified-current-load-actions">
                                                    <button
                                                        type="button"
                                                        on:click=move |_| {
                                                            selected_id.set(Some(edit_record.id.clone()));
                                                            draft.set(unified_tms_network_record_to_draft(&edit_record));
                                                        }
                                                    >
                                                        "Edit"
                                                    </button>
                                                    <button
                                                        type="button"
                                                        on:click=move |_| {
                                                            let selection =
                                                                unified_tms_network_selection_from_record(kind, &select_record);
                                                            starter_draft.update(|draft| {
                                                                apply_unified_tms_network_selection_to_draft(
                                                                    draft,
                                                                    &selection,
                                                                );
                                                            });
                                                            active_module.set(UnifiedTmsModuleId::NewLoad);
                                                            active_area.set(StarterTmsWorkspaceArea::Build);
                                                            active_section.set(StarterTmsSection::BuildLoad);
                                                        }
                                                    >
                                                        "Use in New Load"
                                                    </button>
                                                </div>
                                            </article>
                                        }
                                    })
                                    .collect_view()}
                            }.into_view()
                        }
                    }}
                </div>
            </div>
        </section>
    }
    .into_view()
}

fn starter_load_workspace_view(
    created_load: RwSignal<Option<StarterCreatedLoad>>,
    load_summary: RwSignal<StarterLoadSummaryResponse>,
    load_statuses: RwSignal<StarterLoadStatusesResponse>,
    starter_stloads: RwSignal<StarterStloadsResponse>,
    starter_tracking: RwSignal<StarterTrackingResponse>,
    starter_documents: RwSignal<StarterDocumentsResponse>,
    starter_followups: RwSignal<StarterFollowUpsResponse>,
    starter_rates: RwSignal<StarterRatesResponse>,
    draft: RwSignal<StarterTmsDraft>,
    active_area: RwSignal<StarterTmsWorkspaceArea>,
    _active_section: RwSignal<StarterTmsSection>,
) -> View {
    view! {
        <section
            class="starter-load-workspace"
            aria-label="Saber Launch load workspace"
            aria-live="polite"
        >
            <div class="starter-load-workspace-header">
                <div>
                    <span>"Saber Launch load workspace"</span>
                    <strong>{move || starter_load_workspace_current_load(
                        &created_load.get(),
                        &load_summary.get(),
                    )
                        .map(|load| starter_home_text(&load.load_number, "Created load"))
                        .unwrap_or_else(|| "Load workspace".to_string())}</strong>
                </div>
                <em>"Customer-safe"</em>
            </div>
            {move || {
                let current_load = starter_load_workspace_current_load(
                    &created_load.get(),
                    &load_summary.get(),
                );
                match current_load {
                    None => view! {
                        <></>
                    }.into_view(),
                    Some(load) => {
                        let load_id = load.id.clone();
                        let load_number = starter_home_text(&load.load_number, "Created load");
                        let reference = starter_home_text(&load.customer_reference, &load_number);
                        let status = starter_home_text(&load.status, "Created");
                        let route = format!(
                            "{} to {}",
                            starter_home_text(&load.pickup_summary, "Pickup pending"),
                            starter_home_text(&load.dropoff_summary, "Drop-off pending"),
                        );
                        let rate_summary = starter_load_workspace_rate_summary(
                            &starter_rates.get(),
                            &draft.get(),
                        );
                        let push_summary = starter_load_workspace_push_summary(
                            &load_id,
                            &starter_stloads.get(),
                        );
                        let tracking_summary = starter_load_workspace_tracking_summary(
                            &load_id,
                            &starter_tracking.get(),
                        );
                        let document_count = starter_load_workspace_document_count(
                            &load_id,
                            &starter_documents.get(),
                        );
                        let followup_count = starter_load_workspace_followup_count(
                            &load_id,
                            &starter_followups.get(),
                        );
                        let lifecycle_count = starter_load_workspace_lifecycle_count(
                            &load_id,
                            &load_statuses.get(),
                        );

                        view! {
                            <div class="starter-load-workspace-grid">
                                <article>
                                    <span>"Summary"</span>
                                    <strong>{load_number}</strong>
                                    <p>{format!("{reference} - {status}")}</p>
                                </article>
                                <article>
                                    <span>"Route"</span>
                                    <strong>{route}</strong>
                                    <p>{starter_home_text(&load.next_action, "Review this Saber Launch load before sending.")}</p>
                                </article>
                                <article>
                                    <span>"Rate"</span>
                                    <strong>{rate_summary}</strong>
                                    <button type="button" on:click=move |_| active_area.set(StarterTmsWorkspaceArea::Rates)>
                                        "Open Rates"
                                    </button>
                                </article>
                                <article>
                                    <span>"Push"</span>
                                    <strong>{push_summary}</strong>
                                    <button type="button" on:click=move |_| active_area.set(StarterTmsWorkspaceArea::Push)>
                                        "Open Push"
                                    </button>
                                </article>
                                <article>
                                    <span>"Tracking"</span>
                                    <strong>{tracking_summary}</strong>
                                    <button type="button" on:click=move |_| active_area.set(StarterTmsWorkspaceArea::Tracking)>
                                        "Open Track"
                                    </button>
                                </article>
                                <article>
                                    <span>"Documents"</span>
                                    <strong>{starter_load_workspace_count(document_count, "document", "documents")}</strong>
                                    <button type="button" on:click=move |_| active_area.set(StarterTmsWorkspaceArea::Retention)>
                                        "Open Documents"
                                    </button>
                                </article>
                                <article>
                                    <span>"Follow-ups"</span>
                                    <strong>{starter_load_workspace_count(followup_count, "follow-up", "follow-ups")}</strong>
                                    <button type="button" on:click=move |_| active_area.set(StarterTmsWorkspaceArea::FollowUps)>
                                        "Open Follow-ups"
                                    </button>
                                </article>
                                <article>
                                    <span>"Packet export"</span>
                                    <strong>"Freight packet"</strong>
                                    <button
                                        type="button"
                                        disabled=move || starter_documents_packet_disabled(
                                            &starter_documents.get(),
                                            &draft.get(),
                                        )
                                        on:click=move |_| print_starter_freight_packet()
                                    >
                                        "Download packet"
                                    </button>
                                </article>
                                <article>
                                    <span>"Support notes"</span>
                                    <strong>{STARTER_SUPPORT_PRODUCTION_EMAIL}</strong>
                                    <button type="button" on:click=move |_| active_area.set(StarterTmsWorkspaceArea::Support)>
                                        "Open Support"
                                    </button>
                                </article>
                                <article>
                                    <span>"Lifecycle history"</span>
                                    <strong>{starter_load_workspace_count(lifecycle_count, "status", "statuses")}</strong>
                                    <p>"Only customer-safe status history is shown here."</p>
                                </article>
                            </div>
                        }.into_view()
                    }
                }
            }}
        </section>
    }
    .into_view()
}

fn starter_load_summary_view(
    load_summary: RwSignal<StarterLoadSummaryResponse>,
    load_summary_state: RwSignal<StarterLoadSummaryState>,
    _active_area: RwSignal<StarterTmsWorkspaceArea>,
    _active_section: RwSignal<StarterTmsSection>,
) -> View {
    view! {
        <section
            class="starter-load-summary"
            aria-label="Created Saber Launch loads"
            aria-live="polite"
            aria-busy=move || (load_summary_state.get() == StarterLoadSummaryState::Loading).to_string()
        >
            <div class="starter-load-summary-header">
                <div>
                    <span>"Created loads"</span>
                    <strong>{move || starter_load_summary_count_label(load_summary.get().loads.len())}</strong>
                </div>
                <em>{move || match load_summary_state.get() {
                    state => starter_load_summary_state_label(state),
                }}</em>
            </div>
            {move || match load_summary_state.get() {
                StarterLoadSummaryState::Loading => view! {
                    <p class="starter-load-summary-message">
                        "Looking for created Saber Launch loads in this workspace."
                    </p>
                }.into_view(),
                StarterLoadSummaryState::Failed => view! {
                    <p class="starter-load-summary-message starter-load-summary-error" role="status">
                        "Created-load summary is temporarily unavailable. New loads can still be created from this shell."
                    </p>
                }.into_view(),
                StarterLoadSummaryState::Empty => view! {
                    <></>
                }.into_view(),
                StarterLoadSummaryState::Ready => view! {
                    <div class="starter-load-summary-list" role="list">
                        {load_summary
                            .get()
                            .loads
                            .into_iter()
                            .map(|item| {
                                let load_number = if item.load_number.trim().is_empty() {
                                    "Created load".to_string()
                                } else {
                                    item.load_number.trim().to_string()
                                };
                                let reference = if item.customer_reference.trim().is_empty() {
                                    load_number.clone()
                                } else {
                                    item.customer_reference.trim().to_string()
                                };
                                let status = if item.status.trim().is_empty() {
                                    "Created".to_string()
                                } else {
                                    item.status.trim().to_string()
                                };
                                let draft_status = if item.draft_status.trim().is_empty() {
                                    "created".to_string()
                                } else {
                                    item.draft_status.trim().to_string()
                                };
                                let pickup = if item.pickup_summary.trim().is_empty() {
                                    "Pickup not added".to_string()
                                } else {
                                    item.pickup_summary.trim().to_string()
                                };
                                let dropoff = if item.dropoff_summary.trim().is_empty() {
                                    "Drop-off not added".to_string()
                                } else {
                                    item.dropoff_summary.trim().to_string()
                                };
                                let created_at = if item.created_at.trim().is_empty() {
                                    "Created time unavailable".to_string()
                                } else {
                                    item.created_at.trim().to_string()
                                };
                                let next_action = if item.next_action.trim().is_empty() {
                                    "Continue from this Saber Launch shell while your load workspace is prepared.".to_string()
                                } else {
                                    item.next_action.trim().to_string()
                                };

                                view! {
                                    <article class="starter-load-summary-row" role="listitem">
                                        <div class="starter-load-summary-main">
                                            <span>{reference}</span>
                                            <strong>{load_number}</strong>
                                        </div>
                                        <dl>
                                            <div>
                                                <dt>"Status"</dt>
                                                <dd>{status}</dd>
                                            </div>
                                            <div>
                                                <dt>"Draft"</dt>
                                                <dd>{draft_status}</dd>
                                            </div>
                                            <div>
                                                <dt>"Pickup"</dt>
                                                <dd>{pickup}</dd>
                                            </div>
                                            <div>
                                                <dt>"Drop-off"</dt>
                                                <dd>{dropoff}</dd>
                                            </div>
                                            <div>
                                                <dt>"Created"</dt>
                                                <dd>{created_at}</dd>
                                            </div>
                                        </dl>
                                        <p>{next_action}</p>
                                    </article>
                                }
                            })
                            .collect_view()}
                    </div>
                }.into_view(),
            }}
        </section>
    }
    .into_view()
}

fn starter_load_status_lifecycle_view(
    load_statuses: RwSignal<StarterLoadStatusesResponse>,
    load_statuses_state: RwSignal<StarterLoadStatusesState>,
    _active_area: RwSignal<StarterTmsWorkspaceArea>,
    _active_section: RwSignal<StarterTmsSection>,
) -> View {
    view! {
        <section
            class="starter-status-lifecycle"
            aria-label="Saber Launch load status lifecycle"
            aria-live="polite"
            aria-busy=move || (load_statuses_state.get() == StarterLoadStatusesState::Loading).to_string()
        >
            <div class="starter-status-lifecycle-header">
                <div>
                    <span>"Status"</span>
                    <strong>{move || starter_load_statuses_count_label(load_statuses.get().statuses.len())}</strong>
                </div>
                <em>{move || starter_status_lifecycle_state_label(load_statuses_state.get())}</em>
            </div>
            <p class="starter-status-lifecycle-copy">
                "Status updates are support-managed for Saber Launch. Review current load progress here and contact support when a load needs attention."
            </p>
            {move || match load_statuses_state.get() {
                StarterLoadStatusesState::Loading => view! {
                    <p class="starter-status-lifecycle-message">
                        "Checking current Saber Launch load status."
                    </p>
                }.into_view(),
                StarterLoadStatusesState::Failed => view! {
                    <p class="starter-status-lifecycle-message starter-status-lifecycle-error" role="status">
                        "Status updates are temporarily unavailable. Created loads remain visible above."
                    </p>
                }.into_view(),
                StarterLoadStatusesState::Empty => view! {
                    <div class="starter-status-lifecycle-message starter-empty-state">
                        <strong>"No status records"</strong>
                        <p>"Status updates appear here after the selected load has support-managed progress."</p>
                    </div>
                }.into_view(),
                StarterLoadStatusesState::Ready => view! {
                    <div class="starter-status-lifecycle-list" role="list">
                        {load_statuses
                            .get()
                            .statuses
                            .into_iter()
                            .map(|item| {
                                let reference = if item.customer_reference.trim().is_empty() {
                                    "Created load".to_string()
                                } else {
                                    item.customer_reference.trim().to_string()
                                };
                                let load_number = if item.load_number.trim().is_empty() {
                                    reference.clone()
                                } else {
                                    item.load_number.trim().to_string()
                                };
                                let lifecycle_state = if item.lifecycle_state.trim().is_empty() {
                                    "created".to_string()
                                } else {
                                    item.lifecycle_state.trim().to_string()
                                };
                                let status = if item.status.trim().is_empty() {
                                    starter_status_lifecycle_badge(&lifecycle_state).to_string()
                                } else {
                                    item.status.trim().to_string()
                                };
                                let next_action = if item.next_action.trim().is_empty() {
                                    "Saber TMS is preparing the load workspace.".to_string()
                                } else {
                                    item.next_action.trim().to_string()
                                };
                                let support_next_step = if item.support_next_step.trim().is_empty() {
                                    "Contact support with the customer reference if this load needs attention.".to_string()
                                } else {
                                    item.support_next_step.trim().to_string()
                                };
                                let updated_at = if item.updated_at.trim().is_empty() {
                                    "Status time unavailable".to_string()
                                } else {
                                    item.updated_at.trim().to_string()
                                };
                                let mutation_state = starter_status_lifecycle_mode_label(
                                    load_statuses.get_untracked().mutation_allowed && !item.read_only,
                                ).to_string();

                                view! {
                                    <article class="starter-status-lifecycle-row" role="listitem">
                                        <div class="starter-status-lifecycle-main">
                                            <span>{reference}</span>
                                            <strong>{load_number}</strong>
                                        </div>
                                        <dl>
                                            <div>
                                                <dt>"Status"</dt>
                                                <dd>{status}</dd>
                                            </div>
                                            <div>
                                                <dt>"Lifecycle"</dt>
                                                <dd>{starter_status_lifecycle_badge(&lifecycle_state)}</dd>
                                            </div>
                                            <div>
                                                <dt>"Changes"</dt>
                                                <dd>{mutation_state}</dd>
                                            </div>
                                            <div>
                                                <dt>"Updated"</dt>
                                                <dd>{updated_at}</dd>
                                            </div>
                                        </dl>
                                        <p>{next_action}</p>
                                        <p>{support_next_step}</p>
                                    </article>
                                }
                            })
                            .collect_view()}
                    </div>
                }.into_view(),
            }}
        </section>
    }
    .into_view()
}

fn starter_tracking_lite_panel_view(
    starter_tracking: RwSignal<StarterTrackingResponse>,
    starter_tracking_state: RwSignal<StarterTrackingState>,
    active_area: RwSignal<StarterTmsWorkspaceArea>,
    active_section: RwSignal<StarterTmsSection>,
    starter_how_to_focus: RwSignal<String>,
) -> View {
    view! {
        <section
            class="starter-settings-panel starter-tracking-lite-panel starter-tracking-premium-panel"
            data-panel="tracking-lite"
            aria-label="Saber Launch tracking"
        >
            <div class="starter-settings-header starter-tracking-premium-header">
                <div>
                    <span>"Track"</span>
                    <strong>"Load status"</strong>
                    <p>"Customer-safe tracking, carrier movement, and delivery progress."</p>
                </div>
                <div class="starter-tracking-premium-actions">
                    <em>{move || starter_tracking_status_badge(starter_tracking_state.get())}</em>
                    <button
                        type="button"
                        class="starter-tracking-guide-link"
                        aria-controls="starter-how-to-guide"
                        on:click=move |_| {
                            starter_how_to_focus.set("tracking".to_string());
                            emit_starter_how_to_viewed("tracking");
                            active_area.set(StarterTmsWorkspaceArea::HowTo);
                        }
                    >
                        "Guide"
                    </button>
                </div>
            </div>
            {move || match starter_tracking_state.get() {
                StarterTrackingState::Loading => view! {
                    <div class="starter-launch-blocker-card starter-tracking-premium-empty">
                        <div>
                            <span>"Loading"</span>
                            <strong>"Checking tracking updates"</strong>
                            <p>"Saber Launch shows the status details safe for this customer account."</p>
                        </div>
                    </div>
                }.into_view(),
                StarterTrackingState::Failed => view! {
                    <div class="starter-launch-blocker-card starter-tracking-premium-empty">
                        <div>
                            <span>"Needs update"</span>
                            <strong>"Tracking is temporarily unavailable"</strong>
                            <p>"Try again or contact support with the load reference."</p>
                        </div>
                        <button type="button" on:click=move |_| {
                            fetch_starter_tracking(starter_tracking, starter_tracking_state);
                        }>
                            "Retry"
                        </button>
                    </div>
                }.into_view(),
                StarterTrackingState::Empty => view! {
                    <div class="starter-launch-blocker-card starter-tracking-premium-empty">
                        <div>
                            <span>"No tracking yet"</span>
                            <strong>"No tracking updates yet"</strong>
                            <p>"Tracking begins after a load is created. Carrier movement, delivery progress, documents, and customer-safe status updates will appear here."</p>
                        </div>
                        <button
                            type="button"
                            on:click=move |_| {
                                active_section.set(StarterTmsSection::BuildLoad);
                                active_area.set(StarterTmsWorkspaceArea::Build);
                            }
                        >
                            "New Load"
                        </button>
                    </div>
                }.into_view(),
                StarterTrackingState::Ready => view! {
                    <div class="starter-tracking-premium-ready">
                        <ol class="starter-tracking-progress-rail" aria-label="Tracking lifecycle">
                            <li>"Created"</li>
                            <li>"Submitted"</li>
                            <li>"Booked"</li>
                            <li>"In progress"</li>
                            <li>"Delivered"</li>
                            <li>"Needs update"</li>
                        </ol>
                        <div class="starter-tracking-lite-list" role="list" aria-label="Saber Launch tracking updates">
                            {starter_tracking.get()
                                .tracking
                                .into_iter()
                                .map(|item| {
                                    let lifecycle = starter_tracking_safe_lifecycle(&item.lifecycle_label).to_string();
                                    let eta = starter_tracking_safe_value(&item.eta);
                                    let check_call = starter_tracking_safe_value(&item.check_call_note);
                                    let next_action = starter_tracking_safe_value(&item.customer_safe_next_action);
                                    let reference = starter_tracking_safe_value(&item.customer_reference);
                                    let load_number = starter_tracking_safe_value(&item.load_number);
                                    view! {
                                        <article class="starter-tracking-lite-card" role="listitem">
                                            <div class="starter-tracking-lite-main">
                                                <span>{reference}</span>
                                                <strong>{load_number}</strong>
                                                <em>{lifecycle}</em>
                                            </div>
                                            <dl>
                                                <div>
                                                    <dt>"ETA"</dt>
                                                    <dd>{eta}</dd>
                                                </div>
                                                <div>
                                                    <dt>"Check call note"</dt>
                                                    <dd>{check_call}</dd>
                                                </div>
                                                <div>
                                                    <dt>"Customer-safe next action"</dt>
                                                    <dd>{next_action}</dd>
                                                </div>
                                            </dl>
                                        </article>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </div>
                }.into_view(),
            }}
        </section>
    }
    .into_view()
}

fn starter_tracking_status_badge(state: StarterTrackingState) -> &'static str {
    match state {
        StarterTrackingState::Loading => "Loading",
        StarterTrackingState::Empty => "Ready",
        StarterTrackingState::Ready => "Ready",
        StarterTrackingState::Failed => "Needs update",
    }
}

fn starter_tracking_safe_lifecycle(label: &str) -> &'static str {
    match label.trim() {
        "Created" => "Created",
        "Submitted" => "Submitted",
        "Booked" => "Booked",
        "In progress" => "In progress",
        "Delivered" => "Delivered",
        _ => "Needs update",
    }
}

fn starter_tracking_safe_value(value: &str) -> String {
    trimmed_or_none(Some(value)).unwrap_or_else(|| "Needs update".to_string())
}

fn starter_push_panel_view(
    starter_stloads: RwSignal<StarterStloadsResponse>,
    starter_stloads_state: RwSignal<StarterStloadsState>,
    starter_stloads_action_state: RwSignal<StarterStloadsActionState>,
    starter_stloads_action_notice: RwSignal<Option<String>>,
    active_area: RwSignal<StarterTmsWorkspaceArea>,
    active_section: RwSignal<StarterTmsSection>,
) -> View {
    view! {
        <section
            class="starter-settings-panel starter-launch-blocker-panel"
            data-panel="push"
            aria-label="Saber Launch STLoads push status"
        >
            <div class="starter-settings-header">
                <div>
                    <span>"Push status"</span>
                    <strong>"Push to STLoads"</strong>
                </div>
                <em>{move || starter_stloads_status_badge(starter_stloads_state.get())}</em>
            </div>
            {move || starter_stloads_action_notice.get().map(|notice| view! {
                <p class=move || starter_stloads_notice_class(starter_stloads_action_state.get())>
                    {notice}
                </p>
            })}
            {move || match starter_stloads_state.get() {
                StarterStloadsState::Loading => view! {
                    <div class="starter-launch-blocker-card">
                        <div>
                            <span>"Loading"</span>
                            <strong>"Checking Starter loads"</strong>
                            <p>"Saber is checking safe posting actions for this account."</p>
                        </div>
                    </div>
                }.into_view(),
                StarterStloadsState::Failed => view! {
                    <div class="starter-launch-blocker-card">
                        <div>
                            <span>"Push failed"</span>
                            <strong>"STLoads is temporarily unavailable"</strong>
                            <p>"Try again or contact support with the load reference."</p>
                        </div>
                        <button type="button" on:click=move |_| {
                            fetch_starter_stloads(starter_stloads, starter_stloads_state);
                        }>
                            "Retry"
                        </button>
                    </div>
                }.into_view(),
                StarterStloadsState::Empty => view! {
                    <div class="starter-launch-blocker-card">
                        <div>
                            <span>"Ready for your first load"</span>
                            <strong>"No Starter loads ready for STLoads yet"</strong>
                            <p>"Build a load first, then return here to push or queue it for the Saber load board."</p>
                        </div>
                        <button
                            type="button"
                            on:click=move |_| {
                                active_section.set(StarterTmsSection::BuildLoad);
                                active_area.set(StarterTmsWorkspaceArea::Build);
                            }
                        >
                            "Build load"
                        </button>
                    </div>
                }.into_view(),
                StarterStloadsState::Ready => view! {
                    <div class="starter-stloads-list" role="list" aria-label="Starter STLoads posting actions">
                        {starter_stloads.get()
                            .loads
                            .into_iter()
                            .map(|load| {
                                let load_id = load.load_id.clone();
                                let action_load_id = load_id.clone();
                                let actions = load.actions.clone();
                                let broker_contact = starter_stloads_broker_contact_label(load.broker_contact.as_ref());
                                let bid_number = load.bid_number.clone().unwrap_or_else(|| "Missing bid number".to_string());
                                let lane = starter_stloads_lane_label(&load);
                                let next_action = starter_stloads_next_action(&load);
                                let customer_reference = load.customer_reference.clone();
                                let load_number = load.load_number.clone();
                                let posting_label = if load.posting_label.trim().is_empty() {
                                    "Needs update".to_string()
                                } else {
                                    load.posting_label.clone()
                                };
                                view! {
                                    <article class="starter-stloads-card" role="listitem">
                                        <div class="starter-stloads-card-main">
                                            <span>{customer_reference}</span>
                                            <strong>{load_number}</strong>
                                            <em>{posting_label}</em>
                                        </div>
                                        <dl>
                                            <div>
                                                <dt>"Bid"</dt>
                                                <dd>{bid_number}</dd>
                                            </div>
                                            <div>
                                                <dt>"Broker contact"</dt>
                                                <dd>{broker_contact}</dd>
                                            </div>
                                            <div>
                                                <dt>"Lane"</dt>
                                                <dd>{lane}</dd>
                                            </div>
                                            <div>
                                                <dt>"Next"</dt>
                                                <dd>{next_action}</dd>
                                            </div>
                                        </dl>
                                        <div class="starter-stloads-actions">
                                            {actions.into_iter()
                                                .filter_map(|label| starter_stloads_route_for_action(&label).map(|route| (label, route)))
                                                .map(|(label, route)| {
                                                    let button_load_id = action_load_id.clone();
                                                    let display_label = starter_stloads_action_display_label(&label);
                                                    view! {
                                                        <button
                                                            type="button"
                                                            class=starter_stloads_action_button_class(&label)
                                                            prop:disabled=move || starter_stloads_action_state.get() == StarterStloadsActionState::Running
                                                            on:click=move |_| submit_starter_stloads_action(
                                                                route,
                                                                button_load_id.clone(),
                                                                starter_stloads,
                                                                starter_stloads_state,
                                                                starter_stloads_action_state,
                                                                starter_stloads_action_notice,
                                                            )
                                                        >
                                                            {display_label}
                                                        </button>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>
                                    </article>
                                }
                            })
                            .collect_view()}
                    </div>
                }.into_view(),
            }}
            <div class="starter-settings-boundary starter-launch-gate-grid">
                <div>
                    <span>"Safe posting states"</span>
                    <strong>"Ready to post, Queue to STLoads, Posted"</strong>
                    <p>"Posted appears only after Saber receives durable STLoads evidence."</p>
                </div>
                <div>
                    <span>"Support"</span>
                    <strong>"Broker review stays in Saber"</strong>
                    <p>{format!(
                        "Use {STARTER_SUPPORT_PRODUCTION_EMAIL} if a push needs help."
                    )}</p>
                </div>
            </div>
            <ul class="starter-readiness-checklist" aria-label="Starter STLoads safety rules">
                <li>"No outside load board link"</li>
                <li>"Connection details stay hidden"</li>
                <li>"Posted only after confirmation"</li>
            </ul>
        </section>
    }
    .into_view()
}

fn starter_stloads_status_badge(state: StarterStloadsState) -> &'static str {
    match state {
        StarterStloadsState::Loading => "Loading",
        StarterStloadsState::Empty => "Ready",
        StarterStloadsState::Ready => "Ready",
        StarterStloadsState::Failed => "Push failed",
    }
}

fn starter_stloads_notice_class(state: StarterStloadsActionState) -> &'static str {
    match state {
        StarterStloadsActionState::Failed => "starter-draft-notice starter-draft-notice-error",
        StarterStloadsActionState::Succeeded => "starter-draft-notice starter-draft-notice-success",
        StarterStloadsActionState::Running => "starter-draft-notice starter-draft-notice-info",
        StarterStloadsActionState::Idle => "starter-draft-notice starter-draft-notice-info",
    }
}

fn starter_stloads_action_display_label(label: &str) -> String {
    if label.trim().eq_ignore_ascii_case("Retry/requeue") {
        "Retry".to_string()
    } else {
        label.trim().to_string()
    }
}

fn starter_stloads_route_for_action(label: &str) -> Option<&'static str> {
    match label.trim() {
        "Push to STLoads" => Some(STARTER_STLOADS_PUSH_ROUTE),
        "Queue to STLoads" => Some(STARTER_STLOADS_QUEUE_ROUTE),
        "Retry/requeue" | "Retry" => Some(STARTER_STLOADS_REQUEUE_ROUTE),
        "Withdraw" => Some(STARTER_STLOADS_WITHDRAW_ROUTE),
        "Close" => Some(STARTER_STLOADS_CLOSE_ROUTE),
        _ => None,
    }
}

fn starter_stloads_action_button_class(label: &str) -> &'static str {
    match label {
        "Push to STLoads" | "Queue to STLoads" => "starter-submit-action",
        _ => "starter-secondary-action",
    }
}

fn starter_stloads_broker_contact_label(contact: Option<&StarterStloadsBrokerContact>) -> String {
    contact
        .and_then(|contact| {
            let name = trimmed_or_none(Some(&contact.name))?;
            let email = trimmed_or_none(Some(&contact.email));
            Some(match email {
                Some(email) => format!("{name} ({email})"),
                None => name,
            })
        })
        .unwrap_or_else(|| "Missing broker contact".to_string())
}

fn starter_stloads_lane_label(load: &StarterStloadsLoadItem) -> String {
    let pickup =
        trimmed_or_none(Some(&load.pickup_summary)).unwrap_or_else(|| "Pickup pending".to_string());
    let dropoff = trimmed_or_none(Some(&load.dropoff_summary))
        .unwrap_or_else(|| "Drop-off pending".to_string());
    format!("{pickup} to {dropoff}")
}

fn starter_stloads_next_action(load: &StarterStloadsLoadItem) -> String {
    trimmed_or_none(Some(&load.next_action)).unwrap_or_else(|| {
        load.actions
            .first()
            .cloned()
            .unwrap_or_else(|| "Needs update".to_string())
    })
}

fn fetch_starter_followups(
    starter_followups: RwSignal<StarterFollowUpsResponse>,
    starter_followups_state: RwSignal<StarterFollowUpsState>,
) {
    starter_followups_state.set(StarterFollowUpsState::Loading);
    spawn_local(async move {
        let response = Request::get(STARTER_FOLLOW_UPS_ROUTE).send().await;
        match response {
            Ok(response) if response.ok() => {
                match response.json::<StarterFollowUpsResponse>().await {
                    Ok(followups)
                        if followups.source == "starter_tms"
                            && followups.customer_route == TMS_CUSTOMER_ROUTE =>
                    {
                        let state = starter_followups_state_for_response(&followups);
                        starter_followups.set(followups);
                        starter_followups_state.set(state);
                    }
                    Ok(_) | Err(_) => starter_followups_state.set(StarterFollowUpsState::Failed),
                }
            }
            Ok(response) if response.status() == 401 || response.status() == 403 => {
                starter_followups.set(StarterFollowUpsResponse::default());
                starter_followups_state.set(StarterFollowUpsState::Failed);
            }
            Ok(_) | Err(_) => starter_followups_state.set(StarterFollowUpsState::Failed),
        }
    });
}

fn starter_followups_state_for_response(
    response: &StarterFollowUpsResponse,
) -> StarterFollowUpsState {
    if response.empty || response.follow_ups.is_empty() {
        StarterFollowUpsState::Empty
    } else {
        StarterFollowUpsState::Ready
    }
}

fn submit_starter_followup_action(
    action: &'static str,
    follow_up_id: String,
    starter_followups: RwSignal<StarterFollowUpsResponse>,
    starter_followups_state: RwSignal<StarterFollowUpsState>,
    action_state: RwSignal<StarterFollowUpActionState>,
    action_notice: RwSignal<Option<String>>,
) {
    if follow_up_id.trim().is_empty()
        || action_state.get_untracked() == StarterFollowUpActionState::Running
    {
        return;
    }
    let route = format!(
        "{STARTER_FOLLOW_UPS_ROUTE}/{}/{}",
        follow_up_id.trim(),
        action
    );
    let idempotency_key = starter_followup_action_idempotency_key(&follow_up_id, action);
    action_state.set(StarterFollowUpActionState::Running);
    action_notice.set(Some(starter_followup_action_pending_message(action)));

    spawn_local(async move {
        match Request::post(&route)
            .header(
                STARTER_FOLLOW_UPS_CSRF_HEADER,
                STARTER_FOLLOW_UPS_CSRF_TOKEN,
            )
            .header(STARTER_FOLLOW_UPS_IDEMPOTENCY_HEADER, &idempotency_key)
            .send()
            .await
        {
            Ok(response) if response.ok() => {
                match response.json::<StarterFollowUpActionResponse>().await {
                    Ok(result)
                        if result.source == "starter_tms"
                            && result.customer_route == TMS_CUSTOMER_ROUTE =>
                    {
                        action_state.set(StarterFollowUpActionState::Succeeded);
                        action_notice.set(Some(starter_followup_action_success_message(action)));
                        if action == "complete" {
                            emit_starter_workflow_event("follow_up_completed", "follow_ups", None);
                        }
                        fetch_starter_followups(starter_followups, starter_followups_state);
                    }
                    Ok(_) | Err(_) => {
                        action_state.set(StarterFollowUpActionState::Failed);
                        action_notice
                            .set(Some("Follow-up response could not be read.".to_string()));
                    }
                }
            }
            Ok(response) if response.status() == 400 || response.status() == 404 => {
                action_state.set(StarterFollowUpActionState::Failed);
                action_notice.set(Some(
                    "This follow-up is no longer available. Refresh Follow-ups.".to_string(),
                ));
            }
            Ok(response) if response.status() == 401 || response.status() == 403 => {
                action_state.set(StarterFollowUpActionState::Failed);
                action_notice.set(Some(
                    "Saber Launch access is needed for Follow-ups.".to_string(),
                ));
            }
            Ok(_) | Err(_) => {
                action_state.set(StarterFollowUpActionState::Failed);
                action_notice.set(Some(
                    "Follow-ups are temporarily unavailable. Try again.".to_string(),
                ));
            }
        }
    });
}

fn starter_followup_action_idempotency_key(follow_up_id: &str, action: &str) -> String {
    format!(
        "starter-follow-up:{}:{}",
        action.trim(),
        starter_document_name_fingerprint(follow_up_id)
    )
}

fn starter_followup_action_pending_message(action: &str) -> String {
    match action {
        "complete" => "Marking follow-up done.".to_string(),
        "dismiss" => "Dismissing follow-up.".to_string(),
        _ => "Updating follow-up.".to_string(),
    }
}

fn starter_followup_action_success_message(action: &str) -> String {
    match action {
        "complete" => "Follow-up marked done.".to_string(),
        "dismiss" => "Follow-up dismissed.".to_string(),
        _ => "Follow-up updated.".to_string(),
    }
}

fn starter_followups_state_label(state: StarterFollowUpsState) -> &'static str {
    match state {
        StarterFollowUpsState::Loading => "Checking",
        StarterFollowUpsState::Empty => "No follow-ups",
        StarterFollowUpsState::Ready => "Ready",
        StarterFollowUpsState::Failed => "Try again",
    }
}

fn starter_followup_notice_class(state: StarterFollowUpActionState) -> &'static str {
    match state {
        StarterFollowUpActionState::Failed => "starter-draft-notice starter-draft-notice-error",
        StarterFollowUpActionState::Succeeded => {
            "starter-draft-notice starter-draft-notice-success"
        }
        StarterFollowUpActionState::Running => "starter-draft-notice starter-draft-notice-info",
        StarterFollowUpActionState::Idle => "starter-draft-notice starter-draft-notice-info",
    }
}

fn starter_followup_safe_label(value: &str, fallback: &str) -> String {
    trimmed_or_none(Some(value)).unwrap_or_else(|| fallback.to_string())
}

fn starter_followups_lite_panel_view(
    starter_followups: RwSignal<StarterFollowUpsResponse>,
    starter_followups_state: RwSignal<StarterFollowUpsState>,
    starter_followup_action_state: RwSignal<StarterFollowUpActionState>,
    starter_followup_action_notice: RwSignal<Option<String>>,
    active_area: RwSignal<StarterTmsWorkspaceArea>,
    active_section: RwSignal<StarterTmsSection>,
) -> View {
    view! {
        <section
            class="starter-settings-panel starter-launch-blocker-panel"
            data-panel="follow-ups"
            aria-label="Saber Launch open follow-ups"
            aria-busy=move || (starter_followups_state.get() == StarterFollowUpsState::Loading).to_string()
        >
            <div class="starter-settings-header">
                <div>
                    <span>"Follow-ups"</span>
                    <strong>"Open follow-ups"</strong>
                </div>
                <em>{move || starter_followups_state_label(starter_followups_state.get())}</em>
            </div>
            {move || starter_followup_action_notice.get().map(|notice| view! {
                <p class=move || starter_followup_notice_class(starter_followup_action_state.get())>
                    {notice}
                </p>
            })}
            {move || match starter_followups_state.get() {
                StarterFollowUpsState::Loading => view! {
                    <div class="starter-launch-blocker-card">
                        <div>
                            <span>"Loading"</span>
                            <strong>"Checking follow-ups"</strong>
                            <p>"Saber is checking Starter documents, tracking, push, customer update, and carrier follow-up evidence."</p>
                        </div>
                    </div>
                }.into_view(),
                StarterFollowUpsState::Failed => view! {
                    <div class="starter-launch-blocker-card">
                        <div>
                            <span>"Follow-ups unavailable"</span>
                            <strong>"Try again"</strong>
                            <p>"Follow-ups could not be refreshed. Try again or contact support with the load reference."</p>
                        </div>
                        <button
                            type="button"
                            on:click=move |_| fetch_starter_followups(
                                starter_followups,
                                starter_followups_state,
                            )
                        >
                            "Retry"
                        </button>
                    </div>
                }.into_view(),
                StarterFollowUpsState::Empty => view! {
                    <div class="starter-launch-blocker-card">
                        <div>
                            <span>"No open follow-ups"</span>
                            <strong>"No follow-ups need attention"</strong>
                            <p>"Open follow-ups appear after a Saber Launch load needs a document, check call, push retry, customer update, or carrier review."</p>
                        </div>
                        <button
                            type="button"
                            on:click=move |_| {
                                active_section.set(StarterTmsSection::BuildLoad);
                                active_area.set(StarterTmsWorkspaceArea::Build);
                            }
                        >
                            "Build load"
                        </button>
                    </div>
                }.into_view(),
                StarterFollowUpsState::Ready => view! {
                    <div class="starter-stloads-list starter-followups-list" role="list" aria-label="Saber Launch follow-up actions">
                        {starter_followups.get()
                            .follow_ups
                            .into_iter()
                            .map(|follow_up| {
                                let complete_id = follow_up.follow_up_id.clone();
                                let dismiss_id = follow_up.follow_up_id.clone();
                                let complete_allowed = follow_up.action_available
                                    && follow_up.allowed_actions.iter().any(|action| action == "complete");
                                let dismiss_allowed = follow_up.action_available
                                    && follow_up.allowed_actions.iter().any(|action| action == "dismiss");
                                let customer_reference = starter_followup_safe_label(
                                    &follow_up.customer_reference,
                                    "Reference pending",
                                );
                                let load_number = starter_followup_safe_label(
                                    &follow_up.load_number,
                                    "Starter load",
                                );
                                let status = starter_followup_safe_label(&follow_up.status, "Open");
                                let label = starter_followup_safe_label(&follow_up.label, "Follow-up");
                                let evidence = starter_followup_safe_label(
                                    &follow_up.evidence_label,
                                    "Starter evidence",
                                );
                                let next_action = starter_followup_safe_label(
                                    &follow_up.next_action,
                                    "Review the Starter load.",
                                );
                                view! {
                                    <article class="starter-stloads-card starter-followup-card" role="listitem">
                                        <div class="starter-stloads-card-main">
                                            <span>{customer_reference}</span>
                                            <strong>{label}</strong>
                                            <em>{status}</em>
                                        </div>
                                        <dl>
                                            <div>
                                                <dt>"Load"</dt>
                                                <dd>{load_number}</dd>
                                            </div>
                                            <div>
                                                <dt>"Evidence"</dt>
                                                <dd>{evidence}</dd>
                                            </div>
                                            <div>
                                                <dt>"Next"</dt>
                                                <dd>{next_action}</dd>
                                            </div>
                                        </dl>
                                        <div class="starter-stloads-actions">
                                            <button
                                                type="button"
                                                class="starter-submit-action"
                                                prop:disabled=move || starter_followup_action_state.get() == StarterFollowUpActionState::Running || !complete_allowed
                                                on:click=move |_| submit_starter_followup_action(
                                                    "complete",
                                                    complete_id.clone(),
                                                    starter_followups,
                                                    starter_followups_state,
                                                    starter_followup_action_state,
                                                    starter_followup_action_notice,
                                                )
                                            >
                                                "Mark done"
                                            </button>
                                            <button
                                                type="button"
                                                class="starter-secondary-action"
                                                prop:disabled=move || starter_followup_action_state.get() == StarterFollowUpActionState::Running || !dismiss_allowed
                                                on:click=move |_| submit_starter_followup_action(
                                                    "dismiss",
                                                    dismiss_id.clone(),
                                                    starter_followups,
                                                    starter_followups_state,
                                                    starter_followup_action_state,
                                                    starter_followup_action_notice,
                                                )
                                            >
                                                "Dismiss"
                                            </button>
                                        </div>
                                    </article>
                                }
                            })
                            .collect_view()}
                    </div>
                }.into_view(),
            }}
            <div class="starter-settings-boundary starter-launch-gate-grid">
                <div>
                    <span>"Supported types"</span>
                    <strong>"Missing document, Check call, Push failed"</strong>
                    <p>"Follow-ups are generated from Saber Launch evidence only."</p>
                </div>
                <div>
                    <span>"Supported types"</span>
                    <strong>"Customer update, Carrier follow-up"</strong>
                    <p>{format!(
                        "Use {STARTER_SUPPORT_PRODUCTION_EMAIL} if a follow-up needs help."
                    )}</p>
                </div>
            </div>
            <ul class="starter-readiness-checklist" aria-label="Follow-ups safety rules">
                <li>"Only Saber Launch loads"</li>
                <li>"Only Mark done or Dismiss"</li>
                <li>"No private carrier notes"</li>
            </ul>
        </section>
    }
    .into_view()
}

fn starter_settings_option_value(value: Option<String>) -> String {
    value.unwrap_or_default()
}

fn starter_broker_readiness_prompt_view(
    starter_settings: RwSignal<StarterSettingsResponse>,
    starter_settings_state: RwSignal<StarterSettingsState>,
    active_area: RwSignal<StarterTmsWorkspaceArea>,
) -> View {
    view! {
        <section
            class="starter-broker-readiness-card"
            data-state=move || if starter_broker_readiness_ready(
                &starter_settings.get(),
                starter_settings_state.get(),
            ) {
                "ready"
            } else {
                "action-required"
            }
            aria-live="polite"
        >
            {move || match starter_settings_state.get() {
                StarterSettingsState::Loading => view! {
                    <div class="starter-broker-readiness-copy">
                        <span>"Broker validation"</span>
                        <strong>"Checking requirements"</strong>
                        <p>"Saber Launch is confirming your account readiness before load creation."</p>
                    </div>
                }.into_view(),
                StarterSettingsState::Failed => view! {
                    <div class="starter-broker-readiness-copy">
                        <span>"Broker validation"</span>
                        <strong>"Settings unavailable"</strong>
                        <p>"Broker validation must be confirmed before a Saber Launch load can be created."</p>
                    </div>
                    <button
                        type="button"
                        on:click=move |_| active_area.set(StarterTmsWorkspaceArea::Settings)
                    >
                        "Open settings"
                    </button>
                }.into_view(),
                StarterSettingsState::Ready | StarterSettingsState::Saving | StarterSettingsState::Saved => {
                    let settings = starter_settings.get();
                    if starter_broker_readiness_ready(&settings, starter_settings_state.get()) {
                        view! {
                            <div class="starter-broker-readiness-copy">
                                <span>"Broker validation"</span>
                                <strong>"Ready to create loads"</strong>
                                <p>"MC authority, BOC-3, FMCSA profile, and KYC certification are confirmed for Saber Launch."</p>
                            </div>
                        }.into_view()
                    } else {
                        let blockers = starter_broker_readiness_blockers(&settings);
                        view! {
                            <div class="starter-broker-readiness-copy">
                                <span>"Broker validation"</span>
                                <strong>"Required before first load"</strong>
                                <p>"Complete legal business, MC authority, BOC-3, FMCSA profile, and KYC certification before creating a Saber Launch load."</p>
                            </div>
                            <ul class="starter-readiness-checklist" aria-label="Broker validation blockers">
                                {blockers
                                    .into_iter()
                                    .map(|code| view! {
                                        <li>{starter_broker_readiness_blocker_label(&code)}</li>
                                    })
                                    .collect_view()}
                            </ul>
                            <button
                                type="button"
                                on:click=move |_| active_area.set(StarterTmsWorkspaceArea::Settings)
                            >
                                "Complete in settings"
                            </button>
                        }.into_view()
                    }
                },
            }}
        </section>
    }
    .into_view()
}

fn starter_settings_panel_view(
    starter_settings: RwSignal<StarterSettingsResponse>,
    starter_settings_state: RwSignal<StarterSettingsState>,
    draft_notice: RwSignal<Option<StarterDraftNotice>>,
) -> View {
    view! {
        <section
            class="starter-settings-panel"
            aria-label="Starter account and company settings"
            aria-live="polite"
            aria-busy=move || (starter_settings_state.get() == StarterSettingsState::Loading
                || starter_settings_state.get() == StarterSettingsState::Saving).to_string()
        >
            <div class="starter-settings-header">
                <div>
                    <span>"Account settings"</span>
                    <strong>{move || {
                        let settings = starter_settings.get();
                        if settings.company.company_display_name.trim().is_empty() {
                            "Saber Launch workspace".to_string()
                        } else {
                            settings.company.company_display_name
                        }
                    }}</strong>
                </div>
                <em>{move || starter_settings_state_label(starter_settings_state.get())}</em>
            </div>
            {move || match starter_settings_state.get() {
                StarterSettingsState::Loading => view! {
                    <p class="starter-settings-message">"Checking account settings."</p>
                }.into_view(),
                StarterSettingsState::Failed => view! {
                    <div class="starter-settings-message starter-settings-error" role="status">
                        <p>"Saber Launch settings are temporarily unavailable."</p>
                        <button
                            type="button"
                            on:click=move |_| fetch_starter_settings(starter_settings, starter_settings_state)
                        >
                            "Retry"
                        </button>
                    </div>
                }.into_view(),
                StarterSettingsState::Ready | StarterSettingsState::Saving | StarterSettingsState::Saved => view! {
                    <div class="starter-settings-boundary starter-broker-readiness-summary">
                        <div>
                            <span>"Broker validation"</span>
                            <strong>{move || if starter_settings.get().readiness.can_create_load {
                                "Ready"
                            } else {
                                "Action required"
                            }}</strong>
                        </div>
                        <div>
                            <span>"Authority"</span>
                            <strong>{move || starter_broker_authority_status_label(
                                &starter_settings.get().broker_compliance.broker_authority_status,
                            )}</strong>
                        </div>
                        <div>
                            <span>"Open requirements"</span>
                            <strong>{move || starter_broker_readiness_blockers(&starter_settings.get()).len().to_string()}</strong>
                        </div>
                    </div>
                    <div class="starter-settings-grid starter-account-settings-grid">
                        <fieldset class="starter-settings-group">
                            <legend>"Account"</legend>
                            <label>
                                <span>"Display name"</span>
                                <input
                                    type="text"
                                    autocomplete="name"
                                    prop:value=move || starter_settings.get().account.display_name
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        starter_settings.update(|settings| {
                                            settings.account.display_name = value;
                                        });
                                        if starter_settings_state.get_untracked() == StarterSettingsState::Saved {
                                            starter_settings_state.set(StarterSettingsState::Ready);
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Email"</span>
                                <input
                                    type="email"
                                    autocomplete="email"
                                    readonly=true
                                    prop:value=move || starter_settings.get().account.email
                                />
                            </label>
                            <label>
                                <span>"Phone"</span>
                                <input
                                    type="tel"
                                    autocomplete="tel"
                                    prop:value=move || starter_settings_option_value(starter_settings.get().account.phone)
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        starter_settings.update(|settings| {
                                            settings.account.phone = starter_settings_optional_value(&value);
                                        });
                                        if starter_settings_state.get_untracked() == StarterSettingsState::Saved {
                                            starter_settings_state.set(StarterSettingsState::Ready);
                                        }
                                    }
                                />
                            </label>
                        </fieldset>
                        <fieldset class="starter-settings-group">
                            <legend>"Company"</legend>
                            <label>
                                <span>"Company display name"</span>
                                <input
                                    type="text"
                                    autocomplete="organization"
                                    prop:value=move || starter_settings.get().company.company_display_name
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        starter_settings.update(|settings| {
                                            settings.company.company_display_name = value;
                                        });
                                        if starter_settings_state.get_untracked() == StarterSettingsState::Saved {
                                            starter_settings_state.set(StarterSettingsState::Ready);
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Primary contact"</span>
                                <input
                                    type="text"
                                    autocomplete="name"
                                    prop:value=move || starter_settings_option_value(starter_settings.get().company.primary_contact_name)
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        starter_settings.update(|settings| {
                                            settings.company.primary_contact_name = starter_settings_optional_value(&value);
                                        });
                                        if starter_settings_state.get_untracked() == StarterSettingsState::Saved {
                                            starter_settings_state.set(StarterSettingsState::Ready);
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Primary email"</span>
                                <input
                                    type="email"
                                    autocomplete="email"
                                    prop:value=move || starter_settings_option_value(starter_settings.get().company.primary_contact_email)
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        starter_settings.update(|settings| {
                                            settings.company.primary_contact_email = starter_settings_optional_value(&value);
                                        });
                                        if starter_settings_state.get_untracked() == StarterSettingsState::Saved {
                                            starter_settings_state.set(StarterSettingsState::Ready);
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Primary phone"</span>
                                <input
                                    type="tel"
                                    autocomplete="tel"
                                    prop:value=move || starter_settings_option_value(starter_settings.get().company.primary_contact_phone)
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        starter_settings.update(|settings| {
                                            settings.company.primary_contact_phone = starter_settings_optional_value(&value);
                                        });
                                        if starter_settings_state.get_untracked() == StarterSettingsState::Saved {
                                            starter_settings_state.set(StarterSettingsState::Ready);
                                        }
                                    }
                                />
                            </label>
                        </fieldset>
                        <fieldset class="starter-settings-group starter-broker-compliance-group">
                            <legend>"Broker validation"</legend>
                            <label>
                                <span>"Legal business name"</span>
                                <input
                                    type="text"
                                    autocomplete="organization"
                                    prop:value=move || starter_settings_option_value(
                                        starter_settings.get().broker_compliance.legal_business_name,
                                    )
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        starter_settings.update(|settings| {
                                            settings.broker_compliance.legal_business_name =
                                                starter_settings_optional_value(&value);
                                        });
                                        if starter_settings_state.get_untracked() == StarterSettingsState::Saved {
                                            starter_settings_state.set(StarterSettingsState::Ready);
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"MC number"</span>
                                <input
                                    type="text"
                                    inputmode="text"
                                    autocomplete="off"
                                    placeholder="MC-123456"
                                    prop:value=move || starter_settings_option_value(
                                        starter_settings.get().broker_compliance.mc_number,
                                    )
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        starter_settings.update(|settings| {
                                            settings.broker_compliance.mc_number =
                                                starter_settings_optional_value(&value);
                                        });
                                        if starter_settings_state.get_untracked() == StarterSettingsState::Saved {
                                            starter_settings_state.set(StarterSettingsState::Ready);
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"DOT number"</span>
                                <input
                                    type="text"
                                    inputmode="numeric"
                                    autocomplete="off"
                                    placeholder="Optional"
                                    prop:value=move || starter_settings_option_value(
                                        starter_settings.get().broker_compliance.dot_number,
                                    )
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        starter_settings.update(|settings| {
                                            settings.broker_compliance.dot_number =
                                                starter_settings_optional_value(&value);
                                        });
                                        if starter_settings_state.get_untracked() == StarterSettingsState::Saved {
                                            starter_settings_state.set(StarterSettingsState::Ready);
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Broker authority"</span>
                                <select
                                    prop:value=move || starter_broker_authority_status_value(
                                        &starter_settings.get().broker_compliance.broker_authority_status,
                                    )
                                    on:change=move |event| {
                                        let value = event_target_value(&event);
                                        starter_settings.update(|settings| {
                                            settings.broker_compliance.broker_authority_status =
                                                starter_broker_authority_status_value(&value).to_string();
                                        });
                                        if starter_settings_state.get_untracked() == StarterSettingsState::Saved {
                                            starter_settings_state.set(StarterSettingsState::Ready);
                                        }
                                    }
                                >
                                    <option value="not_confirmed">"Not confirmed"</option>
                                    <option value="pending">"Pending"</option>
                                    <option value="active">"Active"</option>
                                    <option value="inactive">"Inactive"</option>
                                </select>
                            </label>
                            <div class="starter-settings-compliance-copy">
                                <strong>"Required before load creation"</strong>
                                <p>"Saber Launch requires active broker authority, BOC-3, FMCSA profile confirmation, and KYC certification before a load can be created."</p>
                            </div>
                        </fieldset>
                        <fieldset class="starter-settings-group">
                            <legend>"Billing contact"</legend>
                            <label>
                                <span>"Billing name"</span>
                                <input
                                    type="text"
                                    autocomplete="name"
                                    prop:value=move || starter_settings_option_value(starter_settings.get().company.billing_contact_name)
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        starter_settings.update(|settings| {
                                            settings.company.billing_contact_name = starter_settings_optional_value(&value);
                                        });
                                        if starter_settings_state.get_untracked() == StarterSettingsState::Saved {
                                            starter_settings_state.set(StarterSettingsState::Ready);
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Billing email"</span>
                                <input
                                    type="email"
                                    autocomplete="email"
                                    prop:value=move || starter_settings_option_value(starter_settings.get().company.billing_contact_email)
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        starter_settings.update(|settings| {
                                            settings.company.billing_contact_email = starter_settings_optional_value(&value);
                                        });
                                        if starter_settings_state.get_untracked() == StarterSettingsState::Saved {
                                            starter_settings_state.set(StarterSettingsState::Ready);
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Billing phone"</span>
                                <input
                                    type="tel"
                                    autocomplete="tel"
                                    prop:value=move || starter_settings_option_value(starter_settings.get().company.billing_contact_phone)
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        starter_settings.update(|settings| {
                                            settings.company.billing_contact_phone = starter_settings_optional_value(&value);
                                        });
                                        if starter_settings_state.get_untracked() == StarterSettingsState::Saved {
                                            starter_settings_state.set(StarterSettingsState::Ready);
                                        }
                                    }
                                />
                            </label>
                        </fieldset>
                        <fieldset class="starter-settings-group starter-settings-toggles starter-broker-confirmations">
                            <legend>"Compliance confirmations"</legend>
                            <label>
                                <input
                                    type="checkbox"
                                    prop:checked=move || starter_settings.get().broker_compliance.boc3_filing_confirmed
                                    on:change=move |event| {
                                        let checked = starter_event_target_checked(&event);
                                        starter_settings.update(|settings| {
                                            settings.broker_compliance.boc3_filing_confirmed = checked;
                                        });
                                        if starter_settings_state.get_untracked() == StarterSettingsState::Saved {
                                            starter_settings_state.set(StarterSettingsState::Ready);
                                        }
                                    }
                                />
                                <span>"BOC-3 filing confirmed"</span>
                            </label>
                            <label>
                                <input
                                    type="checkbox"
                                    prop:checked=move || starter_settings.get().broker_compliance.fmcsa_profile_confirmed
                                    on:change=move |event| {
                                        let checked = starter_event_target_checked(&event);
                                        starter_settings.update(|settings| {
                                            settings.broker_compliance.fmcsa_profile_confirmed = checked;
                                        });
                                        if starter_settings_state.get_untracked() == StarterSettingsState::Saved {
                                            starter_settings_state.set(StarterSettingsState::Ready);
                                        }
                                    }
                                />
                                <span>"FMCSA profile confirmed"</span>
                            </label>
                            <label>
                                <input
                                    type="checkbox"
                                    prop:checked=move || starter_settings.get().broker_compliance.kyc_certification_confirmed
                                    on:change=move |event| {
                                        let checked = starter_event_target_checked(&event);
                                        starter_settings.update(|settings| {
                                            settings.broker_compliance.kyc_certification_confirmed = checked;
                                        });
                                        if starter_settings_state.get_untracked() == StarterSettingsState::Saved {
                                            starter_settings_state.set(StarterSettingsState::Ready);
                                        }
                                    }
                                />
                                <span>"KYC information certified"</span>
                            </label>
                            <ul class="starter-readiness-checklist starter-settings-readiness-list" aria-label="Open broker validation requirements">
                                {move || starter_broker_readiness_blockers(&starter_settings.get())
                                    .into_iter()
                                    .map(|code| view! {
                                        <li>{starter_broker_readiness_blocker_label(&code)}</li>
                                    })
                                    .collect_view()}
                            </ul>
                        </fieldset>
                        <fieldset class="starter-settings-group starter-settings-toggles">
                            <legend>"Notifications"</legend>
                            <label>
                                <input
                                    type="checkbox"
                                    prop:checked=move || starter_settings.get().notifications.load_created_email
                                    on:change=move |event| {
                                        let checked = starter_event_target_checked(&event);
                                        starter_settings.update(|settings| {
                                            settings.notifications.load_created_email = checked;
                                        });
                                        if starter_settings_state.get_untracked() == StarterSettingsState::Saved {
                                            starter_settings_state.set(StarterSettingsState::Ready);
                                        }
                                    }
                                />
                                <span>"Load created email"</span>
                            </label>
                            <label>
                                <input
                                    type="checkbox"
                                    prop:checked=move || starter_settings.get().notifications.status_update_email
                                    on:change=move |event| {
                                        let checked = starter_event_target_checked(&event);
                                        starter_settings.update(|settings| {
                                            settings.notifications.status_update_email = checked;
                                        });
                                        if starter_settings_state.get_untracked() == StarterSettingsState::Saved {
                                            starter_settings_state.set(StarterSettingsState::Ready);
                                        }
                                    }
                                />
                                <span>"Status update email"</span>
                            </label>
                            <label>
                                <input
                                    type="checkbox"
                                    prop:checked=move || starter_settings.get().notifications.support_updates_email
                                    on:change=move |event| {
                                        let checked = starter_event_target_checked(&event);
                                        starter_settings.update(|settings| {
                                            settings.notifications.support_updates_email = checked;
                                        });
                                        if starter_settings_state.get_untracked() == StarterSettingsState::Saved {
                                            starter_settings_state.set(StarterSettingsState::Ready);
                                        }
                                    }
                                />
                                <span>"Support update email"</span>
                            </label>
                        </fieldset>
                    </div>
                    <div class="starter-settings-boundary">
                        <div>
                            <span>"Password"</span>
                            <strong>{move || if starter_settings.get().session_controls.password_change_available {
                                "Available"
                            } else {
                                "Coming later"
                            }}</strong>
                        </div>
                        <div>
                            <span>"Billing"</span>
                            <strong>{move || if starter_settings.get().billing.billing_contact_placeholder {
                                "Contact only"
                            } else {
                                "Contact support"
                            }}</strong>
                        </div>
                    </div>
                    <div class="starter-settings-actions">
                        <button
                            type="button"
                            prop:disabled=move || starter_settings_state.get() == StarterSettingsState::Saving
                                || !starter_settings.get().write_enabled
                            on:click=move |_| save_starter_settings(
                                starter_settings,
                                starter_settings_state,
                                draft_notice,
                            )
                        >
                            {move || if starter_settings_state.get() == StarterSettingsState::Saving {
                                "Saving settings"
                            } else {
                                "Save settings"
                            }}
                        </button>
                    </div>
                }.into_view(),
            }}
        </section>
    }
    .into_view()
}

fn starter_rates_panel_view(
    starter_rates: RwSignal<StarterRatesResponse>,
    starter_rates_state: RwSignal<StarterRatesState>,
    draft: RwSignal<StarterTmsDraft>,
    draft_notice: RwSignal<Option<StarterDraftNotice>>,
) -> View {
    let source_feature_id = starter_rates_feature_library_source().id;
    view! {
        <section
            class="starter-settings-panel starter-rates-panel"
            aria-label="Starter broker rate configuration"
            aria-live="polite"
            aria-busy=move || (starter_rates_state.get() == StarterRatesState::Loading
                || starter_rates_state.get() == StarterRatesState::Saving).to_string()
            data-source-feature=source_feature_id
        >
            <div class="starter-settings-header">
                <div>
                    <span>"Rate configuration"</span>
                    <strong>{move || {
                        let config = starter_rates.get().configuration;
                        format!(
                            "{} / {}",
                            starter_pricing_mode_label(&config.pricing_mode),
                            config.currency
                        )
                    }}</strong>
                </div>
                <em>{move || starter_rates_state_label(starter_rates_state.get())}</em>
            </div>
            {move || match starter_rates_state.get() {
                StarterRatesState::Loading => view! {
                    <p class="starter-settings-message">"Checking broker rate configuration."</p>
                }.into_view(),
                StarterRatesState::Failed => view! {
                    <div class="starter-settings-message starter-settings-error" role="status">
                        <p>"Broker rate configuration is temporarily unavailable."</p>
                        <button
                            type="button"
                            on:click=move |_| fetch_starter_rates(starter_rates, starter_rates_state)
                        >
                            "Retry"
                        </button>
                    </div>
                }.into_view(),
                StarterRatesState::Ready | StarterRatesState::Saving | StarterRatesState::Saved => view! {
                    <div class="starter-settings-boundary starter-rates-summary">
                        <div>
                            <span>"Mode"</span>
                            <strong>{move || starter_pricing_mode_label(&starter_rates.get().configuration.pricing_mode)}</strong>
                        </div>
                        <div>
                            <span>"Linehaul"</span>
                            <strong>{move || {
                                let config = starter_rates.get().configuration;
                                if config.pricing_mode == "manual_quote" {
                                    "Manual".to_string()
                                } else {
                                    format!(
                                        "{} / mi",
                                        starter_money_label(
                                            config.linehaul_rate_cents_per_mile,
                                            &config.currency,
                                        )
                                    )
                                }
                            }}</strong>
                        </div>
                        <div>
                            <span>"Minimum"</span>
                            <strong>{move || {
                                let config = starter_rates.get().configuration;
                                starter_money_label(config.minimum_charge_cents, &config.currency)
                            }}</strong>
                        </div>
                        <div>
                            <span>"Rate con"</span>
                            <strong>{move || if starter_rates.get().configuration.rate_confirmation_required {
                                "Required"
                            } else {
                                "Optional"
                            }}</strong>
                        </div>
                    </div>
                    <div class="starter-settings-grid">
                        <fieldset class="starter-settings-group">
                            <legend>"Broker rate setup"</legend>
                            <label>
                                <span>"Rate mode"</span>
                                <select
                                    prop:value=move || starter_rates.get().configuration.pricing_mode
                                    on:change=move |event| {
                                        let value = event_target_value(&event);
                                        starter_rates.update(|rates| rates.configuration.pricing_mode = value);
                                        if starter_rates_state.get_untracked() == StarterRatesState::Saved {
                                            starter_rates_state.set(StarterRatesState::Ready);
                                        }
                                    }
                                >
                                    <option value="per_mile">"Per mile"</option>
                                    <option value="minimum_plus_mileage">"Minimum plus mileage"</option>
                                    <option value="manual_quote">"Manual quote"</option>
                                </select>
                            </label>
                            <label>
                                <span>"Currency"</span>
                                <select
                                    prop:value=move || starter_rates.get().configuration.currency
                                    on:change=move |event| {
                                        let value = event_target_value(&event);
                                        starter_rates.update(|rates| rates.configuration.currency = value);
                                        if starter_rates_state.get_untracked() == StarterRatesState::Saved {
                                            starter_rates_state.set(StarterRatesState::Ready);
                                        }
                                    }
                                >
                                    <option value="USD">"USD"</option>
                                    <option value="CAD">"CAD"</option>
                                </select>
                            </label>
                            <label>
                                <span>"Linehaul per mile"</span>
                                <input
                                    type="number"
                                    min="0"
                                    step="0.01"
                                    inputmode="decimal"
                                    prop:value=move || starter_cents_input_value(
                                        starter_rates.get().configuration.linehaul_rate_cents_per_mile,
                                    )
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        let cents = starter_decimal_to_cents(&value).unwrap_or(-1);
                                        starter_rates.update(|rates| {
                                            rates.configuration.linehaul_rate_cents_per_mile = cents;
                                        });
                                        if starter_rates_state.get_untracked() == StarterRatesState::Saved {
                                            starter_rates_state.set(StarterRatesState::Ready);
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Minimum charge"</span>
                                <input
                                    type="number"
                                    min="0"
                                    step="0.01"
                                    inputmode="decimal"
                                    prop:value=move || starter_cents_input_value(
                                        starter_rates.get().configuration.minimum_charge_cents,
                                    )
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        let cents = starter_decimal_to_cents(&value).unwrap_or(-1);
                                        starter_rates.update(|rates| {
                                            rates.configuration.minimum_charge_cents = cents;
                                        });
                                        if starter_rates_state.get_untracked() == StarterRatesState::Saved {
                                            starter_rates_state.set(StarterRatesState::Ready);
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Fuel surcharge %"</span>
                                <input
                                    type="number"
                                    min="0"
                                    max="100"
                                    step="0.01"
                                    inputmode="decimal"
                                    prop:value=move || starter_basis_points_input_value(
                                        starter_rates.get().configuration.fuel_surcharge_basis_points,
                                    )
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        let basis_points = starter_percent_to_basis_points(&value).unwrap_or(-1);
                                        starter_rates.update(|rates| {
                                            rates.configuration.fuel_surcharge_basis_points = basis_points;
                                        });
                                        if starter_rates_state.get_untracked() == StarterRatesState::Saved {
                                            starter_rates_state.set(StarterRatesState::Ready);
                                        }
                                    }
                                />
                            </label>
                        </fieldset>
                        <fieldset class="starter-settings-group starter-rates-rules">
                            <legend>"Broker rules"</legend>
                            <label>
                                <span>"Accessorial handling"</span>
                                <select
                                    prop:value=move || starter_rates.get().configuration.accessorial_policy
                                    on:change=move |event| {
                                        let value = event_target_value(&event);
                                        starter_rates.update(|rates| rates.configuration.accessorial_policy = value);
                                        if starter_rates_state.get_untracked() == StarterRatesState::Saved {
                                            starter_rates_state.set(StarterRatesState::Ready);
                                        }
                                    }
                                >
                                    <option value="approval_required">"Approval required"</option>
                                    <option value="pass_through">"Pass through"</option>
                                    <option value="included">"Included"</option>
                                </select>
                            </label>
                            <label>
                                <span>"Quote expiration days"</span>
                                <input
                                    type="number"
                                    min="1"
                                    max="90"
                                    step="1"
                                    inputmode="numeric"
                                    prop:value=move || starter_rates.get().configuration.quote_expiration_days.to_string()
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        let days = value.trim().parse::<i16>().unwrap_or(0);
                                        starter_rates.update(|rates| {
                                            rates.configuration.quote_expiration_days = days;
                                        });
                                        if starter_rates_state.get_untracked() == StarterRatesState::Saved {
                                            starter_rates_state.set(StarterRatesState::Ready);
                                        }
                                    }
                                />
                            </label>
                            <label class="starter-rates-checkbox">
                                <input
                                    type="checkbox"
                                    prop:checked=move || starter_rates.get().configuration.rate_confirmation_required
                                    on:change=move |event| {
                                        let checked = starter_event_target_checked(&event);
                                        starter_rates.update(|rates| {
                                            rates.configuration.rate_confirmation_required = checked;
                                        });
                                        if starter_rates_state.get_untracked() == StarterRatesState::Saved {
                                            starter_rates_state.set(StarterRatesState::Ready);
                                        }
                                    }
                                />
                                <span>"Require rate confirmation"</span>
                            </label>
                            <label>
                                <span>"Customer quote terms"</span>
                                <textarea
                                    rows="4"
                                    maxlength="500"
                                    prop:value=move || starter_settings_option_value(
                                        starter_rates.get().configuration.customer_quote_terms,
                                    )
                                    on:input=move |event| {
                                        let value = event_target_value(&event);
                                        starter_rates.update(|rates| {
                                            rates.configuration.customer_quote_terms =
                                                starter_settings_optional_value(&value);
                                        });
                                        if starter_rates_state.get_untracked() == StarterRatesState::Saved {
                                            starter_rates_state.set(StarterRatesState::Ready);
                                        }
                                    }
                                />
                            </label>
                        </fieldset>
                        <fieldset class="starter-settings-group starter-rate-preview">
                            <legend>"Draft quote preview"</legend>
                            {move || {
                                let rates = starter_rates.get();
                                let config = rates.configuration;
                                let current_draft = draft.get();
                                match starter_rates_quote_miles(&current_draft) {
                                    Some(miles) if config.pricing_mode != "manual_quote" => {
                                        let linehaul = starter_rates_quote_linehaul_cents(&config, miles)
                                            .unwrap_or_default();
                                        let fuel = starter_rates_quote_fuel_cents(&config, linehaul);
                                        let total = starter_rates_quote_total_cents(&config, miles)
                                            .unwrap_or(linehaul + fuel);
                                        view! {
                                            <dl class="starter-rate-preview-list">
                                                <div>
                                                    <dt>"Miles"</dt>
                                                    <dd>{format!("{miles:.1}")}</dd>
                                                </div>
                                                <div>
                                                    <dt>"Linehaul"</dt>
                                                    <dd>{starter_money_label(linehaul, &config.currency)}</dd>
                                                </div>
                                                <div>
                                                    <dt>"Fuel"</dt>
                                                    <dd>{starter_money_label(fuel, &config.currency)}</dd>
                                                </div>
                                                <div>
                                                    <dt>"Quote"</dt>
                                                    <dd>{starter_money_label(total, &config.currency)}</dd>
                                                </div>
                                                <div>
                                                    <dt>"Accessorials"</dt>
                                                    <dd>{starter_accessorial_policy_label(&config.accessorial_policy)}</dd>
                                                </div>
                                                <div>
                                                    <dt>"Expires"</dt>
                                                    <dd>{format!("{} days", config.quote_expiration_days.max(1))}</dd>
                                                </div>
                                            </dl>
                                        }.into_view()
                                    }
                                    Some(_) => view! {
                                        <p class="starter-settings-message">
                                            "Manual rate mode is active for this draft."
                                        </p>
                                    }.into_view(),
                                    None => view! {
                                        <p class="starter-settings-message">
                                            "Estimate mileage in Build load to preview a broker quote."
                                        </p>
                                    }.into_view(),
                                }
                            }}
                        </fieldset>
                    </div>
                    <div class="starter-settings-actions">
                        <button
                            type="button"
                            prop:disabled=move || starter_rates_state.get() == StarterRatesState::Saving
                                || !starter_rates.get().write_enabled
                            on:click=move |_| save_starter_rates(
                                starter_rates,
                                starter_rates_state,
                                draft_notice,
                            )
                        >
                            {move || if starter_rates_state.get() == StarterRatesState::Saving {
                                "Saving rates"
                            } else {
                                "Save rates"
                            }}
                        </button>
                    </div>
                }.into_view(),
            }}
        </section>
    }
    .into_view()
}

fn starter_rate_readiness_view(
    starter_rates: RwSignal<StarterRatesResponse>,
    starter_rates_state: RwSignal<StarterRatesState>,
    draft: RwSignal<StarterTmsDraft>,
    account: RwSignal<String>,
    active_module: RwSignal<UnifiedTmsModuleId>,
    active_area: RwSignal<StarterTmsWorkspaceArea>,
) -> View {
    let rate_query = create_rw_signal(String::new());
    let rate_matches = create_rw_signal(Vec::<NewLoadRateOption>::new());
    let selector_state = create_rw_signal(NewLoadRateSelectorState::Loading);
    let selected_rate_id = create_rw_signal(None::<String>);
    let selected_rate_disposition = create_rw_signal(None::<NewLoadRateDisposition>);
    let draft_handoff_state = create_rw_signal(NewLoadRateDraftHandoffState::Idle);
    let draft_handoff_notice = create_rw_signal(None::<String>);

    create_effect(move |_| {
        fetch_new_load_rate_matches(
            draft.get(),
            rate_query.get(),
            rate_matches,
            selector_state,
        );
    });

    view! {
        <section class="starter-rate-readiness" aria-label="Load rate readiness">
            <div class="starter-settings-header">
                <div>
                    <span>"Rate readiness"</span>
                    <strong>{move || unified_current_load_rate_readiness(
                        &draft.get(),
                        &starter_rates.get(),
                    )}</strong>
                </div>
                <em>{move || starter_rates_state_label(starter_rates_state.get())}</em>
            </div>
            <div class="starter-settings-boundary starter-rates-summary">
                <div>
                    <span>"Mode"</span>
                    <strong>{move || starter_pricing_mode_label(
                        &starter_rates.get().configuration.pricing_mode,
                    )}</strong>
                </div>
                <div>
                    <span>"Rate confirmation"</span>
                    <strong>{move || if starter_rates.get().configuration.rate_confirmation_required {
                        "Required"
                    } else {
                        "Optional"
                    }}</strong>
                </div>
                <div>
                    <span>"Quote terms"</span>
                    <strong>{move || starter_packet_terms(&starter_rates.get())}</strong>
                </div>
            </div>
            <p class="starter-settings-message">
                "Rate settings are saved in the Rates module and used by packet generation, carrier-facing rate confirmation, and STLoads readiness."
            </p>
            <div class="starter-new-load-rate-selector" aria-label="Approved active rate selector">
                <div class="starter-rate-selector-toolbar">
                    <label>
                        <span>"Search approved active rates"</span>
                        <input
                            type="search"
                            autocomplete="off"
                            placeholder="Customer, lane, carrier, equipment"
                            prop:value=move || rate_query.get()
                            aria-describedby="starter-new-load-rate-keyboard-hint"
                            on:input=move |event| {
                                rate_query.set(event_target_value(&event));
                                selected_rate_id.set(None);
                                selected_rate_disposition.set(None);
                            }
                            on:keydown=move |event: leptos::ev::KeyboardEvent| {
                                let key = event.key();
                                if key == "Escape" {
                                    rate_query.set(String::new());
                                    selected_rate_id.set(None);
                                    selected_rate_disposition.set(None);
                                } else if key == "Enter" {
                                    if let Some(first_rate) = rate_matches.get_untracked().first() {
                                        selected_rate_id.set(Some(first_rate.id.clone()));
                                        selected_rate_disposition.set(None);
                                        event.prevent_default();
                                    }
                                } else if key == "ArrowDown" || key == "ArrowUp" {
                                    event.prevent_default();
                                }
                            }
                        />
                    </label>
                    <div class="starter-rate-selector-tabs" role="tablist" aria-label="Rate selector states">
                        <button type="button" class="starter-rate-selector-tab" aria-selected="true">
                            "Approved Active"
                        </button>
                        <button type="button" class="starter-rate-selector-tab" disabled=true aria-disabled="true">
                            "Spot request"
                        </button>
                    </div>
                </div>
                <p id="starter-new-load-rate-keyboard-hint" class="starter-settings-message">
                    {starter_new_load_rate_keyboard_hint()}
                </p>
                <div class="starter-rate-selector-state" aria-live="polite">
                    <span>{move || starter_new_load_rate_selector_state_label(selector_state.get())}</span>
                    <button
                        type="button"
                        class="starter-submit-secondary-action"
                        on:click=move |_| fetch_new_load_rate_matches(
                            draft.get_untracked(),
                            rate_query.get_untracked(),
                            rate_matches,
                            selector_state,
                        )
                    >
                        "Refresh rates"
                    </button>
                </div>
                {move || match selector_state.get() {
                    NewLoadRateSelectorState::Loading => view! {
                        <div class="starter-settings-message" role="status">"Loading approved active rates."</div>
                    }.into_view(),
                    NewLoadRateSelectorState::Denied => view! {
                        <div class="starter-settings-message starter-settings-error" role="status">
                            "Rate lookup permission is required."
                        </div>
                    }.into_view(),
                    NewLoadRateSelectorState::Stale => view! {
                        <div class="starter-settings-message starter-settings-error" role="status">
                            "Rate results changed. Refresh before choosing a rate."
                        </div>
                    }.into_view(),
                    NewLoadRateSelectorState::Unavailable => view! {
                        <div class="starter-settings-message starter-settings-error" role="status">
                            "Approved active rates are temporarily unavailable."
                        </div>
                    }.into_view(),
                    NewLoadRateSelectorState::NoMatch => view! {
                        <div class="starter-settings-message" role="status">
                            "No approved active rates match this draft yet."
                        </div>
                    }.into_view(),
                    NewLoadRateSelectorState::Ready => {
                        let selected = selected_rate_id.get();
                        view! {
                            <div class="starter-rate-selector-list" role="listbox" aria-label="Matching approved active rates">
                                {rate_matches
                                    .get()
                                    .into_iter()
                                    .map(|rate| {
                                        let rate_id = rate.id.clone();
                                        let selected_option = selected.as_deref() == Some(rate_id.as_str());
                                        view! {
                                            <button
                                                type="button"
                                                class=if selected_option {
                                                    "starter-rate-selector-option starter-rate-selector-option-selected"
                                                } else {
                                                    "starter-rate-selector-option"
                                                }
                                                role="option"
                                                aria-selected=selected_option.to_string()
                                                on:click=move |_| {
                                                    selected_rate_id.set(Some(rate_id.clone()));
                                                    selected_rate_disposition.set(None);
                                                }
                                            >
                                                <span>{rate.customer_name.clone()}</span>
                                                <strong>{starter_new_load_rate_option_title(&rate)}</strong>
                                                <em>{starter_new_load_rate_option_detail(&rate)}</em>
                                                <small>{starter_new_load_rate_pricing_context(&rate)}</small>
                                                <small>{starter_new_load_rate_option_window(&rate)}</small>
                                                <small>{starter_new_load_rate_source_context(&rate)}</small>
                                                <small>{starter_new_load_rate_indicators(&rate)}</small>
                                                <small>{starter_new_load_rate_warning_context(&rate)}</small>
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        }.into_view()
                    }
                }}
                <div class="starter-rate-disposition-actions" aria-label="Rate disposition actions">
                    <button
                        type="button"
                        data-action-audit=starter_new_load_rate_disposition_audit_key(NewLoadRateDisposition::SelectedRate)
                        prop:disabled=move || !starter_new_load_rate_can_use_selected(
                            selector_state.get(),
                            selected_rate_id.get().as_deref(),
                        )
                        on:click=move |_| {
                            if starter_new_load_rate_can_use_selected(
                                selector_state.get_untracked(),
                                selected_rate_id.get_untracked().as_deref(),
                            ) {
                                let selected = selected_rate_id.get_untracked();
                                if let Some(rate) = starter_new_load_selected_rate(
                                    &rate_matches.get_untracked(),
                                    selected.as_deref(),
                                ) {
                                    draft.update(|draft| {
                                        starter_apply_selected_rate_snapshot(
                                            draft,
                                            &rate,
                                            &account.get_untracked(),
                                        );
                                    });
                                    selected_rate_disposition.set(Some(NewLoadRateDisposition::SelectedRate));
                                }
                            }
                        }
                    >
                        {starter_new_load_rate_disposition_label(NewLoadRateDisposition::SelectedRate)}
                    </button>
                    <button
                        type="button"
                        data-action-audit=starter_new_load_rate_disposition_audit_key(NewLoadRateDisposition::NoMatchingRate)
                        prop:disabled=move || !starter_new_load_rate_can_mark_no_match(selector_state.get())
                        on:click=move |_| {
                            if starter_new_load_rate_can_mark_no_match(selector_state.get_untracked()) {
                                selected_rate_id.set(None);
                                draft.update(|draft| draft.selected_rate_snapshot = None);
                                selected_rate_disposition.set(Some(NewLoadRateDisposition::NoMatchingRate));
                            }
                        }
                    >
                        {starter_new_load_rate_disposition_label(NewLoadRateDisposition::NoMatchingRate)}
                    </button>
                    <button
                        type="button"
                        class="starter-rate-disposition-spot"
                        data-action-audit=starter_new_load_rate_disposition_audit_key(NewLoadRateDisposition::SpotRateRequest)
                        prop:disabled=move || {
                            let rates = starter_rates.get();
                            !starter_new_load_rate_spot_entry_allowed(&rates)
                        }
                        aria-disabled=move || {
                            let rates = starter_rates.get();
                            (!starter_new_load_rate_spot_entry_allowed(&rates)).to_string()
                        }
                        on:click=move |_| {
                            let rates = starter_rates.get_untracked();
                            if starter_new_load_rate_spot_entry_allowed(&rates) {
                                selected_rate_id.set(None);
                                draft.update(|draft| draft.selected_rate_snapshot = None);
                                selected_rate_disposition.set(Some(NewLoadRateDisposition::SpotRateRequest));
                            }
                        }
                    >
                        {starter_new_load_rate_disposition_label(NewLoadRateDisposition::SpotRateRequest)}
                    </button>
                </div>
                <p class="starter-rate-disposition-status" aria-live="polite">
                    {move || {
                        let rates = starter_rates.get();
                        let selected = selected_rate_id.get();
                        starter_new_load_rate_disposition_status(
                            selected_rate_disposition.get(),
                            selected.as_deref(),
                            starter_new_load_rate_spot_entry_allowed(&rates),
                        )
                    }}
                </p>
                {move || {
                    let current_draft = draft.get();
                    starter_selected_rate_submission_blocker(&current_draft)
                        .map(|message| {
                            let rates = starter_rates.get();
                            view! {
                                <div class="starter-rate-safety-actions" role="alert">
                                    <span>"Selected rate needs review"</span>
                                    <p>{message}</p>
                                    <div>
                                        {starter_selected_rate_safe_actions(
                                            starter_new_load_rate_spot_entry_allowed(&rates),
                                        )
                                            .into_iter()
                                            .map(|action| view! { <em>{action}</em> })
                                            .collect_view()}
                                    </div>
                                </div>
                            }
                        })
                }}
                <div class="starter-rate-draft-handoff" aria-label="Create rate from load handoff">
                    <div>
                        <span>"Draft rate handoff"</span>
                        <strong>{move || starter_new_load_rate_draft_handoff_state_label(draft_handoff_state.get())}</strong>
                    </div>
                    <p>
                        "Save this load context as a draft Finance Rate for review. It will not create an active approved rate automatically."
                    </p>
                    <div class="starter-rate-draft-handoff-actions">
                        <button
                            type="button"
                            prop:disabled=move || {
                                draft_handoff_state.get() == NewLoadRateDraftHandoffState::Saving
                                    || starter_new_load_rate_draft_handoff_blocker(
                                        &draft.get(),
                                        &starter_rates.get(),
                                    ).is_some()
                            }
                            on:click=move |_| save_new_load_rate_draft_handoff(
                                draft.get_untracked(),
                                starter_rates.get_untracked(),
                                account.get_untracked(),
                                draft_handoff_state,
                                draft_handoff_notice,
                            )
                        >
                            "Save as draft rate"
                        </button>
                        <button
                            type="button"
                            disabled=true
                            aria-disabled="true"
                            title="Draft handoff is available; active approved rate creation requires the Rates approval workflow."
                        >
                            "Create rate from load"
                        </button>
                    </div>
                    <small>{move || {
                        draft_handoff_notice
                            .get()
                            .or_else(|| starter_new_load_rate_draft_handoff_blocker(
                                &draft.get(),
                                &starter_rates.get(),
                            ).map(str::to_string))
                            .unwrap_or_else(|| "Ready to save a draft rate through POST /api/finance/rates.".to_string())
                    }}</small>
                </div>
            </div>
            <div class="starter-settings-actions">
                <button
                    type="button"
                    on:click=move |_| {
                        active_module.set(UnifiedTmsModuleId::Rates);
                        active_area.set(StarterTmsWorkspaceArea::Rates);
                    }
                >
                    "Open Rates"
                </button>
            </div>
        </section>
    }
    .into_view()
}

fn starter_team_panel_view(
    starter_team: RwSignal<StarterTeamResponse>,
    starter_team_state: RwSignal<StarterTeamState>,
) -> View {
    view! {
        <section
            class="starter-settings-panel starter-team-panel"
            aria-label="Starter account access"
            aria-live="polite"
            aria-busy=move || (starter_team_state.get() == StarterTeamState::Loading).to_string()
        >
            <div class="starter-settings-header">
                <div>
                    <span>"Account access"</span>
                    <strong>{move || {
                        let team = starter_team.get();
                        if team.user.role_label.trim().is_empty() {
                            "Single user".to_string()
                        } else {
                            team.user.role_label
                        }
                    }}</strong>
                </div>
                <em>{move || starter_team_state_label(starter_team_state.get())}</em>
            </div>
            {move || match starter_team_state.get() {
                StarterTeamState::Loading => view! {
                    <p class="starter-settings-message">"Checking account access."</p>
                }.into_view(),
                StarterTeamState::Failed => view! {
                    <div class="starter-settings-message starter-settings-error" role="status">
                        <p>"Account access is temporarily unavailable."</p>
                        <button
                            type="button"
                            on:click=move |_| fetch_starter_team(starter_team, starter_team_state)
                        >
                            "Retry"
                        </button>
                    </div>
                }.into_view(),
                StarterTeamState::Ready => view! {
                    <div class="starter-settings-boundary">
                        <div>
                            <span>"User"</span>
                            <strong>{move || {
                                let team = starter_team.get();
                                if team.user.display_name.trim().is_empty() {
                                    team.user.email
                                } else {
                                    team.user.display_name
                                }
                            }}</strong>
                        </div>
                        <div>
                            <span>"Access"</span>
                            <strong>{move || {
                                let team = starter_team.get();
                                format!("{} of {} seat", team.active_user_count, team.seat_limit)
                            }}</strong>
                        </div>
                    </div>
                    <div class="starter-settings-boundary">
                        <div>
                            <span>"Status"</span>
                            <strong>{move || {
                                let status = starter_team.get().user.status;
                                if status.trim().is_empty() {
                                    "Active".to_string()
                                } else {
                                    status
                                }
                            }}</strong>
                        </div>
                        <div>
                            <span>"Plan"</span>
                            <strong>{move || if starter_team.get().invite_enabled {
                                "Expanded".to_string()
                            } else {
                                "Single user".to_string()
                            }}</strong>
                        </div>
                    </div>
                    <p class="starter-settings-message">{move || {
                        let team = starter_team.get();
                        if team.support_next_step.trim().is_empty() {
                            "Use this account for Saber Launch access.".to_string()
                        } else {
                            team.support_next_step
                        }
                    }}</p>
                }.into_view(),
            }}
        </section>
    }
    .into_view()
}

fn starter_support_text(value: &str, fallback: &str) -> String {
    let value = value.trim();
    if value.is_empty() {
        fallback.to_string()
    } else {
        value.to_string()
    }
}

fn starter_support_category_label(
    support: &StarterSupportResponse,
    selected_category: &str,
) -> String {
    support
        .categories
        .iter()
        .find(|category| category.key == selected_category)
        .or_else(|| support.categories.first())
        .map(|category| starter_support_text(&category.label, "Support"))
        .unwrap_or_else(|| "Support".to_string())
}

fn starter_support_reference_context(value: &str) -> String {
    let value = value.trim();
    if value.is_empty() {
        "No load reference entered".to_string()
    } else {
        value.to_string()
    }
}

fn starter_support_panel_view(
    starter_support: RwSignal<StarterSupportResponse>,
    starter_support_state: RwSignal<StarterSupportState>,
    selected_category: RwSignal<String>,
    load_reference: RwSignal<String>,
) -> View {
    view! {
        <section
            class="starter-settings-panel starter-support-panel"
            aria-label="Starter help and support"
            aria-live="polite"
            aria-busy=move || (starter_support_state.get() == StarterSupportState::Loading).to_string()
        >
            <div class="starter-settings-header">
                <div>
                    <span>"Help"</span>
                    <strong>{move || {
                        starter_support_text(&starter_support.get().contact.label, "Saber Launch support")
                    }}</strong>
                </div>
                <em>{move || starter_support_state_label(starter_support_state.get())}</em>
            </div>
            {move || match starter_support_state.get() {
                StarterSupportState::Loading => view! {
                    <p class="starter-settings-message">"Checking support contact."</p>
                }.into_view(),
                StarterSupportState::Failed => view! {
                    <div class="starter-settings-message starter-settings-error" role="status">
                        <p>"Support contact is temporarily unavailable."</p>
                        <button
                            type="button"
                            on:click=move |_| fetch_starter_support(starter_support, starter_support_state)
                        >
                            "Retry"
                        </button>
                    </div>
                }.into_view(),
                StarterSupportState::Ready => view! {
                    <div class="starter-settings-grid">
                        <fieldset class="starter-settings-group">
                            <legend>"Contact"</legend>
                            <label>
                                <span>"Email"</span>
                                <input
                                    type="email"
                                    readonly=true
                                    prop:value=move || {
                                        starter_support_text(&starter_support.get().contact.email, STARTER_SUPPORT_PRODUCTION_EMAIL)
                                    }
                                />
                            </label>
                            <label>
                                <span>"Category"</span>
                                <select
                                    prop:value=move || selected_category.get()
                                    on:change=move |event| {
                                        selected_category.set(event_target_value(&event));
                                    }
                                >
                                    {move || starter_support
                                        .get()
                                        .categories
                                        .into_iter()
                                        .map(|category| {
                                            view! {
                                                <option value=category.key>{category.label}</option>
                                            }
                                        })
                                        .collect_view()}
                                </select>
                            </label>
                            <label>
                                <span>{move || {
                                    starter_support_text(
                                        &starter_support.get().load_reference.label,
                                        "Load reference",
                                    )
                                }}</span>
                                <input
                                    type="text"
                                    prop:placeholder=move || {
                                        starter_support_text(
                                            &starter_support.get().load_reference.hint,
                                            "Load number, customer reference, or draft reference",
                                        )
                                    }
                                    prop:value=move || load_reference.get()
                                    on:input=move |event| {
                                        load_reference.set(event_target_value(&event));
                                    }
                                />
                            </label>
                        </fieldset>
                        <fieldset class="starter-settings-group">
                            <legend>"Next step"</legend>
                            <p class="starter-settings-message">{move || {
                                starter_support_text(
                                    &starter_support.get().next_step,
                                    "Email support with the category and load reference.",
                                )
                            }}</p>
                            <p class="starter-settings-message">"Nothing is stored in this shell."</p>
                            <a
                                class="starter-submit-action starter-support-contact-action"
                                data-action-audit="support-contact"
                                href=STARTER_SUPPORT_PRODUCTION_MAILTO
                                aria-label="Contact support by email"
                                on:click=move |_| {
                                    emit_starter_workflow_event("support_opened", "support", None);
                                }
                            >
                                "Contact support"
                            </a>
                        </fieldset>
                    </div>
                    <div class="starter-settings-boundary">
                        <div>
                            <span>"Prepared category"</span>
                            <strong>{move || {
                                let support = starter_support.get();
                                starter_support_category_label(
                                    &support,
                                    &selected_category.get(),
                                )
                            }}</strong>
                        </div>
                        <div>
                            <span>"Prepared reference"</span>
                            <strong>{move || starter_support_reference_context(&load_reference.get())}</strong>
                        </div>
                    </div>
                }.into_view(),
            }}
        </section>
    }
    .into_view()
}

fn starter_plan_usage_panel_view(
    starter_plan_usage: RwSignal<StarterPlanUsageResponse>,
    starter_plan_usage_state: RwSignal<StarterPlanUsageState>,
) -> View {
    let checkout_state = create_rw_signal(StarterBillingCheckoutState::Idle);

    view! {
        <section
            class="starter-settings-panel starter-plan-usage-panel"
            aria-label="Starter plan usage"
            aria-live="polite"
            aria-busy=move || (starter_plan_usage_state.get() == StarterPlanUsageState::Loading).to_string()
        >
            <div class="starter-settings-header">
                <div>
                    <span>"Plan usage"</span>
                    <strong>{move || starter_plan_usage_heading(&starter_plan_usage.get())}</strong>
                </div>
                <em>{move || starter_plan_usage_state_label(starter_plan_usage_state.get())}</em>
            </div>
            {move || match starter_plan_usage_state.get() {
                StarterPlanUsageState::Loading => view! {
                    <p class="starter-settings-message">"Checking plan usage."</p>
                }.into_view(),
                StarterPlanUsageState::Failed => view! {
                    <div class="starter-settings-message starter-settings-error" role="status">
                        <p>"Plan usage is temporarily unavailable."</p>
                        <button
                            type="button"
                            on:click=move |_| fetch_starter_plan_usage(
                                starter_plan_usage,
                                starter_plan_usage_state,
                            )
                        >
                            "Retry"
                        </button>
                    </div>
                }.into_view(),
                StarterPlanUsageState::Ready => view! {
                    <div class="starter-settings-boundary">
                        <div>
                            <span>"Access"</span>
                            <strong>{move || starter_plan_entitlement_label(&starter_plan_usage.get())}</strong>
                        </div>
                        <div>
                            <span>"Trial"</span>
                            <strong>{move || starter_plan_trial_label(&starter_plan_usage.get())}</strong>
                        </div>
                        <div>
                            <span>"Billing"</span>
                            <strong>{move || if starter_plan_usage.get().billing_available {
                                "Available"
                            } else {
                                "Contact support"
                            }}</strong>
                        </div>
                    </div>
                    <div
                        class="starter-plan-upgrade-card"
                        data-state=move || if starter_plan_upgrade_required(&starter_plan_usage.get()) {
                            "required"
                        } else {
                            "ready"
                        }
                    >
                        <div>
                            <span>"Saber Launch subscription"</span>
                            <strong>{move || starter_plan_usage_heading(&starter_plan_usage.get())}</strong>
                            <p>{move || starter_plan_upgrade_message(&starter_plan_usage.get())}</p>
                            {move || if checkout_state.get() == StarterBillingCheckoutState::Failed {
                                view! {
                                    <em>"Checkout could not be opened. Try again or contact Saber TMS support."</em>
                                }.into_view()
                            } else {
                                view! { <em>{move || format!("Status: {}", starter_plan_entitlement_label(&starter_plan_usage.get()))}</em> }.into_view()
                            }}
                        </div>
                        <button
                            type="button"
                            disabled=move || starter_plan_upgrade_disabled(
                                &starter_plan_usage.get(),
                                checkout_state.get(),
                            )
                            on:click=move |_| start_starter_tms_checkout(
                                starter_plan_usage,
                                checkout_state,
                            )
                        >
                            {move || starter_plan_upgrade_action_label(
                                &starter_plan_usage.get(),
                                checkout_state.get(),
                            )}
                        </button>
                    </div>
                    <fieldset class="starter-settings-group starter-plan-tier-list">
                        <legend>"Subscription tiers"</legend>
                        {move || {
                            let usage = starter_plan_usage.get();
                            if usage.tiers.is_empty() {
                                view! {
                                    <p class="starter-settings-message">"Saber Launch is the active introductory tier."</p>
                                }.into_view()
                            } else {
                                usage
                                    .tiers
                                    .into_iter()
                                    .map(|tier| {
                                        let label = if tier.label.trim().is_empty() {
                                            "Saber tier".to_string()
                                        } else {
                                            tier.label.clone()
                                        };
                                        let summary = if tier.summary.trim().is_empty() {
                                            "Tier details are managed by Saber TMS.".to_string()
                                        } else {
                                            tier.summary.clone()
                                        };
                                        view! {
                                            <div
                                                class="starter-plan-tier-row"
                                                data-tier=tier.code.clone()
                                                data-state=tier.state.clone()
                                                data-active=tier.active.to_string()
                                            >
                                                <div>
                                                    <span>{label}</span>
                                                    <strong>{starter_plan_tier_state_label(&tier)}</strong>
                                                </div>
                                                <p>{summary}</p>
                                            </div>
                                        }
                                    })
                                    .collect_view()
                                    .into_view()
                            }
                        }}
                    </fieldset>
                    <div class="starter-settings-grid">
                        <fieldset class="starter-settings-group starter-plan-limit-list">
                            <legend>"Limits"</legend>
                            {move || {
                                let usage = starter_plan_usage.get();
                                if usage.limits.is_empty() {
                                    view! {
                                        <p class="starter-settings-message">"No plan limits are available yet."</p>
                                    }.into_view()
                                } else {
                                    usage
                                        .limits
                                        .into_iter()
                                        .map(|limit| {
                                            let label = if limit.label.trim().is_empty() {
                                                "Plan limit".to_string()
                                            } else {
                                                limit.label.clone()
                                            };
                                            let state = starter_plan_limit_state_label(&limit);
                                            let value = starter_plan_limit_value(&limit);
                                            let reset = starter_plan_reset_label(&limit.reset);
                                            view! {
                                                <div
                                                    class="starter-plan-limit-row"
                                                    data-limit=limit.key
                                                    data-state=limit.state
                                                >
                                                    <div>
                                                        <span>{label}</span>
                                                        <strong>{value}</strong>
                                                    </div>
                                                    <em>{format!("{state} - {reset}")}</em>
                                                </div>
                                            }
                                        })
                                        .collect_view()
                                        .into_view()
                                }
                            }}
                        </fieldset>
                        <fieldset class="starter-settings-group starter-plan-policy-list">
                            <legend>"Policies"</legend>
                            {move || {
                                let usage = starter_plan_usage.get();
                                if usage.policies.is_empty() {
                                    view! {
                                        <p class="starter-settings-message">"No policy details are available yet."</p>
                                    }.into_view()
                                } else {
                                    usage
                                        .policies
                                        .into_iter()
                                        .map(|policy| {
                                            let label = if policy.label.trim().is_empty() {
                                                "Plan policy".to_string()
                                            } else {
                                                policy.label.clone()
                                            };
                                            let value = starter_plan_policy_value(&policy);
                                            let state = if policy.state.trim().is_empty() {
                                                "Managed".to_string()
                                            } else {
                                                starter_title_case(&policy.state)
                                            };
                                            view! {
                                                <div
                                                    class="starter-plan-limit-row"
                                                    data-policy=policy.key
                                                    data-state=policy.state
                                                >
                                                    <div>
                                                        <span>{label}</span>
                                                        <strong>{value}</strong>
                                                    </div>
                                                    <em>{state}</em>
                                                </div>
                                            }
                                        })
                                        .collect_view()
                                        .into_view()
                                }
                            }}
                        </fieldset>
                    </div>
                    <p class="starter-settings-message">"Usage is confirmed for this company."</p>
                }.into_view(),
            }}
        </section>
    }
    .into_view()
}

fn starter_document_retention_panel_view(
    starter_document_retention: RwSignal<StarterDocumentRetentionResponse>,
    starter_document_retention_state: RwSignal<StarterDocumentRetentionState>,
) -> View {
    view! {
        <section
            class="starter-settings-panel starter-document-retention-panel"
            aria-label="Starter document retention"
            aria-live="polite"
            aria-busy=move || (starter_document_retention_state.get() == StarterDocumentRetentionState::Loading).to_string()
        >
            <div class="starter-settings-header">
                <div>
                    <span>"Retention policy"</span>
                    <strong>{move || {
                        let retention = starter_document_retention.get();
                        if retention.mode == "documents_lite" {
                            "Documents ready".to_string()
                        } else {
                            "Policy ready".to_string()
                        }
                    }}</strong>
                </div>
                <em>{move || starter_document_retention_state_label(starter_document_retention_state.get())}</em>
            </div>
            {move || match starter_document_retention_state.get() {
                StarterDocumentRetentionState::Loading => view! {
                    <p class="starter-settings-message">"Checking document retention policy."</p>
                }.into_view(),
                StarterDocumentRetentionState::Failed => view! {
                    <div class="starter-settings-message starter-settings-error" role="status">
                        <p>"Document retention policy is temporarily unavailable."</p>
                        <button
                            type="button"
                            on:click=move |_| fetch_starter_document_retention(
                                starter_document_retention,
                                starter_document_retention_state,
                            )
                        >
                            "Retry"
                        </button>
                    </div>
                }.into_view(),
                StarterDocumentRetentionState::Ready => view! {
                    <div class="starter-settings-boundary">
                        <div>
                            <span>"Retention"</span>
                            <strong>{move || starter_document_retention_window(&starter_document_retention.get())}</strong>
                        </div>
                        <div>
                            <span>"Storage"</span>
                            <strong>{STARTER_DOCUMENT_NO_STORED_FILES_COPY}</strong>
                        </div>
                    </div>
                    <div class="starter-settings-grid">
                        <fieldset class="starter-settings-group">
                            <legend>"Document handling"</legend>
                            <p class="starter-settings-message">
                                "Documents stores only safe document details for uploaded files."
                            </p>
                            <p class="starter-settings-message">
                                "Scan, retention, and packet states stay customer-safe and do not show internal details."
                            </p>
                        </fieldset>
                        <fieldset class="starter-settings-group starter-plan-policy-list">
                            <legend>"Policy states"</legend>
                            <div class="starter-plan-limit-row" data-policy="document_uploads">
                                <div>
                                    <span>"Uploads"</span>
                                    <strong>{move || if starter_document_retention.get().uploads.uploads_enabled {
                                        "Enabled".to_string()
                                    } else {
                                        "Not included".to_string()
                                    }}</strong>
                                </div>
                                <em>{move || starter_document_policy_state(
                                    &starter_document_retention.get().uploads.upload_state,
                                )}</em>
                            </div>
                            <div class="starter-plan-limit-row" data-policy="cleanup">
                                <div>
                                    <span>"Cleanup"</span>
                                    <strong>{STARTER_DOCUMENT_NO_STORED_FILES_COPY}</strong>
                                </div>
                                <em>{move || starter_document_policy_state(
                                    &starter_document_retention.get().cleanup.cleanup_state,
                                )}</em>
                            </div>
                            <div class="starter-plan-limit-row" data-policy="legal_hold">
                                <div>
                                    <span>"Legal hold"</span>
                                    <strong>{move || starter_document_policy_state(
                                        &starter_document_retention.get().cleanup.legal_hold_state,
                                    )}</strong>
                                </div>
                                <em>"No stored file records"</em>
                            </div>
                            <div class="starter-plan-limit-row" data-policy="malware_scan">
                                <div>
                                    <span>"Malware scan"</span>
                                    <strong>{move || starter_document_policy_state(
                                        &starter_document_retention.get().uploads.malware_scan_state,
                                    )}</strong>
                                </div>
                                <em>"Customer-safe scan state"</em>
                            </div>
                        </fieldset>
                    </div>
                }.into_view(),
            }}
        </section>
    }
    .into_view()
}

fn starter_current_document_load(
    created_load: &Option<StarterCreatedLoad>,
    load_summary: &StarterLoadSummaryResponse,
) -> Option<(String, String)> {
    created_load
        .as_ref()
        .and_then(|load| {
            let id = load.id.trim();
            if id.is_empty() {
                None
            } else {
                Some((
                    id.to_string(),
                    trimmed_or_none(Some(&load.load_number))
                        .unwrap_or_else(|| "Starter load".to_string()),
                ))
            }
        })
        .or_else(|| {
            load_summary.loads.first().and_then(|load| {
                let id = load.id.trim();
                if id.is_empty() {
                    None
                } else {
                    Some((
                        id.to_string(),
                        trimmed_or_none(Some(&load.load_number))
                            .unwrap_or_else(|| "Starter load".to_string()),
                    ))
                }
            })
        })
}

fn starter_documents_upload_intents() -> Vec<StarterDocumentIntent> {
    vec![
        StarterDocumentIntent {
            intent: "upload_pod".to_string(),
            label: "Upload POD".to_string(),
        },
        StarterDocumentIntent {
            intent: "upload_rate_confirmation".to_string(),
            label: "Upload rate confirmation".to_string(),
        },
        StarterDocumentIntent {
            intent: "upload_lumper_receipt".to_string(),
            label: "Upload lumper receipt".to_string(),
        },
        StarterDocumentIntent {
            intent: "upload_scale_ticket".to_string(),
            label: "Upload scale ticket".to_string(),
        },
        StarterDocumentIntent {
            intent: "attach_to_starter_load".to_string(),
            label: "Attach to Starter-created load".to_string(),
        },
    ]
}

fn starter_documents_state_label(state: StarterDocumentsState) -> &'static str {
    match state {
        StarterDocumentsState::Loading => "Checking",
        StarterDocumentsState::Empty => "Ready",
        StarterDocumentsState::Ready => "Ready",
        StarterDocumentsState::Failed => "Try again",
    }
}

fn starter_document_upload_button_label(state: StarterDocumentUploadState) -> &'static str {
    match state {
        StarterDocumentUploadState::Uploading => "Uploading document",
        StarterDocumentUploadState::Succeeded => "Upload document",
        StarterDocumentUploadState::Failed => "Retry upload",
        StarterDocumentUploadState::Idle => "Upload document",
    }
}

fn starter_documents_packet_disabled(
    documents: &StarterDocumentsResponse,
    draft: &StarterTmsDraft,
) -> bool {
    documents.documents.is_empty()
        && starter_freight_packet_documents(&draft.required_docs).is_empty()
}

fn starter_documents_lite_panel_view(
    created_load: RwSignal<Option<StarterCreatedLoad>>,
    load_summary: RwSignal<StarterLoadSummaryResponse>,
    draft: RwSignal<StarterTmsDraft>,
    company: RwSignal<String>,
    starter_settings: RwSignal<StarterSettingsResponse>,
    starter_rates: RwSignal<StarterRatesResponse>,
    starter_rates_state: RwSignal<StarterRatesState>,
    starter_documents: RwSignal<StarterDocumentsResponse>,
    starter_documents_state: RwSignal<StarterDocumentsState>,
    starter_document_upload_state: RwSignal<StarterDocumentUploadState>,
    starter_document_upload_intent: RwSignal<String>,
    starter_document_notice: RwSignal<Option<String>>,
    starter_document_retention: RwSignal<StarterDocumentRetentionResponse>,
    starter_document_retention_state: RwSignal<StarterDocumentRetentionState>,
    active_area: RwSignal<StarterTmsWorkspaceArea>,
    active_section: RwSignal<StarterTmsSection>,
) -> View {
    view! {
        <section
            class="starter-settings-panel starter-documents-lite-panel"
            aria-label="Saber Launch documents"
            aria-live="polite"
            aria-busy=move || (starter_documents_state.get() == StarterDocumentsState::Loading).to_string()
        >
            <div class="starter-settings-header">
                <div>
                    <span>"Documents"</span>
                    <strong>{move || {
                        let count = starter_documents.get().documents.len();
                        match count {
                            0 => "Upload later support".to_string(),
                            1 => "1 document attached".to_string(),
                            count => format!("{count} documents attached"),
                        }
                    }}</strong>
                </div>
                <em>{move || starter_documents_state_label(starter_documents_state.get())}</em>
            </div>
            <div class="starter-settings-boundary">
                <div>
                    <span>"Starter load"</span>
                    <strong>{move || {
                        starter_current_document_load(&created_load.get(), &load_summary.get())
                            .map(|(_, label)| label)
                            .unwrap_or_else(|| "Create a Starter load first".to_string())
                    }}</strong>
                </div>
                <div>
                    <span>"Scan state"</span>
                    <strong>"Customer-safe status only"</strong>
                </div>
            </div>
            {move || starter_document_notice.get().map(|notice| view! {
                <p class="starter-settings-message" role="status">{notice}</p>
            })}
            <div class="starter-settings-grid">
                <fieldset class="starter-settings-group">
                    <legend>"Upload document"</legend>
                    <p class="starter-settings-message">
                        "Attach POD, rate confirmation, lumper receipt, scale ticket, or a general Starter load document after the load is created."
                    </p>
                    <label class="starter-settings-field" for="starter-documents-upload-intent">
                        <span>"Document intent"</span>
                        <select
                            id="starter-documents-upload-intent"
                            prop:value=move || starter_document_upload_intent.get()
                            on:change=move |event| {
                                starter_document_upload_intent.set(event_target_value(&event));
                            }
                        >
                            {starter_documents_upload_intents()
                                .into_iter()
                                .map(|intent| view! {
                                    <option value=intent.intent>{intent.label}</option>
                                })
                                .collect_view()}
                        </select>
                    </label>
                    <label class="starter-settings-field" for="starter-documents-upload-file">
                        <span>"File"</span>
                        <input
                            id="starter-documents-upload-file"
                            type="file"
                            accept=".pdf,.png,.jpg,.jpeg,.txt,application/pdf,image/png,image/jpeg,text/plain"
                            disabled=move || {
                                starter_current_document_load(&created_load.get(), &load_summary.get()).is_none()
                                    || starter_document_upload_state.get() == StarterDocumentUploadState::Uploading
                            }
                            on:change=move |event| {
                                let file_value = event_target_value(&event);
                                if file_value.trim().is_empty() {
                                    starter_document_notice.set(Some("Choose a document to upload.".to_string()));
                                    return;
                                }
                                let Some((load_id, _)) = starter_current_document_load(
                                    &created_load.get_untracked(),
                                    &load_summary.get_untracked(),
                                ) else {
                                    active_area.set(StarterTmsWorkspaceArea::Build);
                                    active_section.set(StarterTmsSection::BuildLoad);
                                    starter_document_notice.set(Some("Create a Starter load before attaching documents.".to_string()));
                                    return;
                                };
                                let intent = starter_document_upload_intent.get_untracked();
                                let Some(payload) = starter_document_upload_payload_from_file_name(&load_id, &intent, &file_value) else {
                                    starter_document_upload_state.set(StarterDocumentUploadState::Failed);
                                    starter_document_notice.set(Some("Choose a supported PDF, image, or text document.".to_string()));
                                    return;
                                };
                                upload_starter_document(
                                    payload,
                                    starter_documents,
                                    starter_documents_state,
                                    starter_document_upload_state,
                                    starter_document_notice,
                                );
                            }
                        />
                    </label>
                    <button
                        type="button"
                        disabled=move || starter_current_document_load(&created_load.get(), &load_summary.get()).is_none()
                            || starter_document_upload_state.get() == StarterDocumentUploadState::Uploading
                        on:click=move |_| {
                            if starter_current_document_load(&created_load.get_untracked(), &load_summary.get_untracked()).is_none() {
                                active_area.set(StarterTmsWorkspaceArea::Build);
                                active_section.set(StarterTmsSection::BuildLoad);
                                starter_document_notice.set(Some("Create a Starter load before attaching documents.".to_string()));
                            } else {
                                starter_document_notice.set(Some("Choose a file above to upload.".to_string()));
                            }
                        }
                    >
                        {move || starter_document_upload_button_label(starter_document_upload_state.get())}
                    </button>
                </fieldset>
                <fieldset class="starter-settings-group">
                    <legend>"Packet"</legend>
                    <p class="starter-settings-message">
                        "Download/export packet uses checked requirements and attached Starter documents."
                    </p>
                    {move || {
                        let blockers = unified_tms_packet_blockers(
                            &draft.get(),
                            &starter_rates.get(),
                            starter_rates_state.get(),
                            &starter_documents.get(),
                        );
                        if blockers.is_empty() {
                            view! {
                                <p class="starter-settings-message" role="status">
                                    "Packet preview and PDF export are ready."
                                </p>
                            }.into_view()
                        } else {
                            view! {
                                <div class="starter-packet-blocker-list" role="status">
                                    {blockers
                                        .into_iter()
                                        .map(|blocker| view! {
                                            <div data-blocker=blocker.code data-fix-route=blocker.fix_route>
                                                <span>{blocker.label}</span>
                                                <small>{format!(
                                                    "Fix in {}",
                                                    unified_tms_module_for_id(blocker.fix_module).label,
                                                )}</small>
                                            </div>
                                        })
                                        .collect_view()}
                                </div>
                            }.into_view()
                        }
                    }}
                    <button
                        type="button"
                        disabled=move || unified_tms_packet_export_disabled(
                            &draft.get(),
                            &starter_rates.get(),
                            starter_rates_state.get(),
                            &starter_documents.get(),
                        )
                        on:click=move |_| {
                            let blockers = unified_tms_packet_blockers(
                                &draft.get_untracked(),
                                &starter_rates.get_untracked(),
                                starter_rates_state.get_untracked(),
                                &starter_documents.get_untracked(),
                            );
                            if let Some(blocker) = blockers.first() {
                                active_area.set(blocker.fix_area);
                                active_section.set(blocker.fix_section);
                                starter_document_notice.set(Some(blocker.label.to_string()));
                            } else {
                                print_starter_freight_packet();
                            }
                        }
                    >
                        "Download packet"
                    </button>
                </fieldset>
            </div>
            {move || match starter_documents_state.get() {
                StarterDocumentsState::Loading => view! {
                    <p class="starter-settings-message">"Checking attached documents."</p>
                }.into_view(),
                StarterDocumentsState::Failed => view! {
                    <div class="starter-settings-message starter-settings-error" role="status">
                        <p>"Documents are temporarily unavailable."</p>
                        <button
                            type="button"
                            on:click=move |_| {
                                let load_id = starter_current_document_load(
                                    &created_load.get_untracked(),
                                    &load_summary.get_untracked(),
                                ).map(|(id, _)| id);
                                fetch_starter_documents(
                                    starter_documents,
                                    starter_documents_state,
                                    load_id,
                                );
                            }
                        >
                            "Retry"
                        </button>
                    </div>
                }.into_view(),
                StarterDocumentsState::Empty => view! {
                    <div class="starter-settings-message" role="status">
                        <p>"No documents have been attached to this Starter load yet."</p>
                    </div>
                }.into_view(),
                StarterDocumentsState::Ready => view! {
                    <div class="starter-document-list" role="list" aria-label="Attached Starter documents">
                        {starter_documents
                            .get()
                            .documents
                            .into_iter()
                            .map(|document| view! {
                                <article class="starter-document-row" role="listitem">
                                    <div>
                                        <span>{document.label}</span>
                                        <strong>{document.file_name}</strong>
                                        <small>{document.load_number}</small>
                                    </div>
                                    <div>
                                        <span>{document.scan_label}</span>
                                        <strong>{starter_document_policy_state(&document.packet_state)}</strong>
                                        <small>{starter_document_policy_state(&document.retention_state)}</small>
                                    </div>
                                </article>
                            })
                            .collect_view()}
                    </div>
                }.into_view(),
            }}
            {starter_freight_packet_view(
                draft,
                company,
                starter_settings,
                starter_rates,
                starter_rates_state,
                starter_documents,
            )}
        </section>
        {starter_document_retention_panel_view(
            starter_document_retention,
            starter_document_retention_state,
        )}
    }
    .into_view()
}

fn starter_how_to_panel_view(
    how_to_focus: RwSignal<String>,
    active_area: RwSignal<StarterTmsWorkspaceArea>,
    active_section: RwSignal<StarterTmsSection>,
) -> View {
    view! {
        <section
            id="starter-how-to-guide"
            class="starter-settings-panel starter-how-to-panel"
            aria-label="How to use Saber Launch"
        >
            <div class="starter-settings-header">
                <div>
                    <span>"How to use"</span>
                    <strong>"How to use Saber Launch"</strong>
                </div>
                <em>"Guide"</em>
            </div>
            <p class="starter-settings-message">
                "Use this guide to move from account readiness to a finished freight packet without leaving Saber Launch."
            </p>
            <div class="starter-how-to-step-grid" role="list" aria-label="Saber Launch guide steps">
                {starter_how_to_steps()
                    .into_iter()
                    .map(|step| {
                        let step_key = step.key;
                        let state = step.state;
                        view! {
                            <article
                                id=format!("starter-how-to-step-{step_key}")
                                class="starter-how-to-step-card"
                                role="listitem"
                                data-how-to-step=step_key
                                data-state=state
                                data-active=move || (how_to_focus.get() == step_key).to_string()
                            >
                                <div class="starter-how-to-step-heading">
                                    <span>{step.title}</span>
                                    <em class=starter_how_to_state_class(state)>{state}</em>
                                </div>
                                <p>{step.summary}</p>
                                <small>{step.detail}</small>
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        let (area, section) = starter_how_to_step_target(step_key);
                                        how_to_focus.set(step_key.to_string());
                                        emit_starter_how_to_viewed(step_key);
                                        active_section.set(section);
                                        active_area.set(area);
                                    }
                                >
                                    {step.action_label}
                                </button>
                            </article>
                        }
                    })
                    .collect_view()}
            </div>
            <div class="starter-how-to-guide-grid">
                <section class="starter-how-to-list-panel" aria-label="Information needed before starting">
                    <h2>"Before you start"</h2>
                    <ul>
                        {starter_how_to_starting_requirements()
                            .iter()
                            .map(|item| view! { <li>{*item}</li> })
                            .collect_view()}
                    </ul>
                </section>
                <section class="starter-how-to-list-panel" aria-label="Example load lifecycle">
                    <h2>"Example lifecycle"</h2>
                    <ol>
                        {starter_how_to_lifecycle_example()
                            .iter()
                            .map(|item| view! { <li>{*item}</li> })
                            .collect_view()}
                    </ol>
                </section>
            </div>
            <section class="starter-how-to-list-panel" aria-label="Blocked state support">
                <h2>"When something is blocked"</h2>
                <div class="starter-how-to-blocker-grid">
                    {starter_how_to_blocked_states()
                        .iter()
                        .map(|(label, next_step)| view! {
                            <div class="starter-how-to-blocker-row">
                                <span>{*label}</span>
                                <p>{*next_step}</p>
                            </div>
                        })
                        .collect_view()}
                </div>
                <p class="starter-settings-message">
                    "For help, email development@sabertechlogistics.com with the load reference and the blocked state shown in Saber Launch."
                </p>
            </section>
        </section>
    }
    .into_view()
}

fn starter_section_view(
    section: StarterTmsSection,
    company: RwSignal<String>,
    account: RwSignal<String>,
    draft: RwSignal<StarterTmsDraft>,
    pickup_suggestions: RwSignal<Vec<StarterPlaceSuggestion>>,
    dropoff_suggestions: RwSignal<Vec<StarterPlaceSuggestion>>,
    draft_storage_key: RwSignal<Option<String>>,
    draft_notice: RwSignal<Option<StarterDraftNotice>>,
    create_state: RwSignal<StarterLoadCreateState>,
    created_load: RwSignal<Option<StarterCreatedLoad>>,
    home_summary: RwSignal<StarterHomeSummaryResponse>,
    home_summary_state: RwSignal<StarterHomeSummaryState>,
    load_summary: RwSignal<StarterLoadSummaryResponse>,
    load_summary_state: RwSignal<StarterLoadSummaryState>,
    load_statuses: RwSignal<StarterLoadStatusesResponse>,
    load_statuses_state: RwSignal<StarterLoadStatusesState>,
    starter_settings: RwSignal<StarterSettingsResponse>,
    starter_settings_state: RwSignal<StarterSettingsState>,
    starter_rates: RwSignal<StarterRatesResponse>,
    starter_rates_state: RwSignal<StarterRatesState>,
    starter_documents: RwSignal<StarterDocumentsResponse>,
    starter_plan_usage: RwSignal<StarterPlanUsageResponse>,
    starter_plan_usage_state: RwSignal<StarterPlanUsageState>,
    active_module: RwSignal<UnifiedTmsModuleId>,
    active_area: RwSignal<StarterTmsWorkspaceArea>,
    active_section: RwSignal<StarterTmsSection>,
) -> View {
    let fields = starter_fields_for_section(section);
    let cards = starter_section_cards(section);

    view! {
        <div class="starter-build-load-panel">
            <div class="starter-build-load-header">
                <span>{SABER_LAUNCH_TIER_LABEL}</span>
                <h1 id=STARTER_TMS_PANEL_HEADING_ID>{starter_section_heading(section)}</h1>
                <p>{starter_section_summary(section)}</p>
            </div>
            {starter_build_step_tabs_view(active_section, draft)}
            <form
                class="starter-build-load-form enterprise-form-section phase7-form-field-check phase7-density-check"
                aria-labelledby=STARTER_TMS_PANEL_HEADING_ID
                aria-describedby=format!(
                    "{STARTER_TMS_FORM_STATUS_ID} {STARTER_TMS_VALIDATION_SUMMARY_ID}",
                )
                on:submit=move |event: leptos::ev::SubmitEvent| {
                    event.prevent_default();
                    save_starter_tms_draft(draft_storage_key, draft, draft_notice);
                }
            >
                {move || draft_notice
                    .get()
                    .map(|notice| {
                        let class_name = starter_draft_notice_class(notice.kind);
                        let role = if notice.kind == StarterDraftNoticeKind::Error {
                            "alert"
                        } else {
                            "status"
                        };
                        view! {
                            <div
                                id=STARTER_TMS_FORM_STATUS_ID
                                class=class_name
                                role=role
                                aria-live={if notice.kind == StarterDraftNoticeKind::Error {
                                    "assertive"
                                } else {
                                    "polite"
                                }}
                            >
                                {notice.message}
                            </div>
                        }
                    })}
                {starter_broker_readiness_prompt_view(
                    starter_settings,
                    starter_settings_state,
                    active_area,
                )}
                <div class="starter-build-load-section-status" aria-live="polite">
                    <span>"Section readiness"</span>
                    <strong>{move || starter_section_badge_label(
                        &starter_validation_issues(&draft.get()),
                        active_section.get(),
                    )
                        .unwrap_or_else(|| "Ready".to_string())}</strong>
                    <p>{move || starter_submit_readiness_message(
                        &draft.get(),
                        &starter_settings.get(),
                        starter_settings_state.get(),
                    )}</p>
                </div>
                {starter_validation_summary_view(draft, active_section)}
                <div class="starter-section-card-grid">
                    {cards
                        .into_iter()
                        .map(|card| {
                            view! {
                                <div
                                    class="starter-section-card"
                                    data-section=card.section.id()
                                    data-route=card.customer_route
                                >
                                    <span>{card.label}</span>
                                    <p>{card.detail}</p>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
                {if section == StarterTmsSection::Review {
                    starter_review_card_view(draft)
                } else if section == StarterTmsSection::Docs {
                    starter_document_readiness_view(
                        draft,
                        company,
                        starter_settings,
                        starter_rates,
                        starter_rates_state,
                        starter_documents,
                    )
                } else if section == StarterTmsSection::Rate {
                    starter_rate_readiness_view(
                        starter_rates,
                        starter_rates_state,
                        draft,
                        account,
                        active_module,
                        active_area,
                    )
                } else {
                    view! {
                        <div class="starter-build-load-grid">
                            {fields
                                .into_iter()
                                .map(|field| starter_field_view(
                                    field,
                                    draft,
                                    pickup_suggestions,
                                    dropoff_suggestions,
                                ))
                                .collect_view()}
                        </div>
                        {if section == StarterTmsSection::Route {
                            starter_mileage_card_view(
                                draft,
                                draft_notice,
                                starter_plan_usage,
                                starter_plan_usage_state,
                            )
                        } else {
                            view! {}.into_view()
                        }}
                    }
                    .into_view()
                }}
                {starter_created_load_card_view(created_load)}
                <div class="starter-new-load-actions starter-new-load-submit-bar enterprise-submit-bar phase7-form-field-check phase7-feedback-check">
                    <div class="starter-submit-readiness" aria-live="polite">
                        <span>"Submit readiness"</span>
                        <strong>{move || starter_submit_readiness_message(
                            &draft.get(),
                            &starter_settings.get(),
                            starter_settings_state.get(),
                        )}</strong>
                        <p>{move || starter_submit_disabled_reason(
                            &draft.get(),
                            create_state.get(),
                            &starter_settings.get(),
                            starter_settings_state.get(),
                        )}</p>
                    </div>
                    <div class="starter-submit-actions">
                        <button
                            type="button"
                            class="starter-submit-action"
                            aria-describedby=format!(
                                "{STARTER_TMS_VALIDATION_SUMMARY_ID} {STARTER_TMS_FORM_STATUS_ID}",
                            )
                            prop:disabled=move || {
                                starter_load_create_action_disabled(
                                    &draft.get(),
                                    create_state.get(),
                                    &starter_settings.get(),
                                    starter_settings_state.get(),
                                )
                            }
                            on:click=move |_| {
                                let current_draft = draft.get_untracked();
                                let current_settings = starter_settings.get_untracked();
                                let current_settings_state = starter_settings_state.get_untracked();
                                if starter_load_create_action_disabled(
                                    &current_draft,
                                    create_state.get_untracked(),
                                    &current_settings,
                                    current_settings_state,
                                ) {
                                    if !starter_broker_readiness_ready(
                                        &current_settings,
                                        current_settings_state,
                                    ) {
                                        active_area.set(StarterTmsWorkspaceArea::Settings);
                                        draft_notice
                                            .set(Some(starter_broker_validation_blocked_notice()));
                                    } else if !starter_draft_can_submit(&current_draft) {
                                        let issues = starter_validation_issues(&current_draft);
                                        if let Some(issue) = starter_first_blocker(&issues) {
                                            starter_focus_issue(issue, active_section);
                                        }
                                        emit_starter_validation_blocked(&current_draft);
                                        draft_notice.set(Some(starter_blocked_submit_notice()));
                                    }
                                } else {
                                    draft_notice.set(Some(starter_submit_ready_notice()));
                                    create_starter_tms_load(
                                        draft_storage_key,
                                        draft,
                                        draft_notice,
                                        create_state,
                                        created_load,
                                        home_summary,
                                        home_summary_state,
                                        load_summary,
                                        load_summary_state,
                                        load_statuses,
                                        load_statuses_state,
                                    );
                                }
                            }
                        >
                            {move || starter_submit_label(
                                &draft.get(),
                                create_state.get(),
                                &starter_settings.get(),
                                starter_settings_state.get(),
                            )}
                        </button>
                        <button
                            type="submit"
                            class="starter-submit-secondary-action"
                            prop:disabled=move || create_state.get() == StarterLoadCreateState::Created
                        >
                            "Save draft"
                        </button>
                        <button
                            type="button"
                            class="starter-secondary-action starter-submit-secondary-action"
                            on:click=move |_| {
                                start_unified_new_load_draft(
                                    draft_storage_key,
                                    draft,
                                    pickup_suggestions,
                                    dropoff_suggestions,
                                    draft_notice,
                                    create_state,
                                    created_load,
                                    active_module,
                                    active_area,
                                    active_section,
                                );
                            }
                        >
                            "New Load"
                        </button>
                        <button
                            type="button"
                            class="starter-submit-secondary-action"
                            on:click=move |_| {
                                clear_starter_tms_draft(
                                    draft_storage_key,
                                    draft,
                                    pickup_suggestions,
                                    dropoff_suggestions,
                                    draft_notice,
                                    create_state,
                                    created_load,
                                );
                            }
                        >
                            {move || starter_clear_label(create_state.get())}
                        </button>
                    </div>
                </div>
            </form>
        </div>
    }
    .into_view()
}

fn starter_shell_area_view(
    area: StarterTmsWorkspaceArea,
    company: RwSignal<String>,
    account: RwSignal<String>,
    active_module: RwSignal<UnifiedTmsModuleId>,
    active_area: RwSignal<StarterTmsWorkspaceArea>,
    active_section: RwSignal<StarterTmsSection>,
    draft: RwSignal<StarterTmsDraft>,
    pickup_suggestions: RwSignal<Vec<StarterPlaceSuggestion>>,
    dropoff_suggestions: RwSignal<Vec<StarterPlaceSuggestion>>,
    draft_storage_key: RwSignal<Option<String>>,
    draft_notice: RwSignal<Option<StarterDraftNotice>>,
    create_state: RwSignal<StarterLoadCreateState>,
    created_load: RwSignal<Option<StarterCreatedLoad>>,
    home_summary: RwSignal<StarterHomeSummaryResponse>,
    home_summary_state: RwSignal<StarterHomeSummaryState>,
    load_summary: RwSignal<StarterLoadSummaryResponse>,
    load_summary_state: RwSignal<StarterLoadSummaryState>,
    load_statuses: RwSignal<StarterLoadStatusesResponse>,
    load_statuses_state: RwSignal<StarterLoadStatusesState>,
    starter_tracking: RwSignal<StarterTrackingResponse>,
    starter_tracking_state: RwSignal<StarterTrackingState>,
    starter_settings: RwSignal<StarterSettingsResponse>,
    starter_settings_state: RwSignal<StarterSettingsState>,
    starter_rates: RwSignal<StarterRatesResponse>,
    starter_rates_state: RwSignal<StarterRatesState>,
    starter_team: RwSignal<StarterTeamResponse>,
    starter_team_state: RwSignal<StarterTeamState>,
    starter_support: RwSignal<StarterSupportResponse>,
    starter_support_state: RwSignal<StarterSupportState>,
    starter_support_category: RwSignal<String>,
    starter_support_load_reference: RwSignal<String>,
    starter_plan_usage: RwSignal<StarterPlanUsageResponse>,
    starter_plan_usage_state: RwSignal<StarterPlanUsageState>,
    starter_documents: RwSignal<StarterDocumentsResponse>,
    starter_documents_state: RwSignal<StarterDocumentsState>,
    starter_document_upload_state: RwSignal<StarterDocumentUploadState>,
    starter_document_upload_intent: RwSignal<String>,
    starter_document_notice: RwSignal<Option<String>>,
    starter_followups: RwSignal<StarterFollowUpsResponse>,
    starter_followups_state: RwSignal<StarterFollowUpsState>,
    starter_followup_action_state: RwSignal<StarterFollowUpActionState>,
    starter_followup_action_notice: RwSignal<Option<String>>,
    starter_document_retention: RwSignal<StarterDocumentRetentionResponse>,
    starter_document_retention_state: RwSignal<StarterDocumentRetentionState>,
    starter_stloads: RwSignal<StarterStloadsResponse>,
    starter_stloads_state: RwSignal<StarterStloadsState>,
    starter_stloads_action_state: RwSignal<StarterStloadsActionState>,
    starter_stloads_action_notice: RwSignal<Option<String>>,
    starter_how_to_focus: RwSignal<String>,
) -> View {
    match area {
        StarterTmsWorkspaceArea::Build => view! {
            <div class="starter-shell-area-panel" data-area="build">
                {starter_how_to_context_view("build_load", active_area, starter_how_to_focus)}
                {starter_section_view(
                    active_section.get(),
                    company,
                    account,
                    draft,
                    pickup_suggestions,
                    dropoff_suggestions,
                    draft_storage_key,
                    draft_notice,
                    create_state,
                    created_load,
                    home_summary,
                    home_summary_state,
                    load_summary,
                    load_summary_state,
                    load_statuses,
                    load_statuses_state,
                    starter_settings,
                    starter_settings_state,
                    starter_rates,
                    starter_rates_state,
                    starter_documents,
                    starter_plan_usage,
                    starter_plan_usage_state,
                    active_module,
                    active_area,
                    active_section,
                )}
            </div>
        }
        .into_view(),
        StarterTmsWorkspaceArea::Home => view! {
            <div class="starter-shell-area-panel" data-area="home">
                {starter_home_summary_panel_view(
                    home_summary,
                    home_summary_state,
                    active_area,
                    active_section,
                )}
            </div>
        }
        .into_view(),
        StarterTmsWorkspaceArea::Loads => view! {
            <div class="starter-shell-area-panel" data-area="loads">
                {starter_how_to_context_view("loads", active_area, starter_how_to_focus)}
                {starter_created_load_card_view(created_load)}
                {unified_current_loads_panel_view(
                    load_summary,
                    load_summary_state,
                    load_statuses,
                    starter_rates,
                    starter_documents,
                    draft,
                    draft_storage_key,
                    pickup_suggestions,
                    dropoff_suggestions,
                    draft_notice,
                    create_state,
                    created_load,
                    active_module,
                    active_area,
                    active_section,
                )}
                {move || if starter_loads_area_has_created_loads(
                    &created_load.get(),
                    &load_summary.get(),
                    &load_statuses.get(),
                ) {
                    view! {
                        {starter_load_workspace_view(
                            created_load,
                            load_summary,
                            load_statuses,
                            starter_stloads,
                            starter_tracking,
                            starter_documents,
                            starter_followups,
                            starter_rates,
                            draft,
                            active_area,
                            active_section,
                        )}
                        {starter_load_summary_view(
                            load_summary,
                            load_summary_state,
                            active_area,
                            active_section,
                        )}
                        {starter_load_status_lifecycle_view(
                            load_statuses,
                            load_statuses_state,
                            active_area,
                            active_section,
                        )}
                    }.into_view()
                } else {
                    view! { <></> }.into_view()
                }}
            </div>
        }
        .into_view(),
        StarterTmsWorkspaceArea::Tracking => view! {
            <div class="starter-shell-area-panel" data-area="tracking">
                {starter_tracking_lite_panel_view(
                    starter_tracking,
                    starter_tracking_state,
                    active_area,
                    active_section,
                    starter_how_to_focus,
                )}
            </div>
        }
        .into_view(),
        StarterTmsWorkspaceArea::Push => view! {
            <div class="starter-shell-area-panel" data-area="push">
                {starter_how_to_context_view("push", active_area, starter_how_to_focus)}
                {starter_push_panel_view(
                    starter_stloads,
                    starter_stloads_state,
                    starter_stloads_action_state,
                    starter_stloads_action_notice,
                    active_area,
                    active_section,
                )}
            </div>
        }
        .into_view(),
        StarterTmsWorkspaceArea::FollowUps => view! {
            <div class="starter-shell-area-panel" data-area="follow-ups">
                {starter_how_to_context_view("follow_ups", active_area, starter_how_to_focus)}
                {starter_followups_lite_panel_view(
                    starter_followups,
                    starter_followups_state,
                    starter_followup_action_state,
                    starter_followup_action_notice,
                    active_area,
                    active_section,
                )}
            </div>
        }
        .into_view(),
        StarterTmsWorkspaceArea::Rates => view! {
            <div class="starter-shell-area-panel" data-area="rates">
                {starter_how_to_context_view("rates", active_area, starter_how_to_focus)}
                {starter_rates_panel_view(
                    starter_rates,
                    starter_rates_state,
                    draft,
                    draft_notice,
                )}
            </div>
        }
        .into_view(),
        StarterTmsWorkspaceArea::Settings => view! {
            <div class="starter-shell-area-panel" data-area="settings">
                {starter_how_to_context_view("settings", active_area, starter_how_to_focus)}
                {starter_settings_panel_view(
                    starter_settings,
                    starter_settings_state,
                    draft_notice,
                )}
            </div>
        }
        .into_view(),
        StarterTmsWorkspaceArea::Team => view! {
            <div class="starter-shell-area-panel" data-area="team">
                {starter_team_panel_view(starter_team, starter_team_state)}
            </div>
        }
        .into_view(),
        StarterTmsWorkspaceArea::Support => view! {
            <div class="starter-shell-area-panel" data-area="support">
                {starter_how_to_context_view("support", active_area, starter_how_to_focus)}
                {starter_support_panel_view(
                    starter_support,
                    starter_support_state,
                    starter_support_category,
                    starter_support_load_reference,
                )}
            </div>
        }
        .into_view(),
        StarterTmsWorkspaceArea::Plan => view! {
            <div class="starter-shell-area-panel" data-area="plan">
                {starter_how_to_context_view("plan", active_area, starter_how_to_focus)}
                {starter_plan_usage_panel_view(
                    starter_plan_usage,
                    starter_plan_usage_state,
                )}
            </div>
        }
        .into_view(),
        StarterTmsWorkspaceArea::Retention => view! {
            <div class="starter-shell-area-panel" data-area="documents">
                {starter_how_to_context_view("documents", active_area, starter_how_to_focus)}
                {starter_documents_lite_panel_view(
                    created_load,
                    load_summary,
                    draft,
                    company,
                    starter_settings,
                    starter_rates,
                    starter_rates_state,
                    starter_documents,
                    starter_documents_state,
                    starter_document_upload_state,
                    starter_document_upload_intent,
                    starter_document_notice,
                    starter_document_retention,
                    starter_document_retention_state,
                    active_area,
                    active_section,
                )}
            </div>
        }
        .into_view(),
        StarterTmsWorkspaceArea::HowTo => view! {
            <div class="starter-shell-area-panel" data-area="how-to">
                {starter_how_to_panel_view(starter_how_to_focus, active_area, active_section)}
            </div>
        }
        .into_view(),
    }
}

fn unified_tms_readiness_panel_view(module: UnifiedTmsShellModule) -> View {
    view! {
        <section
            class="unified-tms-module-panel"
            data-module=module.id.key()
            aria-label=format!("{} module readiness", module.label)
        >
            <header class="unified-tms-module-hero">
                <span>{module.group}</span>
                <h1>{module.label}</h1>
                <p>{module.summary}</p>
            </header>
            <div class="unified-tms-module-grid">
                <article>
                    <span>"Workspace state"</span>
                    <strong>"Open for review"</strong>
                    <p>{module.readiness}</p>
                </article>
                <article>
                    <span>"Data boundary"</span>
                    <strong>"Customer safe"</strong>
                    <p>"Uses authenticated Saber sessions and company-scoped data. Internal diagnostics stay out of the customer shell."</p>
                </article>
                <article>
                    <span>"Plan state"</span>
                    <strong>{SABER_LAUNCH_TIER_LABEL}</strong>
                    <p>"Visible during open review with no upgrade prompt in this shell."</p>
                </article>
            </div>
            <section class="unified-tms-action-list" aria-label=format!("{} workflow coverage", module.label)>
                <h2>"Workflow coverage"</h2>
                <div>
                    {module
                        .child_actions
                        .iter()
                        .copied()
                        .map(|action| view! {
                            <article
                                class="unified-tms-action-state"
                                aria-label=format!("{}: {} workflow state", module.label, action)
                            >
                                <span>{action}</span>
                                <small>"Shown only when the module route, setup, and permissions allow it."</small>
                            </article>
                        })
                        .collect_view()}
                </div>
            </section>
        </section>
    }
    .into_view()
}

fn unified_tms_shell_module_view(
    module_id: UnifiedTmsModuleId,
    company: RwSignal<String>,
    account: RwSignal<String>,
    active_module: RwSignal<UnifiedTmsModuleId>,
    active_area: RwSignal<StarterTmsWorkspaceArea>,
    active_section: RwSignal<StarterTmsSection>,
    draft: RwSignal<StarterTmsDraft>,
    pickup_suggestions: RwSignal<Vec<StarterPlaceSuggestion>>,
    dropoff_suggestions: RwSignal<Vec<StarterPlaceSuggestion>>,
    draft_storage_key: RwSignal<Option<String>>,
    draft_notice: RwSignal<Option<StarterDraftNotice>>,
    create_state: RwSignal<StarterLoadCreateState>,
    created_load: RwSignal<Option<StarterCreatedLoad>>,
    home_summary: RwSignal<StarterHomeSummaryResponse>,
    home_summary_state: RwSignal<StarterHomeSummaryState>,
    load_summary: RwSignal<StarterLoadSummaryResponse>,
    load_summary_state: RwSignal<StarterLoadSummaryState>,
    load_statuses: RwSignal<StarterLoadStatusesResponse>,
    load_statuses_state: RwSignal<StarterLoadStatusesState>,
    starter_tracking: RwSignal<StarterTrackingResponse>,
    starter_tracking_state: RwSignal<StarterTrackingState>,
    starter_settings: RwSignal<StarterSettingsResponse>,
    starter_settings_state: RwSignal<StarterSettingsState>,
    starter_rates: RwSignal<StarterRatesResponse>,
    starter_rates_state: RwSignal<StarterRatesState>,
    starter_team: RwSignal<StarterTeamResponse>,
    starter_team_state: RwSignal<StarterTeamState>,
    starter_support: RwSignal<StarterSupportResponse>,
    starter_support_state: RwSignal<StarterSupportState>,
    starter_support_category: RwSignal<String>,
    starter_support_load_reference: RwSignal<String>,
    starter_plan_usage: RwSignal<StarterPlanUsageResponse>,
    starter_plan_usage_state: RwSignal<StarterPlanUsageState>,
    starter_documents: RwSignal<StarterDocumentsResponse>,
    starter_documents_state: RwSignal<StarterDocumentsState>,
    starter_document_upload_state: RwSignal<StarterDocumentUploadState>,
    starter_document_upload_intent: RwSignal<String>,
    starter_document_notice: RwSignal<Option<String>>,
    starter_followups: RwSignal<StarterFollowUpsResponse>,
    starter_followups_state: RwSignal<StarterFollowUpsState>,
    starter_followup_action_state: RwSignal<StarterFollowUpActionState>,
    starter_followup_action_notice: RwSignal<Option<String>>,
    starter_document_retention: RwSignal<StarterDocumentRetentionResponse>,
    starter_document_retention_state: RwSignal<StarterDocumentRetentionState>,
    starter_stloads: RwSignal<StarterStloadsResponse>,
    starter_stloads_state: RwSignal<StarterStloadsState>,
    starter_stloads_action_state: RwSignal<StarterStloadsActionState>,
    starter_stloads_action_notice: RwSignal<Option<String>>,
    starter_how_to_focus: RwSignal<String>,
    unified_tms_shippers: UnifiedTmsNetworkSignals,
    unified_tms_carriers: UnifiedTmsNetworkSignals,
    unified_tms_assets: UnifiedTmsNetworkSignals,
) -> View {
    let module = unified_tms_module_for_id(module_id);
    match module_id {
        UnifiedTmsModuleId::Shippers => {
            return unified_tms_network_panel_view(
                UnifiedTmsNetworkKind::Shippers,
                unified_tms_shippers.records,
                unified_tms_shippers.state,
                unified_tms_shippers.draft,
                unified_tms_shippers.selected_id,
                unified_tms_shippers.notice,
                draft,
                active_module,
                active_area,
                active_section,
            );
        }
        UnifiedTmsModuleId::Carriers => {
            return unified_tms_network_panel_view(
                UnifiedTmsNetworkKind::Carriers,
                unified_tms_carriers.records,
                unified_tms_carriers.state,
                unified_tms_carriers.draft,
                unified_tms_carriers.selected_id,
                unified_tms_carriers.notice,
                draft,
                active_module,
                active_area,
                active_section,
            );
        }
        UnifiedTmsModuleId::Assets => {
            return unified_tms_network_panel_view(
                UnifiedTmsNetworkKind::Assets,
                unified_tms_assets.records,
                unified_tms_assets.state,
                unified_tms_assets.draft,
                unified_tms_assets.selected_id,
                unified_tms_assets.notice,
                draft,
                active_module,
                active_area,
                active_section,
            );
        }
        _ => {}
    }
    if let Some(area) = module.area {
        return starter_shell_area_view(
            area,
            company,
            account,
            active_module,
            active_area,
            active_section,
            draft,
            pickup_suggestions,
            dropoff_suggestions,
            draft_storage_key,
            draft_notice,
            create_state,
            created_load,
            home_summary,
            home_summary_state,
            load_summary,
            load_summary_state,
            load_statuses,
            load_statuses_state,
            starter_tracking,
            starter_tracking_state,
            starter_settings,
            starter_settings_state,
            starter_rates,
            starter_rates_state,
            starter_team,
            starter_team_state,
            starter_support,
            starter_support_state,
            starter_support_category,
            starter_support_load_reference,
            starter_plan_usage,
            starter_plan_usage_state,
            starter_documents,
            starter_documents_state,
            starter_document_upload_state,
            starter_document_upload_intent,
            starter_document_notice,
            starter_followups,
            starter_followups_state,
            starter_followup_action_state,
            starter_followup_action_notice,
            starter_document_retention,
            starter_document_retention_state,
            starter_stloads,
            starter_stloads_state,
            starter_stloads_action_state,
            starter_stloads_action_notice,
            starter_how_to_focus,
        );
    }

    unified_tms_readiness_panel_view(module)
}

#[component]
pub fn TmsShellPage() -> impl IntoView {
    let navigate = use_navigate();
    let query_map = use_query_map();
    let initial_query = query_map.get_untracked().to_query_string();
    let company = create_rw_signal("Workspace".to_string());
    let account = create_rw_signal("Signed in".to_string());
    let loading = create_rw_signal(true);
    let active_area = create_rw_signal(
        starter_tms_shell_area_from_query(&initial_query).unwrap_or(StarterTmsWorkspaceArea::Home),
    );
    let active_module = create_rw_signal(UnifiedTmsModuleId::Dashboard);
    let active_section = create_rw_signal(
        starter_tms_shell_section_from_query(&initial_query).unwrap_or(StarterTmsSection::BuildLoad),
    );
    let starter_draft = create_rw_signal(StarterTmsDraft::default());
    let starter_draft_storage_key = create_rw_signal(None::<String>);
    let starter_draft_notice = create_rw_signal(None::<StarterDraftNotice>);
    let starter_load_create_state = create_rw_signal(StarterLoadCreateState::Idle);
    let starter_created_load = create_rw_signal(None::<StarterCreatedLoad>);
    let starter_home_summary = create_rw_signal(StarterHomeSummaryResponse::default());
    let starter_home_summary_state = create_rw_signal(StarterHomeSummaryState::Loading);
    let starter_load_summary = create_rw_signal(StarterLoadSummaryResponse::default());
    let starter_load_summary_state = create_rw_signal(StarterLoadSummaryState::Loading);
    let starter_load_statuses = create_rw_signal(StarterLoadStatusesResponse::default());
    let starter_load_statuses_state = create_rw_signal(StarterLoadStatusesState::Loading);
    let starter_tracking = create_rw_signal(StarterTrackingResponse::default());
    let starter_tracking_state = create_rw_signal(StarterTrackingState::Loading);
    let starter_settings = create_rw_signal(StarterSettingsResponse::default());
    let starter_settings_state = create_rw_signal(StarterSettingsState::Loading);
    let starter_rates = create_rw_signal(StarterRatesResponse::default());
    let starter_rates_state = create_rw_signal(StarterRatesState::Loading);
    let starter_team = create_rw_signal(StarterTeamResponse::default());
    let starter_team_state = create_rw_signal(StarterTeamState::Loading);
    let starter_support = create_rw_signal(StarterSupportResponse::default());
    let starter_support_state = create_rw_signal(StarterSupportState::Loading);
    let starter_support_category = create_rw_signal("load_question".to_string());
    let starter_support_load_reference = create_rw_signal(String::new());
    let starter_plan_usage = create_rw_signal(StarterPlanUsageResponse::default());
    let starter_plan_usage_state = create_rw_signal(StarterPlanUsageState::Loading);
    let starter_documents = create_rw_signal(StarterDocumentsResponse::default());
    let starter_documents_state = create_rw_signal(StarterDocumentsState::Loading);
    let starter_document_upload_state = create_rw_signal(StarterDocumentUploadState::Idle);
    let starter_document_upload_intent = create_rw_signal("upload_pod".to_string());
    let starter_document_notice = create_rw_signal(None::<String>);
    let starter_followups = create_rw_signal(StarterFollowUpsResponse::default());
    let starter_followups_state = create_rw_signal(StarterFollowUpsState::Loading);
    let starter_followup_action_state = create_rw_signal(StarterFollowUpActionState::Idle);
    let starter_followup_action_notice = create_rw_signal(None::<String>);
    let starter_document_retention = create_rw_signal(StarterDocumentRetentionResponse::default());
    let starter_document_retention_state = create_rw_signal(StarterDocumentRetentionState::Loading);
    let starter_stloads = create_rw_signal(StarterStloadsResponse::default());
    let starter_stloads_state = create_rw_signal(StarterStloadsState::Loading);
    let starter_stloads_action_state = create_rw_signal(StarterStloadsActionState::Idle);
    let starter_stloads_action_notice = create_rw_signal(None::<String>);
    let starter_how_to_focus = create_rw_signal("build_load".to_string());
    let unified_tms_shippers = UnifiedTmsNetworkSignals {
        records: create_rw_signal(Vec::<UnifiedTmsNetworkRecord>::new()),
        state: create_rw_signal(UnifiedTmsNetworkState::Loading),
        draft: create_rw_signal(UnifiedTmsNetworkDraft::default()),
        selected_id: create_rw_signal(None::<String>),
        notice: create_rw_signal(None::<String>),
    };
    let unified_tms_carriers = UnifiedTmsNetworkSignals {
        records: create_rw_signal(Vec::<UnifiedTmsNetworkRecord>::new()),
        state: create_rw_signal(UnifiedTmsNetworkState::Loading),
        draft: create_rw_signal(UnifiedTmsNetworkDraft::default()),
        selected_id: create_rw_signal(None::<String>),
        notice: create_rw_signal(None::<String>),
    };
    let unified_tms_assets = UnifiedTmsNetworkSignals {
        records: create_rw_signal(Vec::<UnifiedTmsNetworkRecord>::new()),
        state: create_rw_signal(UnifiedTmsNetworkState::Loading),
        draft: create_rw_signal(UnifiedTmsNetworkDraft::default()),
        selected_id: create_rw_signal(None::<String>),
        notice: create_rw_signal(None::<String>),
    };
    let pickup_suggestions = create_rw_signal(Vec::<StarterPlaceSuggestion>::new());
    let dropoff_suggestions = create_rw_signal(Vec::<StarterPlaceSuggestion>::new());

    create_effect(move |_| {
        let query = query_map.get().to_query_string();
        if let Some(area) = starter_tms_shell_area_from_query(&query) {
            active_area.set(area);
        }
        if let Some(section) = starter_tms_shell_section_from_query(&query) {
            active_section.set(section);
        }
    });

    let session_navigate = navigate.clone();

    create_effect(move |_| {
        let navigate = session_navigate.clone();
        spawn_local(async move {
            let Ok(response) = Request::get(TMS_SHELL_SESSION_ROUTE).send().await else {
                starter_home_summary_state.set(StarterHomeSummaryState::Failed);
                starter_load_summary_state.set(StarterLoadSummaryState::Failed);
                starter_load_statuses_state.set(StarterLoadStatusesState::Failed);
                starter_tracking_state.set(StarterTrackingState::Failed);
                starter_settings_state.set(StarterSettingsState::Failed);
                starter_rates_state.set(StarterRatesState::Failed);
                starter_team_state.set(StarterTeamState::Failed);
                starter_support_state.set(StarterSupportState::Failed);
                starter_plan_usage_state.set(StarterPlanUsageState::Failed);
                starter_documents_state.set(StarterDocumentsState::Failed);
                starter_followups_state.set(StarterFollowUpsState::Failed);
                starter_document_retention_state.set(StarterDocumentRetentionState::Failed);
                starter_stloads_state.set(StarterStloadsState::Failed);
                unified_tms_shippers
                    .state
                    .set(UnifiedTmsNetworkState::Failed);
                unified_tms_carriers
                    .state
                    .set(UnifiedTmsNetworkState::Failed);
                unified_tms_assets.state.set(UnifiedTmsNetworkState::Failed);
                loading.set(false);
                return;
            };
            if !response.ok() {
                starter_home_summary_state.set(StarterHomeSummaryState::Failed);
                starter_load_summary_state.set(StarterLoadSummaryState::Failed);
                starter_load_statuses_state.set(StarterLoadStatusesState::Failed);
                starter_tracking_state.set(StarterTrackingState::Failed);
                starter_settings_state.set(StarterSettingsState::Failed);
                starter_rates_state.set(StarterRatesState::Failed);
                starter_team_state.set(StarterTeamState::Failed);
                starter_support_state.set(StarterSupportState::Failed);
                starter_plan_usage_state.set(StarterPlanUsageState::Failed);
                starter_documents_state.set(StarterDocumentsState::Failed);
                starter_followups_state.set(StarterFollowUpsState::Failed);
                starter_document_retention_state.set(StarterDocumentRetentionState::Failed);
                starter_stloads_state.set(StarterStloadsState::Failed);
                unified_tms_shippers
                    .state
                    .set(UnifiedTmsNetworkState::Failed);
                unified_tms_carriers
                    .state
                    .set(UnifiedTmsNetworkState::Failed);
                unified_tms_assets.state.set(UnifiedTmsNetworkState::Failed);
                loading.set(false);
                return;
            }
            let Ok(session) = response.json::<TmsShellSessionResponse>().await else {
                starter_home_summary_state.set(StarterHomeSummaryState::Failed);
                starter_load_summary_state.set(StarterLoadSummaryState::Failed);
                starter_load_statuses_state.set(StarterLoadStatusesState::Failed);
                starter_tracking_state.set(StarterTrackingState::Failed);
                starter_settings_state.set(StarterSettingsState::Failed);
                starter_rates_state.set(StarterRatesState::Failed);
                starter_team_state.set(StarterTeamState::Failed);
                starter_support_state.set(StarterSupportState::Failed);
                starter_plan_usage_state.set(StarterPlanUsageState::Failed);
                starter_documents_state.set(StarterDocumentsState::Failed);
                starter_followups_state.set(StarterFollowUpsState::Failed);
                starter_document_retention_state.set(StarterDocumentRetentionState::Failed);
                starter_stloads_state.set(StarterStloadsState::Failed);
                unified_tms_shippers
                    .state
                    .set(UnifiedTmsNetworkState::Failed);
                unified_tms_carriers
                    .state
                    .set(UnifiedTmsNetworkState::Failed);
                unified_tms_assets.state.set(UnifiedTmsNetworkState::Failed);
                loading.set(false);
                return;
            };
            if !session.authenticated {
                navigate("/login", Default::default());
                return;
            }

            let user = session.user.as_ref();
            company.set(company_identity(user));
            account.set(account_identity(user));
            let storage_key = starter_tms_draft_storage_key(user);
            starter_draft_storage_key.set(Some(storage_key.clone()));
            match read_starter_tms_draft(&storage_key) {
                Ok(Some(saved_draft)) => {
                    starter_draft.set(saved_draft);
                    starter_draft_notice.set(Some(starter_draft_notice_message(
                        StarterDraftNoticeKind::Info,
                        "Recovered saved draft on this device.",
                    )));
                }
                Ok(None) => {}
                Err(message) => {
                    starter_draft_notice.set(Some(starter_draft_notice_message(
                        StarterDraftNoticeKind::Error,
                        message,
                    )));
                }
            }
            fetch_starter_home_summary(starter_home_summary, starter_home_summary_state);
            fetch_starter_load_summary(starter_load_summary, starter_load_summary_state);
            fetch_starter_load_statuses(starter_load_statuses, starter_load_statuses_state);
            fetch_starter_tracking(starter_tracking, starter_tracking_state);
            fetch_starter_settings(starter_settings, starter_settings_state);
            fetch_starter_rates(starter_rates, starter_rates_state);
            fetch_starter_team(starter_team, starter_team_state);
            fetch_starter_support(starter_support, starter_support_state);
            fetch_starter_plan_usage(starter_plan_usage, starter_plan_usage_state);
            fetch_starter_documents(starter_documents, starter_documents_state, None);
            fetch_starter_followups(starter_followups, starter_followups_state);
            fetch_starter_document_retention(
                starter_document_retention,
                starter_document_retention_state,
            );
            fetch_starter_stloads(starter_stloads, starter_stloads_state);
            loading.set(false);
        });
    });

    create_effect(move |_| {
        starter_fetch_unified_tms_network_for_module(
            active_module.get(),
            unified_tms_shippers,
            unified_tms_carriers,
            unified_tms_assets,
        );
    });

    create_effect(move |_| {
        if active_area.get() == StarterTmsWorkspaceArea::Push {
            fetch_starter_stloads(starter_stloads, starter_stloads_state);
        }
    });

    create_effect(move |_| {
        if active_area.get() == StarterTmsWorkspaceArea::Tracking {
            fetch_starter_tracking(starter_tracking, starter_tracking_state);
        }
    });

    create_effect(move |_| {
        if active_area.get() == StarterTmsWorkspaceArea::FollowUps {
            fetch_starter_followups(starter_followups, starter_followups_state);
        }
    });

    create_effect(move |_| {
        if active_area.get() == StarterTmsWorkspaceArea::Retention {
            let load_id = starter_current_document_load(
                &starter_created_load.get(),
                &starter_load_summary.get(),
            )
            .map(|(id, _)| id);
            fetch_starter_documents(starter_documents, starter_documents_state, load_id);
        }
    });

    create_effect(move |_| {
        if active_area.get() == StarterTmsWorkspaceArea::HowTo {
            emit_starter_how_to_viewed(&starter_how_to_focus.get());
        }
    });

    let sign_out_navigate = navigate.clone();
    let sign_out = move |_| {
        let navigate = sign_out_navigate.clone();
        spawn_local(async move {
            let _ = Request::post(TMS_SHELL_LOGOUT_ROUTE).send().await;
            navigate("/login", Default::default());
        });
    };

    view! {
        <main class="tms-shell-page" aria-label=SABER_LAUNCH_PRODUCT_NAME>
            <header class="tms-shell-topbar">
                <div class="tms-shell-company">
                    <span>"Workspace"</span>
                    <strong>{move || company.get()}</strong>
                </div>
                <div class="tms-shell-brand-wash" aria-label="Saber TMS">
                    <strong>
                        <span>"SABER"</span>
                        <span>"TMS"</span>
                    </strong>
                    <em class="tms-shell-product-tier">{SABER_LAUNCH_PRODUCT_NAME}</em>
                </div>
                <div class="tms-shell-account">
                    <span>{move || if loading.get() { "Opening".to_string() } else { account.get() }}</span>
                    <button type="button" on:click=sign_out>"Sign out"</button>
                </div>
            </header>
            <section class="tms-shell-workspace unified-tms-workspace">
                <aside
                    class="unified-tms-rail"
                    role="navigation"
                    aria-label="Saber TMS product modules"
                >
                    <div class="unified-tms-rail-heading">
                        <span>"Product"</span>
                        <strong>"Saber TMS"</strong>
                        <em>{SABER_LAUNCH_TIER_LABEL}</em>
                    </div>
                    {unified_tms_shell_modules()
                        .into_iter()
                        .map(|module| {
                            let module_id = module.id;
                            let module_destination =
                                unified_tms_module_browser_destination(module_id);
                            let module_navigate = navigate.clone();
                            view! {
                                <button
                                    type="button"
                                    class=move || unified_tms_module_button_class(
                                        active_module.get() == module_id,
                                    )
                                    aria-label=format!("Open {} module", module.label)
                                    aria-pressed=move || (active_module.get() == module_id).to_string()
                                    aria-current=move || if active_module.get() == module_id {
                                        "page"
                                    } else {
                                        "false"
                                    }
                                    data-module=module.id.key()
                                    on:click=move |_| {
                                        if let Some(destination) = module_destination {
                                            module_navigate(destination, Default::default());
                                            return;
                                        }
                                        active_module.set(module_id);
                                        if let Some(area) = module.area {
                                            active_area.set(area);
                                        }
                                        if module_id == UnifiedTmsModuleId::NewLoad {
                                            active_section.set(StarterTmsSection::BuildLoad);
                                        }
                                    }
                                >
                                    <small>{module.group}</small>
                                    <strong>{module.label}</strong>
                                    <span>{module.summary}</span>
                                </button>
                            }
                        })
                        .collect_view()}
                </aside>
                <section
                    class="starter-tms-panel unified-tms-stage"
                    aria-labelledby=STARTER_TMS_PANEL_HEADING_ID
                    aria-live="polite"
                >
                    {move || unified_tms_shell_module_view(
                        active_module.get(),
                        company,
                        account,
                        active_module,
                        active_area,
                        active_section,
                        starter_draft,
                        pickup_suggestions,
                        dropoff_suggestions,
                        starter_draft_storage_key,
                        starter_draft_notice,
                        starter_load_create_state,
                        starter_created_load,
                        starter_home_summary,
                        starter_home_summary_state,
                        starter_load_summary,
                        starter_load_summary_state,
                        starter_load_statuses,
                        starter_load_statuses_state,
                        starter_tracking,
                        starter_tracking_state,
                        starter_settings,
                        starter_settings_state,
                        starter_rates,
                        starter_rates_state,
                        starter_team,
                        starter_team_state,
                        starter_support,
                        starter_support_state,
                        starter_support_category,
                        starter_support_load_reference,
                        starter_plan_usage,
                        starter_plan_usage_state,
                        starter_documents,
                        starter_documents_state,
                        starter_document_upload_state,
                        starter_document_upload_intent,
                        starter_document_notice,
                        starter_followups,
                        starter_followups_state,
                        starter_followup_action_state,
                        starter_followup_action_notice,
                        starter_document_retention,
                        starter_document_retention_state,
                        starter_stloads,
                        starter_stloads_state,
                        starter_stloads_action_state,
                        starter_stloads_action_notice,
                        starter_how_to_focus,
                        unified_tms_shippers,
                        unified_tms_carriers,
                        unified_tms_assets,
                    )}
                </section>
            </section>
        </main>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_uses_session_company_and_account_with_safe_fallbacks() {
        let user = TmsShellUser {
            id: Some("user-1".to_string()),
            email: Some("operator@saber.example".to_string()),
            display_name: Some(" Operator One ".to_string()),
            company_name: Some(" Saber Logistics ".to_string()),
        };

        assert_eq!(company_identity(Some(&user)), "Saber Logistics");
        assert_eq!(account_identity(Some(&user)), "Operator One");
        assert_eq!(company_identity(None), "Workspace");
        assert_eq!(account_identity(None), "Signed in");

        let email_only = TmsShellUser {
            id: None,
            email: Some("operator@saber.example".to_string()),
            display_name: Some(" ".to_string()),
            company_name: Some(" ".to_string()),
        };
        assert_eq!(company_identity(Some(&email_only)), "Workspace");
        assert_eq!(
            account_identity(Some(&email_only)),
            "operator@saber.example"
        );
    }

    #[test]
    fn customer_shell_contract_uses_existing_session_and_logout_routes() {
        let source = include_str!("tms_shell.rs");

        assert!(source.contains(TMS_SHELL_SESSION_ROUTE));
        assert!(source.contains(TMS_SHELL_LOGOUT_ROUTE));
        assert!(source.contains(TMS_SHELL_READY_MESSAGE));
    }

    #[test]
    fn unified_tms_shell_covers_registered_enterprise_route_inventory() {
        let routes = unified_tms_route_inventory();
        let app_source = include_str!("../app.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let expected = vec![
            "/operations/dashboard",
            "/operations",
            "/search",
            "/search-quality",
            "/loads",
            "/loads/new",
            "/loads/:load_id",
            "/tasks",
            "/tasks/:task_id",
            "/load-boards",
            "/load-boards/:post_id",
            "/tracking",
            "/ltl-orders",
            "/ltl-orders/:order_id",
            "/ltl-orders/new",
            "/edi",
            "/customers",
            "/customers/:customer_id",
            "/shippers",
            "/assets",
            "/assets/:asset_id/maintenance",
            "/assets/:asset_id/shop-appointments",
            "/assets/:asset_id/assignments",
            "/carriers",
            "/carriers/:carrier_id/performance",
            "/carriers/:carrier_id",
            "/locations",
            "/locations/:location_id",
            "/rates",
            "/documents",
            "/documents/:document_id",
            "/document-templates",
            "/reporting",
            "/accounting",
            "/accounting/invoices/:invoice_id",
            "/factoring",
            "/carrier-payments",
            "/ifta",
            "/fuel",
            "/settings",
            "/integrations",
            "/compliance",
            "/audit",
            "/help",
            "/messages",
            "/messages/:message_id",
            "/contact-log",
            "/contact-log/:contact_id",
        ];

        assert_eq!(routes.len(), expected.len());
        for route in expected {
            assert!(
                routes.contains(&route),
                "unified shell module inventory missing {route}"
            );
            assert!(
                app_source.contains(&format!("path=\"{route}\"")),
                "app.rs missing registered route {route}"
            );
            assert!(
                route_docs.contains(route),
                "apiroutes.md missing unified route {route}"
            );
        }
    }

    #[test]
    fn unified_tms_shell_presents_full_product_modules_without_upgrade_prompts() {
        let modules = unified_tms_shell_modules();
        let labels: Vec<_> = modules.iter().map(|module| module.label).collect();

        for required in [
            "Dashboard",
            "Command Center",
            "Search",
            "Search Quality",
            "New Load",
            "Loads",
            "Tasks",
            "Load Boards",
            "Tracking",
            "LTL Orders",
            "EDI / Tenders",
            "Customers",
            "Shippers",
            "Assets",
            "Carriers",
            "Locations",
            "Rates",
            "Documents",
            "Document Templates",
            "Reporting",
            "Accounting",
            "Factoring",
            "Carrier Payments",
            "IFTA",
            "Fuel",
            "Settings",
            "Integrations",
            "Compliance",
            "Audit",
            "Help",
            "Messages",
            "Contact Log",
        ] {
            assert!(
                labels.contains(&required),
                "missing module label {required}"
            );
        }

        for module in &modules {
            assert!(!module.child_actions.is_empty());
            assert!(!module.readiness.trim().is_empty());
            assert!(
                module
                    .child_actions
                    .iter()
                    .all(|action| !action.to_ascii_lowercase().contains("upgrade")),
                "{} exposed upgrade prompt",
                module.label
            );
        }

        assert_eq!(
            unified_tms_module_for_id(UnifiedTmsModuleId::NewLoad).area,
            Some(StarterTmsWorkspaceArea::Build)
        );
        assert_eq!(
            unified_tms_module_for_id(UnifiedTmsModuleId::LoadBoards).area,
            Some(StarterTmsWorkspaceArea::Push)
        );
        assert_eq!(
            unified_tms_module_for_id(UnifiedTmsModuleId::Documents).area,
            Some(StarterTmsWorkspaceArea::Retention)
        );
    }

    #[test]
    fn unified_tms_product_registry_has_stable_future_gating_keys() {
        let keys = unified_tms_future_gating_keys();
        let expected = vec![
            "dashboard",
            "operations",
            "search",
            "search_quality",
            "loads",
            "load_creation",
            "load_detail",
            "tasks",
            "task_detail",
            "load_boards",
            "load_board_detail",
            "tracking",
            "ltl_orders",
            "ltl_order_detail",
            "ltl_order_intake",
            "edi",
            "customers",
            "customer_detail",
            "shippers",
            "assets",
            "asset_maintenance",
            "asset_shop_appointments",
            "asset_assignments",
            "carriers",
            "carrier_performance",
            "carrier_detail",
            "locations",
            "location_detail",
            "rates",
            "documents",
            "document_detail",
            "document_templates",
            "reporting",
            "accounting",
            "invoice_detail",
            "factoring",
            "carrier_payments",
            "ifta",
            "fuel",
            "settings",
            "integrations",
            "compliance",
            "audit",
            "help",
            "messages",
            "message_detail",
            "contact_log",
            "contact_detail",
        ];

        assert_eq!(keys, expected);
        let module_keys: Vec<_> = unified_tms_shell_modules()
            .into_iter()
            .flat_map(|module| module.gating_keys.iter().copied())
            .collect();
        for key in &expected {
            assert!(
                module_keys.contains(key),
                "future-gating key {key} missing from module registry"
            );
        }
        for module in unified_tms_shell_modules() {
            assert!(
                module.open_for_review,
                "{} must be open for review",
                module.label
            );
            assert!(
                module.gating_keys.iter().all(|key| expected.contains(key)),
                "{} has an unapproved future-gating key",
                module.label
            );
        }
    }

    #[test]
    fn unified_tms_product_registry_keeps_subscription_and_stripe_external() {
        for module in unified_tms_shell_modules() {
            let visible_text = format!(
                "{} {} {} {}",
                module.label,
                module.summary,
                module.readiness,
                module.child_actions.join(" ")
            )
            .to_ascii_lowercase();

            for forbidden in ["stripe", "checkout", "price id", "secret", "upgrade"] {
                assert!(
                    !visible_text.contains(forbidden),
                    "{} exposed {forbidden}",
                    module.label
                );
            }
        }
    }

    #[test]
    fn unified_tms_batch23_opens_remaining_enterprise_modules_and_child_workflows() {
        let contracts = unified_tms_open_module_contracts();
        let labels: Vec<_> = contracts.iter().map(|contract| contract.label).collect();

        for required in [
            "Dashboard",
            "Command Center",
            "Search",
            "Search Quality",
            "Load Boards",
            "Tracking",
            "LTL Orders",
            "EDI / Tenders",
            "Customers",
            "Locations",
            "Document Templates",
            "Reporting",
            "Accounting",
            "Factoring",
            "Carrier Payments",
            "IFTA",
            "Fuel",
            "Integrations",
            "Compliance",
            "Audit",
            "Help",
            "Messages",
            "Contact Log",
        ] {
            assert!(
                labels.contains(&required),
                "Batch 23 missing open-review module {required}"
            );
        }

        for (label, route, action) in [
            ("Load Boards", "/load-boards/:post_id", "Load Board Detail"),
            ("LTL Orders", "/ltl-orders/new", "LTL Intake"),
            ("LTL Orders", "/ltl-orders/:order_id", "LTL Detail"),
            ("Customers", "/customers/:customer_id", "Customer Detail"),
            ("Locations", "/locations/:location_id", "Location Detail"),
            ("Documents", "/documents/:document_id", "Document Detail"),
            (
                "Accounting",
                "/accounting/invoices/:invoice_id",
                "Invoice Detail",
            ),
            ("Messages", "/messages/:message_id", "Message Detail"),
            ("Contact Log", "/contact-log/:contact_id", "Contact Detail"),
        ] {
            let contract = contracts
                .iter()
                .find(|contract| contract.label == label)
                .unwrap_or_else(|| panic!("missing module contract {label}"));
            assert!(
                contract.routes.contains(&route),
                "{label} missing child route {route}"
            );
            assert!(
                contract.actions.contains(&action),
                "{label} missing child action {action}"
            );
        }

        for contract in contracts {
            assert!(
                contract.open_for_review,
                "{} must stay open for review",
                contract.label
            );
            assert_eq!(contract.customer_destination, TMS_CUSTOMER_ROUTE);
            assert!(
                !contract.routes.is_empty(),
                "{} missing routes",
                contract.label
            );
            assert!(
                !contract.readiness_state.trim().is_empty(),
                "{} missing readiness state",
                contract.label
            );
        }
    }

    #[test]
    fn unified_tms_batch23_contract_aligns_with_registered_route_surface() {
        let app_source = include_str!("../app.rs");
        let contracts = unified_tms_open_module_contracts();
        let contract_routes: Vec<_> = contracts
            .iter()
            .flat_map(|contract| contract.routes.iter().copied())
            .collect();

        for feature in FEATURES.iter().filter(|feature| {
            feature.feature_library_visible
                && feature.internal_admin_only
                && feature.browser_route != "/saber-admin"
        }) {
            assert!(
                contract_routes.contains(&feature.browser_route),
                "unified shell missing registered feature route {}",
                feature.browser_route
            );
            assert!(
                app_source.contains(&format!("path=\"{}\"", feature.browser_route)),
                "app.rs missing registered route {}",
                feature.browser_route
            );
        }

        for contract in contracts {
            for route in contract.routes {
                let sample = unified_tms_route_sample(route);
                let feature = crate::features::feature_for_browser_path(&sample)
                    .unwrap_or_else(|| panic!("missing feature for route sample {sample}"));
                assert_eq!(
                    feature.id, contract.source_feature_id,
                    "route {route} mapped to unexpected feature"
                );
                assert!(feature.internal_admin_only);
                assert!(!feature.customer_shell_visible);
                assert_eq!(
                    feature.required_admin_permission,
                    Some(crate::features::SABERTECH_ADMIN_ACCESS_PERMISSION)
                );
            }
        }
    }

    #[test]
    fn unified_tms_batch23_customer_safe_panels_do_not_leak_internal_surfaces() {
        for contract in unified_tms_open_module_contracts() {
            let customer_text = format!(
                "{} {} {} {} {} {}",
                contract.label,
                contract.summary,
                contract.readiness_state,
                contract.customer_boundary,
                contract.actions.join(" "),
                contract.customer_destination,
            )
            .to_ascii_lowercase();

            for forbidden in unified_tms_customer_forbidden_terms() {
                assert!(
                    !customer_text.contains(&forbidden.to_ascii_lowercase()),
                    "{} leaked forbidden customer term {forbidden}",
                    contract.label
                );
            }
            assert!(
                contract.customer_boundary.contains("company-scoped"),
                "{} missing company-safe boundary copy",
                contract.label
            );
        }
    }

    #[test]
    fn unified_tms_batch23_routes_are_documented_for_open_review() {
        let docs = include_str!("../../../apiroutes.md");
        assert!(docs.contains("Unified Batch 23 route contract"));
        assert!(docs.contains("development@sabertechlogistics.com"));

        for contract in unified_tms_open_module_contracts() {
            assert!(
                docs.contains(contract.label),
                "apiroutes.md missing module label {}",
                contract.label
            );
            for route in contract.routes {
                assert!(
                    docs.contains(route),
                    "apiroutes.md missing Batch 23 route {route}"
                );
            }
            if let Some(read_api_route) = contract.read_api_route {
                assert!(
                    docs.contains(read_api_route),
                    "apiroutes.md missing Batch 23 read API {read_api_route}"
                );
            }
        }
    }

    #[test]
    fn unified_tms_batch1_command_modules_have_browser_navigation_contract() {
        let docs = include_str!("../../../apiroutes.md");
        assert!(docs.contains("Command Center Batch 1 navigation contract"));

        for (module, browser_route, api_route) in [
            (
                UnifiedTmsModuleId::Dashboard,
                "/operations/dashboard",
                "GET /api/dashboard",
            ),
            (
                UnifiedTmsModuleId::Operations,
                "/operations",
                "GET /api/operations/command-center",
            ),
            (UnifiedTmsModuleId::Search, "/search", "GET /api/search"),
            (
                UnifiedTmsModuleId::SearchQuality,
                "/search-quality",
                "GET /api/admin/search-quality",
            ),
            (
                UnifiedTmsModuleId::NewLoad,
                "/loads/new",
                "POST /api/loadboard/loads",
            ),
            (
                UnifiedTmsModuleId::Loads,
                "/loads",
                "GET /api/loadboard/loads",
            ),
            (UnifiedTmsModuleId::Tasks, "/tasks", "GET /api/tasks"),
            (
                UnifiedTmsModuleId::LoadBoards,
                "/load-boards",
                "GET /api/loadboard/search",
            ),
            (
                UnifiedTmsModuleId::Tracking,
                "/tracking",
                "GET /api/loadboard/loads/tracking",
            ),
            (
                UnifiedTmsModuleId::LtlOrders,
                "/ltl-orders",
                "GET /api/ltl/orders",
            ),
            (
                UnifiedTmsModuleId::Edi,
                "/edi",
                "GET /api/loadboard/loads/tenders",
            ),
            (
                UnifiedTmsModuleId::Documents,
                "/documents",
                "GET /api/documents",
            ),
            (
                UnifiedTmsModuleId::DocumentTemplates,
                "/document-templates",
                "GET /api/document-templates",
            ),
        ] {
            assert_eq!(
                unified_tms_module_browser_destination(module),
                Some(browser_route)
            );
            assert!(
                docs.contains(browser_route),
                "apiroutes.md missing Batch 1 browser route {browser_route}"
            );
            assert!(
                docs.contains(api_route),
                "apiroutes.md missing Batch 1 API route {api_route}"
            );
        }

        for in_shell_module in [
            UnifiedTmsModuleId::Shippers,
            UnifiedTmsModuleId::Assets,
            UnifiedTmsModuleId::Carriers,
            UnifiedTmsModuleId::Rates,
            UnifiedTmsModuleId::Settings,
            UnifiedTmsModuleId::Help,
        ] {
            assert_eq!(
                unified_tms_module_browser_destination(in_shell_module),
                None
            );
        }
    }

    #[test]
    fn unified_tms_batch1_shell_uses_router_navigation_without_raw_links() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let page_source = production_source
            .split("pub fn TmsShellPage")
            .nth(1)
            .expect("TmsShellPage source");

        assert!(production_source.contains("fn unified_tms_module_browser_destination"));
        assert!(page_source.contains("unified_tms_module_browser_destination(module_id)"));
        assert!(page_source.contains("module_navigate(destination, Default::default())"));
        assert!(page_source.contains("return;"));
        assert!(!page_source.contains("href=\"/operations\""));
        assert!(!page_source.contains("href=\"/search\""));
        assert!(!page_source.contains("href=\"/document-templates\""));
    }

    #[test]
    fn unified_tms_batch2_every_visible_module_has_explicit_rail_outcome() {
        let docs = include_str!("../../../apiroutes.md");
        assert!(docs.contains("Command Center Batch 2 module rail contract"));

        for module in unified_tms_shell_modules() {
            let has_browser_destination =
                unified_tms_module_browser_destination(module.id).is_some();
            let has_shell_panel = unified_tms_module_has_in_shell_panel(module.id);
            assert!(
                has_browser_destination || has_shell_panel,
                "{} must have a browser route or in-shell panel outcome",
                module.label
            );
            assert!(
                !module.label.contains("/api/") && !module.readiness.contains("/api/"),
                "{} leaked raw API copy",
                module.label
            );
        }
    }

    #[test]
    fn unified_tms_batch2_route_backed_rail_modules_cover_remaining_sections() {
        let docs = include_str!("../../../apiroutes.md");
        for (module, browser_route, api_route) in [
            (
                UnifiedTmsModuleId::Customers,
                "/customers",
                "GET /api/customers",
            ),
            (
                UnifiedTmsModuleId::Locations,
                "/locations",
                "GET /api/locations",
            ),
            (
                UnifiedTmsModuleId::Reporting,
                "/reporting",
                "GET /api/finance/reports",
            ),
            (
                UnifiedTmsModuleId::Accounting,
                "/accounting",
                "GET /api/finance/accounting",
            ),
            (
                UnifiedTmsModuleId::Factoring,
                "/factoring",
                "GET /api/finance/factoring",
            ),
            (
                UnifiedTmsModuleId::CarrierPayments,
                "/carrier-payments",
                "GET /api/finance/carrier-payments",
            ),
            (UnifiedTmsModuleId::Ifta, "/ifta", "GET /api/finance/ifta"),
            (UnifiedTmsModuleId::Fuel, "/fuel", "GET /api/finance/fuel"),
            (
                UnifiedTmsModuleId::Integrations,
                "/integrations",
                "GET /api/admin/integrations",
            ),
            (
                UnifiedTmsModuleId::Compliance,
                "/compliance",
                "GET /api/admin/compliance",
            ),
            (UnifiedTmsModuleId::Audit, "/audit", "GET /api/admin/audit"),
            (UnifiedTmsModuleId::Messages, "/messages", "GET /api/messages"),
            (
                UnifiedTmsModuleId::ContactLog,
                "/contact-log",
                "GET /api/contact-log",
            ),
        ] {
            assert_eq!(
                unified_tms_module_browser_destination(module),
                Some(browser_route)
            );
            assert!(
                docs.contains(browser_route),
                "apiroutes.md missing Batch 2 browser route {browser_route}"
            );
            assert!(
                docs.contains(api_route),
                "apiroutes.md missing Batch 2 API route {api_route}"
            );
        }
    }

    #[test]
    fn unified_tms_shell_keeps_branding_and_safe_customer_navigation() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let page_source = production_source
            .split("pub fn TmsShellPage")
            .nth(1)
            .expect("TmsShellPage source");

        for required in [
            "class=\"tms-shell-brand-wash\"",
            "\"SABER\"",
            "\"TMS\"",
            "SABER_LAUNCH_PRODUCT_NAME",
            "class=\"unified-tms-rail\"",
            "aria-label=\"Saber TMS product modules\"",
            "class=\"starter-tms-panel unified-tms-stage\"",
            "unified_tms_shell_module_view",
        ] {
            assert!(
                page_source.contains(required),
                "missing shell marker {required}"
            );
        }
        assert!(production_source.contains("fn starter_build_step_tabs_view"));
        assert!(production_source.contains("class=\"starter-build-step-tabs\""));
        assert_eq!(SABER_LAUNCH_PRODUCT_NAME, "Saber Launch");

        for forbidden in [
            "href=\"/loads\"",
            "href=\"/load-boards\"",
            "href=\"/documents\"",
            "href=\"/tasks\"",
            "href=\"/dashboard\"",
            "Feature Library builder",
            "provider internals",
            "raw STLoads payload",
            "Stripe internals",
            "IBM",
            "Docker",
            "git push",
            "deploy behavior",
            "data-route=",
        ] {
            assert!(
                !page_source.contains(forbidden),
                "unified customer shell leaked {forbidden}"
            );
        }
    }

    #[test]
    fn unified_tms_shell_has_responsive_enterprise_layout_markers() {
        let styles = include_str!("../../../frontend/styles.css");

        for required in [
            ".unified-tms-workspace",
            ".unified-tms-rail",
            ".unified-tms-module-button",
            ".unified-tms-module-button-active",
            ".unified-tms-stage",
            ".unified-tms-module-grid",
            ".starter-build-step-tabs",
            "@media (max-width: 1100px)",
            "@media (max-width: 820px)",
            "@media (max-width: 520px)",
            "grid-template-columns: repeat(2, minmax(0, 1fr))",
            "grid-template-columns: 1fr",
        ] {
            assert!(styles.contains(required), "missing style marker {required}");
        }
    }

    #[test]
    fn unified_tms_batch2_readiness_actions_are_passive_permission_safe_states() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let readiness_panel = production_source
            .split("fn unified_tms_readiness_panel_view")
            .nth(1)
            .and_then(|section| section.split("fn unified_tms_shell_module_view").next())
            .expect("unified readiness panel source");
        let styles = include_str!("../../../frontend/styles.css");

        for required in [
            "class=\"unified-tms-action-state\"",
            "workflow state",
            "Shown only when the module route, setup, and permissions allow it.",
        ] {
            assert!(
                readiness_panel.contains(required),
                "readiness action contract missing {required}"
            );
        }

        for forbidden in [
            "class=\"unified-tms-action-disabled\"",
            "prop:disabled=true",
            "Open the connected module panel to continue",
            "preview action unavailable",
            "/api/",
            "Feature Library",
            "debug",
        ] {
            assert!(
                !readiness_panel.contains(forbidden),
                "readiness panel leaked obsolete copy {forbidden}"
            );
        }

        for required in [
            ".unified-tms-action-state",
            ".unified-tms-action-state small",
            "border-radius: 6px",
            "min-height: 48px",
        ] {
            assert!(
                styles.contains(required),
                "readiness action style contract missing {required}"
            );
        }

        assert!(
            !styles.contains("border-radius: 999px;\n  background: #142331;\n  color: #e9f5fb;"),
            "readiness preview buttons must not look like enabled pill CTAs"
        );
    }

    #[test]
    fn starter_build_load_workflow_is_sourced_from_feature_library() {
        let source_feature = starter_tms_feature_library_source();
        let nav_items = starter_tms_nav_items();

        assert_eq!(source_feature.id, "loads");
        assert_eq!(source_feature.label, "Loads");
        assert_eq!(source_feature.browser_route, "/loads");
        assert_eq!(source_feature.read_api_route, Some("/api/loadboard/loads"));
        assert_eq!(starter_rates_feature_library_source().id, "rates");
        assert_eq!(
            nav_items.iter().map(|item| item.label).collect::<Vec<_>>(),
            vec![
                "Customer",
                "Route",
                "Freight",
                "Documents",
                "Rate",
                "Review & Create"
            ]
        );
        assert!(nav_items.iter().all(|item| {
            if item.section == StarterTmsSection::Rate {
                item.source_feature_id == starter_rates_feature_library_source().id
            } else {
                item.source_feature_id == source_feature.id
            }
        }));
        assert!(nav_items.iter().all(|item| item.customer_route == "/tms"));
        assert!(nav_items
            .iter()
            .all(|item| item.customer_route != source_feature.browser_route));
    }

    #[test]
    fn starter_build_load_rail_buttons_have_active_light_state() {
        assert_eq!(starter_nav_button_class(false), "starter-nav-button");
        assert_eq!(
            starter_nav_button_class(true),
            "starter-nav-button starter-nav-button-active"
        );
        assert_eq!(StarterTmsSection::BuildLoad.id(), "customer");
        assert_eq!(StarterTmsSection::Docs.id(), "documents");
        assert_eq!(StarterTmsSection::Rate.id(), "rate");
        assert_eq!(StarterTmsSection::Review.id(), "review-create");
    }

    #[test]
    fn starter_empty_state_ctas_route_to_build_load_step() {
        let source = include_str!("tms_shell.rs");
        let (area, section) = starter_build_load_cta_target();

        assert_eq!(area, StarterTmsWorkspaceArea::Build);
        assert_eq!(section, StarterTmsSection::BuildLoad);
        assert_eq!(
            starter_tms_shell_area_url(StarterTmsWorkspaceArea::Build, Some(StarterTmsSection::BuildLoad)),
            "/tms?area=build&section=customer"
        );
        assert_eq!(
            starter_tms_shell_area_url(StarterTmsWorkspaceArea::Plan, None),
            "/tms?area=plan"
        );
        assert!(source.contains("fn starter_go_to_build_load"));
        assert!(source.contains("fn starter_go_to_plan"));
        assert!(source.contains("starter_tms_shell_area_url(area, Some(section))"));
        assert!(source.contains("starter_tms_shell_area_url(StarterTmsWorkspaceArea::Plan, None)"));
        assert_eq!(
            starter_tms_shell_area_from_query("area=plan"),
            Some(StarterTmsWorkspaceArea::Plan)
        );
        assert_eq!(
            starter_tms_shell_area_from_query("?area=build&section=customer"),
            Some(StarterTmsWorkspaceArea::Build)
        );
        assert_eq!(
            starter_tms_shell_section_from_query("area=build&section=customer"),
            Some(StarterTmsSection::BuildLoad)
        );
        assert_eq!(starter_tms_shell_area_from_query("area=unknown"), None);
        assert_eq!(starter_tms_shell_section_from_query("section=unknown"), None);
        assert!(source.contains("let query_map = use_query_map();"));
        assert!(source.contains("starter_tms_shell_area_from_query(&query)"));
        assert!(source.contains("class=\"starter-empty-state-action\""));

        for fake_cta in [
            "<span>\"Build load\"</span>",
            "<span>\"Create a load\"</span>",
        ] {
            assert!(
                !source.contains(fake_cta),
                "Starter empty-state CTA must be a working button, not {fake_cta}"
            );
        }
    }

    #[test]
    fn starter_dashboard_does_not_prefetch_network_lists() {
        let source = include_str!("tms_shell.rs");
        let page_body = source
            .split("pub fn TmsShellPage")
            .nth(1)
            .expect("TmsShellPage source should exist");
        let session_hydration = page_body
            .split("fetch_starter_home_summary(starter_home_summary, starter_home_summary_state);")
            .nth(1)
            .expect("authenticated hydration fetches should exist")
            .split("loading.set(false);")
            .next()
            .expect("session hydration block should exist");

        assert!(
            !session_hydration.contains("fetch_unified_tms_network("),
            "dashboard session hydration must not fetch Network list endpoints"
        );
        assert!(source.contains("fn starter_fetch_unified_tms_network_for_module"));
        assert!(source.contains("UnifiedTmsModuleId::Carriers => fetch_unified_tms_network("));
        assert!(source.contains("starter_fetch_unified_tms_network_for_module(active_module.get()"));
    }

    #[test]
    fn starter_new_load_sections_keep_simple_guided_cards() {
        let route_cards = starter_section_cards(StarterTmsSection::Route);
        let card_labels: Vec<_> = route_cards.iter().map(|card| card.label).collect();

        assert_eq!(
            card_labels,
            vec![
                "Pickup autocomplete",
                "Drop-off autocomplete",
                "Mileage readiness"
            ]
        );
        assert!(route_cards
            .iter()
            .all(|card| card.customer_route == TMS_CUSTOMER_ROUTE));
        assert!(route_cards
            .iter()
            .all(|card| card.source_feature_id == "loads"));
    }

    #[test]
    fn starter_shell_areas_keep_support_settings_and_plan_out_of_build_flow() {
        let source = include_str!("tms_shell.rs");
        let build_flow_source = source
            .split("fn starter_section_view")
            .nth(1)
            .expect("build flow renderer")
            .split("fn starter_shell_area_view")
            .next()
            .expect("build flow renderer boundary");
        let shell_area_source = source
            .split("fn starter_shell_area_view")
            .nth(1)
            .expect("shell area renderer");

        for panel in [
            "starter_home_summary_panel_view",
            "starter_load_summary_view",
            "starter_load_status_lifecycle_view",
            "starter_tracking_lite_panel_view",
            "starter_push_panel_view",
            "starter_followups_lite_panel_view",
            "starter_settings_panel_view",
            "starter_rates_panel_view",
            "starter_team_panel_view",
            "starter_support_panel_view",
            "starter_plan_usage_panel_view",
            "starter_documents_lite_panel_view",
            "starter_how_to_panel_view",
        ] {
            assert!(
                !build_flow_source.contains(panel),
                "{panel} must not be appended to the build-flow screen"
            );
            assert!(
                shell_area_source.contains(panel),
                "{panel} must be rendered from the compact shell area tabs"
            );
        }
        assert!(!build_flow_source.contains("starter_document_retention_panel_view"));
        assert!(source.contains("starter_document_retention_panel_view"));
    }

    #[test]
    fn starter_shell_area_tabs_cover_non_draft_panels_without_hidden_routes() {
        let items = starter_tms_shell_area_nav_items();
        let labels: Vec<_> = items.iter().map(|item| item.label).collect();

        assert_eq!(
            labels,
            vec![
                "Start here",
                "Build load",
                "Loads",
                "Push",
                "Track",
                "Documents",
                "Follow-ups",
                "Rates",
                "Settings",
                "Plan",
                "Support",
                "How to use"
            ]
        );
        assert!(items
            .iter()
            .all(|item| item.customer_route == TMS_CUSTOMER_ROUTE));
        assert_eq!(starter_shell_area_button_class(false), "starter-shell-tab");
        assert_eq!(
            starter_shell_area_button_class(true),
            "starter-shell-tab starter-shell-tab-active"
        );
    }

    #[test]
    fn starter_clean_surface_navigation_copy_and_home_contract_are_customer_ready() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let routes = include_str!("../../../apiroutes.md");
        let labels: Vec<_> = starter_tms_shell_area_nav_items()
            .iter()
            .map(|item| item.label)
            .collect();

        assert_eq!(
            labels,
            vec![
                "Start here",
                "Build load",
                "Loads",
                "Push",
                "Track",
                "Documents",
                "Follow-ups",
                "Rates",
                "Settings",
                "Plan",
                "Support",
                "How to use",
            ]
        );
        assert!(!labels.contains(&"Team"));
        assert!(production_source.contains("create_rw_signal(StarterTmsWorkspaceArea::Home)"));

        let home_source = production_source
            .split("fn starter_home_summary_panel_view")
            .nth(1)
            .expect("home summary renderer")
            .split("fn starter_load_summary_view")
            .next()
            .expect("home summary boundary");
        for required in [
            "Operations cockpit",
            "Operational summary",
            "Priority work",
            "Created loads",
            "Ready sources",
            "Recent loads",
            "Next best action",
            "Build load",
            "Manage plan",
            "starter-home-cockpit",
            "starter-home-cockpit-inspector",
            "starter-home-priority-row",
        ] {
            assert!(
                home_source.contains(required),
                "clean home surface missing {required}"
            );
        }

        for old_card_wall_copy in [
            "Readiness blockers",
            "Open follow-ups",
            "Plan and billing",
            "Ready for your first load",
            "starter-home-focus-grid",
        ] {
            assert!(
                !home_source.contains(old_card_wall_copy),
                "clean home surface still uses old card-wall copy {old_card_wall_copy}"
            );
        }

        for required in [
            "Build load",
            "Save settings",
            "Estimate mileage",
            "Create load",
            "Push to STLoads",
            "Queue to STLoads",
            "Retry",
            "Upload document",
            "Download packet",
            "Mark done",
            "Contact support",
            "Manage plan",
        ] {
            assert!(
                production_source.contains(required),
                "clean shell missing action label {required}"
            );
        }

        for forbidden in [
            "Starter home",
            "Tracking Lite",
            "Read-only lifecycle",
            "Saber backend",
            "backend-confirmed",
            "checklist-only",
            "mutation-state",
            "source-of-truth",
            "route contract",
            "implementation-specific",
            "href=\"/loads\"",
            "href=\"/load-boards\"",
            "href=\"/tracking\"",
            "href=\"/documents\"",
            "href=\"/tasks\"",
            "href=\"/dashboard\"",
            "IBM",
            "Docker",
            "git push",
            "deployment behavior",
        ] {
            assert!(
                !home_source.contains(forbidden),
                "clean home surface leaked {forbidden}"
            );
        }

        assert!(routes.contains("Starter Clean Surface route/shell contract"));
        assert!(routes.contains("browser route `/tms`"));
        assert!(routes.contains("Start here"));
        assert!(routes.contains("forbidden customer-visible routes"));
    }

    #[test]
    fn starter_clean_surface_has_responsive_and_accessible_markers() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let styles = include_str!("../../../frontend/styles.css");

        for required in [
            "aria-label=\"Saber TMS product modules\"",
            "aria-label=\"New load wizard steps\"",
            "aria-live=\"polite\"",
            "aria-busy",
            "aria-pressed",
            "aria-current",
            "role=\"status\"",
            "starter-home-cockpit",
            "starter-home-cockpit-inspector",
            "starter-empty-state-action",
        ] {
            assert!(
                production_source.contains(required),
                "missing accessibility marker {required}"
            );
        }

        for required in [
            ".starter-shell-tabs",
            ".starter-shell-area-panel",
            ".starter-home-cockpit",
            ".starter-home-cockpit-kpis",
            ".starter-home-cockpit-inspector",
            ".starter-home-priority-row",
            "--starter-shell-nav-bg: #10161c",
            "--starter-shell-center-bg: #17232d",
            "background: var(--starter-shell-nav-bg)",
            "background: var(--starter-shell-center-bg)",
            "@media (max-width: 1100px)",
            "@media (max-width: 820px)",
            "@media (max-width: 520px)",
        ] {
            assert!(
                styles.contains(required),
                "missing responsive marker {required}"
            );
        }
    }

    #[test]
    fn starter_navigation_wiring_action_audit_covers_customer_controls() {
        let routes = include_str!("../../../apiroutes.md");
        let audit = starter_tms_action_audit_items();
        let ids: Vec<_> = audit.iter().map(|item| item.id).collect();

        for required in [
            "tab-start-here",
            "tab-build-load",
            "tab-loads",
            "tab-push",
            "tab-track",
            "tab-documents",
            "tab-follow-ups",
            "tab-rates",
            "tab-settings",
            "tab-plan",
            "tab-support",
            "tab-how-to-use",
            "rail-build-load",
            "home-build-load",
            "home-manage-plan",
            "build-create-load",
            "build-save-draft",
            "build-clear",
            "route-estimate-mileage",
            "settings-save",
            "rates-save",
            "push-submit",
            "push-queue",
            "push-retry",
            "push-withdraw",
            "push-close",
            "track-retry",
            "documents-upload",
            "documents-download-packet",
            "follow-up-mark-done",
            "follow-up-dismiss",
            "plan-manage",
            "support-contact",
            "sign-out",
        ] {
            assert!(
                ids.contains(&required),
                "missing action audit item {required}"
            );
        }

        for item in &audit {
            assert!(!item.id.trim().is_empty(), "action id required");
            assert!(
                !item.label.trim().is_empty(),
                "action label required for {}",
                item.id
            );
            assert!(
                starter_action_destination_allowed(item.allowed_destination),
                "action {} has unsafe destination {}",
                item.id,
                item.allowed_destination
            );
            assert!(
                !item.disabled_next_action.trim().is_empty(),
                "action {} missing disabled next action",
                item.id
            );
            assert!(
                !item.post_action_destination.trim().is_empty(),
                "action {} missing post-action destination",
                item.id
            );
            for forbidden in [
                "/loads",
                "/load-boards",
                "/tracking",
                "/documents",
                "/tasks",
                "/dashboard",
                "Feature Library",
                "admin",
                "provider",
                "IBM",
                "Docker",
                "git push",
                "https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/",
                "/api/",
            ] {
                assert!(
                    !item.allowed_destination.contains(forbidden),
                    "action {} leaked destination {forbidden}",
                    item.id
                );
            }
            if item.retry_operation {
                assert!(
                    !item.post_action_destination.contains("duplicate"),
                    "retry action {} must not duplicate side effects",
                    item.id
                );
            }
        }

        assert!(routes.contains("Starter Navigation Wiring route/shell contract"));
        assert!(routes.contains("allowed destinations"));
        assert!(routes.contains("disabled-state behavior"));
        assert!(routes.contains("post-action destinations"));
    }

    #[test]
    fn starter_navigation_wiring_source_buttons_have_handlers_and_safe_links() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let button_chunks: Vec<_> = production_source.split("<button").skip(1).collect();

        assert!(
            button_chunks.len() >= 30,
            "expected the /tms button inventory"
        );
        for chunk in button_chunks {
            let button = chunk.split("</button>").next().unwrap_or(chunk);
            let is_safe_button = button.contains("on:click=")
                || button.contains("type=\"submit\"")
                || button.contains("type=\"button\"")
                || button.contains("data-action-audit");
            assert!(is_safe_button, "button missing handler/type: {button}");
            assert!(
                !button.contains("href="),
                "button must not contain href: {button}"
            );
        }

        for forbidden in [
            "href=\"/loads\"",
            "href=\"/load-boards\"",
            "href=\"/tracking\"",
            "href=\"/documents\"",
            "href=\"/tasks\"",
            "href=\"/dashboard\"",
            "href=\"/api/",
            "window.location = \"/loads\"",
            "window.location = \"/load-boards\"",
            "https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/",
        ] {
            assert!(
                !production_source.contains(forbidden),
                "navigation wiring leaked forbidden customer target {forbidden}"
            );
        }
        assert!(
            production_source.contains("mailto:development@sabertechlogistics.com"),
            "support contact must use the production support mailto"
        );
        assert!(
            production_source.contains("Contact support"),
            "support panel must expose a visible support action"
        );
    }

    #[test]
    fn starter_end_to_end_workflow_contract_covers_workspace_routes_recovery_and_events() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let routes = include_str!("../../../apiroutes.md");

        for required in [
            "starter_load_workspace_view",
            "Saber Launch load workspace",
            "Summary",
            "Route",
            "Rate",
            "Push",
            "Tracking",
            "Documents",
            "Follow-ups",
            "Packet export",
            "Support notes",
            "Lifecycle history",
        ] {
            assert!(
                production_source.contains(required),
                "missing load workspace fragment {required}"
            );
        }

        let route_map = starter_end_to_end_route_map();
        for required in [
            "readiness_setup",
            "rates_setup",
            "build_load",
            "create_load",
            "push_or_queue",
            "tracking",
            "documents",
            "follow_ups",
            "packet_export",
            "close_or_withdraw",
            "plan",
            "support",
        ] {
            assert!(
                route_map.iter().any(|route| route.key == required),
                "missing end-to-end route map item {required}"
            );
        }
        assert!(route_map.iter().all(|route| route.customer_route == "/tms"));
        assert!(route_map
            .iter()
            .all(|route| !route.api_route.contains("/api/loads")));
        assert!(route_map
            .iter()
            .all(|route| !route.api_route.contains("/api/load-boards")));
        assert!(route_map
            .iter()
            .all(|route| !route.api_route.contains("/api/tasks")));
        assert!(route_map
            .iter()
            .filter(|route| route.mutation)
            .all(|route| route.csrf && route.idempotent));

        let workflow_events = starter_end_to_end_observability_events();
        for required in [
            "guide_viewed",
            "readiness_completed",
            "rate_saved",
            "mileage_estimated",
            "load_created",
            "push_queued",
            "push_posted",
            "push_failed",
            "tracking_viewed",
            "document_uploaded",
            "packet_exported",
            "follow_up_completed",
            "support_opened",
            "checkout_started",
        ] {
            assert!(
                workflow_events
                    .iter()
                    .any(|event| event.semantic_key == required),
                "missing workflow observability event {required}"
            );
        }
        let emitted_names = starter_observability_event_names();
        assert!(workflow_events
            .iter()
            .all(|event| emitted_names.contains(&event.emitted_event)));

        for recovery in [
            "read_starter_tms_draft",
            "starter_load_create_idempotency_key",
            "starter_stloads_idempotency_key",
            "starter_document_upload_idempotency_key",
            "fetch_starter_tracking",
            "save_starter_settings",
            "save_starter_rates",
            "start_starter_tms_checkout",
            "STARTER_SUPPORT_PRODUCTION_MAILTO",
        ] {
            assert!(
                production_source.contains(recovery),
                "missing recovery path {recovery}"
            );
        }

        assert!(routes.contains("Starter End-To-End Workflow route map"));
        assert!(routes.contains("full happy path"));
        assert!(routes.contains("blocked path"));
        assert!(routes.contains("retry path"));
        assert!(routes.contains("forbidden-internal path"));

        let page_source = production_source
            .split("pub fn TmsShellPage")
            .nth(1)
            .unwrap_or(production_source);
        for forbidden in [
            "href=\"/loads\"",
            "href=\"/load-boards\"",
            "href=\"/documents\"",
            "href=\"/tasks\"",
            "raw STLoads",
            "provider payload",
            "stack trace",
            "SQL",
            "Stripe secret",
            "Feature Library",
            "margin",
            "cost",
        ] {
            assert!(
                !page_source.contains(forbidden),
                "end-to-end shell leaked {forbidden}"
            );
        }
    }

    #[test]
    fn starter_production_launch_gate_docs_scripts_and_regression_contract_are_complete() {
        let launch_gate = include_str!("../../../docs/starter-tms-production-launch-gate.md");
        let push_runbook = include_str!("../../../docs/starter-push-incident-runbook.md");
        let seed_policy = include_str!("../../../docs/starter-production-seed-data-policy.md");
        let smoke_script = include_str!("../../../scripts/starter-tms-live-smoke.ps1");
        let gate_script = include_str!("../../../scripts/starter-tms-launch-gate-check.ps1");
        let routes = include_str!("../../../apiroutes.md");

        for required in [
            "environment variables",
            "database migrations",
            "Stripe billing configuration",
            "SAFER/FMSCA broker validation configuration",
            "STLoads credentials",
            "https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/",
            "development@sabertechlogistics.com",
            "file upload/scanning/storage configuration",
            "observability",
            "error monitoring",
            "backups",
            "rollback",
            "final acceptance criteria",
            "backend Starter tests pass",
            "frontend Starter tests pass",
            "browser smoke passes on mobile and desktop",
            "payment/trial gate works",
            "push and document mutations are idempotent",
            "support fallback is visible",
        ] {
            assert!(
                launch_gate.contains(required),
                "launch gate missing {required}"
            );
        }

        for required in [
            "disable push safely",
            "verify the configured STLoads target",
            "redacted push audit evidence",
            "retry/requeue safely",
            "withdraw/close safely",
            "contact STLoads support",
            "development@sabertechlogistics.com",
            "restore service without changing the production Code Engine target",
        ] {
            assert!(
                push_runbook.contains(required),
                "runbook missing {required}"
            );
        }

        for forbidden_seed in [
            "demo loads",
            "fake documents",
            "fake status rows",
            "fake push states",
            "fake tracking events",
            "fake tasks",
            "fake billing data",
        ] {
            assert!(
                seed_policy.contains(forbidden_seed),
                "seed policy missing {forbidden_seed}"
            );
        }

        for smoke_step in [
            "Sign in",
            "Confirm plan/trial",
            "Complete readiness/settings",
            "Estimate mileage",
            "Create a load",
            "View summary",
            "Push or queue",
            "View tracking",
            "Upload a document",
            "Export packet",
            "Complete a follow-up",
            "Manage plan",
            "Open support",
            "Log out",
        ] {
            assert!(
                smoke_script.contains(smoke_step),
                "live smoke script missing {smoke_step}"
            );
        }

        for check in [
            "raw API labels",
            "provider payload",
            "webhook",
            "stack trace",
            "SQL",
            "Stripe secret",
            "price id",
            "Feature Library",
            "direct /loads",
            "direct /load-boards",
            "direct /documents",
            "direct /tasks",
            "IBM",
            "Docker",
            "commit",
            "git push",
            "deployment",
            "margin",
            "cost",
            "carrier-private note",
            "admin",
            "enterprise-only task",
            "route contract",
            "initial /tms load",
            "panel switching",
            "created-load summary",
            "upload controls",
            "packet export",
            "mobile rendering",
        ] {
            assert!(gate_script.contains(check), "gate script missing {check}");
        }

        assert!(routes.contains("Starter Production Launch Gate"));
        assert!(routes.contains("scripts/starter-tms-live-smoke.ps1"));
        assert!(routes.contains("scripts/starter-tms-launch-gate-check.ps1"));
    }

    #[test]
    fn starter_how_to_guide_contract_is_logged_and_customer_safe() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let routes = include_str!("../../../apiroutes.md");

        assert!(routes.contains("Starter How To route/shell contract"));
        assert!(routes.contains("browser route `/tms`"));
        assert!(routes.contains("No new backend API route"));
        assert!(production_source.contains("starter_how_to_panel_view"));
        assert!(production_source.contains("How to use Saber Launch"));
        assert!(production_source.contains("Not started"));
        assert!(production_source.contains("Ready"));
        assert!(production_source.contains("Needs attention"));
        assert!(production_source.contains("Complete"));
        assert!(production_source.contains("Unavailable"));
        assert!(production_source.contains("development@sabertechlogistics.com"));

        for required in [
            "Confirm broker readiness",
            "Configure rates",
            "Build a load",
            "Estimate mileage",
            "Review required documents",
            "Create the load",
            "Push or queue to STLoads",
            "Track status",
            "Upload or attach documents",
            "Resolve follow-ups",
            "Download or export the packet",
            "Contact support",
            "broker legal name",
            "MC number",
            "BOC-3",
            "FMCSA profile confirmation",
            "KYC certification",
            "pickup and delivery addresses",
            "broker contact",
            "document packet ready",
            "closed",
            "missing broker contact",
            "failed push",
            "stale tracking",
            "upload scan issue",
            "trial expired",
            "mileage unavailable",
        ] {
            assert!(
                production_source.contains(required),
                "How To guide missing {required}"
            );
        }

        let guide_source = production_source
            .split("fn starter_how_to_panel_view")
            .nth(1)
            .expect("How To panel renderer")
            .split("fn starter_section_view")
            .next()
            .expect("How To panel boundary");
        for forbidden in [
            "href=\"/loads\"",
            "href=\"/load-boards\"",
            "href=\"/documents\"",
            "href=\"/tasks\"",
            "href=\"/dashboard\"",
            "Feature Library",
            "provider payload",
            "webhook",
            "database",
            "Stripe",
            "price id",
            "IBM",
            "Docker",
            "git push",
            "SQL",
            "stack trace",
            "margin",
            "cost",
            "carrier-private",
        ] {
            assert!(
                !guide_source.contains(forbidden),
                "How To guide leaked {forbidden}"
            );
        }
    }

    #[test]
    fn starter_how_to_contextual_help_links_every_customer_panel() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);

        for required in [
            "starter_how_to_context_view(\"build_load\"",
            "starter_how_to_context_view(\"loads\"",
            "starter_how_to_context_view(\"push\"",
            "starter_how_to_context_view(\"documents\"",
            "starter_how_to_context_view(\"follow_ups\"",
            "starter_how_to_context_view(\"rates\"",
            "starter_how_to_context_view(\"settings\"",
            "starter_how_to_context_view(\"plan\"",
            "starter_how_to_context_view(\"support\"",
        ] {
            assert!(
                production_source.contains(required),
                "missing contextual help hook {required}"
            );
        }

        assert!(production_source.contains("StarterTmsWorkspaceArea::HowTo"));
        assert!(production_source.contains("starter_how_to_focus"));
        assert!(production_source.contains("starter-tracking-guide-link"));
        assert!(production_source.contains("emit_starter_how_to_viewed(\"tracking\")"));
        assert!(!production_source.contains("href=\"/api/"));
    }

    #[test]
    fn starter_how_to_steps_have_safe_targets_and_responsive_styles() {
        let steps = starter_how_to_steps();
        let step_keys: Vec<_> = steps.iter().map(|step| step.key).collect();
        let step_states: Vec<_> = steps.iter().map(|step| step.state).collect();
        let shell_areas: Vec<_> = starter_tms_shell_area_nav_items()
            .iter()
            .map(|item| item.area)
            .collect();
        let build_sections: Vec<_> = starter_tms_nav_items()
            .iter()
            .map(|item| item.section)
            .collect();

        for required in [
            "settings",
            "rates",
            "build_load",
            "mileage",
            "documents",
            "create_load",
            "push",
            "tracking",
            "documents_upload",
            "follow_ups",
            "packet",
            "support",
        ] {
            assert!(
                step_keys.contains(&required),
                "missing guide step {required}"
            );
        }

        for state in [
            "Not started",
            "Ready",
            "Needs attention",
            "Complete",
            "Unavailable",
        ] {
            assert!(step_states.contains(&state), "missing guide state {state}");
        }

        for step in steps {
            let (area, section) = starter_how_to_step_target(step.key);
            assert!(
                shell_areas.contains(&area),
                "guide step {} targets missing shell area {:?}",
                step.key,
                area
            );
            assert!(
                build_sections.contains(&section),
                "guide step {} targets missing build section {:?}",
                step.key,
                section
            );
        }

        let blocked_states = starter_how_to_blocked_states();
        for required in [
            "missing broker contact",
            "missing bid number",
            "failed push",
            "stale tracking",
            "missing document",
            "upload scan issue",
            "trial expired",
            "billing unavailable",
            "mileage unavailable",
            "settings unavailable",
        ] {
            assert!(
                blocked_states.iter().any(|(label, _)| *label == required),
                "missing blocked-state support for {required}"
            );
        }

        for (_, next_step) in blocked_states {
            for forbidden in [
                "/loads",
                "/load-boards",
                "/documents",
                "/tasks",
                "/dashboard",
                "Feature Library",
                "provider payload",
                "webhook",
                "SQL",
                "stack trace",
                "margin",
                "cost",
            ] {
                assert!(
                    !next_step.contains(forbidden),
                    "blocked-state copy leaked {forbidden}"
                );
            }
        }

        let styles = include_str!("../../../frontend/styles.css");
        for required in [
            ".starter-how-to-context",
            ".starter-how-to-step-grid",
            ".starter-how-to-blocker-grid",
            "@media (max-width: 1100px)",
            "@media (max-width: 820px)",
            "@media (max-width: 520px)",
        ] {
            assert!(
                styles.contains(required),
                "missing responsive How To style marker {required}"
            );
        }
    }

    #[test]
    fn starter_route_fields_use_places_autocomplete_proxy_without_browser_key() {
        let route = starter_place_autocomplete_route(" Dallas yard ").unwrap();

        assert_eq!(
            route,
            "/api/places/autocomplete?input=Dallas%20yard&limit=5"
        );
        assert!(!route.contains("key="));
        assert!(starter_place_autocomplete_route("D").is_none());

        let fields = starter_fields_for_section(StarterTmsSection::Route);
        let pickup = fields
            .iter()
            .find(|field| field.id == "pickup_location")
            .expect("pickup field must be present");
        let dropoff = fields
            .iter()
            .find(|field| field.id == "dropoff_location")
            .expect("drop-off field must be present");

        assert_eq!(pickup.autocomplete_kind, StarterAutocompleteKind::Place);
        assert_eq!(dropoff.autocomplete_kind, StarterAutocompleteKind::Place);
        assert_eq!(pickup.lookup_route, Some(STARTER_PLACE_AUTOCOMPLETE_ROUTE));
        assert_eq!(dropoff.lookup_route, Some(STARTER_PLACE_AUTOCOMPLETE_ROUTE));
    }

    #[test]
    fn starter_distance_route_uses_backend_proxy_without_browser_key() {
        let pickup_suggestions = vec![StarterPlaceSuggestion {
            place_id: "pickup-place".to_string(),
            description: "Dallas, TX, USA".to_string(),
            main_text: "Dallas".to_string(),
            secondary_text: "TX, USA".to_string(),
        }];
        let dropoff_suggestions = vec![StarterPlaceSuggestion {
            place_id: "dropoff-place".to_string(),
            description: "Austin, TX, USA".to_string(),
            main_text: "Austin".to_string(),
            secondary_text: "TX, USA".to_string(),
        }];
        let mut draft = StarterTmsDraft::default();

        starter_update_draft_field(
            &mut draft,
            "pickup_location",
            "Dallas, TX, USA".to_string(),
            &pickup_suggestions,
        );
        starter_update_draft_field(
            &mut draft,
            "dropoff_location",
            "Austin, TX, USA".to_string(),
            &dropoff_suggestions,
        );

        let route = starter_place_distance_route(&draft).expect("distance route");

        assert!(route.starts_with("/api/places/distance?"));
        assert!(route.contains("origin=Dallas%2C%20TX%2C%20USA"));
        assert!(route.contains("destination=Austin%2C%20TX%2C%20USA"));
        assert!(route.contains("origin_place_id=pickup-place"));
        assert!(route.contains("destination_place_id=dropoff-place"));
        assert!(!route.contains("key="));
        assert!(starter_place_distance_route(&StarterTmsDraft::default()).is_none());
    }

    #[test]
    fn starter_mileage_status_waits_for_selected_lane_without_fake_miles() {
        let waiting = starter_mileage_status("", "Austin, TX");

        assert_eq!(waiting.label, "Mileage pending");
        assert!(!waiting.ready_for_estimate);
        assert!(!waiting.uses_fake_mileage);

        let ready = starter_mileage_status("Dallas, TX", "Austin, TX");

        assert_eq!(ready.label, "Ready for mileage estimate");
        assert!(ready.ready_for_estimate);
        assert!(!ready.uses_fake_mileage);
        assert!(ready.detail.contains("pickup and drop-off"));
    }

    #[test]
    fn starter_mileage_success_persists_real_provider_miles_only() {
        let response = StarterPlaceDistanceResponse {
            miles: 200.04,
            meters: 321_934,
            distance_text: "200 mi".to_string(),
            duration_text: Some("3 hours 8 mins".to_string()),
            provider: "google_routes".to_string(),
        };
        let mileage = starter_mileage_success_draft(&response).expect("valid mileage");

        assert_eq!(mileage.state, StarterMileageEstimateState::Ready);
        assert_eq!(mileage.estimated_miles.as_deref(), Some("200.0"));
        assert_eq!(mileage.distance_text.as_deref(), Some("200 mi"));
        assert_eq!(mileage.duration_text.as_deref(), Some("3 hours 8 mins"));
        assert!(!mileage.uses_fake_mileage);
    }

    #[test]
    fn unified_tms_batch24_open_review_mileage_does_not_use_plan_lock() {
        let mut usage = StarterPlanUsageResponse {
            entitlement_state: "none".to_string(),
            ..StarterPlanUsageResponse::default()
        };

        assert!(starter_mileage_access_allows_estimate(&usage));
        assert!(starter_mileage_limit_allows_estimate(&usage));
        assert!(starter_mileage_usage_allows_estimate(&usage));

        usage.entitlement_state = "active".to_string();
        assert!(starter_mileage_access_allows_estimate(&usage));

        usage.entitlement_state = "trialing".to_string();
        assert!(starter_mileage_access_allows_estimate(&usage));

        usage.entitlement_state = "inactive".to_string();
        assert!(starter_mileage_access_allows_estimate(&usage));
    }

    #[test]
    fn starter_mileage_action_uses_route_readiness_not_plan_entitlement() {
        let mut draft = valid_starter_draft();
        draft.pickup_location = "Dallas, TX, USA".to_string();
        draft.dropoff_location = "Austin, TX, USA".to_string();
        let inactive_usage = StarterPlanUsageResponse {
            entitlement_state: "none".to_string(),
            ..StarterPlanUsageResponse::default()
        };
        let active_usage = StarterPlanUsageResponse {
            entitlement_state: "active".to_string(),
            ..StarterPlanUsageResponse::default()
        };

        assert!(!starter_mileage_action_disabled(
            &draft,
            &inactive_usage,
            StarterPlanUsageState::Ready,
        ));
        assert!(!starter_mileage_action_disabled(
            &draft,
            &active_usage,
            StarterPlanUsageState::Loading,
        ));
        assert!(!starter_mileage_action_disabled(
            &draft,
            &active_usage,
            StarterPlanUsageState::Ready,
        ));

        let at_limit_usage = StarterPlanUsageResponse {
            entitlement_state: "active".to_string(),
            limits: vec![StarterPlanLimit {
                key: "monthly_mileage_estimates".to_string(),
                label: "Mileage estimates".to_string(),
                limit: 100,
                used: 100,
                remaining: 0,
                state: "at_limit".to_string(),
                enabled: true,
                server_enforced: true,
                reset: "monthly".to_string(),
            }],
            ..StarterPlanUsageResponse::default()
        };
        assert!(!starter_mileage_action_disabled(
            &draft,
            &at_limit_usage,
            StarterPlanUsageState::Ready,
        ));
    }

    #[test]
    fn starter_shell_uses_customer_ready_state_labels() {
        assert_eq!(
            starter_home_summary_state_label(StarterHomeSummaryState::Empty),
            "Start here"
        );
        assert_eq!(
            starter_load_summary_state_label(StarterLoadSummaryState::Empty),
            "No loads yet"
        );
        assert_eq!(
            starter_load_summary_state_label(StarterLoadSummaryState::Failed),
            "Try again"
        );
        assert_eq!(
            starter_status_lifecycle_mode_label(false),
            "Support managed"
        );
        assert_eq!(
            starter_plan_entitlement_label(&StarterPlanUsageResponse::default()),
            "Plan needed"
        );
        assert_eq!(
            starter_plan_trial_label(&StarterPlanUsageResponse::default()),
            "7-day trial"
        );
        assert_eq!(
            starter_settings_state_label(StarterSettingsState::Failed),
            "Try again"
        );
        assert_eq!(
            starter_team_state_label(StarterTeamState::Failed),
            "Try again"
        );
        assert_eq!(
            starter_support_state_label(StarterSupportState::Failed),
            "Try again"
        );

        let admin_usage = StarterPlanUsageResponse {
            admin_build_access: true,
            entitlement_state: "inactive".to_string(),
            ..StarterPlanUsageResponse::default()
        };
        assert_eq!(
            starter_plan_entitlement_label(&admin_usage),
            "Internal preview"
        );
        assert_eq!(starter_plan_trial_label(&admin_usage), "Internal preview");
        assert_eq!(starter_plan_reset_label("monthly"), "Renews monthly");
        assert_eq!(starter_plan_reset_label("not_applicable"), "Starter detail");
        assert_eq!(
            starter_clear_label(StarterLoadCreateState::Created),
            "Build another load"
        );
    }

    #[test]
    fn loads_area_uses_one_empty_load_state_and_hides_dependent_empty_sections() {
        let source = include_str!("tms_shell.rs");
        let production_source = source
            .split("#[cfg(test)]")
            .next()
            .expect("production source before tests");

        assert!(!starter_loads_area_has_created_loads(
            &None,
            &StarterLoadSummaryResponse::default(),
            &StarterLoadStatusesResponse::default(),
        ));

        let mut summary = StarterLoadSummaryResponse::default();
        summary.loads.push(StarterLoadSummaryItem {
            id: "load-1".to_string(),
            load_number: "SBR-1".to_string(),
            ..StarterLoadSummaryItem::default()
        });
        assert!(starter_loads_area_has_created_loads(
            &None,
            &summary,
            &StarterLoadStatusesResponse::default(),
        ));

        assert!(production_source.contains("starter_loads_area_has_created_loads("));
        assert!(production_source.contains("if starter_loads_area_has_created_loads("));
        assert!(production_source.contains("\"No loads yet\""));
        assert!(production_source.contains("\"New Load\""));
        assert!(!production_source.contains("\"No current loads yet\""));
        assert!(!production_source.contains("\"Create another load\""));
        assert!(!production_source.contains("\"No load workspace yet\""));
        assert!(!production_source.contains("\"No loads created yet\""));
        assert!(!production_source
            .contains("\"Use Build load to create the first customer-safe Saber Launch load.\""));
        assert!(!production_source.contains("\"No statuses yet\""));
    }

    #[test]
    fn starter_subscription_trial_and_tier_helpers_prompt_checkout_safely() {
        let trial_usage = StarterPlanUsageResponse {
            plan: Some("starter".to_string()),
            plan_label: "Saber Launch".to_string(),
            active_tier: "saber_launch".to_string(),
            entitlement_state: "trialing".to_string(),
            billing_available: true,
            trial: StarterPlanTrial {
                status: "active".to_string(),
                days: 7,
                days_remaining: 3,
                upgrade_required: false,
                ..StarterPlanTrial::default()
            },
            tiers: vec![
                StarterPlanTier {
                    code: "saber_launch".to_string(),
                    label: "Saber Launch".to_string(),
                    state: "active".to_string(),
                    active: true,
                    enabled: true,
                    checkout_enabled: true,
                    ..StarterPlanTier::default()
                },
                StarterPlanTier {
                    code: "saber_growth".to_string(),
                    label: "Saber Growth".to_string(),
                    state: "locked".to_string(),
                    active: false,
                    enabled: false,
                    checkout_enabled: false,
                    ..StarterPlanTier::default()
                },
            ],
            ..StarterPlanUsageResponse::default()
        };
        let expired_usage = StarterPlanUsageResponse {
            plan: Some("starter".to_string()),
            plan_label: "Saber Launch".to_string(),
            active_tier: "saber_launch".to_string(),
            entitlement_state: "expired".to_string(),
            billing_available: true,
            upgrade_required: true,
            trial: StarterPlanTrial {
                status: "expired".to_string(),
                days: 7,
                days_remaining: 0,
                upgrade_required: true,
                ..StarterPlanTrial::default()
            },
            ..StarterPlanUsageResponse::default()
        };

        assert_eq!(
            starter_plan_usage_heading(&trial_usage),
            "Saber Launch plan"
        );
        assert_eq!(starter_plan_trial_label(&trial_usage), "3 days left");
        assert_eq!(
            starter_plan_upgrade_message(&trial_usage),
            "Saber Launch is active during the 7-day trial. Checkout is ready when you want to keep access after day 7."
        );
        assert_eq!(
            starter_plan_tier_state_label(&trial_usage.tiers[0]),
            "Active"
        );
        assert_eq!(
            starter_plan_tier_state_label(&trial_usage.tiers[1]),
            "Locked"
        );
        assert!(starter_tms_checkout_idempotency_key(&trial_usage)
            .starts_with("starter-checkout:saber_launch:"));
        assert_eq!(starter_plan_trial_label(&expired_usage), "Trial expired");
        assert!(starter_plan_upgrade_required(&expired_usage));
        assert_eq!(
            starter_plan_upgrade_action_label(&expired_usage, StarterBillingCheckoutState::Idle),
            "Manage plan"
        );
        assert!(!starter_plan_upgrade_disabled(
            &expired_usage,
            StarterBillingCheckoutState::Idle
        ));
        assert!(starter_plan_upgrade_disabled(
            &expired_usage,
            StarterBillingCheckoutState::Starting
        ));
        assert!(!starter_redirect_to_billing("http://billing.test/session"));
    }

    #[test]
    fn starter_mileage_access_has_no_plan_cta_during_open_review() {
        let inactive_usage = StarterPlanUsageResponse {
            entitlement_state: "none".to_string(),
            ..StarterPlanUsageResponse::default()
        };
        assert_eq!(
            starter_mileage_access_notice(&inactive_usage, StarterPlanUsageState::Ready),
            None
        );
        assert_eq!(
            starter_mileage_access_cta_label(&inactive_usage, StarterPlanUsageState::Ready),
            None
        );

        let at_limit_usage = StarterPlanUsageResponse {
            entitlement_state: "active".to_string(),
            limits: vec![StarterPlanLimit {
                key: "monthly_mileage_estimates".to_string(),
                label: "Mileage estimates".to_string(),
                limit: 100,
                used: 100,
                remaining: 0,
                state: "at_limit".to_string(),
                enabled: true,
                server_enforced: true,
                reset: "monthly".to_string(),
            }],
            ..StarterPlanUsageResponse::default()
        };
        assert_eq!(
            starter_mileage_access_notice(&at_limit_usage, StarterPlanUsageState::Ready),
            None
        );
        assert_eq!(
            starter_mileage_access_cta_label(&at_limit_usage, StarterPlanUsageState::Ready),
            None
        );
    }

    #[test]
    fn starter_mileage_rejects_zero_distance_without_fake_fallback() {
        let response = StarterPlaceDistanceResponse {
            miles: 0.0,
            meters: 0,
            distance_text: String::new(),
            duration_text: None,
            provider: "google_routes".to_string(),
        };
        let unavailable = starter_mileage_unavailable_draft();

        assert!(starter_mileage_success_draft(&response).is_none());
        assert_eq!(unavailable.state, StarterMileageEstimateState::Unavailable);
        assert_eq!(unavailable.estimated_miles, None);
        assert!(!unavailable.uses_fake_mileage);
        assert_eq!(
            starter_mileage_action_label(unavailable.state),
            "Retry mileage"
        );
    }

    #[test]
    fn starter_draft_model_captures_all_customer_fields() {
        let mut draft = StarterTmsDraft::default();

        for (field_id, value) in [
            ("customer_name", "Acme Foods"),
            ("customer_contact", "ops@acme.test"),
            ("load_reference", "PO-42"),
            ("pickup_date", "2026-06-18"),
            ("delivery_date", "2026-06-19"),
            ("equipment", "Reefer"),
            ("commodity", "Produce"),
            ("weight", "41000"),
            ("required_docs", "BOL, POD"),
        ] {
            starter_update_draft_field(&mut draft, field_id, value.to_string(), &[]);
        }

        assert_eq!(draft.customer_name, "Acme Foods");
        assert_eq!(draft.customer_contact, "ops@acme.test");
        assert_eq!(draft.load_reference, "PO-42");
        assert_eq!(draft.pickup_date, "2026-06-18");
        assert_eq!(draft.delivery_date, "2026-06-19");
        assert_eq!(draft.equipment, "Reefer");
        assert_eq!(draft.commodity, "Produce");
        assert_eq!(draft.weight, "41000");
        assert_eq!(
            starter_required_documents(&draft.required_docs),
            vec!["bol".to_string(), "pod".to_string()]
        );
        assert!(starter_tms_draft_has_data(&draft));
    }

    #[test]
    fn starter_document_checklist_replaces_free_text_required_docs() {
        let mut checklist = StarterDocumentChecklist::default();

        assert!(!checklist.has_selection());
        checklist.set("bol", true);
        checklist.set("pod", true);

        assert!(checklist.has_selection());
        assert_eq!(
            starter_required_documents(&checklist),
            vec!["bol".to_string(), "pod".to_string()]
        );
        assert_eq!(
            starter_document_checklist_field_value(&checklist),
            "BOL, POD"
        );

        let legacy = starter_document_checklist_from_text("BOL; rate con\nscale ticket");
        assert_eq!(
            starter_required_documents(&legacy),
            vec![
                "bol".to_string(),
                "rate_confirmation".to_string(),
                "scale_ticket".to_string(),
            ]
        );
    }

    #[test]
    fn starter_document_checklist_reads_legacy_saved_drafts_and_new_shape() {
        let legacy_json = r#"{"required_docs":"BOL, POD"}"#;
        let new_json = r#"{"required_docs":{"bol":true,"pod":true,"scale_ticket":false}}"#;

        let legacy: StarterTmsDraft = serde_json::from_str(legacy_json).expect("legacy draft");
        let current: StarterTmsDraft = serde_json::from_str(new_json).expect("current draft");

        assert_eq!(
            starter_required_documents(&legacy.required_docs),
            vec!["bol".to_string(), "pod".to_string()]
        );
        assert_eq!(
            starter_required_documents(&current.required_docs),
            vec!["bol".to_string(), "pod".to_string()]
        );
    }

    #[test]
    fn starter_freight_packet_uses_checked_documents_and_subscribed_company() {
        let mut draft = valid_starter_draft();
        draft.required_docs = StarterDocumentChecklist::default();
        draft.required_docs.set("bol", true);
        draft.required_docs.set("pod", true);
        draft.required_docs.set("hazmat_certification", true);
        let documents = starter_freight_packet_documents(&draft.required_docs);

        assert_eq!(
            documents
                .iter()
                .map(|document| document.title)
                .collect::<Vec<_>>(),
            vec!["BOL", "POD", "Hazmat certification"]
        );
        assert!(documents
            .iter()
            .all(|document| document.subscribed_company_required));
        assert!(!documents
            .iter()
            .any(|document| document.title == "Rate confirmation"));
        assert_eq!(
            starter_freight_packet_company_name(" Saber Tech Inc. "),
            "Saber Tech Inc."
        );
        assert_eq!(
            starter_freight_packet_company_name(" "),
            "Subscribed company"
        );
        assert_eq!(
            starter_freight_packet_reference(&draft),
            draft.load_reference
        );
        assert!(!starter_freight_packet_export_disabled(&draft));
    }

    #[test]
    fn starter_legal_freight_packet_populates_real_document_sections() {
        let routes = include_str!("../../../apiroutes.md");
        let mut draft = valid_starter_draft();
        draft.required_docs = StarterDocumentChecklist::default();
        draft.required_docs.set("bol", true);
        draft.required_docs.set("rate_confirmation", true);
        draft.required_docs.set("hazmat_certification", true);
        draft.mileage = StarterMileageDraft {
            estimated_miles: Some("100.0".to_string()),
            ..draft.mileage
        };
        let settings = sample_starter_settings_response();
        let mut rates = StarterRatesResponse::default();
        rates.configuration = StarterBrokerRateConfiguration {
            pricing_mode: "minimum_plus_mileage".to_string(),
            currency: "USD".to_string(),
            linehaul_rate_cents_per_mile: 300,
            minimum_charge_cents: 50000,
            fuel_surcharge_basis_points: 1000,
            accessorial_policy: "approval_required".to_string(),
            quote_expiration_days: 7,
            rate_confirmation_required: true,
            customer_quote_terms: Some("Rate valid for seven calendar days.".to_string()),
        };

        let documents =
            starter_legal_freight_packet_documents(&draft, "Saber Logistics", &settings, &rates);

        let bol = documents
            .iter()
            .find(|document| document.kind == "bol")
            .expect("BOL document");
        assert!(starter_packet_document_text(bol).contains("Bill of Lading"));
        assert!(starter_packet_document_text(bol).contains("Shipper / pickup"));
        assert!(starter_packet_document_text(bol).contains("Consignee / delivery"));
        assert!(starter_packet_document_text(bol).contains("Carrier / driver signature"));
        assert!(starter_packet_document_text(bol).contains("OS&D / exceptions"));

        let rate_confirmation = documents
            .iter()
            .find(|document| document.kind == "rate_confirmation")
            .expect("rate confirmation document");
        let rate_text = starter_packet_document_text(rate_confirmation);
        assert!(rate_text.contains("Carrier Rate Confirmation"));
        assert!(rate_text.contains("Saber Logistics LLC"));
        assert!(rate_text.contains("MC-123456"));
        assert!(rate_text.contains("$550.00"));
        assert!(rate_text.contains("Carrier acceptance"));
        assert!(rate_text.contains("No double brokering"));
        assert!(rate_text.contains("Rate valid for seven calendar days."));

        let hazmat = documents
            .iter()
            .find(|document| document.kind == "hazmat_certification")
            .expect("hazmat document");
        let hazmat_text = starter_packet_document_text(hazmat);
        assert!(hazmat_text.contains("UN/NA number"));
        assert!(hazmat_text.contains("Proper shipping name"));
        assert!(hazmat_text.contains("Emergency response phone"));
        assert_eq!(hazmat.completion_state, "blocked_until_completed");
        assert!(routes.contains("Starter Legal Freight Packet route/shell contract"));
        assert!(routes.contains("Bill of Lading includes shipment parties"));
        assert!(routes.contains("Carrier Rate Confirmation includes broker legal identity"));
        assert!(routes.contains("hazmat certification pages fail closed"));
    }

    #[test]
    fn starter_legal_freight_packet_marks_cross_border_customs_readiness() {
        let mut draft = valid_starter_draft();
        draft.pickup_location = "Buffalo, NY, USA".to_string();
        draft.dropoff_location = "Toronto, ON, Canada".to_string();
        draft.required_docs = StarterDocumentChecklist::default();
        draft.required_docs.set("bol", true);
        draft.required_docs.set("pod", true);
        let documents = starter_legal_freight_packet_documents(
            &draft,
            "Saber Logistics",
            &sample_starter_settings_response(),
            &StarterRatesResponse::default(),
        );
        let cover = starter_freight_packet_cover_sections(
            &draft,
            "Saber Logistics",
            &sample_starter_settings_response(),
            &StarterRatesResponse::default(),
            &documents,
        );
        let cover_text = starter_packet_sections_text(&cover);

        assert!(cover_text.contains("Cross-border readiness"));
        assert!(cover_text.contains("Commercial invoice"));
        assert!(cover_text.contains("Customs broker"));
        assert!(cover_text.contains("PARS/PAPS or entry reference"));
        assert!(cover_text.contains("Canada"));
    }

    #[test]
    fn starter_freight_packet_blocks_export_until_documents_are_checked() {
        let mut draft = valid_starter_draft();
        draft.required_docs = StarterDocumentChecklist::default();

        assert!(starter_freight_packet_documents(&draft.required_docs).is_empty());
        assert!(starter_freight_packet_export_disabled(&draft));
        assert_eq!(
            starter_freight_packet_empty_copy(&draft.required_docs),
            "Select required documents to build the freight packet."
        );
    }

    #[test]
    fn starter_draft_captures_autocomplete_selection_and_mileage_state() {
        let pickup_suggestions = vec![StarterPlaceSuggestion {
            place_id: "pickup-place".to_string(),
            description: "Dallas, TX, USA".to_string(),
            main_text: "Dallas".to_string(),
            secondary_text: "TX, USA".to_string(),
        }];
        let dropoff_suggestions = vec![StarterPlaceSuggestion {
            place_id: "dropoff-place".to_string(),
            description: "Austin, TX, USA".to_string(),
            main_text: "Austin".to_string(),
            secondary_text: "TX, USA".to_string(),
        }];
        let mut draft = StarterTmsDraft::default();

        starter_update_draft_field(
            &mut draft,
            "pickup_location",
            "Dallas, TX, USA".to_string(),
            &pickup_suggestions,
        );
        starter_update_draft_field(
            &mut draft,
            "dropoff_location",
            "Austin, TX, USA".to_string(),
            &dropoff_suggestions,
        );

        assert_eq!(
            draft
                .pickup_selection
                .as_ref()
                .map(|selection| selection.place_id.as_str()),
            Some("pickup-place")
        );
        assert_eq!(
            draft
                .dropoff_selection
                .as_ref()
                .map(|selection| selection.place_id.as_str()),
            Some("dropoff-place")
        );
        assert_eq!(draft.mileage.label, "Ready for mileage estimate");
        assert!(draft.mileage.ready_for_estimate);
        assert!(!draft.mileage.uses_fake_mileage);
    }

    #[test]
    fn starter_draft_storage_key_is_company_and_user_scoped() {
        let first_user = TmsShellUser {
            id: Some("11111111-1111-1111-1111-111111111111".to_string()),
            email: Some("first@saber.example".to_string()),
            display_name: Some("First User".to_string()),
            company_name: Some("Acme Logistics".to_string()),
        };
        let second_user = TmsShellUser {
            id: Some("22222222-2222-2222-2222-222222222222".to_string()),
            email: Some("second@saber.example".to_string()),
            display_name: Some("Second User".to_string()),
            company_name: Some("Acme Logistics".to_string()),
        };
        let other_company_user = TmsShellUser {
            id: Some("11111111-1111-1111-1111-111111111111".to_string()),
            email: Some("first@saber.example".to_string()),
            display_name: Some("First User".to_string()),
            company_name: Some("Beta Freight".to_string()),
        };

        let first_key = starter_tms_draft_storage_key(Some(&first_user));
        let second_key = starter_tms_draft_storage_key(Some(&second_user));
        let other_company_key = starter_tms_draft_storage_key(Some(&other_company_user));

        assert_ne!(first_key, second_key);
        assert_ne!(first_key, other_company_key);
        assert!(first_key.contains("acme_logistics"));
        assert!(first_key.contains("11111111"));
    }

    #[test]
    fn starter_draft_review_rows_show_real_empty_state_without_demo_rows() {
        let mut draft = StarterTmsDraft::default();
        starter_update_draft_field(&mut draft, "customer_name", "Acme Foods".to_string(), &[]);

        let rows = starter_review_rows(&draft);

        assert!(rows.contains(&("Customer", "Acme Foods".to_string())));
        assert!(rows.contains(&("Reference", "Not added".to_string())));
        assert!(!rows
            .iter()
            .any(|(_, value)| value.contains("Demo") || value.contains("Sample")));
    }

    #[test]
    fn starter_draft_save_uses_local_storage_not_load_create_api() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let save_section = production_source
            .split("fn save_starter_tms_draft")
            .nth(1)
            .and_then(|section| section.split("fn clear_starter_tms_draft").next())
            .expect("save draft section");

        assert!(production_source.contains("write_starter_tms_draft"));
        assert!(production_source.contains("local_storage"));
        assert!(!save_section.contains("Request::post"));
        assert!(!save_section.contains("idempotency-key"));
        assert!(!save_section.contains("x-sabertms-csrf"));
    }

    fn valid_starter_draft() -> StarterTmsDraft {
        let pickup_suggestions = vec![StarterPlaceSuggestion {
            place_id: "pickup-place".to_string(),
            description: "Dallas, TX, USA".to_string(),
            main_text: "Dallas".to_string(),
            secondary_text: "TX, USA".to_string(),
        }];
        let dropoff_suggestions = vec![StarterPlaceSuggestion {
            place_id: "dropoff-place".to_string(),
            description: "Austin, TX, USA".to_string(),
            main_text: "Austin".to_string(),
            secondary_text: "TX, USA".to_string(),
        }];
        let mut draft = StarterTmsDraft::default();

        for (field_id, value, suggestions) in [
            (
                "customer_name",
                "Acme Foods",
                &[] as &[StarterPlaceSuggestion],
            ),
            ("customer_contact", "ops@acme.test", &[]),
            ("load_reference", "PO-42", &[]),
            (
                "pickup_location",
                "Dallas, TX, USA",
                pickup_suggestions.as_slice(),
            ),
            ("pickup_date", "2026-06-18", &[]),
            (
                "dropoff_location",
                "Austin, TX, USA",
                dropoff_suggestions.as_slice(),
            ),
            ("delivery_date", "2026-06-19", &[]),
            ("equipment", "Reefer", &[]),
            ("commodity", "Produce", &[]),
            ("weight", "41,000 lb", &[]),
            ("required_docs", "BOL, POD", &[]),
        ] {
            starter_update_draft_field(&mut draft, field_id, value.to_string(), suggestions);
        }
        draft.mileage = starter_mileage_success_draft(&StarterPlaceDistanceResponse {
            miles: 200.0,
            meters: 321_869,
            distance_text: "200 mi".to_string(),
            duration_text: Some("3 hours 5 mins".to_string()),
            provider: "google_routes".to_string(),
        })
        .expect("valid mileage");

        draft
    }

    #[test]
    fn starter_create_payload_maps_valid_draft_to_load_create_contract() {
        let mut draft = valid_starter_draft();
        draft.selected_rate_snapshot = Some(StarterSelectedRateSnapshot {
            immutable_rate_id: "rate_123".to_string(),
            version: Some(7),
            pricing_snapshot: StarterSelectedRatePricingSnapshot {
                sell_amount: Some("2450.00".to_string()),
                currency: Some("USD".to_string()),
                cost_amount: Some("2100.00".to_string()),
                margin_amount: Some("350.00".to_string()),
                margin_percent: Some("14.3".to_string()),
            },
            effective_window: StarterSelectedRateEffectiveWindow {
                effective_date: Some("2026-06-01".to_string()),
                expiration_date: Some("2026-06-30".to_string()),
            },
            accessorial_reference: Some("Accessorials included".to_string()),
            fuel_reference: Some("Fuel indexed".to_string()),
            selected_actor: "Ops Lead".to_string(),
            selected_at: "2026-06-24T12:00:00Z".to_string(),
            source: Some("contract rate card".to_string()),
            rate_type: Some("Contract".to_string()),
            carrier_name: Some("Northwind Logistics".to_string()),
            effective_status: Some("active".to_string()),
            approval_state: Some("approved".to_string()),
            conflict_warning: Some("No conflict warning".to_string()),
            replacement_warning: Some("Replacement not scheduled".to_string()),
            origin: "Dallas, TX, USA".to_string(),
            destination: "Austin, TX, USA".to_string(),
        });
        let payload = starter_load_create_payload(&draft).expect("create payload");
        let payload_json = serde_json::to_value(&payload).expect("payload json");

        assert_eq!(payload.load_number, "PO-42");
        assert_eq!(payload.status, "entered");
        assert_eq!(payload.customer.as_deref(), Some("Acme Foods"));
        assert_eq!(payload.customer_contact.as_deref(), Some("ops@acme.test"));
        assert_eq!(payload.origin.as_deref(), Some("Dallas, TX, USA"));
        assert_eq!(payload.destination.as_deref(), Some("Austin, TX, USA"));
        assert_eq!(payload.pickup_at.as_deref(), Some("2026-06-18T00:00:00Z"));
        assert_eq!(payload.delivery_at.as_deref(), Some("2026-06-19T00:00:00Z"));
        assert_eq!(
            payload.references.as_deref(),
            Some(&["PO-42".to_string()][..])
        );
        assert_eq!(payload.equipment_type.as_deref(), Some("Reefer"));
        assert_eq!(payload.weight_lbs, Some(41000));
        assert_eq!(
            payload.required_documents.as_deref(),
            Some(&["bol".to_string(), "pod".to_string()][..])
        );
        assert_eq!(payload.document_upload_required, Some(false));
        assert_eq!(payload.source_mode.as_deref(), Some("blank"));
        assert_eq!(payload.source_label.as_deref(), Some("Starter TMS /tms"));
        assert_eq!(payload.source_already_created, Some(false));
        let rate_snapshot = payload
            .selected_rate_snapshot
            .as_ref()
            .expect("selected rate snapshot");
        assert_eq!(rate_snapshot.immutable_rate_id, "rate_123");
        assert_eq!(rate_snapshot.version, Some(7));
        assert_eq!(
            rate_snapshot.pricing_snapshot.sell_amount.as_deref(),
            Some("2450.00")
        );
        assert_eq!(
            rate_snapshot.effective_window.expiration_date.as_deref(),
            Some("2026-06-30")
        );
        assert_eq!(rate_snapshot.selected_actor, "Ops Lead");
        assert_eq!(rate_snapshot.selected_at, "2026-06-24T12:00:00Z");
        assert_eq!(
            payload_json
                .pointer("/selected_rate_snapshot/immutable_rate_id")
                .and_then(Value::as_str),
            Some("rate_123")
        );
        assert_eq!(payload_json.get("company_name"), None);
        assert_eq!(payload_json.get("company"), None);
        assert_eq!(payload_json.get("stloads_state"), None);
        assert!(!payload_json.to_string().contains("publish"));
    }

    #[test]
    fn starter_create_requires_valid_draft_and_preserves_failure_draft() {
        let mut draft = valid_starter_draft();
        let original = draft.clone();

        assert!(starter_load_create_payload(&draft).is_some());
        starter_update_draft_field(&mut draft, "customer_contact", String::new(), &[]);
        assert!(starter_load_create_payload(&draft).is_none());
        assert!(starter_validation_issues(&draft).iter().any(|issue| {
            issue.field_id == Some("customer_contact")
                && issue.severity == StarterValidationSeverity::Blocker
        }));

        for status in [400, 401, 402, 403, 409, 429, 500, 503] {
            let notice = starter_load_create_failure_notice(status);
            assert_eq!(notice.kind, StarterDraftNoticeKind::Error);
            assert!(!notice.message.contains("/api/"));
            assert!(!notice.message.contains("/loads"));
            assert!(!notice.message.contains("price"));
            assert!(!notice.message.contains("Stripe"));
            assert!(!notice.message.contains("stack"));
            assert!(!notice.message.contains("SQL"));
        }
        assert_eq!(original, valid_starter_draft());
    }

    #[test]
    fn starter_subscription_routes_are_backend_only_without_secret_or_price_copy() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let create_required = starter_load_create_failure_notice(402);

        assert_eq!(
            STARTER_TMS_ENTITLEMENT_ROUTE,
            "/api/starter-tms/entitlement"
        );
        assert_eq!(
            STARTER_TMS_CHECKOUT_ROUTE,
            "/api/starter-tms/billing/checkout"
        );
        assert_eq!(
            STARTER_TMS_BILLING_PORTAL_ROUTE,
            "/api/starter-tms/billing/portal"
        );
        assert!(create_required.message.contains("Saber Launch access"));
        assert!(!create_required.message.contains("price"));
        assert!(!create_required.message.contains("Stripe"));
        assert!(!production_source.contains("STRIPE_SECRET_KEY"));
        assert!(!production_source.contains("STRIPE_STARTER_PRICE_ID"));
        assert!(!production_source.contains("price_"));
        assert!(!production_source.contains("sk_live_") && !production_source.contains("sk_test_"));
    }

    #[test]
    fn starter_create_request_uses_csrf_idempotency_and_blocks_duplicates() {
        let mut draft = valid_starter_draft();
        let settings = sample_starter_settings_response();
        let headers = starter_load_create_headers(&draft);
        let first_key = starter_load_create_idempotency_key(&draft);
        let repeated_key = starter_load_create_idempotency_key(&draft);

        assert!(headers.contains(&(
            STARTER_LOAD_CREATE_CSRF_HEADER,
            STARTER_LOAD_CREATE_CSRF_TOKEN.to_string()
        )));
        assert!(headers.contains(&(STARTER_LOAD_CREATE_IDEMPOTENCY_HEADER, first_key.clone())));
        assert_eq!(first_key, repeated_key);
        assert!(first_key.starts_with("starter-tms-create:"));
        assert!(!first_key.contains("PO-42"));

        assert!(!starter_load_create_action_disabled(
            &draft,
            StarterLoadCreateState::Idle,
            &settings,
            StarterSettingsState::Ready,
        ));
        assert!(starter_load_create_action_disabled(
            &draft,
            StarterLoadCreateState::Submitting,
            &settings,
            StarterSettingsState::Ready,
        ));
        assert!(starter_load_create_action_disabled(
            &draft,
            StarterLoadCreateState::Created,
            &settings,
            StarterSettingsState::Ready,
        ));
        assert_eq!(
            starter_submit_label(
                &draft,
                StarterLoadCreateState::Submitting,
                &settings,
                StarterSettingsState::Ready,
            ),
            "Creating load"
        );
        assert_eq!(
            starter_submit_label(
                &draft,
                StarterLoadCreateState::Created,
                &settings,
                StarterSettingsState::Ready,
            ),
            "Load created"
        );

        let mut blocked_settings = settings.clone();
        blocked_settings.readiness.can_create_load = false;
        blocked_settings.readiness.blockers = vec!["mc_number_required".to_string()];
        assert!(starter_load_create_action_disabled(
            &draft,
            StarterLoadCreateState::Idle,
            &blocked_settings,
            StarterSettingsState::Ready,
        ));
        assert_eq!(
            starter_submit_label(
                &draft,
                StarterLoadCreateState::Idle,
                &blocked_settings,
                StarterSettingsState::Ready,
            ),
            "Complete broker validation"
        );

        starter_update_draft_field(&mut draft, "load_reference", "PO-43".to_string(), &[]);
        assert_ne!(first_key, starter_load_create_idempotency_key(&draft));
    }

    #[test]
    fn starter_observability_event_contract_covers_batch_07_events() {
        let names = starter_observability_event_names();
        for required in [
            "draft_save",
            "draft_save_failure",
            "draft_clear",
            "draft_discard_cancelled",
            "validation_summary",
            "validation_blocked",
            "mileage_estimate_attempt",
            "mileage_estimate_success",
            "mileage_estimate_failure",
            "create_load_attempt",
            "create_load_success",
            "create_load_failure",
            "subscription_denial",
            "place_autocomplete_failure",
            "mileage_provider_failure",
        ] {
            assert!(
                names.contains(&required),
                "missing Starter observability event {required}"
            );
        }

        let metadata = starter_observability_metadata(&[
            ("status_code", json!(402)),
            ("status_class", json!("client_error")),
            ("field_id", json!("pickup_location")),
            ("customer_name", json!("Acme Foods")),
            ("route_url", json!("/api/places/distance?origin=Dallas")),
            ("provider_payload", json!({"secret": "raw"})),
        ]);
        let correlation_id =
            starter_observability_correlation_id("subscription_denial", "safe-seed");
        let payload = starter_observability_payload(
            "subscription_denial",
            "create_load",
            Some("subscription_required"),
            correlation_id.clone(),
            metadata,
        );
        let idempotency_key = starter_observability_idempotency_key(&payload);
        let payload_json = serde_json::to_string(&payload).expect("payload json");

        assert_eq!(
            STARTER_TMS_OBSERVABILITY_ROUTE,
            "/api/starter-tms/observability/events"
        );
        assert_eq!(STARTER_TMS_OBSERVABILITY_CSRF_TOKEN, "starter-tms.v1");
        assert!(correlation_id.starts_with("starter-tms:subscription_denial:"));
        assert!(idempotency_key.starts_with("starter-observability:subscription_denial:"));
        assert!(payload_json.contains("subscription_required"));
        assert!(payload_json.contains("pickup_location"));
        assert!(!payload_json.contains("Acme Foods"));
        assert!(!payload_json.contains("/api/places"));
        assert!(!payload_json.contains("provider_payload"));
        assert!(!payload_json.contains("raw"));
    }

    #[test]
    fn starter_observability_is_customer_safe_and_diagnostics_are_admin_only() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let routes = include_str!("../../../apiroutes.md");

        for required in [
            "emit_starter_observability_event",
            "emit_starter_validation_blocked",
            "emit_starter_validation_summary",
            "place_autocomplete_failure",
            "mileage_provider_failure",
            "create_load_failure",
            "subscription_denial",
        ] {
            assert!(
                production_source.contains(required),
                "Starter observability source missing {required}"
            );
        }
        assert!(routes.contains("Starter TMS Batch 07 route contract"));
        assert!(routes.contains("POST /api/starter-tms/observability/events"));
        assert!(routes.contains("GET /api/starter-tms/observability/diagnostics"));
        assert!(!production_source.contains("/observability/diagnostics"));
        assert!(!production_source.contains("SABERTECH_ADMIN_ACCESS"));
        assert!(!production_source.contains("raw_payloads_included"));
    }

    #[test]
    fn starter_batch_08_freeze_accessibility_and_responsive_contract_is_logged() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let styles = include_str!("../../../frontend/styles.css");
        let routes = include_str!("../../../apiroutes.md");
        let freeze = include_str!("../../../docs/starter-tms-scope-freeze.md");
        let script = include_str!("../../../scripts/starter-tms-scope-freeze-check.ps1");
        let package = include_str!("../../../package.json");

        for required in [
            "role=\"navigation\"",
            "aria-label=\"Saber TMS product modules\"",
            "aria-label=\"New load wizard steps\"",
            "aria-pressed",
            "aria-current",
            "aria-live",
            "aria-busy",
            "aria-invalid",
            "aria-describedby",
            "STARTER_TMS_PANEL_HEADING_ID",
            "STARTER_TMS_VALIDATION_SUMMARY_ID",
            "STARTER_TMS_MILEAGE_STATUS_ID",
            "Recovered saved draft on this device.",
        ] {
            assert!(
                production_source.contains(required),
                "Starter accessibility source missing {required}"
            );
        }

        for required in [
            ".tms-shell-page :focus-visible",
            "scroll-margin-top",
            "overflow-wrap: anywhere",
            "touch-action: manipulation",
            "@media (max-width: 1100px)",
            "@media (max-width: 820px)",
            "@media (max-width: 520px)",
            "@media (prefers-reduced-motion: reduce)",
        ] {
            assert!(
                styles.contains(required),
                "Starter responsive/accessibility CSS missing {required}"
            );
        }

        for required in [
            "Starter TMS scope freeze",
            "docs/starter-tms-scope-freeze.md",
            "scripts/starter-tms-scope-freeze-check.ps1",
            "GET /api/auth/session",
            "POST /api/auth/logout",
            "GET /api/places/autocomplete",
            "GET /api/places/distance",
            "POST /api/loadboard/loads",
            "Deferred non-Starter features",
        ] {
            assert!(
                routes.contains(required) || freeze.contains(required),
                "Starter freeze evidence missing {required}"
            );
        }

        assert!(script.contains("Starter TMS scope freeze check passed."));
        assert!(package.contains("test:starter-tms:freeze"));
        assert!(!production_source.contains("/observability/diagnostics"));
        assert!(!production_source.contains("sabertech.admin.access"));
    }

    #[test]
    fn starter_create_success_state_is_customer_safe_without_hidden_route() {
        let load = StarterCreatedLoad {
            id: "11111111-1111-1111-1111-111111111111".to_string(),
            load_number: "PO-42".to_string(),
            status: "entered".to_string(),
        };
        let notice = starter_load_create_success_notice(&load);
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);

        assert_eq!(notice.kind, StarterDraftNoticeKind::Success);
        assert!(notice.message.contains("PO-42"));
        assert!(notice.message.contains("11111111"));
        assert!(notice.message.contains("Saber Launch shell"));
        assert!(notice.message.contains("Created"));
        assert!(!notice.message.contains("entered"));
        assert!(!notice.message.contains("/loads"));
        assert!(!notice.message.contains("Feature Library"));
        assert!(!notice.message.contains("STLoads"));
        assert!(production_source.contains(STARTER_LOAD_CREATE_ROUTE));
        assert!(!production_source.contains("href=\"/loads"));
        assert!(!production_source.contains("navigate(\"/loads"));
    }

    #[test]
    fn starter_load_summary_contract_is_customer_safe_and_logged() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let routes = include_str!("../../../apiroutes.md");
        let item = StarterLoadSummaryItem {
            id: "11111111-1111-1111-1111-111111111111".to_string(),
            load_number: "PO-42".to_string(),
            status: "Created".to_string(),
            draft_status: "created".to_string(),
            pickup_summary: "Dallas, TX, USA".to_string(),
            dropoff_summary: "Austin, TX, USA".to_string(),
            customer_reference: "REF-42".to_string(),
            created_at: "2026-06-18T14:15:00Z".to_string(),
            next_action:
                "Continue from this Saber Launch shell while your load workspace is prepared."
                    .to_string(),
        };
        let response = StarterLoadSummaryResponse {
            source: "starter_tms".to_string(),
            customer_route: "/tms".to_string(),
            empty: false,
            loads: vec![item],
        };
        let payload = serde_json::to_string(&response).expect("summary json");

        assert_eq!(STARTER_LOAD_SUMMARY_ROUTE, "/api/starter-tms/load-summary");
        assert_eq!(
            starter_load_summary_state_for_response(&response),
            StarterLoadSummaryState::Ready
        );
        assert_eq!(starter_customer_safe_load_status("entered"), "Created");
        assert_eq!(starter_load_summary_count_label(1), "1 created load");
        assert_eq!(
            starter_load_summary_state_for_response(&StarterLoadSummaryResponse {
                empty: true,
                ..StarterLoadSummaryResponse::default()
            }),
            StarterLoadSummaryState::Empty
        );
        assert!(production_source.contains("fetch_starter_load_summary"));
        assert!(production_source.contains("starter_load_summary_view"));
        assert!(routes.contains("Starter TMS Batch 09 route contract"));
        assert!(routes.contains("GET /api/starter-tms/load-summary"));
        assert!(routes.contains("customer_route: /tms"));

        for forbidden in [
            "/loads",
            "margin",
            "cost",
            "carrier-only",
            "provider_payload",
            "Feature Library",
            "source_label",
            "company_name",
            "SABERTECH_ADMIN_ACCESS",
        ] {
            assert!(
                !payload.contains(forbidden),
                "summary payload leaked {forbidden}: {payload}"
            );
        }
        assert!(!production_source.contains("href=\"/loads"));
        assert!(!production_source.contains("navigate(\"/loads"));
    }

    #[test]
    fn starter_status_lifecycle_contract_is_read_only_customer_safe_and_logged() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let routes = include_str!("../../../apiroutes.md");
        let item = StarterLoadStatusItem {
            id: "22222222-2222-2222-2222-222222222222".to_string(),
            load_number: "PO-84".to_string(),
            customer_reference: "REF-84".to_string(),
            lifecycle_state: "in_progress".to_string(),
            status: "In progress".to_string(),
            read_only: true,
            mutation_state: "read_only_deferred".to_string(),
            next_action: "The shipment is moving through the planned workflow.".to_string(),
            support_next_step: "Contact support with the customer reference for shipment updates."
                .to_string(),
            audit_evidence: "company_scoped_starter_load_created_event".to_string(),
            updated_at: "2026-06-18T15:30:00Z".to_string(),
            created_at: "2026-06-18T14:15:00Z".to_string(),
        };
        let response = StarterLoadStatusesResponse {
            source: "starter_tms".to_string(),
            customer_route: "/tms".to_string(),
            mutation_allowed: false,
            mutation_state: "read_only_deferred".to_string(),
            empty: false,
            statuses: vec![item],
        };
        let payload = serde_json::to_string(&response).expect("status json");

        assert_eq!(
            STARTER_LOAD_STATUSES_ROUTE,
            "/api/starter-tms/load-statuses"
        );
        assert_eq!(
            starter_load_statuses_state_for_response(&response),
            StarterLoadStatusesState::Ready
        );
        assert_eq!(starter_load_statuses_count_label(1), "1 status record");
        assert_eq!(
            starter_customer_safe_lifecycle_state("dispatched"),
            "in_progress"
        );
        assert_eq!(
            starter_customer_safe_load_status("internal_accounting_hold"),
            "Created"
        );
        assert_eq!(starter_status_lifecycle_badge("in_progress"), "In progress");
        assert!(production_source.contains("fetch_starter_load_statuses"));
        assert!(production_source.contains("starter_load_status_lifecycle_view"));
        assert!(routes.contains("Starter TMS Batch 10 route contract"));
        assert!(routes.contains("GET /api/starter-tms/load-statuses"));
        assert!(routes.contains("read_only_deferred"));

        for forbidden in [
            "/loads",
            "/api/loadboard",
            "dispatch",
            "accounting",
            "carrier-only",
            "provider_payload",
            "STLoads",
            "source_label",
            "company_name",
            "margin",
            "cost",
            "mutation_route",
        ] {
            assert!(
                !payload.contains(forbidden),
                "Starter status payload leaked {forbidden}: {payload}"
            );
        }
        assert!(!production_source.contains("href=\"/loads"));
        assert!(!production_source.contains("navigate(\"/loads"));
    }

    fn sample_starter_settings_response() -> StarterSettingsResponse {
        StarterSettingsResponse {
            source: "starter_tms".to_string(),
            customer_route: "/tms".to_string(),
            account: StarterAccountSettings {
                display_name: "Ops Lead".to_string(),
                email: "ops@saber.example".to_string(),
                phone: Some("+1 555 0100".to_string()),
                password_management_state: "not_enabled".to_string(),
            },
            company: StarterCompanySettings {
                company_display_name: "Saber Logistics".to_string(),
                primary_contact_name: Some("Ops Lead".to_string()),
                primary_contact_email: Some("ops@saber.example".to_string()),
                primary_contact_phone: Some("+1 555 0100".to_string()),
                billing_contact_name: Some("Billing".to_string()),
                billing_contact_email: Some("billing@saber.example".to_string()),
                billing_contact_phone: Some("+1 555 0110".to_string()),
            },
            broker_compliance: StarterBrokerComplianceSettings {
                legal_business_name: Some("Saber Logistics LLC".to_string()),
                mc_number: Some("MC-123456".to_string()),
                dot_number: Some("1234567".to_string()),
                broker_authority_status: "active".to_string(),
                boc3_filing_confirmed: true,
                fmcsa_profile_confirmed: true,
                kyc_certification_confirmed: true,
            },
            readiness: StarterBrokerReadiness {
                can_create_load: true,
                state: "ready".to_string(),
                blockers: Vec::new(),
                required_fields: vec![
                    "legal_business_name".to_string(),
                    "mc_number".to_string(),
                    "broker_authority_status".to_string(),
                    "boc3_filing_confirmed".to_string(),
                    "fmcsa_profile_confirmed".to_string(),
                    "kyc_certification_confirmed".to_string(),
                ],
            },
            notifications: StarterNotificationPreferences {
                load_created_email: true,
                status_update_email: true,
                support_updates_email: false,
            },
            session_controls: StarterSessionControls {
                sign_out_available: true,
                password_change_available: false,
                password_change_state: "not_enabled".to_string(),
            },
            billing: StarterBillingSettings {
                billing_contact_placeholder: true,
                stripe_customer_visible: false,
                plan_identifier_visible: false,
            },
            write_enabled: true,
            replayed: false,
            updated_at: Some("2026-06-18T16:00:00Z".to_string()),
        }
    }

    #[test]
    fn starter_settings_contract_is_customer_safe_and_logged() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let routes = include_str!("../../../apiroutes.md");
        let settings = sample_starter_settings_response();
        let payload = starter_settings_update_payload(&settings);
        let payload_json = serde_json::to_string(&payload).expect("settings payload");
        let response_json = serde_json::to_string(&settings).expect("settings response");

        assert_eq!(STARTER_SETTINGS_ROUTE, "/api/starter-tms/settings");
        assert_eq!(STARTER_SETTINGS_CSRF_TOKEN, "starter-tms.v1");
        assert_eq!(
            starter_settings_state_label(StarterSettingsState::Saving),
            "Saving"
        );
        assert_eq!(payload.account.display_name, "Ops Lead");
        assert_eq!(
            payload.company.primary_contact_email.as_deref(),
            Some("ops@saber.example")
        );
        assert_eq!(
            payload.broker_compliance.mc_number.as_deref(),
            Some("MC-123456")
        );
        assert_eq!(payload.broker_compliance.broker_authority_status, "active");
        assert!(settings.readiness.can_create_load);
        assert_eq!(
            starter_broker_readiness_blocker_label("mc_number_required"),
            "Enter MC number"
        );
        assert_eq!(payload.notifications.support_updates_email, false);
        assert!(starter_settings_update_blocker(&payload).is_none());
        assert!(starter_settings_idempotency_key(&payload).starts_with("starter-settings:"));
        assert!(production_source.contains("fetch_starter_settings"));
        assert!(production_source.contains("save_starter_settings"));
        assert!(production_source.contains("starter_settings_panel_view"));
        assert!(routes.contains("Starter TMS Batch 11 route contract"));
        assert!(routes.contains("GET /api/starter-tms/settings"));
        assert!(routes.contains("PATCH /api/starter-tms/settings"));
        assert!(routes.contains("starter_tms_settings_audit"));

        for forbidden in [
            "/api/admin/settings",
            "provider_credentials",
            "database_id",
            "permission",
            "Feature Library",
            "margin",
            "cost",
            "stripe_customer_id",
            "price_",
            "SABERTECH_ADMIN_ACCESS",
        ] {
            assert!(
                !payload_json.contains(forbidden) && !response_json.contains(forbidden),
                "Starter settings leaked {forbidden}"
            );
        }
        assert!(!production_source.contains("/api/admin/settings"));
        assert!(!production_source.contains("SABERTECH_ADMIN_ACCESS"));
    }

    #[test]
    fn starter_settings_validation_blocks_invalid_customer_values() {
        let mut settings = sample_starter_settings_response();
        let valid_payload = starter_settings_update_payload(&settings);
        let repeated_key = starter_settings_idempotency_key(&valid_payload);

        assert_eq!(
            repeated_key,
            starter_settings_idempotency_key(&valid_payload)
        );

        settings.account.display_name = " ".to_string();
        assert_eq!(
            starter_settings_update_blocker(&starter_settings_update_payload(&settings)),
            Some("Account name is required.")
        );

        settings = sample_starter_settings_response();
        settings.company.company_display_name = " ".to_string();
        assert_eq!(
            starter_settings_update_blocker(&starter_settings_update_payload(&settings)),
            Some("Company display name is required.")
        );

        settings = sample_starter_settings_response();
        settings.company.primary_contact_email = Some("bad email".to_string());
        assert_eq!(
            starter_settings_update_blocker(&starter_settings_update_payload(&settings)),
            Some("Contact emails must be valid email addresses.")
        );

        let mut invalid_payload = valid_payload.clone();
        invalid_payload.broker_compliance.mc_number = Some("M".to_string());
        assert_eq!(
            starter_settings_update_blocker(&invalid_payload),
            Some("MC number can use letters, numbers, or dashes.")
        );

        let mut invalid_payload = valid_payload.clone();
        invalid_payload.broker_compliance.dot_number = Some("DOT-ABC".to_string());
        assert_eq!(
            starter_settings_update_blocker(&invalid_payload),
            Some("DOT number must use digits only.")
        );

        let mut invalid_payload = valid_payload;
        invalid_payload.broker_compliance.broker_authority_status = "revoked".to_string();
        assert_eq!(
            starter_settings_update_blocker(&invalid_payload),
            Some("Broker authority status must be one of the listed choices.")
        );
    }

    #[test]
    fn starter_rates_contract_is_read_write_route_backed_and_customer_safe() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let routes = include_str!("../../../apiroutes.md");
        let response = StarterRatesResponse {
            source: "starter_tms".to_string(),
            customer_route: "/tms".to_string(),
            configuration: StarterBrokerRateConfiguration {
                pricing_mode: "minimum_plus_mileage".to_string(),
                currency: "USD".to_string(),
                linehaul_rate_cents_per_mile: 325,
                minimum_charge_cents: 92500,
                fuel_surcharge_basis_points: 1825,
                accessorial_policy: "approval_required".to_string(),
                quote_expiration_days: 14,
                rate_confirmation_required: true,
                customer_quote_terms: Some("Quote expires after acceptance window.".to_string()),
            },
            write_enabled: true,
            replayed: false,
            updated_at: Some("2026-06-19T12:00:00Z".to_string()),
            audit_evidence: "company_scoped_broker_rate_config".to_string(),
        };
        let payload = starter_rates_update_payload(&response);
        let payload_json = serde_json::to_string(&payload).expect("rates payload");

        assert_eq!(STARTER_RATES_ROUTE, "/api/starter-tms/rates");
        assert_eq!(STARTER_RATES_CSRF_TOKEN, "starter-tms.v1");
        assert_eq!(
            starter_rates_state_label(StarterRatesState::Saving),
            "Saving"
        );
        assert!(starter_rates_idempotency_key(&payload).starts_with("starter-rates:"));
        assert!(starter_rates_update_blocker(&payload).is_none());
        assert_eq!(starter_pricing_mode_label("manual_quote"), "Manual quote");
        assert_eq!(
            starter_accessorial_policy_label("pass_through"),
            "Pass through"
        );
        assert_eq!(starter_rates_feature_library_source().id, "rates");
        assert!(production_source.contains("fetch_starter_rates"));
        assert!(production_source.contains("save_starter_rates"));
        assert!(production_source.contains("starter_rates_panel_view"));
        assert!(routes.contains("GET /api/starter-tms/rates"));
        assert!(routes.contains("PATCH /api/starter-tms/rates"));

        for forbidden in [
            "/api/finance/rates",
            "finance.rates",
            "/rates",
            "margin",
            "cost",
            "stripe_customer_id",
            "price_",
            "provider_payload",
            "SABERTECH_ADMIN_ACCESS",
        ] {
            assert!(
                !payload_json.contains(forbidden),
                "Starter rates payload leaked {forbidden}"
            );
        }
    }

    #[test]
    fn starter_rates_quote_preview_uses_real_mileage_and_saved_configuration() {
        let mut draft = valid_starter_draft();
        draft.mileage = StarterMileageDraft {
            estimated_miles: Some("100.0".to_string()),
            ..draft.mileage
        };
        let config = StarterBrokerRateConfiguration {
            pricing_mode: "minimum_plus_mileage".to_string(),
            currency: "USD".to_string(),
            linehaul_rate_cents_per_mile: 300,
            minimum_charge_cents: 50000,
            fuel_surcharge_basis_points: 1000,
            accessorial_policy: "approval_required".to_string(),
            quote_expiration_days: 7,
            rate_confirmation_required: true,
            customer_quote_terms: None,
        };
        let miles = starter_rates_quote_miles(&draft).expect("miles");
        let linehaul = starter_rates_quote_linehaul_cents(&config, miles).expect("linehaul");
        let fuel = starter_rates_quote_fuel_cents(&config, linehaul);
        let total = starter_rates_quote_total_cents(&config, miles).expect("total");

        assert_eq!(miles, 100.0);
        assert_eq!(linehaul, 50000);
        assert_eq!(fuel, 5000);
        assert_eq!(total, 55000);
        assert_eq!(starter_money_label(total, "USD"), "$550.00");
        assert_eq!(starter_cents_input_value(325), "3.25");
        assert_eq!(starter_decimal_to_cents("3.25"), Some(325));
        assert_eq!(starter_percent_to_basis_points("18.25"), Some(1825));
    }

    #[test]
    fn starter_rates_validation_blocks_invalid_customer_values() {
        let mut response = StarterRatesResponse {
            write_enabled: true,
            ..StarterRatesResponse::default()
        };
        response.configuration.pricing_mode = "per_mile".to_string();
        response.configuration.linehaul_rate_cents_per_mile = 0;

        assert_eq!(
            starter_rates_update_blocker(&starter_rates_update_payload(&response)),
            Some("Add a per-mile linehaul rate.")
        );

        response.configuration.pricing_mode = "manual_quote".to_string();
        response.configuration.quote_expiration_days = 0;
        assert_eq!(
            starter_rates_update_blocker(&starter_rates_update_payload(&response)),
            Some("Quote expiration must be 1 to 90 days.")
        );
    }

    #[test]
    fn starter_new_load_rate_selector_uses_route_backed_active_approved_rates() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let routes = include_str!("../../../apiroutes.md");
        let mut draft = valid_starter_draft();
        draft.customer_name = "Acme Foods".to_string();
        draft.carrier_name = "Northwind Logistics".to_string();
        draft.pickup_location = "Dallas, TX".to_string();
        draft.dropoff_location = "Austin, TX".to_string();
        draft.pickup_date = "2026-06-18".to_string();
        draft.delivery_date = "2026-06-19".to_string();
        draft.mode = "truckload".to_string();
        draft.equipment = "Dry van".to_string();
        draft.service_level = "standard".to_string();
        draft.commodity = "Produce".to_string();
        draft.hazmat = true;

        let lookup_route = starter_new_load_rate_lookup_route(&draft, "Dallas Austin");

        assert_eq!(NEW_LOAD_RATE_LOOKUP_ROUTE, "/api/finance/rates");
        assert!(lookup_route.starts_with("/api/finance/rates?"));
        assert!(lookup_route.contains("effective_status=active"));
        assert!(lookup_route.contains("approval_state=approved"));
        assert!(lookup_route.contains("limit=25"));
        assert!(lookup_route.contains("customer=Acme%20Foods"));
        assert!(lookup_route.contains("carrier=Northwind%20Logistics"));
        assert!(lookup_route.contains("origin=Dallas%2C%20TX"));
        assert!(lookup_route.contains("destination=Austin%2C%20TX"));
        assert!(lookup_route.contains("lane=Dallas%2C%20TX%20Austin%2C%20TX"));
        assert!(lookup_route.contains("lane_direction=Dallas%2C%20TX-%3EAustin%2C%20TX"));
        assert!(lookup_route.contains("mode=truckload"));
        assert!(lookup_route.contains("equipment=Dry%20van"));
        assert!(lookup_route.contains("service_level=standard"));
        assert!(lookup_route.contains("commodity=Produce"));
        assert!(lookup_route.contains("hazmat=true"));
        assert!(lookup_route.contains("pickup_date=2026-06-18"));
        assert!(lookup_route.contains("delivery_date=2026-06-19"));
        assert!(lookup_route.contains("effective_on=2026-06-18"));
        assert!(lookup_route.contains("q=Dallas%20Austin"));
        let matching_rate = NewLoadRateOption {
            id: "rate_123".to_string(),
            customer_name: "Acme Foods".to_string(),
            carrier_name: Some("Northwind Logistics".to_string()),
            origin: "Dallas, TX".to_string(),
            destination: "Austin, TX".to_string(),
            equipment: Some("Dry van".to_string()),
            mode: Some("truckload".to_string()),
            service_level: Some("standard".to_string()),
            commodity: Some("Produce".to_string()),
            hazmat_allowed: Some(true),
            rate_type: Some("Contract".to_string()),
            sell_amount: Some("2450.00".to_string()),
            cost_amount: Some("2100.00".to_string()),
            margin_amount: Some("350.00".to_string()),
            margin_percent: Some("14.3".to_string()),
            currency: Some("USD".to_string()),
            effective_date: Some("2026-06-01".to_string()),
            expiration_date: Some("2026-06-30".to_string()),
            effective_status: Some("active".to_string()),
            approval_state: Some("approved".to_string()),
            version: Some(7),
            source: Some("contract rate card".to_string()),
            accessorial_indicator: Some("Accessorials included".to_string()),
            fuel_indicator: Some("Fuel indexed".to_string()),
            conflict_warning: Some("No conflict warning".to_string()),
            replacement_warning: Some("Replacement not scheduled".to_string()),
            ..NewLoadRateOption::default()
        };
        let expired_rate = NewLoadRateOption {
            effective_status: Some("expired".to_string()),
            ..matching_rate.clone()
        };
        let pending_rate = NewLoadRateOption {
            approval_state: Some("pending".to_string()),
            ..matching_rate.clone()
        };
        let cross_context_rate = NewLoadRateOption {
            destination: "Houston, TX".to_string(),
            ..matching_rate.clone()
        };
        assert!(starter_new_load_rate_matches_context(&matching_rate, &draft));
        assert!(!starter_new_load_rate_matches_context(&expired_rate, &draft));
        assert!(!starter_new_load_rate_matches_context(&pending_rate, &draft));
        assert!(!starter_new_load_rate_matches_context(&cross_context_rate, &draft));
        assert!(
            starter_new_load_rate_option_detail(&matching_rate)
                .contains("Contract | Dry van | truckload | standard")
        );
        assert!(
            starter_new_load_rate_pricing_context(&matching_rate)
                .contains("Sell 2450.00 USD | Cost 2100.00 | Margin 14.3%")
        );
        assert!(
            starter_new_load_rate_source_context(&matching_rate).contains("contract rate card")
        );
        assert!(
            starter_new_load_rate_indicators(&matching_rate)
                .contains("Accessorials included | Fuel indexed")
        );
        assert!(
            starter_new_load_rate_warning_context(&matching_rate)
                .contains("No conflict warning | Replacement not scheduled")
        );
        let snapshot = starter_selected_rate_snapshot(
            &matching_rate,
            "Ops Lead",
            "2026-06-24T12:00:00Z",
        )
        .expect("selected rate snapshot");
        assert_eq!(snapshot.immutable_rate_id, "rate_123");
        assert_eq!(snapshot.version, Some(7));
        assert_eq!(
            snapshot.pricing_snapshot.sell_amount.as_deref(),
            Some("2450.00")
        );
        assert_eq!(
            snapshot.effective_window.effective_date.as_deref(),
            Some("2026-06-01")
        );
        assert_eq!(
            snapshot.accessorial_reference.as_deref(),
            Some("Accessorials included")
        );
        assert_eq!(snapshot.fuel_reference.as_deref(), Some("Fuel indexed"));
        assert_eq!(snapshot.selected_actor, "Ops Lead");
        assert_eq!(snapshot.selected_at, "2026-06-24T12:00:00Z");
        assert_eq!(
            starter_new_load_selected_rate(&[matching_rate.clone()], Some("rate_123"))
                .map(|rate| rate.id),
            Some("rate_123".to_string())
        );
        let mut snapshot_draft = draft.clone();
        snapshot_draft.selected_rate_snapshot = Some(snapshot.clone());
        assert!(starter_selected_rate_submission_blocker(&snapshot_draft).is_none());
        let mut expired_snapshot_draft = snapshot_draft.clone();
        expired_snapshot_draft
            .selected_rate_snapshot
            .as_mut()
            .expect("snapshot")
            .effective_window
            .expiration_date = Some("2026-06-10".to_string());
        assert_eq!(
            starter_selected_rate_submission_blocker(&expired_snapshot_draft),
            Some("Refresh rates before creating the load; the selected rate is expired or outside the load dates.")
        );
        let mut stale_snapshot_draft = snapshot_draft.clone();
        stale_snapshot_draft.dropoff_location = "Houston, TX".to_string();
        assert_eq!(
            starter_selected_rate_submission_blocker(&stale_snapshot_draft),
            Some("Choose another rate before creating the load; the selected rate no longer matches this load draft.")
        );
        let mut replaced_snapshot_draft = snapshot_draft.clone();
        replaced_snapshot_draft
            .selected_rate_snapshot
            .as_mut()
            .expect("snapshot")
            .replacement_warning = Some("Superseded by rate_456".to_string());
        assert_eq!(
            starter_selected_rate_submission_blocker(&replaced_snapshot_draft),
            Some("Refresh rates before creating the load; the selected rate has a replacement or superseded warning.")
        );
        let mut conflicted_snapshot_draft = snapshot_draft.clone();
        conflicted_snapshot_draft
            .selected_rate_snapshot
            .as_mut()
            .expect("snapshot")
            .conflict_warning = Some("Lane conflict".to_string());
        assert_eq!(
            starter_selected_rate_submission_blocker(&conflicted_snapshot_draft),
            Some("Choose another rate before creating the load; the selected rate has a conflict warning.")
        );
        let mut denied_snapshot_draft = snapshot_draft.clone();
        denied_snapshot_draft
            .selected_rate_snapshot
            .as_mut()
            .expect("snapshot")
            .approval_state = Some("permission_denied".to_string());
        assert_eq!(
            starter_selected_rate_submission_blocker(&denied_snapshot_draft),
            Some("Choose another rate before creating the load; the selected rate is no longer approved for this user.")
        );
        assert_eq!(
            starter_selected_rate_safe_actions(false),
            vec!["Refresh rates", "Choose another rate", "Save draft"]
        );
        let handoff_rates = StarterRatesResponse {
            write_enabled: true,
            configuration: StarterBrokerRateConfiguration {
                currency: "USD".to_string(),
                ..StarterBrokerRateConfiguration::default()
            },
            ..StarterRatesResponse::default()
        };
        let handoff_payload = starter_new_load_rate_draft_handoff_payload(
            &snapshot_draft,
            &handoff_rates,
            "Ops Lead",
        )
        .expect("draft rate handoff payload");
        assert_eq!(NEW_LOAD_RATE_DRAFT_HANDOFF_ROUTE, "/api/finance/rates");
        assert_eq!(NEW_LOAD_RATE_DRAFT_HANDOFF_CSRF_TOKEN, "finance.v1");
        assert_eq!(handoff_payload.customer_name.as_deref(), Some("Acme Foods"));
        assert_eq!(handoff_payload.carrier_name.as_deref(), Some("Northwind Logistics"));
        assert_eq!(handoff_payload.origin.as_deref(), Some("Dallas, TX"));
        assert_eq!(handoff_payload.destination.as_deref(), Some("Austin, TX"));
        assert_eq!(handoff_payload.mode.as_deref(), Some("truckload"));
        assert_eq!(handoff_payload.equipment.as_deref(), Some("Dry van"));
        assert_eq!(handoff_payload.service_level.as_deref(), Some("standard"));
        assert_eq!(handoff_payload.sell_amount.as_deref(), Some("2450.00"));
        assert_eq!(handoff_payload.effective_date.as_deref(), Some("2026-06-18"));
        assert_eq!(handoff_payload.approval_state, "draft");
        assert_eq!(handoff_payload.effective_status, "draft");
        assert!(
            handoff_payload
                .notes
                .as_deref()
                .unwrap_or_default()
                .contains("New Load draft handoff from selected rate rate_123")
        );
        assert!(starter_new_load_rate_draft_handoff_idempotency_key(&handoff_payload)
            .starts_with("new-load-rate-draft:"));
        assert!(starter_new_load_rate_draft_handoff_blocker(
            &snapshot_draft,
            &handoff_rates
        )
        .is_none());
        assert_eq!(
            starter_new_load_rate_draft_handoff_blocker(
                &snapshot_draft,
                &StarterRatesResponse::default(),
            ),
            Some("Finance rate write permission is required.")
        );
        assert_eq!(
            starter_new_load_rate_selector_state_label(NewLoadRateSelectorState::Loading),
            "Loading rates"
        );
        assert_eq!(
            starter_new_load_rate_selector_state_label(NewLoadRateSelectorState::Denied),
            "Rate access denied"
        );
        assert_eq!(
            starter_new_load_rate_selector_state_label(NewLoadRateSelectorState::Stale),
            "Refresh rates"
        );
        assert_eq!(
            starter_new_load_rate_keyboard_hint(),
            "Type to search rates. Use Arrow Up and Arrow Down to move through results, Enter to choose, and Escape to clear."
        );
        assert_eq!(
            starter_new_load_rate_disposition_label(NewLoadRateDisposition::SelectedRate),
            "Use selected rate"
        );
        assert_eq!(
            starter_new_load_rate_disposition_label(NewLoadRateDisposition::NoMatchingRate),
            "No matching rate"
        );
        assert_eq!(
            starter_new_load_rate_disposition_label(NewLoadRateDisposition::SpotRateRequest),
            "Request/enter spot rate"
        );
        assert_eq!(
            starter_new_load_rate_disposition_audit_key(NewLoadRateDisposition::SpotRateRequest),
            "new_load_rate_spot_request"
        );
        assert!(starter_new_load_rate_can_use_selected(
            NewLoadRateSelectorState::Ready,
            Some("rate_123")
        ));
        assert!(!starter_new_load_rate_can_use_selected(
            NewLoadRateSelectorState::Ready,
            None
        ));
        assert!(!starter_new_load_rate_can_use_selected(
            NewLoadRateSelectorState::Denied,
            Some("rate_123")
        ));
        assert!(starter_new_load_rate_can_mark_no_match(
            NewLoadRateSelectorState::NoMatch
        ));
        assert!(!starter_new_load_rate_spot_entry_allowed(&StarterRatesResponse {
            write_enabled: true,
            ..StarterRatesResponse::default()
        }));
        assert!(
            starter_new_load_rate_disposition_status(
                Some(NewLoadRateDisposition::SpotRateRequest),
                None,
                false,
            )
            .contains("permissioned audited backend route")
        );

        for required in [
            "starter-new-load-rate-selector",
            "role=\"listbox\"",
            "role=\"option\"",
            "on:keydown",
            "fetch_new_load_rate_matches",
            "Request::get(&route)",
            "starter_new_load_rate_matches_context",
            "starter_new_load_rate_pricing_context",
            "starter_new_load_rate_restricted_financial_label",
            "starter_new_load_rate_source_context",
            "starter_new_load_rate_indicators",
            "starter_new_load_rate_warning_context",
            "starter-rate-disposition-actions",
            "starter_new_load_rate_can_use_selected",
            "starter_new_load_rate_can_mark_no_match",
            "starter_new_load_rate_spot_entry_allowed",
            "StarterSelectedRateSnapshot",
            "StarterSelectedRatePricingSnapshot",
            "StarterSelectedRateEffectiveWindow",
            "starter_selected_rate_snapshot",
            "starter_apply_selected_rate_snapshot",
            "starter_new_load_selected_rate",
            "starter_selected_rate_submission_blocker",
            "starter_selected_rate_safe_actions",
            "starter-rate-safety-actions",
            "NewLoadRateDraftHandoffState",
            "NewLoadRateDraftHandoffPayload",
            "starter_new_load_rate_draft_handoff_payload",
            "starter_new_load_rate_draft_handoff_blocker",
            "starter_new_load_rate_draft_handoff_idempotency_key",
            "save_new_load_rate_draft_handoff",
            "NEW_LOAD_RATE_DRAFT_HANDOFF_ROUTE",
            "x-sabertms-csrf",
            "finance.v1",
            "Save as draft rate",
            "Create rate from load",
            "Draft rate saved in Rates for review; it was not activated or approved.",
            "selected_rate_snapshot",
            "selected_rate_snapshot",
            "selected rate has a conflict warning",
            "selected rate has a replacement or superseded warning",
            "selected_rate_snapshot",
            "immutable_rate_id",
            "new_load_rate_spot_request",
            "GET /api/finance/rates?effective_status=active&approval_state=approved",
            "New Load Rate Task 3 route contract",
            "New Load Rate Task 4 route contract",
            "New Load Rate Task 5 route contract",
            "New Load Rate Task 6 route contract",
            "New Load Rate Task 7 route contract",
            "New Load Rate Task 8 acceptance route contract",
        ] {
            assert!(
                production_source.contains(required) || routes.contains(required),
                "missing New Load rate selector contract {required}"
            );
        }
    }

    #[test]
    fn starter_team_contract_is_single_user_without_invite_promises() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let routes = include_str!("../../../apiroutes.md");
        let response = StarterTeamResponse {
            source: "starter_tms".to_string(),
            customer_route: "/tms".to_string(),
            model: "single_user".to_string(),
            seat_limit: 1,
            active_user_count: 1,
            invite_enabled: false,
            invite_state: "not_available".to_string(),
            user: StarterTeamUser {
                display_name: "Ops Lead".to_string(),
                email: "ops@saber.example".to_string(),
                status: "active".to_string(),
                role_label: "Account owner".to_string(),
            },
            pending_invites: Vec::new(),
            disabled_users: Vec::new(),
            audit_evidence: "session_company_scoped_single_user_access".to_string(),
            support_next_step: "Use this account for Saber Launch access.".to_string(),
        };
        let payload = serde_json::to_string(&response).expect("team payload");

        assert_eq!(STARTER_TEAM_ROUTE, "/api/starter-tms/team");
        assert_eq!(starter_team_state_label(StarterTeamState::Ready), "Ready");
        assert_eq!(response.model, "single_user");
        assert!(!response.invite_enabled);
        assert_eq!(response.user.role_label, "Account owner");
        assert!(production_source.contains("fetch_starter_team"));
        assert!(production_source.contains("starter_team_panel_view"));
        assert!(routes.contains("Starter TMS Batch 12 route contract"));
        assert!(routes.contains("GET /api/starter-tms/team"));

        for forbidden in [
            "Invite teammate",
            "Send invite",
            "Resend invite",
            "Pending invite",
            "/api/starter-tms/team/invites",
            "hidden module",
        ] {
            assert!(
                !production_source.contains(forbidden),
                "Starter team surface exposed {forbidden}"
            );
        }

        for forbidden in [
            "sabertech.admin.access",
            "permission",
            "Feature Library",
            "stripe_customer_id",
            "price_",
            "company_name",
            "role_id",
            "/api/starter-tms/team/invites",
        ] {
            assert!(
                !payload.contains(forbidden),
                "Starter team payload leaked {forbidden}"
            );
        }
    }

    #[test]
    fn starter_support_contract_is_contact_instructions_only() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let routes = include_str!("../../../apiroutes.md");
        let response = StarterSupportResponse {
            source: "starter_tms".to_string(),
            customer_route: "/tms".to_string(),
            contact: StarterSupportContact {
                label: "Saber Launch support".to_string(),
                email: STARTER_SUPPORT_PRODUCTION_EMAIL.to_string(),
                contact_method: "email".to_string(),
            },
            categories: vec![StarterSupportCategory {
                key: "load_question".to_string(),
                label: "Load question".to_string(),
                load_reference_recommended: true,
            }],
            load_reference: StarterSupportLoadReference {
                label: "Load reference".to_string(),
                hint: "Load number, customer reference, or draft reference".to_string(),
                required: false,
            },
            storage_state: "contact_instructions_only".to_string(),
            message_create_enabled: false,
            validation_state: "local_contact_instructions".to_string(),
            rate_limit_state: "not_applicable".to_string(),
            next_step: "Email support with the category and load reference.".to_string(),
            audit_evidence: "session_company_scoped_support_instructions".to_string(),
        };
        let payload = serde_json::to_string(&response).expect("support payload");

        assert_eq!(STARTER_SUPPORT_ROUTE, "/api/starter-tms/support");
        assert_eq!(
            starter_support_state_label(StarterSupportState::Ready),
            "Ready"
        );
        assert_eq!(
            starter_support_category_label(&response, "load_question"),
            "Load question"
        );
        assert_eq!(
            starter_support_reference_context("  REF-123  "),
            "REF-123".to_string()
        );
        assert!(!response.message_create_enabled);
        assert_eq!(response.storage_state, "contact_instructions_only");
        assert!(production_source.contains("fetch_starter_support"));
        assert!(production_source.contains("starter_support_panel_view"));
        assert!(routes.contains("Starter TMS Batch 13 route contract"));
        assert!(routes.contains("GET /api/starter-tms/support"));

        for forbidden in [
            "Create ticket",
            "Submit support request",
            "Support queue",
            "/api/starter-tms/support/messages",
            "/api/starter-tms/support/tickets",
        ] {
            assert!(
                !production_source.contains(forbidden),
                "Starter support surface exposed {forbidden}"
            );
        }

        for forbidden in [
            "ticket",
            "queue",
            "private_note",
            "provider_payload",
            "diagnostic",
            "Feature Library",
            "permission",
            "sabertech.admin.access",
            "/api/admin",
            "raw_payload",
            "company_name",
        ] {
            assert!(
                !payload.contains(forbidden),
                "Starter support payload leaked {forbidden}"
            );
        }
    }

    #[test]
    fn starter_plan_usage_contract_is_backend_confirmed_and_secret_safe() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let routes = include_str!("../../../apiroutes.md");
        let response = StarterPlanUsageResponse {
            source: "starter_tms".to_string(),
            customer_route: "/tms".to_string(),
            plan: Some("starter".to_string()),
            entitlement_state: "active".to_string(),
            active_tier: "saber_launch".to_string(),
            plan_label: "Saber Launch".to_string(),
            admin_build_access: false,
            billing_available: true,
            upgrade_required: false,
            upgrade_route: "POST /api/starter-tms/billing/checkout".to_string(),
            trial: StarterPlanTrial {
                status: "subscribed".to_string(),
                days: 7,
                ..StarterPlanTrial::default()
            },
            tiers: vec![StarterPlanTier {
                code: "saber_launch".to_string(),
                label: "Saber Launch".to_string(),
                state: "active".to_string(),
                summary: "Introductory TMS".to_string(),
                active: true,
                enabled: true,
                checkout_enabled: true,
            }],
            limits: vec![
                StarterPlanLimit {
                    key: "monthly_load_creation".to_string(),
                    label: "Monthly loads".to_string(),
                    limit: 25,
                    used: 24,
                    remaining: 1,
                    state: "near_limit".to_string(),
                    enabled: true,
                    server_enforced: true,
                    reset: "monthly".to_string(),
                },
                StarterPlanLimit {
                    key: "document_uploads".to_string(),
                    label: "Document uploads".to_string(),
                    limit: 100,
                    used: 0,
                    remaining: 100,
                    state: "available".to_string(),
                    enabled: true,
                    server_enforced: true,
                    reset: "monthly".to_string(),
                },
            ],
            policies: vec![StarterPlanPolicy {
                key: "support_level".to_string(),
                label: "Support".to_string(),
                value: "Starter support".to_string(),
                state: "included".to_string(),
                server_enforced: true,
            }],
            audit_evidence: "company_scoped_starter_usage_snapshot".to_string(),
        };
        let payload = serde_json::to_string(&response).expect("usage payload");

        assert_eq!(STARTER_TMS_USAGE_ROUTE, "/api/starter-tms/usage");
        assert_eq!(
            starter_plan_usage_state_label(StarterPlanUsageState::Ready),
            "Ready"
        );
        assert_eq!(
            starter_plan_limit_value(&response.limits[0]),
            "24 of 25".to_string()
        );
        assert_eq!(
            starter_plan_limit_value(&response.limits[1]),
            "0 of 100".to_string()
        );
        assert_eq!(starter_plan_trial_label(&response), "Subscribed");
        assert_eq!(starter_plan_tier_state_label(&response.tiers[0]), "Active");
        assert!(production_source.contains("fetch_starter_plan_usage"));
        assert!(production_source.contains("starter_plan_usage_panel_view"));
        assert!(production_source.contains("STARTER_TMS_BILLING_IDEMPOTENCY_HEADER"));
        assert!(routes.contains("Starter TMS Batch 14 route contract"));
        assert!(routes.contains("GET /api/starter-tms/usage"));
        assert!(routes.contains("starter_tms_trial_expired"));

        for forbidden in [
            "stripe_customer_id",
            "stripe_subscription_id",
            "price_",
            "sk_",
            "STRIPE",
            "provider_payload",
            "database",
            "SABERTECH_ADMIN_ACCESS",
        ] {
            assert!(
                !payload.contains(forbidden),
                "Starter usage payload leaked {forbidden}"
            );
        }
    }

    #[test]
    fn starter_home_summary_contract_is_route_backed_and_customer_safe() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let routes = include_str!("../../../apiroutes.md");
        let response = StarterHomeSummaryResponse {
            source: "starter_tms".to_string(),
            customer_route: "/tms".to_string(),
            empty: false,
            draft_count: 0,
            draft_state: "server_drafts_not_enabled".to_string(),
            created_load_count: 1,
            recent_loads: vec![StarterLoadSummaryItem {
                id: "load-1".to_string(),
                load_number: "PO-42".to_string(),
                status: "Created".to_string(),
                draft_status: "created".to_string(),
                pickup_summary: "Dallas, TX".to_string(),
                dropoff_summary: "Austin, TX".to_string(),
                customer_reference: "REF-42".to_string(),
                created_at: "2026-06-18T14:15:00Z".to_string(),
                next_action: "Continue from this Saber Launch shell.".to_string(),
            }],
            open_actions: vec![StarterHomeActionItem {
                key: "load_status_0".to_string(),
                label: "Booked".to_string(),
                detail: "Coverage is being coordinated for the shipment.".to_string(),
                state: "open".to_string(),
            }],
            account: StarterHomeAccountSummary {
                model: "single_user".to_string(),
                label: "Operator One".to_string(),
                state: "active".to_string(),
            },
            billing: StarterHomeReadiness {
                state: "plan_usage_available".to_string(),
                label: "Plan usage".to_string(),
                detail: "Plan usage is available in this shell.".to_string(),
                available: true,
            },
            mileage: StarterHomeReadiness {
                state: "available".to_string(),
                label: "Mileage".to_string(),
                detail: "Mileage estimates are available from the Route step.".to_string(),
                available: true,
            },
            documents: StarterHomeReadiness {
                state: "documents_lite".to_string(),
                label: "Documents".to_string(),
                detail: "Documents are available for Saber Launch loads.".to_string(),
                available: true,
            },
            partial_failure: false,
            audit_evidence: "company_scoped_starter_home_summary".to_string(),
        };
        let payload = serde_json::to_string(&response).expect("home summary payload");

        assert_eq!(STARTER_HOME_SUMMARY_ROUTE, "/api/starter-tms/home-summary");
        assert_eq!(
            starter_home_summary_state_for_response(&response),
            StarterHomeSummaryState::Ready
        );
        assert_eq!(
            starter_home_summary_state_label(StarterHomeSummaryState::Degraded),
            "Needs attention"
        );
        assert_eq!(
            starter_home_summary_count_label(&response),
            "1 created load"
        );
        assert!(production_source.contains("fetch_starter_home_summary"));
        assert!(production_source.contains("starter_home_summary_panel_view"));
        assert!(routes.contains("Starter TMS Batch 15 route contract"));
        assert!(routes.contains("GET /api/starter-tms/home-summary"));
        assert!(routes.contains("browser routes `/tms` and `/home`"));

        for forbidden in [
            "/dashboard",
            "/loads",
            "demo",
            "sample",
            "margin",
            "cost",
            "carrier-only",
            "admin_exception",
            "provider_payload",
            "Feature Library",
            "company_name",
            "source_label",
            "SABERTECH_ADMIN_ACCESS",
        ] {
            assert!(
                !payload.contains(forbidden),
                "Starter home summary payload leaked {forbidden}"
            );
        }
    }

    #[test]
    fn starter_validation_reports_required_blockers_and_first_invalid_target() {
        let draft = StarterTmsDraft::default();
        let settings = sample_starter_settings_response();
        let issues = starter_validation_issues(&draft);
        let blocker_count =
            starter_issue_count_by_severity(&issues, StarterValidationSeverity::Blocker);
        let warning_count =
            starter_issue_count_by_severity(&issues, StarterValidationSeverity::Warning);

        assert_eq!(blocker_count, 11);
        assert_eq!(warning_count, 0);
        assert_eq!(
            starter_first_blocker(&issues).and_then(|issue| issue.field_id),
            Some("customer_name")
        );
        assert!(!starter_draft_can_submit(&draft));
        assert_eq!(
            starter_submit_label(
                &draft,
                StarterLoadCreateState::Idle,
                &settings,
                StarterSettingsState::Ready,
            ),
            "Complete required fields"
        );
    }

    #[test]
    fn unified_enterprise_load_wizard_uses_required_batch20_steps_and_routes() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let routes = include_str!("../../../apiroutes.md");
        let labels: Vec<_> = starter_tms_nav_items()
            .iter()
            .map(|item| item.label)
            .collect();
        let ids: Vec<_> = starter_tms_nav_items()
            .iter()
            .map(|item| item.section.id())
            .collect();

        assert_eq!(
            labels,
            vec![
                "Customer",
                "Route",
                "Freight",
                "Documents",
                "Rate",
                "Review & Create"
            ]
        );
        assert_eq!(
            ids,
            vec![
                "customer",
                "route",
                "freight",
                "documents",
                "rate",
                "review-create"
            ]
        );
        assert_eq!(
            starter_section_heading(StarterTmsSection::BuildLoad),
            "Customer"
        );
        assert_eq!(starter_section_heading(StarterTmsSection::Rate), "Rate");
        assert_eq!(
            starter_section_heading(StarterTmsSection::Review),
            "Review & Create"
        );
        assert!(starter_fields_for_section(StarterTmsSection::Rate).is_empty());
        assert!(production_source.contains("starter_rate_readiness_view"));
        assert!(production_source.contains("New Load"));
        assert!(routes.contains("Unified Batch 20 route contract"));
        assert!(routes.contains("POST /api/starter-tms/load"));
        assert!(routes.contains("GET /api/places/autocomplete"));
        assert!(routes.contains("GET /api/places/distance"));
        assert!(routes.contains("GET/PATCH /api/starter-tms/rates"));
    }

    #[test]
    fn unified_enterprise_current_loads_rows_are_customer_safe_and_actionable() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let routes = include_str!("../../../apiroutes.md");
        let mut draft = valid_starter_draft();
        draft.mileage.estimated_miles = Some("936.4".to_string());
        let summary = StarterLoadSummaryResponse {
            source: "starter_tms".to_string(),
            customer_route: "/tms".to_string(),
            empty: false,
            loads: vec![StarterLoadSummaryItem {
                id: "load-1".to_string(),
                load_number: "SBR-1001".to_string(),
                status: "entered".to_string(),
                draft_status: "created".to_string(),
                pickup_summary: "Dallas, TX".to_string(),
                dropoff_summary: "Denver, CO".to_string(),
                customer_reference: "REF-1001".to_string(),
                created_at: "2026-06-20T14:15:00Z".to_string(),
                next_action: "Review rate and documents before STLoads.".to_string(),
            }],
        };
        let statuses = StarterLoadStatusesResponse {
            source: "starter_tms".to_string(),
            customer_route: "/tms".to_string(),
            mutation_allowed: false,
            mutation_state: "read_only_deferred".to_string(),
            empty: false,
            statuses: vec![StarterLoadStatusItem {
                id: "load-1".to_string(),
                load_number: "SBR-1001".to_string(),
                customer_reference: "REF-1001".to_string(),
                lifecycle_state: "in_progress".to_string(),
                status: "In progress".to_string(),
                read_only: true,
                mutation_state: "read_only_deferred".to_string(),
                next_action: "Track the load.".to_string(),
                support_next_step: "Contact support.".to_string(),
                audit_evidence: "company_scoped_starter_load_created_event".to_string(),
                updated_at: "2026-06-20T15:00:00Z".to_string(),
                created_at: "2026-06-20T14:15:00Z".to_string(),
            }],
        };
        let rates = StarterRatesResponse::default();
        let documents = StarterDocumentsResponse::default();

        let rows = unified_current_load_rows(&summary, &statuses, &draft, &rates, &documents);

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].reference, "REF-1001");
        assert_eq!(rows[0].origin, "Dallas, TX");
        assert_eq!(rows[0].destination, "Denver, CO");
        assert_eq!(rows[0].equipment, "Reefer");
        assert_eq!(rows[0].status, "In progress");
        assert_eq!(rows[0].mileage, "936.4 mi");
        assert_eq!(rows[0].last_updated, "2026-06-20T15:00:00Z");
        assert!(rows[0].rate_readiness.contains("Required"));
        assert!(rows[0].document_readiness.contains("Selected"));
        assert_eq!(
            unified_current_load_actions(),
            vec![
                "Open",
                "Edit draft",
                "Generate packet",
                "Push to STLoads",
                "Track status"
            ]
        );
        assert!(production_source.contains("unified_current_loads_panel_view"));
        assert!(routes.contains("GET /api/starter-tms/load-summary"));
        assert!(routes.contains("GET /api/starter-tms/load-statuses"));
        assert!(!serde_json::to_string(&rows).unwrap().contains("/loads"));
        assert!(!serde_json::to_string(&rows).unwrap().contains("margin"));
        assert!(!serde_json::to_string(&rows)
            .unwrap()
            .contains("provider_payload"));
    }

    #[test]
    fn unified_enterprise_start_new_load_resets_only_active_draft_state() {
        let mut draft = valid_starter_draft();
        let mut suggestions = vec![StarterPlaceSuggestion {
            place_id: "place-1".to_string(),
            description: "Dallas, TX, USA".to_string(),
            main_text: "Dallas".to_string(),
            secondary_text: "TX, USA".to_string(),
        }];
        let mut create_state = StarterLoadCreateState::Created;
        let mut created_load = Some(StarterCreatedLoad {
            id: "load-1".to_string(),
            load_number: "SBR-1001".to_string(),
            status: "entered".to_string(),
        });
        let notice = reset_unified_active_load_draft(
            &mut draft,
            &mut suggestions,
            &mut create_state,
            &mut created_load,
        );

        assert_eq!(draft, StarterTmsDraft::default());
        assert!(suggestions.is_empty());
        assert_eq!(create_state, StarterLoadCreateState::Idle);
        assert!(created_load.is_none());
        assert_eq!(notice.kind, StarterDraftNoticeKind::Info);
        assert!(notice.message.contains("New load draft"));
        assert!(!notice.message.contains("company settings"));
        assert!(!notice.message.contains("loads history"));
    }

    #[test]
    fn unified_tms_network_modules_are_route_backed_customer_safe_and_logged() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let routes = include_str!("../../../apiroutes.md");
        let specs = unified_tms_network_module_specs();
        let labels: Vec<_> = specs.iter().map(|spec| spec.label).collect();

        assert_eq!(labels, vec!["Shippers", "Carriers", "Assets"]);
        assert!(production_source.contains("unified_tms_network_panel_view"));
        assert!(production_source.contains("fetch_unified_tms_network"));
        assert!(production_source.contains("save_unified_tms_network_record"));
        assert!(routes.contains("Unified Batch 21 route contract"));

        for spec in specs {
            assert!(routes.contains(spec.read_route));
            assert!(routes.contains(spec.write_route));
            if spec.kind == UnifiedTmsNetworkKind::Assets {
                assert!(spec
                    .fields
                    .iter()
                    .any(|field| field.label == "Compliance readiness"));
                assert!(spec
                    .fields
                    .iter()
                    .any(|field| field.label == "Load assignment Notes"));
            } else {
                assert!(spec.fields.iter().any(|field| field.label == "Contact"));
            }
            assert!(spec
                .fields
                .iter()
                .any(|field| field.label.contains("Notes")));
            assert!(!spec.forbidden_terms.iter().any(|term| {
                spec.fields
                    .iter()
                    .any(|field| field.label.contains(term) || field.payload_key.contains(term))
            }));
        }
    }

    #[test]
    fn unified_tms_network_payloads_map_allowed_read_write_fields() {
        let draft = UnifiedTmsNetworkDraft {
            primary: "Acme Foods".to_string(),
            location: "Dallas, TX".to_string(),
            contact: "Ops Lead".to_string(),
            phone_email: "ops@example.com".to_string(),
            authority: "MC-123456 / DOT 7654321".to_string(),
            equipment: "Reefer".to_string(),
            readiness: "Ready".to_string(),
            notes: "Morning pickup, use north dock.".to_string(),
        };

        let shipper = unified_tms_network_payload(UnifiedTmsNetworkKind::Shippers, &draft);
        let carrier = unified_tms_network_payload(UnifiedTmsNetworkKind::Carriers, &draft);
        let asset = unified_tms_network_payload(UnifiedTmsNetworkKind::Assets, &draft);
        let shipper_json = serde_json::to_string(&shipper).expect("shipper payload");
        let carrier_json = serde_json::to_string(&carrier).expect("carrier payload");
        let asset_json = serde_json::to_string(&asset).expect("asset payload");

        assert_eq!(UNIFIED_TMS_SHIPPERS_ROUTE, "/api/shippers?limit=25");
        assert_eq!(UNIFIED_TMS_CARRIERS_ROUTE, "/api/carriers?limit=25");
        assert_eq!(UNIFIED_TMS_ASSETS_ROUTE, "/api/assets?limit=25");
        assert_eq!(UNIFIED_TMS_SHIPPERS_CSRF_TOKEN, "shippers.v1");
        assert_eq!(UNIFIED_TMS_CARRIERS_CSRF_TOKEN, "carriers.v1");
        assert_eq!(UNIFIED_TMS_ASSETS_CSRF_TOKEN, "assets.v1");
        assert!(shipper_json.contains("primary_pickup_location"));
        assert!(shipper_json.contains("pickup_instructions"));
        assert!(carrier_json.contains("mc_number"));
        assert!(carrier_json.contains("dot_number"));
        assert!(carrier_json.contains("equipment_offered"));
        assert!(asset_json.contains("unit_number"));
        assert!(asset_json.contains("equipment_class"));
        assert!(asset_json.contains("current_location"));

        for forbidden in [
            "provider",
            "accounting",
            "banking",
            "tax_id",
            "raw",
            "Feature Library",
            "/loads",
            "/load-boards",
            "margin",
            "cost",
        ] {
            assert!(!shipper_json.contains(forbidden));
            assert!(!carrier_json.contains(forbidden));
            assert!(!asset_json.contains(forbidden));
        }
    }

    #[test]
    fn unified_tms_network_selection_updates_load_context_without_internal_routes() {
        let mut draft = StarterTmsDraft::default();
        let shipper = UnifiedTmsNetworkSelection {
            kind: UnifiedTmsNetworkKind::Shippers,
            name: "Acme Foods".to_string(),
            location: "Dallas, TX".to_string(),
            contact: "Ops Lead".to_string(),
            equipment: "Reefer".to_string(),
            readiness: "Ready".to_string(),
            notes: "Use north dock.".to_string(),
        };
        let carrier = UnifiedTmsNetworkSelection {
            kind: UnifiedTmsNetworkKind::Carriers,
            name: "Safe Carrier".to_string(),
            location: "Southwest".to_string(),
            contact: "Dispatch".to_string(),
            equipment: "Reefer".to_string(),
            readiness: "Authority ready / Insurance ready".to_string(),
            notes: "Preferred lane.".to_string(),
        };
        let asset = UnifiedTmsNetworkSelection {
            kind: UnifiedTmsNetworkKind::Assets,
            name: "TR-100".to_string(),
            location: "Dallas yard".to_string(),
            contact: "Carrier assigned".to_string(),
            equipment: "Reefer".to_string(),
            readiness: "Available".to_string(),
            notes: "Clean trailer.".to_string(),
        };

        apply_unified_tms_network_selection_to_draft(&mut draft, &shipper);
        apply_unified_tms_network_selection_to_draft(&mut draft, &carrier);
        apply_unified_tms_network_selection_to_draft(&mut draft, &asset);
        let context = unified_tms_network_load_context(&[shipper, carrier, asset]);

        assert_eq!(draft.customer_name, "Acme Foods");
        assert_eq!(draft.pickup_location, "Dallas, TX");
        assert_eq!(draft.customer_contact, "Ops Lead");
        assert_eq!(draft.equipment, "Reefer");
        assert!(context.contains("Acme Foods"));
        assert!(context.contains("Safe Carrier"));
        assert!(context.contains("TR-100"));
        assert!(!context.contains("/loads"));
        assert!(!context.contains("provider"));
        assert!(!context.contains("accounting"));
    }

    #[test]
    fn unified_tms_rates_documents_packet_contract_is_route_backed_and_customer_safe() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let routes = include_str!("../../../apiroutes.md");
        let contracts = unified_tms_rate_document_route_contracts();

        assert!(contracts.iter().any(|contract| {
            contract.module == UnifiedTmsModuleId::Rates
                && contract.read_route == "GET /api/starter-tms/rates"
                && contract.write_route == Some("PATCH /api/starter-tms/rates")
                && contract.browser_route == "/tms"
        }));
        assert!(contracts.iter().any(|contract| {
            contract.module == UnifiedTmsModuleId::Documents
                && contract.read_route == "GET /api/starter-tms/documents"
                && contract.write_route == Some("POST /api/starter-tms/documents")
                && contract.export_route == Some("browser:packet-export-pdf")
        }));
        assert!(production_source.contains("starter_rates_panel_view"));
        assert!(production_source.contains("starter_documents_lite_panel_view"));
        assert!(production_source.contains("starter_freight_packet_view"));
        assert!(routes.contains("Unified Batch 22 route contract"));
        for contract in contracts {
            assert!(!contract.customer_safe_fields.iter().any(|field| {
                field.contains("margin")
                    || field.contains("cost")
                    || field.contains("stripe")
                    || field.contains("provider_payload")
            }));
        }
    }

    #[test]
    fn unified_tms_rate_payload_supports_load_overrides_without_margin_or_cost() {
        let mut draft = valid_starter_draft();
        draft.mileage.estimated_miles = Some("100.0".to_string());
        draft.required_docs.set("rate_confirmation", true);
        let rates = StarterRatesResponse {
            source: "starter_tms".to_string(),
            customer_route: "/tms".to_string(),
            configuration: StarterBrokerRateConfiguration {
                pricing_mode: "minimum_plus_mileage".to_string(),
                currency: "USD".to_string(),
                linehaul_rate_cents_per_mile: 300,
                minimum_charge_cents: 50000,
                fuel_surcharge_basis_points: 1000,
                accessorial_policy: "approval_required".to_string(),
                quote_expiration_days: 10,
                rate_confirmation_required: true,
                customer_quote_terms: Some("Carrier acceptance before dispatch.".to_string()),
            },
            write_enabled: true,
            replayed: false,
            updated_at: Some("2026-06-20T12:00:00Z".to_string()),
            audit_evidence: "company_scoped_broker_rate_config".to_string(),
        };

        let context = unified_tms_load_rate_context(&draft, &rates);
        let context_json = serde_json::to_string(&context).expect("rate context");

        assert_eq!(context.load_reference, draft.load_reference);
        assert_eq!(context.linehaul_rate_cents_per_mile, 300);
        assert_eq!(context.fuel_surcharge_basis_points, 1000);
        assert_eq!(context.carrier_facing_total_cents, Some(55000));
        assert_eq!(context.load_specific_override_state, "draft_rate_context");
        assert!(context.rate_confirmation_required);
        assert!(context_json.contains("carrier_facing_total_cents"));
        for forbidden in [
            "margin",
            "cost",
            "profit",
            "/api/finance/rates",
            "finance.rates",
            "accounting",
            "provider_payload",
            "stripe",
        ] {
            assert!(
                !context_json.contains(forbidden),
                "rate context leaked {forbidden}"
            );
        }
    }

    #[test]
    fn unified_tms_packet_readiness_blocks_missing_rates_documents_and_routes_fix_actions() {
        let mut draft = valid_starter_draft();
        draft.required_docs = StarterDocumentChecklist::default();
        draft.mileage.estimated_miles = None;
        let mut rates = StarterRatesResponse {
            write_enabled: true,
            ..StarterRatesResponse::default()
        };
        rates.configuration.linehaul_rate_cents_per_mile = 0;
        let documents = StarterDocumentsResponse::default();

        let blockers =
            unified_tms_packet_blockers(&draft, &rates, StarterRatesState::Ready, &documents);
        let codes: Vec<_> = blockers.iter().map(|blocker| blocker.code).collect();

        assert!(codes.contains(&"required_documents_missing"));
        assert!(codes.contains(&"rate_configuration_invalid"));
        assert!(codes.contains(&"mileage_required"));
        assert!(blockers.iter().any(|blocker| {
            blocker.fix_module == UnifiedTmsModuleId::Documents
                && blocker.fix_section == StarterTmsSection::Docs
                && blocker.fix_route == "panel:documents"
        }));
        assert!(blockers.iter().any(|blocker| {
            blocker.fix_module == UnifiedTmsModuleId::Rates
                && blocker.fix_section == StarterTmsSection::Rate
                && blocker.fix_route == "panel:rates"
        }));
        assert!(unified_tms_packet_export_disabled(
            &draft,
            &rates,
            StarterRatesState::Ready,
            &documents,
        ));
        assert!(unified_tms_stloads_handoff_blockers(
            &draft,
            &rates,
            StarterRatesState::Ready,
            &documents,
        )
        .iter()
        .any(|blocker| blocker.code == "required_documents_missing"));
    }

    #[test]
    fn unified_tms_freight_packet_manifest_includes_pdf_company_and_selected_documents() {
        let mut draft = valid_starter_draft();
        draft.mileage.estimated_miles = Some("110.5".to_string());
        draft.required_docs.set("bol", true);
        draft.required_docs.set("rate_confirmation", true);
        draft.required_docs.set("pod", true);
        draft.required_docs.set("hazmat_certification", true);
        let mut documents = StarterDocumentsResponse {
            source: "starter_tms".to_string(),
            customer_route: "/tms".to_string(),
            packet_export_enabled: true,
            audit_evidence: "company_scoped_starter_document_upload_event".to_string(),
            ..StarterDocumentsResponse::default()
        };
        documents.documents.push(StarterDocumentItem {
            safe_document_ref: "DOC-1".to_string(),
            load_id: "load-1".to_string(),
            load_number: "SBR-1001".to_string(),
            intent: "upload_rate_confirmation".to_string(),
            label: "Rate confirmation".to_string(),
            file_name: "rate-confirmation.pdf".to_string(),
            content_type: "application/pdf".to_string(),
            file_size_bytes: 1234,
            scan_state: "scan_clean".to_string(),
            scan_label: "Scan clean".to_string(),
            packet_state: "packet_ready".to_string(),
            retention_state: "retained".to_string(),
            retention_expires_at: "2026-09-20T00:00:00Z".to_string(),
            created_at: "2026-06-20T00:00:00Z".to_string(),
        });

        let manifest = unified_tms_freight_packet_manifest(
            &draft,
            "Saber Tech Internal",
            &sample_starter_settings_response(),
            &StarterRatesResponse::default(),
            StarterRatesState::Ready,
            &documents,
        );
        let manifest_json = serde_json::to_string(&manifest).expect("packet manifest");

        assert_eq!(manifest.subscribed_company, "Saber Tech Internal");
        assert_eq!(manifest.export_label, "Export PDF");
        assert!(manifest.pdf_export_available);
        assert_eq!(manifest.attached_document_count, 1);
        assert!(manifest
            .selected_documents
            .iter()
            .any(|document| document == "Bill of Lading"));
        assert!(manifest
            .selected_documents
            .iter()
            .any(|document| document == "Carrier Rate Confirmation"));
        assert!(manifest.cross_border_readiness.contains("Review"));
        assert!(manifest_json.contains("Saber Tech Internal"));
        assert!(manifest_json.contains("browser:packet-export-pdf"));
        for forbidden in [
            "signed_url",
            "storage_key",
            "malware_provider",
            "provider_payload",
            "margin",
            "cost",
            "stripe",
            "/documents/",
        ] {
            assert!(
                !manifest_json.contains(forbidden),
                "packet manifest leaked {forbidden}"
            );
        }
    }

    #[test]
    fn starter_validation_blocks_bad_weight_and_delivery_before_pickup() {
        let mut draft = valid_starter_draft();

        starter_update_draft_field(&mut draft, "weight", "heavy".to_string(), &[]);
        starter_update_draft_field(&mut draft, "delivery_date", "2026-06-17".to_string(), &[]);

        let issues = starter_validation_issues(&draft);

        assert!(issues.iter().any(|issue| {
            issue.field_id == Some("weight") && issue.severity == StarterValidationSeverity::Blocker
        }));
        assert!(issues.iter().any(|issue| {
            issue.field_id == Some("delivery_date")
                && issue.message == "Delivery date must be on or after pickup date."
        }));
        assert!(!starter_draft_can_submit(&draft));
    }

    #[test]
    fn starter_validation_requires_real_mileage_estimate() {
        let mut draft = valid_starter_draft();
        draft.mileage = starter_mileage_draft(&draft.pickup_location, &draft.dropoff_location);

        let issues = starter_validation_issues(&draft);

        assert!(issues.iter().any(|issue| {
            issue.field_id == Some("dropoff_location")
                && issue.message == "Estimate mileage before final submit."
                && issue.severity == StarterValidationSeverity::Blocker
        }));
        assert!(!starter_draft_can_submit(&draft));
    }

    #[test]
    fn starter_validation_allows_warning_only_manual_locations() {
        let mut draft = valid_starter_draft();
        let settings = sample_starter_settings_response();
        draft.pickup_selection = None;
        draft.dropoff_selection = None;

        let issues = starter_validation_issues(&draft);

        assert_eq!(
            starter_issue_count_by_severity(&issues, StarterValidationSeverity::Blocker),
            0
        );
        assert_eq!(
            starter_issue_count_by_severity(&issues, StarterValidationSeverity::Warning),
            2
        );
        assert!(starter_draft_can_submit(&draft));
        assert_eq!(
            starter_submit_label(
                &draft,
                StarterLoadCreateState::Idle,
                &settings,
                StarterSettingsState::Ready,
            ),
            "Create load"
        );
    }

    #[test]
    fn starter_review_status_reflects_missing_check_and_ready_states() {
        let mut draft = valid_starter_draft();
        assert_eq!(starter_review_status(&draft, "customer_name"), "Ready");

        draft.pickup_selection = None;
        assert_eq!(starter_review_status(&draft, "pickup_location"), "Check");

        starter_update_draft_field(&mut draft, "weight", "".to_string(), &[]);
        assert_eq!(starter_review_status(&draft, "weight"), "Missing");
    }

    #[test]
    fn starter_section_issue_badges_summarize_blockers_before_warnings() {
        let mut draft = valid_starter_draft();
        starter_update_draft_field(&mut draft, "weight", "".to_string(), &[]);
        draft.pickup_selection = None;

        let issues = starter_validation_issues(&draft);

        assert_eq!(
            starter_section_badge_label(&issues, StarterTmsSection::Freight),
            Some("1 required".to_string())
        );
        assert_eq!(
            starter_section_badge_label(&issues, StarterTmsSection::Route),
            Some("1 check".to_string())
        );
    }

    #[test]
    fn starter_validation_copy_stays_customer_safe() {
        let issues = starter_validation_issues(&StarterTmsDraft::default());
        let combined = issues
            .iter()
            .map(|issue| issue.message)
            .collect::<Vec<_>>()
            .join(" ");

        for forbidden in [
            "/api/",
            "provider",
            "stack",
            "sabertech",
            "Feature Library",
            "permission",
            "SQL",
            "Stripe",
            "entitlement",
        ] {
            assert!(
                !combined.contains(forbidden),
                "validation copy leaked {forbidden}"
            );
        }
    }

    #[test]
    fn starter_build_load_fields_are_plain_customer_draft_inputs() {
        let fields = starter_build_load_fields();
        let field_ids: Vec<_> = fields.iter().map(|field| field.id).collect();

        for required in [
            "customer_name",
            "customer_contact",
            "load_reference",
            "pickup_location",
            "pickup_date",
            "dropoff_location",
            "delivery_date",
            "equipment",
            "commodity",
            "weight",
        ] {
            assert!(
                field_ids.contains(&required),
                "starter Build Load field missing {required}"
            );
        }

        assert!(!field_ids.contains(&"required_docs"));
        assert!(fields.iter().all(|field| field.input_type != "hidden"));
        assert!(fields.iter().all(|field| field.customer_route == "/tms"));
    }

    #[test]
    fn phase3_new_load_form_uses_enterprise_field_section_and_submit_contracts() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let section_source = production_source
            .split("fn starter_section_view")
            .nth(1)
            .and_then(|section| section.split("fn unified_tms_readiness_panel_view").next())
            .expect("starter section source");
        let field_source = production_source
            .split("fn starter_field_view")
            .nth(1)
            .and_then(|section| section.split("fn starter_event_target_checked").next())
            .expect("starter field source");
        let styles = include_str!("../../../frontend/styles.css");

        for required in [
            "enterprise-form-section",
            "starter-build-load-section-status",
            "starter-build-load-field-help",
            "starter-field-width-wide",
            "starter-field-width-short",
            "starter-new-load-submit-bar",
            "starter-submit-readiness",
            "starter-submit-secondary-action",
        ] {
            assert!(
                section_source.contains(required)
                    || field_source.contains(required)
                    || styles.contains(required),
                "Phase 3 New Load form missing {required}"
            );
        }

        for required in [
            "aria-describedby=format!(\"{} {}\", starter_field_help_id(field_id), starter_field_issue_id(field_id))",
            "starter_field_help_text(field_id)",
            "starter_field_width_class(field_id)",
            "starter_submit_readiness_message",
            "starter_submit_disabled_reason",
        ] {
            assert!(
                production_source.contains(required),
                "Phase 3 New Load source missing {required}"
            );
        }
    }

    #[test]
    fn phase3_new_load_field_helpers_are_operator_safe_and_sized_by_domain() {
        for field_id in [
            "customer_name",
            "customer_contact",
            "load_reference",
            "pickup_location",
            "pickup_date",
            "dropoff_location",
            "delivery_date",
            "equipment",
            "commodity",
            "weight",
        ] {
            let helper = starter_field_help_text(field_id);
            assert!(!helper.trim().is_empty(), "{field_id} helper copy missing");
            for forbidden in ["/api/", "database", "enum", "provider", "debug"] {
                assert!(
                    !helper.contains(forbidden),
                    "{field_id} helper leaked {forbidden}"
                );
            }
        }

        assert_eq!(
            starter_field_width_class("pickup_location"),
            "starter-field-width-wide"
        );
        assert_eq!(
            starter_field_width_class("dropoff_location"),
            "starter-field-width-wide"
        );
        assert_eq!(
            starter_field_width_class("pickup_date"),
            "starter-field-width-short"
        );
        assert_eq!(
            starter_field_width_class("delivery_date"),
            "starter-field-width-short"
        );
        assert_eq!(
            starter_field_width_class("weight"),
            "starter-field-width-short"
        );
    }

    #[test]
    fn starter_docs_surface_supports_documents_lite_without_enterprise_routes() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let documents_panel_source = production_source
            .split("fn starter_documents_lite_panel_view")
            .nth(1)
            .and_then(|section| section.split("fn starter_section_view").next())
            .expect("documents lite panel source");
        let docs_cards = starter_section_cards(StarterTmsSection::Docs);

        assert!(STARTER_DOCUMENT_UPLOADS_ENABLED);
        assert!(STARTER_DOCUMENT_CHECKLIST_ONLY_COPY.contains("Required paperwork"));
        assert!(docs_cards
            .iter()
            .any(|card| card.label == "Upload documents"));
        assert!(production_source.contains("starter_freight_packet_view"));
        assert!(production_source.contains("starter_freight_packet_documents"));
        assert!(production_source.contains("print_starter_freight_packet"));
        assert!(production_source.contains("type=\"file\""));
        assert!(production_source.contains("/api/starter-tms/documents"));
        assert!(production_source.contains("Upload POD"));
        assert!(production_source.contains("Upload rate confirmation"));
        assert!(production_source.contains("Upload lumper receipt"));
        assert!(production_source.contains("Upload scale ticket"));
        assert!(production_source.contains("Attach to Starter-created load"));
        assert!(production_source.contains("Download packet"));
        assert!(!production_source.contains("/api/documents"));
        assert!(!documents_panel_source.contains("signed_url"));
        assert!(!documents_panel_source.contains("storage_key"));
        assert!(!documents_panel_source.contains("malware_scan_payload"));
    }

    #[test]
    fn starter_document_upload_metadata_uses_safe_file_intents_and_types() {
        let payload = starter_document_upload_payload_from_file_name(
            "11111111-1111-1111-1111-111111111111",
            "upload_pod",
            r"C:\fakepath\pod.pdf",
        )
        .expect("upload payload");

        assert_eq!(payload.intent, "upload_pod");
        assert_eq!(payload.file_name, "pod.pdf");
        assert_eq!(payload.content_type, "application/pdf");
        assert_eq!(payload.file_size_bytes, 1);
        assert!(starter_document_upload_idempotency_key(&payload)
            .starts_with("starter-doc-upload:11111111-1111-1111-1111-111111111111:upload_pod"));
        assert!(starter_document_upload_payload_from_file_name(
            "11111111-1111-1111-1111-111111111111",
            "upload_pod",
            "pod.exe",
        )
        .is_none());
    }

    #[test]
    fn starter_docs_checklist_clear_returns_to_empty_ready_state() {
        let mut draft = StarterTmsDraft::default();

        starter_update_draft_field(&mut draft, "required_docs", "BOL, POD".to_string(), &[]);
        assert!(draft.required_docs.has_selection());
        assert!(starter_tms_draft_has_data(&draft));

        draft = StarterTmsDraft::default();
        assert!(!draft.required_docs.has_selection());
        assert!(!starter_tms_draft_has_data(&draft));
        assert_eq!(
            starter_document_checklist_review_value(&draft.required_docs),
            "Not selected"
        );
    }

    #[test]
    fn starter_docs_route_contract_is_logged_for_documents_lite() {
        let routes = include_str!("../../../apiroutes.md");

        assert!(routes.contains("Starter Documents Lite route contract"));
        assert!(routes.contains("browser routes `/tms` and `/home`"));
        assert!(routes.contains("GET /api/starter-tms/documents"));
        assert!(routes.contains("POST /api/starter-tms/documents"));
        assert!(routes.contains("Upload POD"));
        assert!(routes.contains("Download/export packet"));
    }

    #[test]
    fn starter_docs_retention_policy_is_visible_without_storage_mutations() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let routes = include_str!("../../../apiroutes.md");

        assert!(production_source.contains("/api/starter-tms/document-retention"));
        assert!(production_source.contains("Retention policy"));
        assert!(production_source.contains("90 days"));
        assert!(production_source.contains("No stored files yet"));
        assert!(routes.contains("Starter TMS Batch 16 route contract"));
        assert!(routes.contains("GET /api/starter-tms/document-retention"));

        for forbidden in [
            "Request::delete(STARTER_DOCUMENT",
            "/api/starter-tms/document-retention/cleanup",
            "/api/starter-tms/document-retention/delete",
            "provider_payload",
            "malware_scan_payload",
        ] {
            assert!(
                !production_source.contains(forbidden),
                "Starter docs retention surface exposed {forbidden}"
            );
        }
    }

    #[test]
    fn starter_followups_lite_route_contract_and_states_are_customer_safe() {
        let routes = include_str!("../../../apiroutes.md");
        let follow_ups = vec![
            StarterFollowUpItem {
                follow_up_id: "starter-follow-up-11111111111111111111111111111111-missing-document"
                    .to_string(),
                load_id: "11111111-1111-1111-1111-111111111111".to_string(),
                load_number: "SL-100".to_string(),
                customer_reference: "REF-100".to_string(),
                follow_up_type: "missing_document".to_string(),
                label: "Missing document".to_string(),
                evidence_label: "Starter document checklist".to_string(),
                status: "Open".to_string(),
                action_available: true,
                allowed_actions: vec!["complete".to_string(), "dismiss".to_string()],
                next_action: "Upload or attach the missing Starter document.".to_string(),
                audit_evidence: "company_scoped_starter_follow_up_event".to_string(),
            },
            StarterFollowUpItem {
                follow_up_id:
                    "starter-follow-up-11111111111111111111111111111111-carrier-follow-up"
                        .to_string(),
                follow_up_type: "carrier_follow_up".to_string(),
                label: "Carrier follow-up".to_string(),
                allowed_actions: vec!["complete".to_string(), "dismiss".to_string()],
                action_available: true,
                ..StarterFollowUpItem::default()
            },
        ];
        let response = StarterFollowUpsResponse {
            source: "starter_tms".to_string(),
            customer_route: TMS_CUSTOMER_ROUTE.to_string(),
            empty: false,
            follow_ups,
            supported_types: vec![
                StarterFollowUpType {
                    key: "missing_document".to_string(),
                    label: "Missing document".to_string(),
                },
                StarterFollowUpType {
                    key: "check_call".to_string(),
                    label: "Check call".to_string(),
                },
                StarterFollowUpType {
                    key: "push_failed".to_string(),
                    label: "Push failed".to_string(),
                },
                StarterFollowUpType {
                    key: "customer_update".to_string(),
                    label: "Customer update".to_string(),
                },
                StarterFollowUpType {
                    key: "carrier_follow_up".to_string(),
                    label: "Carrier follow-up".to_string(),
                },
            ],
            mutation_allowed: true,
            stable_errors: vec![
                "starter_tms_followup_csrf_required".to_string(),
                "starter_tms_followup_idempotency_required".to_string(),
            ],
            audit_evidence: "company_scoped_starter_follow_up_event".to_string(),
        };

        assert_eq!(
            starter_followups_state_for_response(&response),
            StarterFollowUpsState::Ready
        );
        assert_eq!(
            starter_followups_state_for_response(&StarterFollowUpsResponse::default()),
            StarterFollowUpsState::Empty
        );
        assert_eq!(
            starter_followups_state_label(StarterFollowUpsState::Empty),
            "No follow-ups"
        );
        assert_eq!(
            response
                .supported_types
                .iter()
                .map(|kind| kind.label.as_str())
                .collect::<Vec<_>>(),
            vec![
                "Missing document",
                "Check call",
                "Push failed",
                "Customer update",
                "Carrier follow-up"
            ]
        );
        assert!(response
            .follow_ups
            .iter()
            .all(|item| item.allowed_actions == vec!["complete", "dismiss"]));
        assert!(starter_followup_action_idempotency_key(
            "starter-follow-up-11111111111111111111111111111111-missing-document",
            "complete",
        )
        .starts_with("starter-follow-up:complete:"));
        assert_eq!(STARTER_FOLLOW_UPS_CSRF_TOKEN, "starter-tms.v1");
        assert_eq!(STARTER_FOLLOW_UPS_IDEMPOTENCY_HEADER, "idempotency-key");
        assert!(routes.contains("Starter Tasks Lite route contract"));
        assert!(routes.contains("GET /api/starter-tms/follow-ups"));
        assert!(routes.contains("POST /api/starter-tms/follow-ups/:follow_up_id/complete"));
        assert!(routes.contains("POST /api/starter-tms/follow-ups/:follow_up_id/dismiss"));
    }

    #[test]
    fn starter_followups_lite_panel_hides_enterprise_task_surfaces() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let panel_source = production_source
            .split("fn starter_followups_lite_panel_view")
            .nth(1)
            .expect("Follow-ups panel renderer")
            .split("fn starter_settings_option_value")
            .next()
            .expect("Follow-ups panel boundary");

        for required in [
            "Follow-ups",
            "Missing document",
            "Check call",
            "Push failed",
            "Customer update",
            "Carrier follow-up",
            "Mark done",
            "Dismiss",
            "Only Saber Launch loads",
            "STARTER_SUPPORT_PRODUCTION_EMAIL",
        ] {
            assert!(panel_source.contains(required), "missing {required}");
        }
        assert_eq!(
            STARTER_SUPPORT_PRODUCTION_EMAIL,
            "development@sabertechlogistics.com"
        );
        assert!(production_source.contains(STARTER_FOLLOW_UPS_ROUTE));
        assert!(production_source.contains("STARTER_FOLLOW_UPS_CSRF_HEADER"));
        assert!(production_source.contains("STARTER_FOLLOW_UPS_IDEMPOTENCY_HEADER"));

        for forbidden in [
            "href=\"/tasks\"",
            "href=\"/loads\"",
            "task_queue",
            "automation payload",
            "SLA",
            "provider payload",
            "stack trace",
            "SQL",
            "Feature Library",
            "margin",
            "cost",
        ] {
            assert!(
                !panel_source.contains(forbidden),
                "Follow-ups panel leaked {forbidden}"
            );
        }
    }

    #[test]
    fn starter_two_hour_gate_renders_safe_v1_blockers_without_internal_surfaces() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let routes = include_str!("../../../apiroutes.md");
        let area_items = starter_tms_shell_area_nav_items();
        let area_labels: Vec<_> = area_items.iter().map(|item| item.label).collect();

        assert_eq!(SABER_LAUNCH_PRODUCT_NAME, "Saber Launch");
        assert!(area_labels.contains(&"Push"));
        assert!(area_labels.contains(&"Track"));
        assert!(area_labels.contains(&"Follow-ups"));
        assert!(area_items.iter().all(|item| item.customer_route == "/tms"));
        assert!(production_source.contains("starter_push_panel_view"));
        assert!(production_source.contains("starter_tracking_lite_panel_view"));
        assert!(production_source.contains(STARTER_TRACKING_ROUTE));
        assert!(production_source.contains("starter_followups_lite_panel_view"));
        assert!(production_source.contains("/api/starter-tms/follow-ups"));
        assert!(production_source.contains(STARTER_STLOADS_ROUTE));
        assert!(production_source.contains(STARTER_STLOADS_PUSH_ROUTE));
        assert!(production_source.contains(STARTER_STLOADS_QUEUE_ROUTE));
        assert!(production_source.contains("Status updates"));
        assert!(production_source.contains("Documents"));
        assert!(production_source.contains("development@sabertechlogistics.com"));
        assert!(routes.contains("Two-Hour Starter Production Gate route contract"));
        assert!(routes.contains("Saber Launch Starter v1"));

        for forbidden in [
            "href=\"/loads\"",
            "href=\"/load-boards\"",
            "href=\"/documents\"",
            "href=\"/tasks\"",
            "href=\"/dashboard\"",
            "https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/",
            "raw STLoads",
            "provider payload",
            "webhook",
            "SQL",
            "stack trace",
            "margin",
            "cost",
            "Feature Library",
            "Docker",
            "deploy",
            "git push",
        ] {
            assert!(
                !production_source
                    .split("pub fn TmsShellPage")
                    .nth(1)
                    .unwrap_or(production_source)
                    .contains(forbidden),
                "two-hour gate leaked {forbidden}"
            );
        }
    }

    #[test]
    fn starter_push_panel_uses_backend_stloads_routes_without_direct_navigation() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let panel_source = production_source
            .split("fn starter_push_panel_view")
            .nth(1)
            .expect("Starter Push panel renderer")
            .split("fn starter_followups_lite_panel_view")
            .next()
            .expect("Starter Push panel boundary");

        for required in [
            "STARTER_STLOADS_ROUTE",
            "STARTER_STLOADS_PUSH_ROUTE",
            "STARTER_STLOADS_QUEUE_ROUTE",
            "STARTER_STLOADS_REQUEUE_ROUTE",
            "STARTER_STLOADS_WITHDRAW_ROUTE",
            "STARTER_STLOADS_CLOSE_ROUTE",
            "Push to STLoads",
            "Queue to STLoads",
            "Retry/requeue",
            "Posted",
            "Withdraw",
            "Close",
            "x-sabertms-csrf",
            "idempotency-key",
        ] {
            assert!(
                panel_source.contains(required) || production_source.contains(required),
                "Starter Push panel must include {required}"
            );
        }

        assert!(!panel_source.contains("window.location"));
        assert!(!panel_source.contains("href="));
        assert!(!panel_source.contains(
            "https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/"
        ));
    }

    #[test]
    fn starter_tracking_lite_panel_uses_safe_labels_and_backend_route_only() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let panel_source = production_source
            .split("fn starter_tracking_lite_panel_view")
            .nth(1)
            .expect("Tracking Lite panel renderer")
            .split("fn starter_tracking_status_badge")
            .next()
            .expect("Tracking Lite panel boundary");

        assert_eq!(STARTER_TRACKING_ROUTE, "/api/starter-tms/tracking");
        for label in [
            "Created",
            "Submitted",
            "Booked",
            "In progress",
            "Delivered",
            "Needs update",
            "ETA",
            "Check call note",
            "Customer-safe next action",
        ] {
            assert!(panel_source.contains(label), "missing {label}");
        }
        for unsafe_text in [
            "provider payload",
            "webhook",
            "tracking_provider_id",
            "driver_contact",
            "carrier-private",
            "href=\"/tracking\"",
            "href=\"/loads\"",
        ] {
            assert!(
                !panel_source.contains(unsafe_text),
                "Tracking Lite leaked {unsafe_text}"
            );
        }
        assert_eq!(
            starter_tracking_safe_lifecycle("dispatched"),
            "Needs update"
        );
        assert_eq!(starter_tracking_safe_lifecycle("Delivered"), "Delivered");
    }

    #[test]
    fn starter_tracking_panel_uses_premium_empty_state_and_guided_progress() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let panel_source = production_source
            .split("fn starter_tracking_lite_panel_view")
            .nth(1)
            .expect("Tracking Lite panel renderer")
            .split("fn starter_tracking_status_badge")
            .next()
            .expect("Tracking Lite panel boundary");
        let styles = include_str!("../../styles.css");

        for required in [
            "starter-tracking-premium-panel",
            "starter-tracking-guide-link",
            "starter-tracking-premium-empty",
            "starter-tracking-progress-rail",
            "No tracking updates yet",
            "Tracking begins after a load is created. Carrier movement, delivery progress, documents, and customer-safe status updates will appear here.",
            "New Load",
        ] {
            assert!(panel_source.contains(required), "missing {required}");
        }

        for required_style in [
            ".starter-tracking-premium-panel",
            ".starter-tracking-guide-link",
            ".starter-tracking-premium-empty",
            ".starter-tracking-progress-rail",
        ] {
            assert!(
                styles.contains(required_style),
                "missing tracking premium style {required_style}"
            );
        }

        for old_copy in [
            "No Starter tracking updates",
            "Build a load first, then customer-safe tracking updates will appear here.",
            "\">Build load<",
            "starter-readiness-checklist",
        ] {
            assert!(
                !panel_source.contains(old_copy),
                "Tracking panel still uses old empty-state treatment {old_copy}"
            );
        }

        assert!(!production_source.contains("starter_how_to_context_view(\"tracking\""));
    }

    #[test]
    fn customer_tms_production_source_exposes_tms_of_record_modules() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);

        for required in [
            "Load Boards",
            "LTL Orders",
            "EDI",
            "Customers",
            "Carriers",
            "Assets",
            "Accounting",
            "Factoring",
            "Carrier Payments",
            "IFTA",
            "Integrations",
            "Audit",
            "Search Quality",
        ] {
            assert!(
                production_source.contains(required),
                "customer TMS of record must expose {required}"
            );
        }
        for forbidden in [
            "Feature Library builder",
            "provider internals",
            "raw STLoads payload",
            "href=\"/saber-admin",
            "sabertech.admin.access",
        ] {
            assert!(
                !production_source.contains(forbidden),
                "customer TMS source must not expose {forbidden}"
            );
        }
        assert!(production_source.contains(STARTER_RATES_ROUTE));
        assert!(!production_source.contains("/api/finance/rates"));
        assert!(!TMS_SHELL_READY_MESSAGE.contains("/api/"));
    }
}
