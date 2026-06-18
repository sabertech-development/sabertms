use crate::features::{Feature, FEATURES};
use gloo_net::http::Request;
use leptos::*;
use leptos_router::use_navigate;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{json, Map, Value};
use wasm_bindgen_futures::spawn_local;

pub const TMS_SHELL_READY_MESSAGE: &str =
    "Start a customer-safe load draft from the starter TMS shell.";
pub const STARTER_BUILD_LOAD_TITLE: &str = "Build Load / New Load";
const TMS_CUSTOMER_ROUTE: &str = "/tms";
const STARTER_BUILD_LOAD_FEATURE_ID: &str = "loads";
const TMS_SHELL_SESSION_ROUTE: &str = "/api/auth/session";
const TMS_SHELL_LOGOUT_ROUTE: &str = "/api/auth/logout";
const STARTER_TMS_ENTITLEMENT_ROUTE: &str = "/api/starter-tms/entitlement";
const STARTER_TMS_CHECKOUT_ROUTE: &str = "/api/starter-tms/billing/checkout";
const STARTER_TMS_BILLING_PORTAL_ROUTE: &str = "/api/starter-tms/billing/portal";
const STARTER_LOAD_SUMMARY_ROUTE: &str = "/api/starter-tms/load-summary";
const STARTER_LOAD_STATUSES_ROUTE: &str = "/api/starter-tms/load-statuses";
const STARTER_SETTINGS_ROUTE: &str = "/api/starter-tms/settings";
const STARTER_PLACE_AUTOCOMPLETE_ROUTE: &str = "/api/places/autocomplete";
const STARTER_PLACE_DISTANCE_ROUTE: &str = "/api/places/distance";
const STARTER_LOAD_CREATE_ROUTE: &str = "/api/loadboard/loads";
const STARTER_LOAD_CREATE_CSRF_HEADER: &str = "x-sabertms-csrf";
const STARTER_LOAD_CREATE_CSRF_TOKEN: &str = "loads.v1";
const STARTER_LOAD_CREATE_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const STARTER_TMS_OBSERVABILITY_ROUTE: &str = "/api/starter-tms/observability/events";
const STARTER_TMS_OBSERVABILITY_CSRF_HEADER: &str = "x-sabertms-csrf";
const STARTER_TMS_OBSERVABILITY_CSRF_TOKEN: &str = "starter-tms.v1";
const STARTER_TMS_OBSERVABILITY_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const STARTER_SETTINGS_CSRF_HEADER: &str = "x-sabertms-csrf";
const STARTER_SETTINGS_CSRF_TOKEN: &str = "starter-tms.v1";
const STARTER_SETTINGS_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const STARTER_PLACE_AUTOCOMPLETE_LIMIT: usize = 5;
const STARTER_PICKUP_DATALIST_ID: &str = "starter-pickup-place-options";
const STARTER_DROPOFF_DATALIST_ID: &str = "starter-dropoff-place-options";
const STARTER_TMS_PANEL_HEADING_ID: &str = "starter-tms-panel-heading";
const STARTER_TMS_FORM_STATUS_ID: &str = "starter-tms-form-status";
const STARTER_TMS_VALIDATION_SUMMARY_ID: &str = "starter-tms-validation-summary";
const STARTER_TMS_MILEAGE_STATUS_ID: &str = "starter-tms-mileage-status";
const STARTER_TMS_CREATED_LOAD_STATUS_ID: &str = "starter-tms-created-load-status";
const STARTER_DOCUMENT_UPLOADS_ENABLED: bool = false;
const STARTER_DOCUMENT_CHECKLIST_ONLY_COPY: &str =
    "Checklist only. File uploads are not enabled in Starter TMS yet.";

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
    Review,
}

impl StarterTmsSection {
    fn id(self) -> &'static str {
        match self {
            Self::BuildLoad => "build-load",
            Self::Route => "route",
            Self::Freight => "freight",
            Self::Docs => "docs",
            Self::Review => "review",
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
enum StarterLoadStatusesState {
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
struct StarterDocumentOption {
    kind: &'static str,
    label: &'static str,
    detail: &'static str,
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

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterSettingsUpdatePayload {
    account: StarterSettingsAccountUpdate,
    company: StarterCompanySettings,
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
    pickup_location: String,
    pickup_date: String,
    dropoff_location: String,
    delivery_date: String,
    equipment: String,
    commodity: String,
    weight: String,
    required_docs: StarterDocumentChecklist,
    pickup_selection: Option<StarterPlaceSelection>,
    dropoff_selection: Option<StarterPlaceSelection>,
    mileage: StarterMileageDraft,
}

impl Default for StarterTmsDraft {
    fn default() -> Self {
        Self {
            customer_name: String::new(),
            customer_contact: String::new(),
            load_reference: String::new(),
            pickup_location: String::new(),
            pickup_date: String::new(),
            dropoff_location: String::new(),
            delivery_date: String::new(),
            equipment: String::new(),
            commodity: String::new(),
            weight: String::new(),
            required_docs: StarterDocumentChecklist::default(),
            pickup_selection: None,
            dropoff_selection: None,
            mileage: StarterMileageDraft::default(),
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
        .expect("starter TMS Build Load must be backed by the Loads Feature Library entry")
}

fn starter_tms_nav_items() -> Vec<StarterTmsNavItem> {
    let source = starter_tms_feature_library_source();

    vec![
        StarterTmsNavItem {
            section: StarterTmsSection::BuildLoad,
            label: "Build Load",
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
            label: "Docs",
            summary: "Required paperwork",
            source_feature_id: source.id,
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterTmsNavItem {
            section: StarterTmsSection::Review,
            label: "Review",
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
        StarterTmsSection::BuildLoad => STARTER_BUILD_LOAD_TITLE,
        StarterTmsSection::Route => "Route",
        StarterTmsSection::Freight => "Freight",
        StarterTmsSection::Docs => "Docs",
        StarterTmsSection::Review => "Review Draft",
    }
}

fn starter_section_summary(section: StarterTmsSection) -> &'static str {
    match section {
        StarterTmsSection::BuildLoad => TMS_SHELL_READY_MESSAGE,
        StarterTmsSection::Route => "Add pickup and drop-off details with place lookup.",
        StarterTmsSection::Freight => "Capture the equipment and freight basics.",
        StarterTmsSection::Docs => "Select the paperwork this load needs.",
        StarterTmsSection::Review => "Check the draft before the load workspace is enabled.",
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
            card("Starter draft", "Customer-safe load intake only."),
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
            card("Checklist only", "No Starter file storage in this batch."),
            card("Create ready", "Selected docs move with the load request."),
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
                            "Starter access is required before estimating mileage.",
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
        "equipment" => draft.equipment = value,
        "commodity" => draft.commodity = value,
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
        "pickup_location" => draft.pickup_location.clone(),
        "pickup_date" => draft.pickup_date.clone(),
        "dropoff_location" => draft.dropoff_location.clone(),
        "delivery_date" => draft.delivery_date.clone(),
        "equipment" => draft.equipment.clone(),
        "commodity" => draft.commodity.clone(),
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
        &draft.pickup_location,
        &draft.pickup_date,
        &draft.dropoff_location,
        &draft.delivery_date,
        &draft.equipment,
        &draft.commodity,
        &draft.weight,
    ]
    .iter()
    .any(|value| !value.trim().is_empty())
        || draft.required_docs.has_selection()
        || draft.pickup_selection.is_some()
        || draft.dropoff_selection.is_some()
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
        "subscription_denial",
        "place_autocomplete_failure",
        "mileage_provider_failure",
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
) -> bool {
    !starter_draft_can_submit(draft)
        || matches!(
            create_state,
            StarterLoadCreateState::Submitting | StarterLoadCreateState::Created
        )
}

fn starter_submit_label(
    draft: &StarterTmsDraft,
    create_state: StarterLoadCreateState,
) -> &'static str {
    match create_state {
        StarterLoadCreateState::Submitting => "Creating load",
        StarterLoadCreateState::Created => "Load created",
        StarterLoadCreateState::Idle | StarterLoadCreateState::Failed => {
            if starter_draft_can_submit(draft) {
                "Create load"
            } else {
                "Complete required fields"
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
        402 => "Starter access is required before creating a load.",
        403 => "Your account cannot create loads yet.",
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

fn starter_load_summary_count_label(count: usize) -> String {
    match count {
        0 => "No created loads".to_string(),
        1 => "1 created load".to_string(),
        count => format!("{count} created loads"),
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
        StarterSettingsState::Failed => "Unavailable",
    }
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
        format!("{identity}.{suffix}{status} Next step: continue from this Starter TMS shell."),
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
                .confirm_with_message("Clear this Starter TMS draft?")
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
        "Saving Starter account settings.",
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
                            "Starter account settings saved.",
                        )));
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
                    403 => "Your account cannot update Starter settings yet.",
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
            <label class=move || starter_field_class(&draft.get(), field_id) for=field.id>
                <span>{field.label}</span>
                <input
                    id=field.id
                    name=field.id
                    type=field.input_type
                    placeholder=field.placeholder
                    autocomplete="off"
                    list=STARTER_PICKUP_DATALIST_ID
                    aria-invalid=move || starter_field_is_blocked(&draft.get(), field_id).to_string()
                    aria-describedby=starter_field_issue_id(field_id)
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
                {starter_place_datalist_view(STARTER_PICKUP_DATALIST_ID, pickup_suggestions)}
                {starter_field_issue_view(draft, field_id)}
            </label>
        }
        .into_view(),
        StarterAutocompleteKind::Place if field.id == "dropoff_location" => view! {
            <label class=move || starter_field_class(&draft.get(), field_id) for=field.id>
                <span>{field.label}</span>
                <input
                    id=field.id
                    name=field.id
                    type=field.input_type
                    placeholder=field.placeholder
                    autocomplete="off"
                    list=STARTER_DROPOFF_DATALIST_ID
                    aria-invalid=move || starter_field_is_blocked(&draft.get(), field_id).to_string()
                    aria-describedby=starter_field_issue_id(field_id)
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
                {starter_place_datalist_view(STARTER_DROPOFF_DATALIST_ID, dropoff_suggestions)}
                {starter_field_issue_view(draft, field_id)}
            </label>
        }
        .into_view(),
        _ => view! {
            <label class=move || starter_field_class(&draft.get(), field_id) for=field.id>
                <span>{field.label}</span>
                <input
                    id=field.id
                    name=field.id
                    type=field.input_type
                    placeholder=field.placeholder
                    autocomplete="off"
                    aria-invalid=move || starter_field_is_blocked(&draft.get(), field_id).to_string()
                    aria-describedby=starter_field_issue_id(field_id)
                    prop:value=move || starter_draft_field_value(&draft.get(), field_id)
                    on:input=move |event| {
                        let value = event_target_value(&event);
                        draft.update(|draft| {
                            starter_update_draft_field(draft, field_id, value, &[]);
                        });
                    }
                />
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

fn starter_document_readiness_view(draft: RwSignal<StarterTmsDraft>) -> View {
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
                <span>"Checklist only"</span>
                <p>{STARTER_DOCUMENT_CHECKLIST_ONLY_COPY}</p>
                <p>"Selected requirements are saved with the draft and sent with Create load; files can be handled after the load workspace is ready."</p>
            </div>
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

fn starter_mileage_action_disabled(draft: &StarterTmsDraft) -> bool {
    draft.mileage.state == StarterMileageEstimateState::Estimating
        || starter_place_distance_route(draft).is_none()
}

fn starter_mileage_card_view(
    draft: RwSignal<StarterTmsDraft>,
    draft_notice: RwSignal<Option<StarterDraftNotice>>,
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
                prop:disabled=move || starter_mileage_action_disabled(&draft.get())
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
                            <span>"Created"</span>
                            <strong>{load_number}</strong>
                        </div>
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
                        <p>"Next step: continue from this Starter TMS shell while your load workspace is prepared."</p>
                    </div>
                }
            })}
    }
    .into_view()
}

fn starter_load_summary_view(
    load_summary: RwSignal<StarterLoadSummaryResponse>,
    load_summary_state: RwSignal<StarterLoadSummaryState>,
) -> View {
    view! {
        <section
            class="starter-load-summary"
            aria-label="Created Starter loads"
            aria-live="polite"
            aria-busy=move || (load_summary_state.get() == StarterLoadSummaryState::Loading).to_string()
        >
            <div class="starter-load-summary-header">
                <div>
                    <span>"Created loads"</span>
                    <strong>{move || starter_load_summary_count_label(load_summary.get().loads.len())}</strong>
                </div>
                <em>{move || match load_summary_state.get() {
                    StarterLoadSummaryState::Loading => "Checking",
                    StarterLoadSummaryState::Empty => "Empty",
                    StarterLoadSummaryState::Ready => "Ready",
                    StarterLoadSummaryState::Failed => "Unavailable",
                }}</em>
            </div>
            {move || match load_summary_state.get() {
                StarterLoadSummaryState::Loading => view! {
                    <p class="starter-load-summary-message">
                        "Looking for created Starter loads in this workspace."
                    </p>
                }.into_view(),
                StarterLoadSummaryState::Failed => view! {
                    <p class="starter-load-summary-message starter-load-summary-error" role="status">
                        "Created-load summary is temporarily unavailable. New loads can still be created from this shell."
                    </p>
                }.into_view(),
                StarterLoadSummaryState::Empty => view! {
                    <p class="starter-load-summary-message">
                        "No Starter loads have been created in this workspace yet."
                    </p>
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
                                    "Continue from this Starter TMS shell while your load workspace is prepared.".to_string()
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
) -> View {
    view! {
        <section
            class="starter-status-lifecycle"
            aria-label="Starter load status lifecycle"
            aria-live="polite"
            aria-busy=move || (load_statuses_state.get() == StarterLoadStatusesState::Loading).to_string()
        >
            <div class="starter-status-lifecycle-header">
                <div>
                    <span>"Status lifecycle"</span>
                    <strong>{move || starter_load_statuses_count_label(load_statuses.get().statuses.len())}</strong>
                </div>
                <em>"Read only"</em>
            </div>
            <p class="starter-status-lifecycle-copy">
                "Starter status changes are handled by Saber TMS support. This shell shows customer-safe status and next steps only."
            </p>
            {move || match load_statuses_state.get() {
                StarterLoadStatusesState::Loading => view! {
                    <p class="starter-status-lifecycle-message">
                        "Checking current Starter load status."
                    </p>
                }.into_view(),
                StarterLoadStatusesState::Failed => view! {
                    <p class="starter-status-lifecycle-message starter-status-lifecycle-error" role="status">
                        "Status lifecycle is temporarily unavailable. Created loads remain visible above."
                    </p>
                }.into_view(),
                StarterLoadStatusesState::Empty => view! {
                    <p class="starter-status-lifecycle-message">
                        "No Starter status records are available yet."
                    </p>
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
                                let mutation_state = if item.read_only || !load_statuses.get_untracked().mutation_allowed {
                                    "Read only".to_string()
                                } else {
                                    "Contact support".to_string()
                                };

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

fn starter_settings_option_value(value: Option<String>) -> String {
    value.unwrap_or_default()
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
                            "Starter workspace".to_string()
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
                        <p>"Starter settings are temporarily unavailable."</p>
                        <button
                            type="button"
                            on:click=move |_| fetch_starter_settings(starter_settings, starter_settings_state)
                        >
                            "Retry"
                        </button>
                    </div>
                }.into_view(),
                StarterSettingsState::Ready | StarterSettingsState::Saving | StarterSettingsState::Saved => view! {
                    <div class="starter-settings-grid">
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
                                "Not enabled"
                            }}</strong>
                        </div>
                        <div>
                            <span>"Billing"</span>
                            <strong>{move || if starter_settings.get().billing.billing_contact_placeholder {
                                "Contact only"
                            } else {
                                "Unavailable"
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

fn starter_section_view(
    section: StarterTmsSection,
    draft: RwSignal<StarterTmsDraft>,
    pickup_suggestions: RwSignal<Vec<StarterPlaceSuggestion>>,
    dropoff_suggestions: RwSignal<Vec<StarterPlaceSuggestion>>,
    draft_storage_key: RwSignal<Option<String>>,
    draft_notice: RwSignal<Option<StarterDraftNotice>>,
    create_state: RwSignal<StarterLoadCreateState>,
    created_load: RwSignal<Option<StarterCreatedLoad>>,
    load_summary: RwSignal<StarterLoadSummaryResponse>,
    load_summary_state: RwSignal<StarterLoadSummaryState>,
    load_statuses: RwSignal<StarterLoadStatusesResponse>,
    load_statuses_state: RwSignal<StarterLoadStatusesState>,
    starter_settings: RwSignal<StarterSettingsResponse>,
    starter_settings_state: RwSignal<StarterSettingsState>,
    active_section: RwSignal<StarterTmsSection>,
) -> View {
    let fields = starter_fields_for_section(section);
    let cards = starter_section_cards(section);

    view! {
        <div class="starter-build-load-panel">
            <div class="starter-build-load-header">
                <span>"Starter TMS"</span>
                <h1 id=STARTER_TMS_PANEL_HEADING_ID>{starter_section_heading(section)}</h1>
                <p>{starter_section_summary(section)}</p>
            </div>
            <form
                class="starter-build-load-form"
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
                    starter_document_readiness_view(draft)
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
                            starter_mileage_card_view(draft, draft_notice)
                        } else {
                            view! {}.into_view()
                        }}
                    }
                    .into_view()
                }}
                {starter_created_load_card_view(created_load)}
                {starter_load_summary_view(load_summary, load_summary_state)}
                {starter_load_status_lifecycle_view(load_statuses, load_statuses_state)}
                {starter_settings_panel_view(
                    starter_settings,
                    starter_settings_state,
                    draft_notice,
                )}
                <div class="starter-new-load-actions">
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
                            )
                        }
                        on:click=move |_| {
                            let current_draft = draft.get_untracked();
                            if starter_load_create_action_disabled(
                                &current_draft,
                                create_state.get_untracked(),
                            ) {
                                if !starter_draft_can_submit(&current_draft) {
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
                                    load_summary,
                                    load_summary_state,
                                    load_statuses,
                                    load_statuses_state,
                                );
                            }
                        }
                    >
                        {move || starter_submit_label(&draft.get(), create_state.get())}
                    </button>
                    <button type="submit">"Save draft"</button>
                    <button
                        type="button"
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
                        "Clear"
                    </button>
                </div>
            </form>
        </div>
    }
    .into_view()
}

#[component]
pub fn TmsShellPage() -> impl IntoView {
    let navigate = use_navigate();
    let company = create_rw_signal("Workspace".to_string());
    let account = create_rw_signal("Signed in".to_string());
    let loading = create_rw_signal(true);
    let active_section = create_rw_signal(StarterTmsSection::BuildLoad);
    let starter_draft = create_rw_signal(StarterTmsDraft::default());
    let starter_draft_storage_key = create_rw_signal(None::<String>);
    let starter_draft_notice = create_rw_signal(None::<StarterDraftNotice>);
    let starter_load_create_state = create_rw_signal(StarterLoadCreateState::Idle);
    let starter_created_load = create_rw_signal(None::<StarterCreatedLoad>);
    let starter_load_summary = create_rw_signal(StarterLoadSummaryResponse::default());
    let starter_load_summary_state = create_rw_signal(StarterLoadSummaryState::Loading);
    let starter_load_statuses = create_rw_signal(StarterLoadStatusesResponse::default());
    let starter_load_statuses_state = create_rw_signal(StarterLoadStatusesState::Loading);
    let starter_settings = create_rw_signal(StarterSettingsResponse::default());
    let starter_settings_state = create_rw_signal(StarterSettingsState::Loading);
    let pickup_suggestions = create_rw_signal(Vec::<StarterPlaceSuggestion>::new());
    let dropoff_suggestions = create_rw_signal(Vec::<StarterPlaceSuggestion>::new());
    let session_navigate = navigate.clone();

    create_effect(move |_| {
        let navigate = session_navigate.clone();
        spawn_local(async move {
            let Ok(response) = Request::get(TMS_SHELL_SESSION_ROUTE).send().await else {
                starter_load_summary_state.set(StarterLoadSummaryState::Failed);
                starter_load_statuses_state.set(StarterLoadStatusesState::Failed);
                starter_settings_state.set(StarterSettingsState::Failed);
                loading.set(false);
                return;
            };
            if !response.ok() {
                starter_load_summary_state.set(StarterLoadSummaryState::Failed);
                starter_load_statuses_state.set(StarterLoadStatusesState::Failed);
                starter_settings_state.set(StarterSettingsState::Failed);
                loading.set(false);
                return;
            }
            let Ok(session) = response.json::<TmsShellSessionResponse>().await else {
                starter_load_summary_state.set(StarterLoadSummaryState::Failed);
                starter_load_statuses_state.set(StarterLoadStatusesState::Failed);
                starter_settings_state.set(StarterSettingsState::Failed);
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
            fetch_starter_load_summary(starter_load_summary, starter_load_summary_state);
            fetch_starter_load_statuses(starter_load_statuses, starter_load_statuses_state);
            fetch_starter_settings(starter_settings, starter_settings_state);
            loading.set(false);
        });
    });

    let sign_out = move |_| {
        let navigate = navigate.clone();
        spawn_local(async move {
            let _ = Request::post(TMS_SHELL_LOGOUT_ROUTE).send().await;
            navigate("/login", Default::default());
        });
    };

    view! {
        <main class="tms-shell-page" aria-label="Saber TMS">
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
                </div>
                <div class="tms-shell-account">
                    <span>{move || if loading.get() { "Opening".to_string() } else { account.get() }}</span>
                    <button type="button" on:click=sign_out>"Sign out"</button>
                </div>
            </header>
            <section class="tms-shell-workspace starter-tms-workspace">
                <aside
                    class="starter-tms-rail"
                    role="navigation"
                    aria-label="Build load workflow"
                >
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
                                        let issues = starter_validation_issues(&starter_draft.get());
                                        starter_section_badge_label(&issues, section)
                                            .map(|label| view! {
                                                <em class="starter-nav-issue-badge">{label}</em>
                                            })
                                    }}
                                </button>
                            }
                        })
                        .collect_view()}
                </aside>
                <section
                    class="starter-tms-panel"
                    aria-labelledby=STARTER_TMS_PANEL_HEADING_ID
                    aria-live="polite"
                >
                    {move || starter_section_view(
                        active_section.get(),
                        starter_draft,
                        pickup_suggestions,
                        dropoff_suggestions,
                        starter_draft_storage_key,
                        starter_draft_notice,
                        starter_load_create_state,
                        starter_created_load,
                        starter_load_summary,
                        starter_load_summary_state,
                        starter_load_statuses,
                        starter_load_statuses_state,
                        starter_settings,
                        starter_settings_state,
                        active_section,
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
    fn starter_build_load_workflow_is_sourced_from_feature_library() {
        let source_feature = starter_tms_feature_library_source();
        let nav_items = starter_tms_nav_items();

        assert_eq!(source_feature.id, "loads");
        assert_eq!(source_feature.label, "Loads");
        assert_eq!(source_feature.browser_route, "/loads");
        assert_eq!(source_feature.read_api_route, Some("/api/loadboard/loads"));
        assert_eq!(
            nav_items.iter().map(|item| item.label).collect::<Vec<_>>(),
            vec!["Build Load", "Route", "Freight", "Docs", "Review"]
        );
        assert!(nav_items
            .iter()
            .all(|item| item.source_feature_id == source_feature.id));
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
        assert_eq!(StarterTmsSection::BuildLoad.id(), "build-load");
        assert_eq!(StarterTmsSection::Docs.id(), "docs");
        assert_eq!(StarterTmsSection::Review.id(), "review");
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
            provider: "google_distance_matrix".to_string(),
        };
        let mileage = starter_mileage_success_draft(&response).expect("valid mileage");

        assert_eq!(mileage.state, StarterMileageEstimateState::Ready);
        assert_eq!(mileage.estimated_miles.as_deref(), Some("200.0"));
        assert_eq!(mileage.distance_text.as_deref(), Some("200 mi"));
        assert_eq!(mileage.duration_text.as_deref(), Some("3 hours 8 mins"));
        assert!(!mileage.uses_fake_mileage);
    }

    #[test]
    fn starter_mileage_rejects_zero_distance_without_fake_fallback() {
        let response = StarterPlaceDistanceResponse {
            miles: 0.0,
            meters: 0,
            distance_text: String::new(),
            duration_text: None,
            provider: "google_distance_matrix".to_string(),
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
            provider: "google_distance_matrix".to_string(),
        })
        .expect("valid mileage");

        draft
    }

    #[test]
    fn starter_create_payload_maps_valid_draft_to_load_create_contract() {
        let draft = valid_starter_draft();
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
        assert!(create_required.message.contains("Starter access"));
        assert!(!create_required.message.contains("price"));
        assert!(!create_required.message.contains("Stripe"));
        assert!(!production_source.contains("STRIPE_SECRET_KEY"));
        assert!(!production_source.contains("STRIPE_STARTER_PRICE_ID"));
        assert!(!production_source.contains("price_"));
        assert!(!production_source.contains("sk_"));
    }

    #[test]
    fn starter_create_request_uses_csrf_idempotency_and_blocks_duplicates() {
        let mut draft = valid_starter_draft();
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
            StarterLoadCreateState::Idle
        ));
        assert!(starter_load_create_action_disabled(
            &draft,
            StarterLoadCreateState::Submitting
        ));
        assert!(starter_load_create_action_disabled(
            &draft,
            StarterLoadCreateState::Created
        ));
        assert_eq!(
            starter_submit_label(&draft, StarterLoadCreateState::Submitting),
            "Creating load"
        );
        assert_eq!(
            starter_submit_label(&draft, StarterLoadCreateState::Created),
            "Load created"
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
            "aria-label=\"Build load workflow\"",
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
        assert!(notice.message.contains("Starter TMS shell"));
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
                "Continue from this Starter TMS shell while your load workspace is prepared."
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
    }

    #[test]
    fn starter_validation_reports_required_blockers_and_first_invalid_target() {
        let draft = StarterTmsDraft::default();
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
            starter_submit_label(&draft, StarterLoadCreateState::Idle),
            "Complete required fields"
        );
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
            starter_submit_label(&draft, StarterLoadCreateState::Idle),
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
    fn starter_docs_surface_is_checklist_only_without_upload_route() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let docs_cards = starter_section_cards(StarterTmsSection::Docs);

        assert!(!STARTER_DOCUMENT_UPLOADS_ENABLED);
        assert!(STARTER_DOCUMENT_CHECKLIST_ONLY_COPY.contains("Checklist only"));
        assert!(docs_cards.iter().any(|card| card.label == "Checklist only"));
        assert!(!production_source.contains("type=\"file\""));
        assert!(!production_source.contains("/api/documents"));
        assert!(!production_source.contains("/attachments"));
        assert!(!production_source.contains("Request::post(STARTER_DOCUMENT"));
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
    fn starter_docs_route_contract_is_logged_without_attachment_routes() {
        let routes = include_str!("../../../apiroutes.md");

        assert!(routes.contains("Starter TMS Batch 06 route contract"));
        assert!(routes.contains("browser routes `/tms` and `/home`"));
        assert!(routes.contains("checklist-only"));
        assert!(routes.contains("No document upload, attachment staging"));
    }

    #[test]
    fn customer_shell_production_source_excludes_feature_heavy_content() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);

        for forbidden in [
            "Load Boards",
            "Tracking",
            "LTL Orders",
            "EDI",
            "Documents",
            "Customers",
            "Carriers",
            "Assets",
            "Rates",
            "Accounting",
            "Factoring",
            "Carrier Payments",
            "IFTA",
            "Integrations",
            "Compliance",
            "Audit",
            "Search Quality",
            "sabertech.admin.access",
        ] {
            assert!(
                !production_source.contains(forbidden),
                "clean customer shell must not expose {forbidden}"
            );
        }
        assert!(!TMS_SHELL_READY_MESSAGE.contains("/api/"));
    }
}
