use leptos::*;
use leptos_router::use_query_map;
use serde::{Deserialize, Serialize};

const LTL_ORDER_INTAKE_BROWSER_ROUTE: &str = "/ltl-orders/new";
const LTL_ORDER_INTAKE_CREATE_ROUTE: &str = "/api/ltl/orders";
const LTL_ORDER_RATING_ROUTE: &str = "/api/ltl/orders/rates";
const LTL_ORDER_CARRIER_SELECTION_ROUTE_SUFFIX: &str = "carrier-selection";
const LTL_ORDER_TENDER_ROUTE_SUFFIX: &str = "tenders";
const LTL_ORDER_DOCUMENT_GENERATE_ROUTE_SUFFIX: &str = "documents/generate";
const LTL_ORDER_PICKUP_SCHEDULE_ROUTE_SUFFIX: &str = "pickup-schedule";
const LTL_ORDER_CONSOLIDATION_CANDIDATES_ROUTE_SUFFIX: &str = "consolidation-candidates";
const LTL_ORDER_CONSOLIDATION_DECISIONS_ROUTE_SUFFIX: &str = "consolidation-decisions";
const LTL_ORDER_ROUTING_GUIDE_ROUTE_SUFFIX: &str = "routing-guide";
const LTL_ORDER_ETA_ROUTE_SUFFIX: &str = "eta";
const LTL_ORDER_TRACKING_EVENTS_ROUTE_SUFFIX: &str = "tracking-events";
const LTL_ORDER_EXCEPTIONS_ROUTE_SUFFIX: &str = "exceptions";
const LTL_ORDER_DOCUMENTS_ROUTE_SUFFIX: &str = "documents";
const LTL_ORDER_CUSTOMER_NOTIFICATIONS_ROUTE_SUFFIX: &str = "customer-notifications";
const LTL_ORDER_CARRIER_COMMUNICATIONS_ROUTE_SUFFIX: &str = "carrier-communications";
const LTL_TRACKING_EVENT_STATUSES: &[&str] = &[
    "pickup",
    "in_transit",
    "terminal_arrival",
    "terminal_departure",
    "out_for_delivery",
    "delivered",
    "exception",
    "refused",
];
const LTL_EXCEPTION_TYPES: &[&str] = &[
    "missed_pickup",
    "osd",
    "reweigh",
    "reclass",
    "damage",
    "shortage",
    "refusal",
    "appointment_issue",
    "carrier_delay",
];
const LTL_DOCUMENT_TYPES: &[&str] = &[
    "bol",
    "pod",
    "delivery_receipt",
    "invoice",
    "claim_document",
    "photo",
    "carrier_document",
];
const LTL_CUSTOMER_NOTIFICATION_EVENTS: &[&str] = &[
    "tendered",
    "picked_up",
    "delayed",
    "out_for_delivery",
    "delivered",
    "exception",
];
const LTL_CARRIER_COMMUNICATION_REQUEST_TYPES: &[&str] = &[
    "pickup_update",
    "tracking_update",
    "document_update",
    "exception_clarification",
];
const LTL_VALID_FREIGHT_CLASSES: &[&str] = &[
    "50", "55", "60", "65", "70", "77.5", "85", "92.5", "100", "110", "125", "150", "175", "200",
    "250", "300", "400", "500",
];
const LTL_VALID_PACKAGE_TYPES: &[&str] = &[
    "bag", "box", "bundle", "carton", "crate", "drum", "pallet", "roll", "skid", "tote",
];

const TABS: &[&str] = &["Orders", "Quotes", "Pickup", "In Transit", "Exceptions"];
const INSPECTOR: &[&str] = &[
    "Order",
    "Status",
    "Customer",
    "Shipper",
    "Consignee",
    "Pickup",
    "Delivery",
    "Carrier",
    "PRO",
    "Margin",
    "Exception",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LtlOrderColumn {
    label: &'static str,
    sort_key: Option<&'static str>,
    numeric: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlOrderIntakeDraft {
    customer: String,
    shipper: String,
    consignee: String,
    pickup_date: String,
    pickup_window: String,
    delivery_date: String,
    delivery_window: String,
    pieces: String,
    weight: String,
    freight_class: String,
    commodity: String,
    accessorials: String,
    #[serde(default)]
    accessorial_codes: Vec<String>,
    references: String,
    billing_terms: String,
    special_instructions: String,
    freight_lines: Vec<LtlFreightLineItem>,
    #[serde(default)]
    rating_request: Option<LtlRatingRequestDraft>,
    #[serde(default)]
    carrier_selection: Option<LtlCarrierSelectionDraft>,
    #[serde(default)]
    tender: Option<LtlTenderDraft>,
    #[serde(default)]
    document_generation: Option<LtlDocumentGenerationDraft>,
    #[serde(default)]
    pickup_schedule: Option<LtlPickupScheduleDraft>,
    #[serde(default)]
    consolidation_candidates: Vec<LtlConsolidationCandidate>,
    #[serde(default)]
    routing_guide_result: Option<LtlRoutingGuideResult>,
    #[serde(default)]
    eta: Option<LtlEtaResult>,
    #[serde(default)]
    tracking_events: Vec<LtlTrackingEvent>,
    #[serde(default)]
    exceptions: Vec<LtlException>,
    #[serde(default)]
    document_management: Option<LtlDocumentManagementState>,
    #[serde(default)]
    customer_notifications: Vec<LtlCustomerNotification>,
    #[serde(default)]
    carrier_communications: Vec<LtlCarrierCommunication>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlFreightLineItem {
    pieces: String,
    package_type: String,
    weight: String,
    length: String,
    width: String,
    height: String,
    nmfc: String,
    freight_class: String,
    commodity: String,
    stackable: bool,
    hazardous: bool,
    temperature: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LtlFreightLineError {
    line_index: usize,
    code: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LtlAccessorialOption {
    code: &'static str,
    label: &'static str,
    applies_to_rating: bool,
    applies_to_billing: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LtlRatingSourceOption {
    code: &'static str,
    label: &'static str,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlRatingSourceResponse {
    source: String,
    state: String,
    quote_id: Option<String>,
    rate_id: Option<String>,
    expires_at: Option<String>,
    failure_code: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlRatingRequestDraft {
    state: String,
    quote_id: Option<String>,
    rate_id: Option<String>,
    expires_at: Option<String>,
    source_responses: Vec<LtlRatingSourceResponse>,
    #[serde(default)]
    rate_options: Vec<LtlRateComparisonOption>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlRateComparisonOption {
    carrier: String,
    service_level: String,
    transit_days: i32,
    cost_cents: i64,
    fuel_cents: i64,
    accessorial_cents: i64,
    liability_limit_cents: i64,
    reliability_score: i32,
    quote_id: String,
    rate_id: String,
    expires_at: String,
    valid: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LtlRateComparisonRow {
    carrier: String,
    service_level: String,
    transit_days: i32,
    cost_cents: i64,
    fuel_cents: i64,
    accessorial_cents: i64,
    total_cents: i64,
    liability_limit_cents: i64,
    reliability_score: i32,
    quote_id: String,
    rate_id: String,
    expires_at: String,
    selection_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCarrierSelectionDraft {
    carrier: String,
    reason: String,
    quote_id: String,
    rate_id: String,
    service_level: String,
    expires_at: String,
    override_required: bool,
    override_reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlTenderDraft {
    tender_id: Option<String>,
    carrier: String,
    status: String,
    confirmation: Option<String>,
    sent_at: String,
    actor: String,
    provider_response: String,
    quote_id: String,
    rate_id: String,
    service_level: String,
    retry_of: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlGeneratedDocument {
    document_id: String,
    document_type: String,
    label: String,
    order_id: String,
    pro_number: String,
    references: Vec<String>,
    generated_at: String,
    actor: String,
    generation_count: u32,
    regenerated_from: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlDocumentGenerationDraft {
    order_id: String,
    pro_number: String,
    documents: Vec<LtlGeneratedDocument>,
    actor: String,
    generated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlManagedDocumentInput {
    document_id: String,
    document_type: String,
    label: String,
    scan_state: String,
    permission: String,
    source: String,
    uploaded_by: String,
    uploaded_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlManagedDocument {
    document_id: String,
    document_type: String,
    label: String,
    scan_state: String,
    permission: String,
    source: String,
    uploaded_by: String,
    uploaded_at: String,
    release_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlDocumentManagementState {
    order_id: String,
    documents: Vec<LtlManagedDocument>,
    missing_required_documents: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCustomerNotificationTemplate {
    template_id: String,
    event: String,
    channel: String,
    approved: bool,
    subject: String,
    body: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCustomerNotificationRequest {
    order_id: String,
    event: String,
    customer: String,
    recipient: String,
    channel: String,
    template_id: Option<String>,
    controlled_text: Option<String>,
    actor: String,
    sent_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCustomerNotification {
    notification_id: String,
    order_id: String,
    event: String,
    customer: String,
    recipient: String,
    channel: String,
    template_id: Option<String>,
    source: String,
    message: String,
    actor: String,
    sent_at: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCarrierCommunicationRequest {
    order_id: String,
    request_type: String,
    channel: String,
    recipient: String,
    requested_at: String,
    actor: String,
    message: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCarrierCommunication {
    communication_id: String,
    order_id: String,
    request_type: String,
    channel: String,
    recipient: String,
    requested_at: String,
    actor: String,
    message: String,
    response_state: String,
    response: Option<String>,
    responded_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlPickupScheduleHistoryEntry {
    operation: String,
    pickup_date: String,
    pickup_window: String,
    contact: String,
    instructions: String,
    confirmation_number: Option<String>,
    actor: String,
    timestamp: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlPickupScheduleDraft {
    order_id: String,
    carrier: String,
    pickup_date: String,
    pickup_window: String,
    contact: String,
    instructions: String,
    confirmation_number: Option<String>,
    actor: String,
    scheduled_at: String,
    history: Vec<LtlPickupScheduleHistoryEntry>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlConsolidationOrderSnapshot {
    order_id: String,
    origin: String,
    destination: String,
    pickup_date: String,
    customer: String,
    carrier: String,
    pool_point: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlConsolidationCandidate {
    order_id: String,
    candidate_order_id: String,
    matched_on: Vec<String>,
    state: String,
    auto_combined: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlConsolidationDecision {
    order_id: String,
    candidate_order_id: String,
    action: String,
    reason: String,
    actor: String,
    decided_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlRoutingGuideRule {
    rule_id: String,
    customer: String,
    origin: String,
    destination: String,
    carrier: String,
    service_level: String,
    priority: i32,
    active: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlRoutingGuideShipment {
    customer: String,
    origin: String,
    destination: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlRoutingGuideResult {
    rule_id: String,
    carrier: String,
    service_level: String,
    explanation: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlEtaInput {
    pickup_date: String,
    service_days: u32,
    holidays: Vec<String>,
    terminal_closed_weekdays: Vec<u32>,
    carrier: String,
    carrier_eta_date: Option<String>,
    timezone: String,
    source: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlEtaResult {
    eta_date: String,
    source: String,
    confidence: String,
    timezone: String,
    skipped_dates: Vec<String>,
    carrier: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlTrackingEventInput {
    status: String,
    occurred_at: String,
    location: String,
    carrier: String,
    carrier_event_id: Option<String>,
    provider_event_id: Option<String>,
    source: String,
    note: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlTrackingEvent {
    status: String,
    label: String,
    occurred_at: String,
    location: String,
    carrier: String,
    carrier_event_id: Option<String>,
    provider_event_id: Option<String>,
    source: String,
    note: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlExceptionInput {
    exception_type: String,
    owner: String,
    reason: String,
    severity: String,
    carrier: String,
    source_event_id: Option<String>,
    created_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlException {
    exception_id: String,
    exception_type: String,
    label: String,
    owner: String,
    reason: String,
    severity: String,
    carrier: String,
    source_event_id: Option<String>,
    state: String,
    created_at: String,
    escalated_to: Option<String>,
    escalated_reason: Option<String>,
    escalated_at: Option<String>,
    resolution: Option<String>,
    resolved_by: Option<String>,
    resolved_at: Option<String>,
}

impl LtlFreightLineError {
    fn new(line_index: usize, code: &'static str) -> Self {
        Self { line_index, code }
    }
}

const LTL_ACCESSORIAL_OPTIONS: &[LtlAccessorialOption] = &[
    LtlAccessorialOption {
        code: "liftgate",
        label: "Liftgate",
        applies_to_rating: true,
        applies_to_billing: true,
    },
    LtlAccessorialOption {
        code: "residential",
        label: "Residential",
        applies_to_rating: true,
        applies_to_billing: true,
    },
    LtlAccessorialOption {
        code: "inside_pickup",
        label: "Inside Pickup",
        applies_to_rating: true,
        applies_to_billing: true,
    },
    LtlAccessorialOption {
        code: "inside_delivery",
        label: "Inside Delivery",
        applies_to_rating: true,
        applies_to_billing: true,
    },
    LtlAccessorialOption {
        code: "limited_access",
        label: "Limited Access",
        applies_to_rating: true,
        applies_to_billing: true,
    },
    LtlAccessorialOption {
        code: "appointment",
        label: "Appointment",
        applies_to_rating: true,
        applies_to_billing: true,
    },
    LtlAccessorialOption {
        code: "notify_before_delivery",
        label: "Notify Before Delivery",
        applies_to_rating: true,
        applies_to_billing: true,
    },
    LtlAccessorialOption {
        code: "hazardous",
        label: "Hazardous",
        applies_to_rating: true,
        applies_to_billing: true,
    },
    LtlAccessorialOption {
        code: "sort_and_segregation",
        label: "Sort and Segregation",
        applies_to_rating: true,
        applies_to_billing: true,
    },
    LtlAccessorialOption {
        code: "freeze_protection",
        label: "Freeze Protection",
        applies_to_rating: true,
        applies_to_billing: true,
    },
    LtlAccessorialOption {
        code: "detention",
        label: "Detention",
        applies_to_rating: true,
        applies_to_billing: true,
    },
];

const LTL_RATING_SOURCE_OPTIONS: &[LtlRatingSourceOption] = &[
    LtlRatingSourceOption {
        code: "contracted_carriers",
        label: "Contracted Carriers",
    },
    LtlRatingSourceOption {
        code: "carrier_apis",
        label: "Carrier APIs",
    },
    LtlRatingSourceOption {
        code: "tariffs",
        label: "Tariffs",
    },
    LtlRatingSourceOption {
        code: "internal_rate_tables",
        label: "Internal Rate Tables",
    },
];

const LTL_ORDER_COLUMNS: &[LtlOrderColumn] = &[
    LtlOrderColumn {
        label: "Order",
        sort_key: None,
        numeric: false,
    },
    LtlOrderColumn {
        label: "Status",
        sort_key: Some("status"),
        numeric: false,
    },
    LtlOrderColumn {
        label: "Customer",
        sort_key: Some("customer"),
        numeric: false,
    },
    LtlOrderColumn {
        label: "Shipper",
        sort_key: None,
        numeric: false,
    },
    LtlOrderColumn {
        label: "Consignee",
        sort_key: None,
        numeric: false,
    },
    LtlOrderColumn {
        label: "Pickup",
        sort_key: Some("pickup"),
        numeric: false,
    },
    LtlOrderColumn {
        label: "Delivery ETA",
        sort_key: Some("delivery_eta"),
        numeric: false,
    },
    LtlOrderColumn {
        label: "Carrier",
        sort_key: Some("carrier"),
        numeric: false,
    },
    LtlOrderColumn {
        label: "PRO",
        sort_key: None,
        numeric: false,
    },
    LtlOrderColumn {
        label: "Pieces",
        sort_key: None,
        numeric: true,
    },
    LtlOrderColumn {
        label: "Weight",
        sort_key: None,
        numeric: true,
    },
    LtlOrderColumn {
        label: "Class",
        sort_key: None,
        numeric: true,
    },
    LtlOrderColumn {
        label: "Revenue",
        sort_key: None,
        numeric: true,
    },
    LtlOrderColumn {
        label: "Cost",
        sort_key: None,
        numeric: true,
    },
    LtlOrderColumn {
        label: "Margin",
        sort_key: Some("margin"),
        numeric: true,
    },
    LtlOrderColumn {
        label: "Exception",
        sort_key: Some("exception"),
        numeric: false,
    },
];

fn ltl_order_column_labels() -> Vec<&'static str> {
    LTL_ORDER_COLUMNS
        .iter()
        .map(|column| column.label)
        .collect()
}

fn ltl_sortable_column_labels() -> Vec<&'static str> {
    LTL_ORDER_COLUMNS
        .iter()
        .filter(|column| column.sort_key.is_some())
        .map(|column| column.label)
        .collect()
}

fn ltl_sortable_tokens() -> Vec<String> {
    LTL_ORDER_COLUMNS
        .iter()
        .filter_map(|column| column.sort_key)
        .flat_map(|sort_key| [format!("{sort_key}_asc"), format!("{sort_key}_desc")])
        .collect()
}

fn ltl_sort_href(sort_key: &str) -> String {
    format!("/ltl-orders?sort={sort_key}_asc")
}

fn ltl_next_sort_href(sort_key: &str, current_sort: &str) -> String {
    let ascending = format!("{sort_key}_asc");
    let descending = format!("{sort_key}_desc");
    if current_sort == ascending {
        format!("/ltl-orders?sort={descending}")
    } else {
        format!("/ltl-orders?sort={ascending}")
    }
}

fn ltl_sort_aria(sort_key: &str, current_sort: &str) -> &'static str {
    if current_sort == format!("{sort_key}_asc") {
        "ascending"
    } else if current_sort == format!("{sort_key}_desc") {
        "descending"
    } else {
        "none"
    }
}

fn ltl_order_intake_create_route() -> &'static str {
    LTL_ORDER_INTAKE_CREATE_ROUTE
}

fn ltl_order_rating_route() -> &'static str {
    LTL_ORDER_RATING_ROUTE
}

fn ltl_order_carrier_selection_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_CARRIER_SELECTION_ROUTE_SUFFIX
    )
}

fn ltl_order_tender_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_TENDER_ROUTE_SUFFIX
    )
}

fn ltl_order_tender_retry_route(order_id: &str, tender_id: &str) -> String {
    format!(
        "{}/{}/retry",
        ltl_order_tender_route(order_id),
        tender_id.trim_matches('/')
    )
}

fn ltl_order_document_generation_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_DOCUMENT_GENERATE_ROUTE_SUFFIX
    )
}

fn ltl_order_document_regeneration_route(order_id: &str, document_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/documents/{}/regenerate",
        order_id.trim_matches('/'),
        document_id.trim_matches('/')
    )
}

fn ltl_order_documents_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_DOCUMENTS_ROUTE_SUFFIX
    )
}

fn ltl_order_document_link_route(order_id: &str, document_id: &str) -> String {
    format!(
        "{}/{}/link",
        ltl_order_documents_route(order_id),
        document_id.trim_matches('/')
    )
}

fn ltl_order_document_scan_route(order_id: &str, document_id: &str) -> String {
    format!(
        "{}/{}/scan",
        ltl_order_documents_route(order_id),
        document_id.trim_matches('/')
    )
}

fn ltl_order_customer_notifications_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_CUSTOMER_NOTIFICATIONS_ROUTE_SUFFIX
    )
}

fn ltl_order_customer_notification_preview_route(order_id: &str) -> String {
    format!(
        "{}/preview",
        ltl_order_customer_notifications_route(order_id)
    )
}

fn ltl_order_carrier_communications_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_CARRIER_COMMUNICATIONS_ROUTE_SUFFIX
    )
}

fn ltl_order_carrier_communication_response_route(
    order_id: &str,
    communication_id: &str,
) -> String {
    format!(
        "{}/{}/response",
        ltl_order_carrier_communications_route(order_id),
        communication_id.trim_matches('/')
    )
}

fn ltl_order_pickup_schedule_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_PICKUP_SCHEDULE_ROUTE_SUFFIX
    )
}

fn ltl_order_consolidation_candidates_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_CONSOLIDATION_CANDIDATES_ROUTE_SUFFIX
    )
}

fn ltl_order_consolidation_decision_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_CONSOLIDATION_DECISIONS_ROUTE_SUFFIX
    )
}

fn ltl_order_routing_guide_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_ROUTING_GUIDE_ROUTE_SUFFIX
    )
}

fn ltl_order_eta_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_ETA_ROUTE_SUFFIX
    )
}

fn ltl_order_tracking_events_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_TRACKING_EVENTS_ROUTE_SUFFIX
    )
}

fn ltl_order_exceptions_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_EXCEPTIONS_ROUTE_SUFFIX
    )
}

fn ltl_order_exception_escalation_route(order_id: &str, exception_id: &str) -> String {
    format!(
        "{}/{}/escalations",
        ltl_order_exceptions_route(order_id),
        exception_id.trim_matches('/')
    )
}

fn ltl_order_exception_resolution_route(order_id: &str, exception_id: &str) -> String {
    format!(
        "{}/{}/resolution",
        ltl_order_exceptions_route(order_id),
        exception_id.trim_matches('/')
    )
}

fn ltl_rating_source_options() -> &'static [LtlRatingSourceOption] {
    LTL_RATING_SOURCE_OPTIONS
}

fn ltl_order_intake_storage_key(user_email: Option<&str>) -> String {
    let user = user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "workspace".to_string());
    format!("sabertms.ltl-orders.intake-draft.{user}")
}

fn encode_ltl_order_intake_draft(draft: &LtlOrderIntakeDraft) -> String {
    serde_json::to_string(draft).unwrap_or_else(|_| "{}".to_string())
}

fn decode_ltl_order_intake_draft(raw: &str) -> Option<LtlOrderIntakeDraft> {
    serde_json::from_str::<LtlOrderIntakeDraft>(raw).ok()
}

fn ltl_accessorial_options() -> &'static [LtlAccessorialOption] {
    LTL_ACCESSORIAL_OPTIONS
}

fn ltl_accessorial_index(code: &str) -> Option<usize> {
    LTL_ACCESSORIAL_OPTIONS
        .iter()
        .position(|option| option.code == code)
}

fn ltl_valid_accessorial_code(code: &str) -> bool {
    ltl_accessorial_index(code).is_some()
}

fn ltl_order_intake_set_accessorial(
    draft: &mut LtlOrderIntakeDraft,
    code: &'static str,
    selected: bool,
) {
    if !ltl_valid_accessorial_code(code) {
        return;
    }

    if selected {
        if !draft
            .accessorial_codes
            .iter()
            .any(|selected_code| selected_code == code)
        {
            draft.accessorial_codes.push(code.to_string());
        }
    } else {
        draft
            .accessorial_codes
            .retain(|selected_code| selected_code != code);
    }

    draft
        .accessorial_codes
        .retain(|selected_code| ltl_valid_accessorial_code(selected_code));
    draft
        .accessorial_codes
        .sort_by_key(|selected_code| ltl_accessorial_index(selected_code).unwrap_or(usize::MAX));
}

fn ltl_accessorial_codes_for(
    draft: &LtlOrderIntakeDraft,
    predicate: fn(&LtlAccessorialOption) -> bool,
) -> Vec<String> {
    LTL_ACCESSORIAL_OPTIONS
        .iter()
        .filter(|option| predicate(option))
        .filter(|option| {
            draft
                .accessorial_codes
                .iter()
                .any(|selected_code| selected_code == option.code)
        })
        .map(|option| option.code.to_string())
        .collect()
}

fn ltl_order_intake_accessorial_payload(draft: &LtlOrderIntakeDraft) -> Vec<String> {
    ltl_accessorial_codes_for(draft, |_| true)
}

fn ltl_accessorial_rating_codes(draft: &LtlOrderIntakeDraft) -> Vec<String> {
    ltl_accessorial_codes_for(draft, |option| option.applies_to_rating)
}

fn ltl_accessorial_billing_codes(draft: &LtlOrderIntakeDraft) -> Vec<String> {
    ltl_accessorial_codes_for(draft, |option| option.applies_to_billing)
}

fn ltl_accessorial_audit_changes(before: &[String], after: &[String]) -> Vec<String> {
    let mut changes = Vec::new();

    for option in LTL_ACCESSORIAL_OPTIONS {
        if after.iter().any(|code| code == option.code)
            && !before.iter().any(|code| code == option.code)
        {
            changes.push(format!("accessorial_added:{}", option.code));
        }
    }
    for option in LTL_ACCESSORIAL_OPTIONS {
        if before.iter().any(|code| code == option.code)
            && !after.iter().any(|code| code == option.code)
        {
            changes.push(format!("accessorial_removed:{}", option.code));
        }
    }

    changes
}

fn ltl_order_intake_prepare_rating_request(draft: &LtlOrderIntakeDraft) -> LtlRatingRequestDraft {
    let mut request = LtlRatingRequestDraft {
        state: "requested".to_string(),
        quote_id: None,
        rate_id: None,
        expires_at: None,
        source_responses: LTL_RATING_SOURCE_OPTIONS
            .iter()
            .map(|source| LtlRatingSourceResponse {
                source: source.code.to_string(),
                state: "pending".to_string(),
                quote_id: None,
                rate_id: None,
                expires_at: None,
                failure_code: None,
            })
            .collect(),
        rate_options: Vec::new(),
    };

    if !ltl_order_intake_required_errors(draft).is_empty()
        || !ltl_order_intake_freight_errors(draft).is_empty()
    {
        request.state = "blocked".to_string();
    }

    request
}

fn ltl_order_rating_source_response_mut<'a>(
    request: &'a mut LtlRatingRequestDraft,
    source: &str,
) -> Option<&'a mut LtlRatingSourceResponse> {
    request
        .source_responses
        .iter_mut()
        .find(|response| response.source == source)
}

fn ltl_order_rating_refresh_state(request: &mut LtlRatingRequestDraft) {
    let has_available = request
        .source_responses
        .iter()
        .any(|response| response.state == "available");
    let has_pending = request
        .source_responses
        .iter()
        .any(|response| response.state == "pending");
    let has_failed_or_unavailable = request
        .source_responses
        .iter()
        .any(|response| response.state == "failed" || response.state == "unavailable");

    request.state = if has_available && !has_pending && !has_failed_or_unavailable {
        "rated".to_string()
    } else if has_available {
        "partial".to_string()
    } else if has_pending {
        "requested".to_string()
    } else {
        "unavailable".to_string()
    };
}

fn ltl_order_rating_record_available(
    request: &mut LtlRatingRequestDraft,
    source: &str,
    quote_id: &str,
    rate_id: &str,
    expires_at: &str,
) {
    if let Some(response) = ltl_order_rating_source_response_mut(request, source) {
        response.state = "available".to_string();
        response.quote_id = Some(quote_id.to_string());
        response.rate_id = Some(rate_id.to_string());
        response.expires_at = Some(expires_at.to_string());
        response.failure_code = None;
    }
    request.quote_id = Some(quote_id.to_string());
    request.rate_id = Some(rate_id.to_string());
    request.expires_at = Some(expires_at.to_string());
    ltl_order_rating_refresh_state(request);
}

fn ltl_order_rating_record_unavailable(
    request: &mut LtlRatingRequestDraft,
    source: &str,
    failure_code: &str,
) {
    if let Some(response) = ltl_order_rating_source_response_mut(request, source) {
        response.state = "unavailable".to_string();
        response.failure_code = Some(failure_code.to_string());
    }
    ltl_order_rating_refresh_state(request);
}

fn ltl_order_rating_record_failed(
    request: &mut LtlRatingRequestDraft,
    source: &str,
    failure_code: &str,
) {
    if let Some(response) = ltl_order_rating_source_response_mut(request, source) {
        response.state = "failed".to_string();
        response.failure_code = Some(failure_code.to_string());
    }
    ltl_order_rating_refresh_state(request);
}

fn ltl_order_rating_response_state<'a>(
    request: &'a LtlRatingRequestDraft,
    source: &str,
) -> Option<&'a str> {
    request
        .source_responses
        .iter()
        .find(|response| response.source == source)
        .map(|response| response.state.as_str())
}

fn ltl_compare_rate_options(
    rates: &[LtlRateComparisonOption],
    now: &str,
) -> Vec<LtlRateComparisonRow> {
    let mut rows = rates
        .iter()
        .map(|rate| {
            let total_cents = rate.cost_cents + rate.fuel_cents + rate.accessorial_cents;
            let expired = !rate.expires_at.trim().is_empty() && rate.expires_at.as_str() <= now;
            let selection_state = if !rate.valid {
                "invalid"
            } else if expired {
                "expired"
            } else {
                "selectable"
            };

            LtlRateComparisonRow {
                carrier: rate.carrier.clone(),
                service_level: rate.service_level.clone(),
                transit_days: rate.transit_days,
                cost_cents: rate.cost_cents,
                fuel_cents: rate.fuel_cents,
                accessorial_cents: rate.accessorial_cents,
                total_cents,
                liability_limit_cents: rate.liability_limit_cents,
                reliability_score: rate.reliability_score,
                quote_id: rate.quote_id.clone(),
                rate_id: rate.rate_id.clone(),
                expires_at: rate.expires_at.clone(),
                selection_state: selection_state.to_string(),
            }
        })
        .collect::<Vec<_>>();

    rows.sort_by_key(|row| {
        (
            !ltl_rate_selection_allowed(row),
            row.total_cents,
            row.transit_days,
        )
    });
    rows
}

fn ltl_rate_comparison_highlight(row: &LtlRateComparisonRow) -> Option<&'static str> {
    match row.selection_state.as_str() {
        "expired" => Some("expired"),
        "invalid" => Some("invalid"),
        _ => None,
    }
}

fn ltl_rate_selection_allowed(row: &LtlRateComparisonRow) -> bool {
    row.selection_state == "selectable"
}

fn ltl_lowest_cost_rate_id(rows: &[LtlRateComparisonRow]) -> Option<&str> {
    rows.iter()
        .filter(|row| ltl_rate_selection_allowed(row))
        .min_by_key(|row| row.total_cents)
        .map(|row| row.rate_id.as_str())
}

fn ltl_select_carrier_from_rate(
    rows: &[LtlRateComparisonRow],
    rate_id: &str,
    required_basis: &str,
    reason: &str,
    has_override_permission: bool,
    override_reason: &str,
) -> Result<LtlCarrierSelectionDraft, &'static str> {
    let selected = rows
        .iter()
        .find(|row| row.rate_id == rate_id)
        .ok_or("carrier_selection_rate_not_found")?;

    if !ltl_rate_selection_allowed(selected) {
        return Err("carrier_selection_rate_invalid");
    }

    let lowest_rate_id = ltl_lowest_cost_rate_id(rows);
    let override_required = match required_basis {
        "lowest_cost" => lowest_rate_id != Some(selected.rate_id.as_str()),
        "routing_guide" => reason != "routing_guide",
        _ => false,
    };
    let normalized_override_reason = override_reason.trim();

    if override_required && !has_override_permission {
        return Err("carrier_selection_override_permission_required");
    }
    if override_required && normalized_override_reason.is_empty() {
        return Err("carrier_selection_override_reason_required");
    }

    Ok(LtlCarrierSelectionDraft {
        carrier: selected.carrier.clone(),
        reason: reason.trim().to_string(),
        quote_id: selected.quote_id.clone(),
        rate_id: selected.rate_id.clone(),
        service_level: selected.service_level.clone(),
        expires_at: selected.expires_at.clone(),
        override_required,
        override_reason: override_required.then(|| normalized_override_reason.to_string()),
    })
}

fn ltl_carrier_selection_audit_event(selection: &LtlCarrierSelectionDraft) -> String {
    let override_state = if selection.override_required {
        "override"
    } else {
        "standard"
    };
    format!(
        "carrier_selected:{}:{}:{}:{}",
        selection.carrier, selection.quote_id, selection.rate_id, override_state
    )
}

fn ltl_prepare_carrier_tender(
    selection: &LtlCarrierSelectionDraft,
    actor: &str,
    sent_at: &str,
    provider_response: &str,
) -> Result<LtlTenderDraft, &'static str> {
    if selection.carrier.trim().is_empty()
        || selection.quote_id.trim().is_empty()
        || selection.rate_id.trim().is_empty()
    {
        return Err("ltl_tender_carrier_selection_required");
    }

    Ok(LtlTenderDraft {
        tender_id: Some(format!("tender-{}", selection.rate_id)),
        carrier: selection.carrier.clone(),
        status: "sent".to_string(),
        confirmation: None,
        sent_at: sent_at.trim().to_string(),
        actor: actor.trim().to_string(),
        provider_response: provider_response.trim().to_string(),
        quote_id: selection.quote_id.clone(),
        rate_id: selection.rate_id.clone(),
        service_level: selection.service_level.clone(),
        retry_of: None,
    })
}

fn ltl_record_tender_response(
    tender: &mut LtlTenderDraft,
    status: &str,
    confirmation: Option<&str>,
    provider_response: &str,
) {
    tender.status = status.trim().to_string();
    tender.confirmation = confirmation
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    tender.provider_response = provider_response.trim().to_string();
}

fn ltl_retry_failed_tender(
    tender: &LtlTenderDraft,
    has_retry_permission: bool,
    actor: &str,
    sent_at: &str,
) -> Result<LtlTenderDraft, &'static str> {
    if tender.status != "failed" {
        return Err("ltl_tender_retry_requires_failed_status");
    }
    if !has_retry_permission {
        return Err("ltl_tender_retry_not_permitted");
    }

    Ok(LtlTenderDraft {
        tender_id: Some(format!(
            "{}-retry",
            tender
                .tender_id
                .as_deref()
                .filter(|value| !value.is_empty())
                .unwrap_or("tender")
        )),
        carrier: tender.carrier.clone(),
        status: "retry_pending".to_string(),
        confirmation: None,
        sent_at: sent_at.trim().to_string(),
        actor: actor.trim().to_string(),
        provider_response: "retry prepared".to_string(),
        quote_id: tender.quote_id.clone(),
        rate_id: tender.rate_id.clone(),
        service_level: tender.service_level.clone(),
        retry_of: tender.tender_id.clone(),
    })
}

fn ltl_tender_audit_event(tender: &LtlTenderDraft) -> String {
    format!(
        "tender_sent:{}:{}:{}:{}",
        tender.carrier, tender.quote_id, tender.rate_id, tender.actor
    )
}

fn ltl_pro_number_from_tender(tender: &LtlTenderDraft) -> String {
    let source = tender
        .confirmation
        .as_deref()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or(tender.rate_id.as_str());
    let normalized = source
        .trim()
        .chars()
        .filter(|character| character.is_ascii_alphanumeric() || *character == '-')
        .collect::<String>()
        .to_ascii_uppercase();
    format!("PRO-{normalized}")
}

fn ltl_generated_document(
    order_id: &str,
    pro_number: &str,
    document_type: &str,
    label: &str,
    references: &[String],
    actor: &str,
    generated_at: &str,
) -> LtlGeneratedDocument {
    LtlGeneratedDocument {
        document_id: format!("{order_id}-{document_type}-1"),
        document_type: document_type.to_string(),
        label: label.to_string(),
        order_id: order_id.to_string(),
        pro_number: pro_number.to_string(),
        references: references.to_vec(),
        generated_at: generated_at.to_string(),
        actor: actor.to_string(),
        generation_count: 1,
        regenerated_from: None,
    }
}

fn ltl_generate_order_documents(
    order_id: &str,
    tender: &LtlTenderDraft,
    references: &[String],
    actor: &str,
    generated_at: &str,
) -> Result<LtlDocumentGenerationDraft, &'static str> {
    if tender.status != "accepted" {
        return Err("ltl_document_generation_requires_accepted_tender");
    }

    let normalized_order_id = order_id.trim();
    if normalized_order_id.is_empty() {
        return Err("ltl_document_generation_order_required");
    }

    let pro_number = ltl_pro_number_from_tender(tender);
    let normalized_references = references
        .iter()
        .map(|reference| reference.trim())
        .filter(|reference| !reference.is_empty())
        .map(str::to_string)
        .collect::<Vec<_>>();

    Ok(LtlDocumentGenerationDraft {
        order_id: normalized_order_id.to_string(),
        pro_number: pro_number.clone(),
        documents: vec![
            ltl_generated_document(
                normalized_order_id,
                &pro_number,
                "bol",
                "Bill of Lading",
                &normalized_references,
                actor,
                generated_at,
            ),
            ltl_generated_document(
                normalized_order_id,
                &pro_number,
                "shipping_labels",
                "Shipping Labels",
                &normalized_references,
                actor,
                generated_at,
            ),
            ltl_generated_document(
                normalized_order_id,
                &pro_number,
                "pallet_labels",
                "Pallet Labels",
                &normalized_references,
                actor,
                generated_at,
            ),
        ],
        actor: actor.trim().to_string(),
        generated_at: generated_at.trim().to_string(),
    })
}

fn ltl_regenerate_order_document(
    document: &LtlGeneratedDocument,
    actor: &str,
    generated_at: &str,
) -> LtlGeneratedDocument {
    let mut regenerated = document.clone();
    regenerated.regenerated_from = Some(document.document_id.clone());
    regenerated.generation_count = document.generation_count + 1;
    regenerated.document_id = format!(
        "{}-{}-{}",
        document.order_id, document.document_type, regenerated.generation_count
    );
    regenerated.actor = actor.trim().to_string();
    regenerated.generated_at = generated_at.trim().to_string();
    regenerated
}

fn ltl_document_generation_audit_event(generation: &LtlDocumentGenerationDraft) -> String {
    format!(
        "ltl_documents_generated:{}:{}:{}:{}",
        generation.order_id,
        generation.pro_number,
        generation.documents.len(),
        generation.actor
    )
}

fn ltl_document_regeneration_audit_event(document: &LtlGeneratedDocument) -> String {
    format!(
        "ltl_document_regenerated:{}:{}:{}:{}",
        document.order_id, document.document_type, document.generation_count, document.actor
    )
}

fn ltl_valid_document_types() -> Vec<&'static str> {
    LTL_DOCUMENT_TYPES.to_vec()
}

fn ltl_managed_document_release_state(
    document: &LtlManagedDocumentInput,
    permissions: &[&str],
) -> String {
    if document.scan_state.trim() != "clean" {
        format!("blocked_scan_{}", document.scan_state.trim())
    } else if !permissions
        .iter()
        .any(|permission| *permission == document.permission.trim())
    {
        "restricted".to_string()
    } else {
        "available".to_string()
    }
}

fn ltl_manage_documents(
    order_id: &str,
    documents: &[LtlManagedDocumentInput],
    permissions: &[&str],
    required_documents: &[&str],
) -> Result<LtlDocumentManagementState, &'static str> {
    let normalized_order_id = order_id.trim();
    if normalized_order_id.is_empty() {
        return Err("ltl_document_order_required");
    }

    let mut managed = Vec::with_capacity(documents.len());
    for document in documents {
        let document_type = document.document_type.trim();
        if !LTL_DOCUMENT_TYPES.contains(&document_type) {
            return Err("ltl_document_type_invalid");
        }
        if document.document_id.trim().is_empty() {
            return Err("ltl_document_id_required");
        }
        if document.scan_state.trim().is_empty() {
            return Err("ltl_document_scan_state_required");
        }
        managed.push(LtlManagedDocument {
            document_id: document.document_id.trim().to_string(),
            document_type: document_type.to_string(),
            label: document.label.trim().to_string(),
            scan_state: document.scan_state.trim().to_string(),
            permission: document.permission.trim().to_string(),
            source: document.source.trim().to_string(),
            uploaded_by: document.uploaded_by.trim().to_string(),
            uploaded_at: document.uploaded_at.trim().to_string(),
            release_state: ltl_managed_document_release_state(document, permissions),
        });
    }

    let missing_required_documents = required_documents
        .iter()
        .copied()
        .filter(|required| {
            !managed
                .iter()
                .any(|document| document.document_type == required.trim())
        })
        .map(str::to_string)
        .collect::<Vec<_>>();

    Ok(LtlDocumentManagementState {
        order_id: normalized_order_id.to_string(),
        documents: managed,
        missing_required_documents,
    })
}

fn ltl_document_management_audit_event(
    management: &LtlDocumentManagementState,
    actor: &str,
) -> String {
    format!(
        "ltl_documents_managed:{}:{}:{}:{}",
        management.order_id,
        management.documents.len(),
        management.missing_required_documents.len(),
        actor.trim()
    )
}

fn ltl_valid_customer_notification_events() -> Vec<&'static str> {
    LTL_CUSTOMER_NOTIFICATION_EVENTS.to_vec()
}

fn ltl_customer_notification_controlled_text_allowed(text: &str) -> bool {
    let normalized = text.trim().to_ascii_lowercase();
    [
        "delivery delayed",
        "pickup confirmed",
        "order tendered",
        "out for delivery",
        "delivered",
        "exception update",
    ]
    .iter()
    .any(|prefix| normalized.starts_with(prefix))
}

fn ltl_render_customer_notification_template(
    template: &LtlCustomerNotificationTemplate,
    request: &LtlCustomerNotificationRequest,
) -> String {
    template
        .body
        .replace("{{order_id}}", request.order_id.trim())
        .replace("{{customer}}", request.customer.trim())
}

fn ltl_send_customer_notification(
    request: &LtlCustomerNotificationRequest,
    templates: &[LtlCustomerNotificationTemplate],
) -> Result<LtlCustomerNotification, &'static str> {
    let event = request.event.trim();
    if !LTL_CUSTOMER_NOTIFICATION_EVENTS.contains(&event) {
        return Err("ltl_customer_notification_event_invalid");
    }
    if request.order_id.trim().is_empty() {
        return Err("ltl_customer_notification_order_required");
    }
    if request.recipient.trim().is_empty() {
        return Err("ltl_customer_notification_recipient_required");
    }

    let (template_id, source, message) = if let Some(template_id) = request.template_id.as_ref() {
        let template = templates
            .iter()
            .find(|template| {
                template.template_id == template_id.trim()
                    && template.event == event
                    && template.channel == request.channel.trim()
            })
            .ok_or("ltl_customer_notification_template_not_found")?;
        if !template.approved {
            return Err("ltl_customer_notification_template_not_approved");
        }
        (
            Some(template.template_id.clone()),
            "template".to_string(),
            ltl_render_customer_notification_template(template, request),
        )
    } else if let Some(text) = request.controlled_text.as_ref() {
        if !ltl_customer_notification_controlled_text_allowed(text) {
            return Err("ltl_customer_notification_controlled_text_required");
        }
        (None, "controlled_text".to_string(), text.trim().to_string())
    } else {
        return Err("ltl_customer_notification_template_required");
    };

    Ok(LtlCustomerNotification {
        notification_id: format!(
            "{}-{}-{}",
            request.order_id.trim_matches('/'),
            event,
            request.channel.trim()
        ),
        order_id: request.order_id.trim().to_string(),
        event: event.to_string(),
        customer: request.customer.trim().to_string(),
        recipient: request.recipient.trim().to_string(),
        channel: request.channel.trim().to_string(),
        template_id,
        source,
        message,
        actor: request.actor.trim().to_string(),
        sent_at: request.sent_at.trim().to_string(),
        audit_state: "audited".to_string(),
    })
}

fn ltl_customer_notification_audit_event(
    notification: &LtlCustomerNotification,
    actor: &str,
) -> String {
    format!(
        "ltl_customer_notification_sent:{}:{}:{}:{}",
        notification.notification_id,
        notification.event,
        notification.channel,
        actor.trim()
    )
}

fn ltl_valid_carrier_communication_request_types() -> Vec<&'static str> {
    LTL_CARRIER_COMMUNICATION_REQUEST_TYPES.to_vec()
}

fn ltl_timestamp_minutes(timestamp: &str) -> Option<i64> {
    let trimmed = timestamp.trim();
    if trimmed.len() < 16 {
        return None;
    }
    let year = trimmed.get(0..4)?.parse::<i32>().ok()?;
    let month = trimmed.get(5..7)?.parse::<u32>().ok()?;
    let day = trimmed.get(8..10)?.parse::<u32>().ok()?;
    let hour = trimmed.get(11..13)?.parse::<i64>().ok()?;
    let minute = trimmed.get(14..16)?.parse::<i64>().ok()?;
    if trimmed.get(4..5)? != "-"
        || trimmed.get(7..8)? != "-"
        || trimmed.get(10..11)? != "T"
        || trimmed.get(13..14)? != ":"
        || hour > 23
        || minute > 59
    {
        return None;
    }
    Some(ltl_date_to_days(year, month, day) * 24 * 60 + hour * 60 + minute)
}

fn ltl_carrier_communication_rate_limited(
    request: &LtlCarrierCommunicationRequest,
    prior: &[LtlCarrierCommunication],
    rate_limit_minutes: i64,
) -> bool {
    let Some(request_minutes) = ltl_timestamp_minutes(&request.requested_at) else {
        return false;
    };
    prior.iter().any(|communication| {
        communication.order_id == request.order_id.trim()
            && communication.request_type == request.request_type.trim()
            && communication.channel == request.channel.trim()
            && communication.recipient == request.recipient.trim()
            && ltl_timestamp_minutes(&communication.requested_at)
                .map(|prior_minutes| (request_minutes - prior_minutes).abs() < rate_limit_minutes)
                .unwrap_or(false)
    })
}

fn ltl_communication_timestamp_slug(timestamp: &str) -> String {
    timestamp
        .trim()
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .collect()
}

fn ltl_create_carrier_communication(
    request: &LtlCarrierCommunicationRequest,
    prior: &[LtlCarrierCommunication],
    rate_limit_minutes: i64,
) -> Result<LtlCarrierCommunication, &'static str> {
    let request_type = request.request_type.trim();
    if !LTL_CARRIER_COMMUNICATION_REQUEST_TYPES.contains(&request_type) {
        return Err("ltl_carrier_communication_type_invalid");
    }
    if request.order_id.trim().is_empty() {
        return Err("ltl_carrier_communication_order_required");
    }
    if request.recipient.trim().is_empty() {
        return Err("ltl_carrier_communication_recipient_required");
    }
    if request.actor.trim().is_empty() {
        return Err("ltl_carrier_communication_actor_required");
    }
    if ltl_timestamp_minutes(&request.requested_at).is_none() {
        return Err("ltl_carrier_communication_requested_at_invalid");
    }
    if ltl_carrier_communication_rate_limited(request, prior, rate_limit_minutes) {
        return Err("ltl_carrier_communication_rate_limited");
    }

    Ok(LtlCarrierCommunication {
        communication_id: format!(
            "{}-{}-{}-{}",
            request.order_id.trim_matches('/'),
            request_type,
            request.channel.trim(),
            ltl_communication_timestamp_slug(&request.requested_at)
        ),
        order_id: request.order_id.trim().to_string(),
        request_type: request_type.to_string(),
        channel: request.channel.trim().to_string(),
        recipient: request.recipient.trim().to_string(),
        requested_at: request.requested_at.trim().to_string(),
        actor: request.actor.trim().to_string(),
        message: request.message.trim().to_string(),
        response_state: "pending".to_string(),
        response: None,
        responded_at: None,
    })
}

fn ltl_record_carrier_communication_response(
    communication: &LtlCarrierCommunication,
    response_state: &str,
    response: &str,
    responded_at: &str,
) -> Result<LtlCarrierCommunication, &'static str> {
    if response_state.trim().is_empty() {
        return Err("ltl_carrier_communication_response_state_required");
    }
    if response.trim().is_empty() {
        return Err("ltl_carrier_communication_response_required");
    }
    if ltl_timestamp_minutes(responded_at).is_none() {
        return Err("ltl_carrier_communication_responded_at_invalid");
    }
    let mut next = communication.clone();
    next.response_state = response_state.trim().to_string();
    next.response = Some(response.trim().to_string());
    next.responded_at = Some(responded_at.trim().to_string());
    Ok(next)
}

fn ltl_carrier_communication_audit_event(
    communication: &LtlCarrierCommunication,
    actor: &str,
) -> String {
    format!(
        "ltl_carrier_communication:{}:{}:{}:{}",
        communication.communication_id,
        communication.request_type,
        communication.response_state,
        actor.trim()
    )
}

fn ltl_valid_pickup_window(window: &str) -> bool {
    let Some((start, end)) = window.trim().split_once('-') else {
        return false;
    };
    let parse_minutes = |value: &str| -> Option<u16> {
        let (hour, minute) = value.trim().split_once(':')?;
        let hour = hour.parse::<u16>().ok()?;
        let minute = minute.parse::<u16>().ok()?;
        if hour < 24 && minute < 60 {
            Some(hour * 60 + minute)
        } else {
            None
        }
    };

    match (parse_minutes(start), parse_minutes(end)) {
        (Some(start), Some(end)) => start < end,
        _ => false,
    }
}

fn ltl_pickup_requirement_missing(
    carrier_requirements: &[&str],
    requirement: &str,
    value: &str,
) -> bool {
    carrier_requirements.contains(&requirement) && value.trim().is_empty()
}

fn ltl_pickup_history_entry(
    operation: &str,
    schedule: &LtlPickupScheduleDraft,
    actor: &str,
    timestamp: &str,
) -> LtlPickupScheduleHistoryEntry {
    LtlPickupScheduleHistoryEntry {
        operation: operation.to_string(),
        pickup_date: schedule.pickup_date.clone(),
        pickup_window: schedule.pickup_window.clone(),
        contact: schedule.contact.clone(),
        instructions: schedule.instructions.clone(),
        confirmation_number: schedule.confirmation_number.clone(),
        actor: actor.trim().to_string(),
        timestamp: timestamp.trim().to_string(),
    }
}

#[allow(clippy::too_many_arguments)]
fn ltl_schedule_pickup(
    order_id: &str,
    carrier: &LtlCarrierSelectionDraft,
    pickup_date: &str,
    pickup_window: &str,
    contact: &str,
    instructions: &str,
    confirmation_number: Option<&str>,
    actor: &str,
    scheduled_at: &str,
    carrier_requirements: &[&str],
) -> Result<LtlPickupScheduleDraft, &'static str> {
    if order_id.trim().is_empty() {
        return Err("ltl_pickup_order_required");
    }
    if carrier.carrier.trim().is_empty() {
        return Err("ltl_pickup_carrier_required");
    }
    if pickup_date.trim().is_empty() {
        return Err("ltl_pickup_date_required");
    }
    if !ltl_valid_pickup_window(pickup_window) {
        return Err("ltl_pickup_window_invalid");
    }
    if ltl_pickup_requirement_missing(carrier_requirements, "contact", contact) {
        return Err("ltl_pickup_contact_required");
    }
    if ltl_pickup_requirement_missing(
        carrier_requirements,
        "confirmation",
        confirmation_number.unwrap_or(""),
    ) {
        return Err("ltl_pickup_confirmation_required");
    }

    let confirmation_number = confirmation_number
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    let mut schedule = LtlPickupScheduleDraft {
        order_id: order_id.trim().to_string(),
        carrier: carrier.carrier.trim().to_string(),
        pickup_date: pickup_date.trim().to_string(),
        pickup_window: pickup_window.trim().to_string(),
        contact: contact.trim().to_string(),
        instructions: instructions.trim().to_string(),
        confirmation_number,
        actor: actor.trim().to_string(),
        scheduled_at: scheduled_at.trim().to_string(),
        history: Vec::new(),
    };
    let history = ltl_pickup_history_entry("scheduled", &schedule, actor, scheduled_at);
    schedule.history.push(history);
    Ok(schedule)
}

fn ltl_reschedule_pickup(
    schedule: &mut LtlPickupScheduleDraft,
    pickup_date: &str,
    pickup_window: &str,
    instructions: &str,
    actor: &str,
    timestamp: &str,
) -> Result<(), &'static str> {
    if pickup_date.trim().is_empty() {
        return Err("ltl_pickup_date_required");
    }
    if !ltl_valid_pickup_window(pickup_window) {
        return Err("ltl_pickup_window_invalid");
    }

    schedule.pickup_date = pickup_date.trim().to_string();
    schedule.pickup_window = pickup_window.trim().to_string();
    schedule.instructions = instructions.trim().to_string();
    schedule.actor = actor.trim().to_string();
    schedule.scheduled_at = timestamp.trim().to_string();
    let history = ltl_pickup_history_entry("rescheduled", schedule, actor, timestamp);
    schedule.history.push(history);
    Ok(())
}

fn ltl_pickup_schedule_audit_event(schedule: &LtlPickupScheduleDraft) -> String {
    format!(
        "ltl_pickup_scheduled:{}:{}:{}:{}:{}",
        schedule.order_id,
        schedule.carrier,
        schedule.pickup_date,
        schedule.pickup_window,
        schedule.actor
    )
}

fn ltl_consolidation_match_fields(
    target: &LtlConsolidationOrderSnapshot,
    candidate: &LtlConsolidationOrderSnapshot,
) -> Vec<&'static str> {
    let mut matched_on = Vec::new();
    if target.origin.eq_ignore_ascii_case(candidate.origin.trim()) {
        matched_on.push("origin");
    }
    if target
        .destination
        .eq_ignore_ascii_case(candidate.destination.trim())
    {
        matched_on.push("destination");
    }
    if target.pickup_date == candidate.pickup_date {
        matched_on.push("pickup_date");
    }
    if target
        .customer
        .eq_ignore_ascii_case(candidate.customer.trim())
    {
        matched_on.push("customer");
    }
    if target
        .carrier
        .eq_ignore_ascii_case(candidate.carrier.trim())
    {
        matched_on.push("carrier");
    }
    if target
        .pool_point
        .eq_ignore_ascii_case(candidate.pool_point.trim())
    {
        matched_on.push("pool_point");
    }
    matched_on
}

fn ltl_consolidation_candidates(
    target: &LtlConsolidationOrderSnapshot,
    orders: &[LtlConsolidationOrderSnapshot],
) -> Vec<LtlConsolidationCandidate> {
    orders
        .iter()
        .filter(|order| order.order_id != target.order_id)
        .filter_map(|order| {
            let matched_on = ltl_consolidation_match_fields(target, order);
            if matched_on.len() >= 4
                && matched_on.contains(&"origin")
                && matched_on.contains(&"destination")
                && matched_on.contains(&"pickup_date")
            {
                Some(LtlConsolidationCandidate {
                    order_id: target.order_id.clone(),
                    candidate_order_id: order.order_id.clone(),
                    matched_on: matched_on.into_iter().map(str::to_string).collect(),
                    state: "candidate".to_string(),
                    auto_combined: false,
                })
            } else {
                None
            }
        })
        .collect()
}

fn ltl_record_consolidation_decision(
    target: &LtlConsolidationOrderSnapshot,
    candidate: &LtlConsolidationCandidate,
    action: &str,
    reason: &str,
    actor: &str,
    decided_at: &str,
) -> Result<LtlConsolidationDecision, &'static str> {
    if action.trim().is_empty() {
        return Err("ltl_consolidation_decision_required");
    }
    if reason.trim().is_empty() {
        return Err("ltl_consolidation_reason_required");
    }
    if candidate.order_id != target.order_id {
        return Err("ltl_consolidation_candidate_mismatch");
    }

    Ok(LtlConsolidationDecision {
        order_id: target.order_id.clone(),
        candidate_order_id: candidate.candidate_order_id.clone(),
        action: action.trim().to_string(),
        reason: reason.trim().to_string(),
        actor: actor.trim().to_string(),
        decided_at: decided_at.trim().to_string(),
    })
}

fn ltl_consolidation_decision_audit_event(decision: &LtlConsolidationDecision) -> String {
    format!(
        "ltl_consolidation_decision:{}:{}:{}:{}",
        decision.order_id, decision.candidate_order_id, decision.action, decision.actor
    )
}

fn ltl_apply_routing_guide(
    shipment: &LtlRoutingGuideShipment,
    rules: &[LtlRoutingGuideRule],
) -> Option<LtlRoutingGuideResult> {
    rules
        .iter()
        .filter(|rule| rule.active)
        .filter(|rule| rule.customer.eq_ignore_ascii_case(shipment.customer.trim()))
        .filter(|rule| rule.origin.eq_ignore_ascii_case(shipment.origin.trim()))
        .filter(|rule| {
            rule.destination
                .eq_ignore_ascii_case(shipment.destination.trim())
        })
        .min_by_key(|rule| rule.priority)
        .map(|rule| LtlRoutingGuideResult {
            rule_id: rule.rule_id.clone(),
            carrier: rule.carrier.clone(),
            service_level: rule.service_level.clone(),
            explanation: format!(
                "Matched {} for {} {} to {}",
                rule.rule_id, shipment.customer, shipment.origin, shipment.destination
            ),
        })
}

fn ltl_validate_routing_guide_selection(
    guide: &LtlRoutingGuideResult,
    selection: &LtlCarrierSelectionDraft,
    override_reason: Option<&str>,
) -> Result<&'static str, &'static str> {
    let matches_guide = guide.carrier.eq_ignore_ascii_case(selection.carrier.trim())
        && guide
            .service_level
            .eq_ignore_ascii_case(selection.service_level.trim());

    if matches_guide {
        return Ok("compliant");
    }

    if override_reason
        .map(str::trim)
        .filter(|reason| !reason.is_empty())
        .is_none()
    {
        return Err("ltl_routing_guide_override_reason_required");
    }

    Ok("override")
}

fn ltl_routing_guide_audit_event(result: &LtlRoutingGuideResult, actor: &str) -> String {
    format!(
        "ltl_routing_guide_applied:{}:{}:{}",
        result.rule_id,
        result.carrier,
        actor.trim()
    )
}

fn ltl_parse_date_parts(value: &str) -> Option<(i32, u32, u32)> {
    let mut parts = value.trim().split('-');
    let year = parts.next()?.parse::<i32>().ok()?;
    let month = parts.next()?.parse::<u32>().ok()?;
    let day = parts.next()?.parse::<u32>().ok()?;
    if parts.next().is_some()
        || !(1..=12).contains(&month)
        || day == 0
        || day > ltl_days_in_month(year, month)
    {
        None
    } else {
        Some((year, month, day))
    }
}

fn ltl_is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn ltl_days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if ltl_is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

fn ltl_date_to_days(year: i32, month: u32, day: u32) -> i64 {
    let mut days = 0_i64;
    for y in 1970..year {
        days += if ltl_is_leap_year(y) { 366 } else { 365 };
    }
    for m in 1..month {
        days += ltl_days_in_month(year, m) as i64;
    }
    days + day as i64 - 1
}

fn ltl_days_to_date(mut days: i64) -> String {
    let mut year = 1970;
    loop {
        let year_days = if ltl_is_leap_year(year) { 366 } else { 365 };
        if days < year_days {
            break;
        }
        days -= year_days;
        year += 1;
    }
    let mut month = 1;
    loop {
        let month_days = ltl_days_in_month(year, month) as i64;
        if days < month_days {
            break;
        }
        days -= month_days;
        month += 1;
    }
    format!("{year:04}-{month:02}-{:02}", days + 1)
}

fn ltl_weekday_iso(date: &str) -> Option<u32> {
    let (year, month, day) = ltl_parse_date_parts(date)?;
    let days = ltl_date_to_days(year, month, day);
    Some(((days + 3).rem_euclid(7) + 1) as u32)
}

fn ltl_add_days(date: &str, amount: i64) -> Option<String> {
    let (year, month, day) = ltl_parse_date_parts(date)?;
    Some(ltl_days_to_date(
        ltl_date_to_days(year, month, day) + amount,
    ))
}

fn ltl_eta_closed_date(input: &LtlEtaInput, date: &str) -> bool {
    input.holidays.iter().any(|holiday| holiday == date)
        || ltl_weekday_iso(date)
            .map(|weekday| input.terminal_closed_weekdays.contains(&weekday))
            .unwrap_or(false)
}

fn ltl_calculate_eta(input: &LtlEtaInput) -> Result<LtlEtaResult, &'static str> {
    if ltl_parse_date_parts(&input.pickup_date).is_none() {
        return Err("ltl_eta_invalid_pickup_date");
    }
    if input.service_days == 0 {
        return Err("ltl_eta_service_days_required");
    }

    let mut current = input.pickup_date.clone();
    let mut skipped_dates = Vec::new();
    let mut counted_days = 0_u32;

    while counted_days < input.service_days {
        current = ltl_add_days(&current, 1).ok_or("ltl_eta_invalid_pickup_date")?;
        if ltl_eta_closed_date(input, &current) {
            skipped_dates.push(current.clone());
        } else {
            counted_days += 1;
        }
    }

    let confidence = if input.carrier_eta_date.is_some() || input.source == "carrier_api" {
        "high"
    } else if input.source == "terminal_schedule" {
        "medium"
    } else {
        "low"
    };

    Ok(LtlEtaResult {
        eta_date: current,
        source: input.source.trim().to_string(),
        confidence: confidence.to_string(),
        timezone: input.timezone.trim().to_string(),
        skipped_dates,
        carrier: input.carrier.trim().to_string(),
    })
}

fn ltl_eta_audit_event(eta: &LtlEtaResult, actor: &str) -> String {
    format!(
        "ltl_eta_calculated:{}:{}:{}:{}:{}",
        eta.carrier,
        eta.eta_date,
        eta.source,
        eta.confidence,
        actor.trim()
    )
}

fn ltl_valid_tracking_event_statuses() -> Vec<&'static str> {
    LTL_TRACKING_EVENT_STATUSES.to_vec()
}

fn ltl_tracking_event_label(status: &str) -> Option<&'static str> {
    match status {
        "pickup" => Some("Picked up"),
        "in_transit" => Some("In transit"),
        "terminal_arrival" => Some("Terminal arrival"),
        "terminal_departure" => Some("Terminal departure"),
        "out_for_delivery" => Some("Out for delivery"),
        "delivered" => Some("Delivered"),
        "exception" => Some("Exception"),
        "refused" => Some("Refused"),
        _ => None,
    }
}

fn ltl_tracking_event_history(
    events: &[LtlTrackingEventInput],
) -> Result<Vec<LtlTrackingEvent>, &'static str> {
    let mut history = Vec::with_capacity(events.len());
    for event in events {
        let status = event.status.trim();
        let label = ltl_tracking_event_label(status).ok_or("ltl_tracking_event_status_invalid")?;
        if event.occurred_at.trim().is_empty() {
            return Err("ltl_tracking_event_occurred_at_required");
        }
        history.push(LtlTrackingEvent {
            status: status.to_string(),
            label: label.to_string(),
            occurred_at: event.occurred_at.trim().to_string(),
            location: event.location.trim().to_string(),
            carrier: event.carrier.trim().to_string(),
            carrier_event_id: event.carrier_event_id.clone(),
            provider_event_id: event.provider_event_id.clone(),
            source: event.source.trim().to_string(),
            note: event.note.trim().to_string(),
        });
    }
    history.sort_by(|left, right| {
        left.occurred_at
            .cmp(&right.occurred_at)
            .then_with(|| left.status.cmp(&right.status))
    });
    Ok(history)
}

fn ltl_tracking_event_audit_event(event: &LtlTrackingEvent, actor: &str) -> String {
    format!(
        "ltl_tracking_event_recorded:{}:{}:{}:{}",
        event.status,
        event.carrier_event_id.as_deref().unwrap_or(""),
        event.provider_event_id.as_deref().unwrap_or(""),
        actor.trim()
    )
}

fn ltl_valid_exception_types() -> Vec<&'static str> {
    LTL_EXCEPTION_TYPES.to_vec()
}

fn ltl_exception_label(exception_type: &str) -> Option<&'static str> {
    match exception_type {
        "missed_pickup" => Some("Missed pickup"),
        "osd" => Some("OS&D"),
        "reweigh" => Some("Reweigh"),
        "reclass" => Some("Reclass"),
        "damage" => Some("Damage"),
        "shortage" => Some("Shortage"),
        "refusal" => Some("Refusal"),
        "appointment_issue" => Some("Appointment issue"),
        "carrier_delay" => Some("Carrier delay"),
        _ => None,
    }
}

fn ltl_create_exception(
    order_id: &str,
    input: &LtlExceptionInput,
) -> Result<LtlException, &'static str> {
    let exception_type = input.exception_type.trim();
    let label = ltl_exception_label(exception_type).ok_or("ltl_exception_type_invalid")?;
    if input.owner.trim().is_empty() {
        return Err("ltl_exception_owner_required");
    }
    if input.reason.trim().is_empty() {
        return Err("ltl_exception_reason_required");
    }
    if input.created_at.trim().is_empty() {
        return Err("ltl_exception_created_at_required");
    }

    Ok(LtlException {
        exception_id: format!("{}-{}", order_id.trim_matches('/'), exception_type),
        exception_type: exception_type.to_string(),
        label: label.to_string(),
        owner: input.owner.trim().to_string(),
        reason: input.reason.trim().to_string(),
        severity: input.severity.trim().to_string(),
        carrier: input.carrier.trim().to_string(),
        source_event_id: input.source_event_id.clone(),
        state: "open".to_string(),
        created_at: input.created_at.trim().to_string(),
        escalated_to: None,
        escalated_reason: None,
        escalated_at: None,
        resolution: None,
        resolved_by: None,
        resolved_at: None,
    })
}

fn ltl_escalate_exception(
    exception: &LtlException,
    escalated_to: &str,
    reason: &str,
    escalated_at: &str,
) -> Result<LtlException, &'static str> {
    if escalated_to.trim().is_empty() {
        return Err("ltl_exception_escalation_owner_required");
    }
    if reason.trim().is_empty() {
        return Err("ltl_exception_escalation_reason_required");
    }
    if escalated_at.trim().is_empty() {
        return Err("ltl_exception_escalated_at_required");
    }

    let mut next = exception.clone();
    next.state = "escalated".to_string();
    next.escalated_to = Some(escalated_to.trim().to_string());
    next.escalated_reason = Some(reason.trim().to_string());
    next.escalated_at = Some(escalated_at.trim().to_string());
    Ok(next)
}

fn ltl_resolve_exception(
    exception: &LtlException,
    resolution: &str,
    resolved_by: &str,
    resolved_at: &str,
) -> Result<LtlException, &'static str> {
    if resolution.trim().is_empty() {
        return Err("ltl_exception_resolution_required");
    }
    if resolved_by.trim().is_empty() {
        return Err("ltl_exception_resolved_by_required");
    }
    if resolved_at.trim().is_empty() {
        return Err("ltl_exception_resolved_at_required");
    }

    let mut next = exception.clone();
    next.state = "resolved".to_string();
    next.resolution = Some(resolution.trim().to_string());
    next.resolved_by = Some(resolved_by.trim().to_string());
    next.resolved_at = Some(resolved_at.trim().to_string());
    Ok(next)
}

fn ltl_exception_audit_event(exception: &LtlException, operation: &str, actor: &str) -> String {
    format!(
        "ltl_exception_{}:{}:{}:{}:{}",
        operation.trim(),
        exception.exception_id,
        exception.exception_type,
        exception.owner,
        actor.trim()
    )
}

fn ltl_format_cents(cents: i64) -> String {
    format!("${:.2}", cents as f64 / 100.0)
}

fn ltl_order_intake_draft_is_empty(draft: &LtlOrderIntakeDraft) -> bool {
    [
        &draft.customer,
        &draft.shipper,
        &draft.consignee,
        &draft.pickup_date,
        &draft.pickup_window,
        &draft.delivery_date,
        &draft.delivery_window,
        &draft.pieces,
        &draft.weight,
        &draft.freight_class,
        &draft.commodity,
        &draft.accessorials,
        &draft.references,
        &draft.billing_terms,
        &draft.special_instructions,
    ]
    .iter()
    .all(|value| value.trim().is_empty())
        && draft.accessorial_codes.is_empty()
        && draft.freight_lines.iter().all(ltl_freight_line_is_empty)
        && draft.rating_request.is_none()
        && draft.carrier_selection.is_none()
        && draft.tender.is_none()
        && draft.document_generation.is_none()
        && draft.document_management.is_none()
        && draft.customer_notifications.is_empty()
        && draft.carrier_communications.is_empty()
        && draft.pickup_schedule.is_none()
        && draft.consolidation_candidates.is_empty()
        && draft.routing_guide_result.is_none()
        && draft.eta.is_none()
        && draft.tracking_events.is_empty()
        && draft.exceptions.is_empty()
}

fn ltl_order_intake_required_errors(draft: &LtlOrderIntakeDraft) -> Vec<&'static str> {
    let mut errors = Vec::new();
    for (field, value) in [
        ("customer_required", &draft.customer),
        ("shipper_required", &draft.shipper),
        ("consignee_required", &draft.consignee),
        ("pickup_date_required", &draft.pickup_date),
        ("delivery_date_required", &draft.delivery_date),
        ("pieces_required", &draft.pieces),
        ("weight_required", &draft.weight),
        ("freight_class_required", &draft.freight_class),
        ("billing_terms_required", &draft.billing_terms),
    ] {
        if value.trim().is_empty() {
            errors.push(field);
        }
    }
    errors
}

fn ltl_freight_line_is_empty(line: &LtlFreightLineItem) -> bool {
    [
        &line.pieces,
        &line.package_type,
        &line.weight,
        &line.length,
        &line.width,
        &line.height,
        &line.nmfc,
        &line.freight_class,
        &line.commodity,
    ]
    .iter()
    .all(|value| value.trim().is_empty())
        && !line.stackable
        && !line.hazardous
        && !line.temperature
}

fn ltl_freight_line_validation_errors(
    line: &LtlFreightLineItem,
    line_index: usize,
) -> Vec<LtlFreightLineError> {
    let mut errors = Vec::new();
    for (code, value) in [
        ("pieces_required", &line.pieces),
        ("package_type_required", &line.package_type),
        ("weight_required", &line.weight),
    ] {
        if value.trim().is_empty() {
            errors.push(LtlFreightLineError::new(line_index, code));
        }
    }
    if line.length.trim().is_empty()
        || line.width.trim().is_empty()
        || line.height.trim().is_empty()
    {
        errors.push(LtlFreightLineError::new(line_index, "dimensions_required"));
    }
    if !line.package_type.trim().is_empty() && !ltl_valid_package_type(&line.package_type) {
        errors.push(LtlFreightLineError::new(line_index, "invalid_package_type"));
    }
    if !line.weight.trim().is_empty() && ltl_parse_positive_f64(&line.weight).is_none() {
        errors.push(LtlFreightLineError::new(line_index, "invalid_weight"));
    }
    if !line.length.trim().is_empty()
        && !line.width.trim().is_empty()
        && !line.height.trim().is_empty()
        && ltl_freight_cube_cubic_feet(line).is_none()
    {
        errors.push(LtlFreightLineError::new(line_index, "invalid_dimensions"));
    }
    for (code, value) in [
        ("nmfc_required", &line.nmfc),
        ("freight_class_required", &line.freight_class),
        ("commodity_required", &line.commodity),
    ] {
        if value.trim().is_empty() {
            errors.push(LtlFreightLineError::new(line_index, code));
        }
    }
    if !line.nmfc.trim().is_empty() && !ltl_valid_nmfc(&line.nmfc) {
        errors.push(LtlFreightLineError::new(line_index, "invalid_nmfc"));
    }
    if !line.freight_class.trim().is_empty() && !ltl_valid_freight_class(&line.freight_class) {
        errors.push(LtlFreightLineError::new(
            line_index,
            "invalid_freight_class",
        ));
    }
    if let (Some(density), Some(entered_class)) = (
        ltl_freight_density_pcf(line),
        ltl_normalized_freight_class(&line.freight_class),
    ) {
        if ltl_density_suggested_class(density) != Some(entered_class) {
            errors.push(LtlFreightLineError::new(
                line_index,
                "class_density_mismatch",
            ));
        }
    }
    errors
}

fn ltl_valid_package_type(value: &str) -> bool {
    let normalized = value.trim().to_ascii_lowercase();
    LTL_VALID_PACKAGE_TYPES.contains(&normalized.as_str())
}

fn ltl_valid_nmfc(value: &str) -> bool {
    let normalized = value.trim();
    (4..=6).contains(&normalized.len())
        && normalized
            .chars()
            .all(|character| character.is_ascii_digit())
}

fn ltl_normalized_freight_class(value: &str) -> Option<&'static str> {
    let normalized = value.trim();
    LTL_VALID_FREIGHT_CLASSES
        .iter()
        .copied()
        .find(|candidate| *candidate == normalized)
}

fn ltl_valid_freight_class(value: &str) -> bool {
    ltl_normalized_freight_class(value).is_some()
}

fn ltl_parse_positive_f64(value: &str) -> Option<f64> {
    value
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|parsed| parsed.is_finite() && *parsed > 0.0)
}

fn ltl_freight_cube_cubic_feet(line: &LtlFreightLineItem) -> Option<f64> {
    let length = ltl_parse_positive_f64(&line.length)?;
    let width = ltl_parse_positive_f64(&line.width)?;
    let height = ltl_parse_positive_f64(&line.height)?;
    Some((length * width * height) / 1728.0)
}

fn ltl_freight_density_pcf(line: &LtlFreightLineItem) -> Option<f64> {
    let weight = ltl_parse_positive_f64(&line.weight)?;
    let cube = ltl_freight_cube_cubic_feet(line)?;
    if cube <= 0.0 {
        return None;
    }
    let density = weight / cube;
    Some((density * 10.0).round() / 10.0)
}

fn ltl_density_suggested_class(density: f64) -> Option<&'static str> {
    if !density.is_finite() || density <= 0.0 {
        None
    } else if density >= 50.0 {
        Some("50")
    } else if density >= 35.0 {
        Some("55")
    } else if density >= 30.0 {
        Some("60")
    } else if density >= 22.5 {
        Some("65")
    } else if density >= 15.0 {
        Some("70")
    } else if density >= 13.5 {
        Some("77.5")
    } else if density >= 12.0 {
        Some("85")
    } else if density >= 10.0 {
        Some("92.5")
    } else if density >= 8.0 {
        Some("100")
    } else if density >= 7.0 {
        Some("110")
    } else if density >= 6.0 {
        Some("125")
    } else if density >= 5.0 {
        Some("150")
    } else if density >= 4.0 {
        Some("175")
    } else if density >= 3.0 {
        Some("200")
    } else if density >= 2.0 {
        Some("250")
    } else if density >= 1.0 {
        Some("400")
    } else {
        Some("500")
    }
}

fn ltl_order_intake_add_freight_line(draft: &mut LtlOrderIntakeDraft) {
    draft.freight_lines.push(LtlFreightLineItem::default());
}

fn ltl_order_intake_remove_freight_line(draft: &mut LtlOrderIntakeDraft, index: usize) {
    if index < draft.freight_lines.len() {
        draft.freight_lines.remove(index);
    }
}

fn ltl_order_intake_update_freight_line(
    draft: &mut LtlOrderIntakeDraft,
    index: usize,
    field: &'static str,
    value: String,
) {
    let Some(line) = draft.freight_lines.get_mut(index) else {
        return;
    };
    match field {
        "pieces" => line.pieces = value,
        "package_type" => line.package_type = value,
        "weight" => line.weight = value,
        "length" => line.length = value,
        "width" => line.width = value,
        "height" => line.height = value,
        "nmfc" => line.nmfc = value,
        "freight_class" => line.freight_class = value,
        "commodity" => line.commodity = value,
        _ => {}
    }
}

fn ltl_order_intake_set_freight_line_flag(
    draft: &mut LtlOrderIntakeDraft,
    index: usize,
    field: &'static str,
    value: bool,
) {
    let Some(line) = draft.freight_lines.get_mut(index) else {
        return;
    };
    match field {
        "stackable" => line.stackable = value,
        "hazardous" => line.hazardous = value,
        "temperature" => line.temperature = value,
        _ => {}
    }
}

fn ltl_order_intake_freight_errors(draft: &LtlOrderIntakeDraft) -> Vec<LtlFreightLineError> {
    draft
        .freight_lines
        .iter()
        .enumerate()
        .flat_map(|(index, line)| ltl_freight_line_validation_errors(line, index))
        .collect()
}

fn ltl_order_intake_error_label(error: &str) -> &'static str {
    match error {
        "customer_required" => "Customer is required",
        "shipper_required" => "Shipper is required",
        "consignee_required" => "Consignee is required",
        "pickup_date_required" => "Pickup date is required",
        "delivery_date_required" => "Delivery date is required",
        "pieces_required" => "Pieces are required",
        "weight_required" => "Weight is required",
        "freight_class_required" => "Class is required",
        "billing_terms_required" => "Billing terms are required",
        _ => "Required field is missing",
    }
}

fn ltl_order_intake_draft_state_label(draft: &LtlOrderIntakeDraft) -> &'static str {
    if ltl_order_intake_draft_is_empty(draft) {
        "No local draft"
    } else {
        "Local draft saved"
    }
}

fn ltl_order_intake_update_field(
    draft: RwSignal<LtlOrderIntakeDraft>,
    field: &'static str,
    value: String,
) {
    draft.update(|draft| match field {
        "customer" => draft.customer = value,
        "shipper" => draft.shipper = value,
        "consignee" => draft.consignee = value,
        "pickup_date" => draft.pickup_date = value,
        "pickup_window" => draft.pickup_window = value,
        "delivery_date" => draft.delivery_date = value,
        "delivery_window" => draft.delivery_window = value,
        "pieces" => draft.pieces = value,
        "weight" => draft.weight = value,
        "freight_class" => draft.freight_class = value,
        "commodity" => draft.commodity = value,
        "accessorials" => draft.accessorials = value,
        "references" => draft.references = value,
        "billing_terms" => draft.billing_terms = value,
        "special_instructions" => draft.special_instructions = value,
        _ => {}
    });
}

fn ltl_order_intake_update_line_signal(
    draft: RwSignal<LtlOrderIntakeDraft>,
    index: usize,
    field: &'static str,
    value: String,
) {
    draft.update(|draft| ltl_order_intake_update_freight_line(draft, index, field, value));
}

fn ltl_order_intake_update_line_flag_signal(
    draft: RwSignal<LtlOrderIntakeDraft>,
    index: usize,
    field: &'static str,
    value: bool,
) {
    draft.update(|draft| ltl_order_intake_set_freight_line_flag(draft, index, field, value));
}

fn ltl_order_intake_update_accessorial_signal(
    draft: RwSignal<LtlOrderIntakeDraft>,
    code: &'static str,
    selected: bool,
) {
    draft.update(|draft| ltl_order_intake_set_accessorial(draft, code, selected));
}

fn ltl_order_intake_prepare_rating_signal(draft: RwSignal<LtlOrderIntakeDraft>) {
    draft.update(|draft| {
        let rating_request = ltl_order_intake_prepare_rating_request(draft);
        draft.rating_request = Some(rating_request);
    });
}

fn ltl_order_intake_select_carrier_signal(draft: RwSignal<LtlOrderIntakeDraft>, rate_id: String) {
    draft.update(|draft| {
        let Some(rating_request) = draft.rating_request.as_ref() else {
            return;
        };
        let rows = ltl_compare_rate_options(&rating_request.rate_options, "2026-05-28T00:00:00Z");
        if let Ok(selection) =
            ltl_select_carrier_from_rate(&rows, &rate_id, "lowest_cost", "lowest_cost", false, "")
        {
            draft.carrier_selection = Some(selection);
        }
    });
}

fn ltl_order_intake_prepare_tender_signal(draft: RwSignal<LtlOrderIntakeDraft>) {
    draft.update(|draft| {
        let Some(selection) = draft.carrier_selection.as_ref() else {
            return;
        };
        if let Ok(tender) = ltl_prepare_carrier_tender(
            selection,
            "workspace",
            "2026-05-28T00:00:00Z",
            "pending provider response",
        ) {
            draft.tender = Some(tender);
        }
    });
}

fn ltl_order_intake_generate_documents_signal(draft: RwSignal<LtlOrderIntakeDraft>) {
    draft.update(|draft| {
        let Some(tender) = draft.tender.as_ref() else {
            return;
        };
        let references = draft
            .references
            .split(',')
            .map(str::trim)
            .filter(|reference| !reference.is_empty())
            .map(str::to_string)
            .collect::<Vec<_>>();
        if let Ok(generation) = ltl_generate_order_documents(
            "draft-ltl-order",
            tender,
            &references,
            "workspace",
            "2026-05-28T00:00:00Z",
        ) {
            draft.document_generation = Some(generation);
        }
    });
}

fn ltl_order_intake_manage_documents_signal(draft: RwSignal<LtlOrderIntakeDraft>) {
    draft.update(|draft| {
        let Some(generation) = draft.document_generation.as_ref() else {
            return;
        };
        let mut documents = generation
            .documents
            .iter()
            .map(|document| LtlManagedDocumentInput {
                document_id: document.document_id.clone(),
                document_type: document.document_type.clone(),
                label: document.label.clone(),
                scan_state: "clean".to_string(),
                permission: "ltl.documents.view".to_string(),
                source: "generated".to_string(),
                uploaded_by: document.actor.clone(),
                uploaded_at: document.generated_at.clone(),
            })
            .collect::<Vec<_>>();
        documents.push(LtlManagedDocumentInput {
            document_id: "draft-pod-pending".to_string(),
            document_type: "pod".to_string(),
            label: "Proof of Delivery".to_string(),
            scan_state: "pending".to_string(),
            permission: "ltl.documents.view".to_string(),
            source: "carrier_portal".to_string(),
            uploaded_by: "carrier@saber.example".to_string(),
            uploaded_at: generation.generated_at.clone(),
        });
        documents.push(LtlManagedDocumentInput {
            document_id: "draft-carrier-invoice".to_string(),
            document_type: "invoice".to_string(),
            label: "Carrier Invoice".to_string(),
            scan_state: "clean".to_string(),
            permission: "ltl.documents.financial".to_string(),
            source: "email".to_string(),
            uploaded_by: "billing@saber.example".to_string(),
            uploaded_at: generation.generated_at.clone(),
        });
        if let Ok(management) = ltl_manage_documents(
            &generation.order_id,
            &documents,
            &["ltl.documents.view"],
            &["bol", "pod", "delivery_receipt"],
        ) {
            draft.document_management = Some(management);
        }
    });
}

fn ltl_order_intake_send_customer_notification_signal(draft: RwSignal<LtlOrderIntakeDraft>) {
    draft.update(|draft| {
        let event = if draft
            .exceptions
            .iter()
            .any(|exception| exception.state != "resolved")
        {
            "exception"
        } else if draft
            .tracking_events
            .iter()
            .any(|tracking_event| tracking_event.status == "delivered")
        {
            "delivered"
        } else if draft.tender.is_some() {
            "tendered"
        } else {
            "delayed"
        };
        let template = LtlCustomerNotificationTemplate {
            template_id: format!("tmpl-{event}"),
            event: event.to_string(),
            channel: "email".to_string(),
            approved: true,
            subject: "LTL update".to_string(),
            body: "Order {{order_id}} update for {{customer}}".to_string(),
        };
        let request = LtlCustomerNotificationRequest {
            order_id: "draft-ltl-order".to_string(),
            event: event.to_string(),
            customer: draft.customer.clone(),
            recipient: "customer@saber.example".to_string(),
            channel: "email".to_string(),
            template_id: Some(template.template_id.clone()),
            controlled_text: None,
            actor: "operator@saber.example".to_string(),
            sent_at: "2026-07-07T21:00:00Z".to_string(),
        };
        if let Ok(notification) = ltl_send_customer_notification(&request, &[template]) {
            draft.customer_notifications.push(notification);
        }
    });
}

fn ltl_order_intake_request_carrier_update_signal(draft: RwSignal<LtlOrderIntakeDraft>) {
    draft.update(|draft| {
        let request_type = if draft
            .document_management
            .as_ref()
            .is_some_and(|management| {
                !management.missing_required_documents.is_empty()
                    || management
                        .documents
                        .iter()
                        .any(|document| document.release_state != "available")
            }) {
            "document_update"
        } else if draft
            .exceptions
            .iter()
            .any(|exception| exception.state != "resolved")
        {
            "exception_clarification"
        } else if draft.tracking_events.is_empty() {
            "pickup_update"
        } else {
            "tracking_update"
        };
        let recipient = draft
            .carrier_selection
            .as_ref()
            .map(|selection| format!("{}@carrier.example", selection.carrier.replace(' ', ".")))
            .unwrap_or_else(|| "carrier@saber.example".to_string());
        let request = LtlCarrierCommunicationRequest {
            order_id: "draft-ltl-order".to_string(),
            request_type: request_type.to_string(),
            channel: "email".to_string(),
            recipient,
            requested_at: "2026-07-07T22:00:00Z".to_string(),
            actor: "operator@saber.example".to_string(),
            message: "Please provide an updated LTL status.".to_string(),
        };
        if let Ok(communication) =
            ltl_create_carrier_communication(&request, &draft.carrier_communications, 120)
        {
            draft.carrier_communications.push(communication);
        }
    });
}

fn ltl_order_intake_schedule_pickup_signal(draft: RwSignal<LtlOrderIntakeDraft>) {
    draft.update(|draft| {
        let Some(carrier) = draft.carrier_selection.as_ref() else {
            return;
        };
        let pickup_date = draft.pickup_date.clone();
        let pickup_window = if draft.pickup_window.trim().is_empty() {
            "09:00-17:00".to_string()
        } else {
            draft.pickup_window.clone()
        };
        if let Ok(schedule) = ltl_schedule_pickup(
            "draft-ltl-order",
            carrier,
            &pickup_date,
            &pickup_window,
            "workspace",
            &draft.special_instructions,
            Some("pending"),
            "workspace",
            "2026-05-28T00:00:00Z",
            &["contact"],
        ) {
            draft.pickup_schedule = Some(schedule);
        }
    });
}

fn ltl_order_intake_find_consolidation_signal(draft: RwSignal<LtlOrderIntakeDraft>) {
    draft.update(|draft| {
        let target = LtlConsolidationOrderSnapshot {
            order_id: "draft-ltl-order".to_string(),
            origin: draft.shipper.clone(),
            destination: draft.consignee.clone(),
            pickup_date: draft.pickup_date.clone(),
            customer: draft.customer.clone(),
            carrier: draft
                .carrier_selection
                .as_ref()
                .map(|selection| selection.carrier.clone())
                .unwrap_or_default(),
            pool_point: "workspace".to_string(),
        };
        let candidate = LtlConsolidationOrderSnapshot {
            order_id: "candidate-review".to_string(),
            ..target.clone()
        };
        draft.consolidation_candidates =
            ltl_consolidation_candidates(&target, &[target.clone(), candidate]);
    });
}

fn ltl_order_intake_apply_routing_guide_signal(draft: RwSignal<LtlOrderIntakeDraft>) {
    draft.update(|draft| {
        let shipment = LtlRoutingGuideShipment {
            customer: draft.customer.clone(),
            origin: draft.shipper.clone(),
            destination: draft.consignee.clone(),
        };
        let carrier = draft
            .carrier_selection
            .as_ref()
            .map(|selection| selection.carrier.clone())
            .unwrap_or_else(|| "Carrier A".to_string());
        let service_level = draft
            .carrier_selection
            .as_ref()
            .map(|selection| selection.service_level.clone())
            .unwrap_or_else(|| "Priority".to_string());
        let rules = vec![LtlRoutingGuideRule {
            rule_id: "workspace-routing-guide".to_string(),
            customer: draft.customer.clone(),
            origin: draft.shipper.clone(),
            destination: draft.consignee.clone(),
            carrier,
            service_level,
            priority: 1,
            active: true,
        }];
        draft.routing_guide_result = ltl_apply_routing_guide(&shipment, &rules);
    });
}

fn ltl_order_intake_calculate_eta_signal(draft: RwSignal<LtlOrderIntakeDraft>) {
    draft.update(|draft| {
        let carrier = draft
            .routing_guide_result
            .as_ref()
            .map(|result| result.carrier.clone())
            .or_else(|| {
                draft
                    .carrier_selection
                    .as_ref()
                    .map(|selection| selection.carrier.clone())
            })
            .unwrap_or_else(|| "Carrier A".to_string());
        let input = LtlEtaInput {
            pickup_date: draft.pickup_date.clone(),
            service_days: 2,
            holidays: Vec::new(),
            terminal_closed_weekdays: vec![6, 7],
            carrier,
            carrier_eta_date: None,
            timezone: "America/New_York".to_string(),
            source: "terminal_schedule".to_string(),
        };
        if let Ok(eta) = ltl_calculate_eta(&input) {
            draft.eta = Some(eta);
        }
    });
}

fn ltl_order_intake_add_tracking_events_signal(draft: RwSignal<LtlOrderIntakeDraft>) {
    draft.update(|draft| {
        let carrier = draft
            .routing_guide_result
            .as_ref()
            .map(|result| result.carrier.clone())
            .or_else(|| {
                draft
                    .carrier_selection
                    .as_ref()
                    .map(|selection| selection.carrier.clone())
            })
            .unwrap_or_else(|| "Carrier A".to_string());
        let events = vec![
            LtlTrackingEventInput {
                status: "pickup".to_string(),
                occurred_at: format!("{}T09:00:00Z", draft.pickup_date.trim()),
                location: draft.shipper.clone(),
                carrier: carrier.clone(),
                carrier_event_id: Some("carrier-pickup-draft".to_string()),
                provider_event_id: Some("provider-pickup-draft".to_string()),
                source: "carrier_api".to_string(),
                note: "Picked up".to_string(),
            },
            LtlTrackingEventInput {
                status: "in_transit".to_string(),
                occurred_at: format!("{}T12:00:00Z", draft.pickup_date.trim()),
                location: "Linehaul".to_string(),
                carrier: carrier.clone(),
                carrier_event_id: Some("carrier-linehaul-draft".to_string()),
                provider_event_id: Some("provider-linehaul-draft".to_string()),
                source: "edi_214".to_string(),
                note: "In transit".to_string(),
            },
            LtlTrackingEventInput {
                status: "delivered".to_string(),
                occurred_at: format!("{}T16:00:00Z", draft.delivery_date.trim()),
                location: draft.consignee.clone(),
                carrier,
                carrier_event_id: Some("carrier-delivered-draft".to_string()),
                provider_event_id: Some("provider-delivered-draft".to_string()),
                source: "carrier_api".to_string(),
                note: "Delivered".to_string(),
            },
        ];
        if let Ok(history) = ltl_tracking_event_history(&events) {
            draft.tracking_events = history;
        }
    });
}

fn ltl_order_intake_add_exception_signal(draft: RwSignal<LtlOrderIntakeDraft>) {
    draft.update(|draft| {
        let carrier = draft
            .routing_guide_result
            .as_ref()
            .map(|result| result.carrier.clone())
            .or_else(|| {
                draft
                    .carrier_selection
                    .as_ref()
                    .map(|selection| selection.carrier.clone())
            })
            .unwrap_or_else(|| "Carrier A".to_string());
        let source_event_id = draft
            .tracking_events
            .iter()
            .find(|event| event.status == "exception" || event.status == "terminal_arrival")
            .and_then(|event| event.provider_event_id.clone());
        let input = LtlExceptionInput {
            exception_type: "carrier_delay".to_string(),
            owner: "operations@saber.example".to_string(),
            reason: "Carrier delay requires review".to_string(),
            severity: "medium".to_string(),
            carrier,
            source_event_id,
            created_at: "2026-07-07T18:45:00Z".to_string(),
        };
        if let Ok(exception) = ltl_create_exception("draft-ltl-order", &input) {
            draft.exceptions = vec![exception];
        }
    });
}

fn ltl_freight_line_error_label(error: &LtlFreightLineError) -> String {
    let label = match error.code {
        "pieces_required" => "pieces",
        "package_type_required" => "package type",
        "weight_required" => "weight",
        "dimensions_required" => "dimensions",
        "nmfc_required" => "NMFC",
        "freight_class_required" => "class",
        "commodity_required" => "commodity",
        "invalid_package_type" => "valid package type",
        "invalid_weight" => "valid weight",
        "invalid_dimensions" => "valid dimensions",
        "invalid_nmfc" => "valid NMFC",
        "invalid_freight_class" => "valid class",
        "class_density_mismatch" => "class/density review",
        _ => "field",
    };
    format!("Line {} {label} required", error.line_index + 1)
}

#[cfg(target_arch = "wasm32")]
fn read_ltl_order_intake_draft(key: &str) -> Option<LtlOrderIntakeDraft> {
    web_sys::window()
        .and_then(|window| window.session_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
        .and_then(|raw| decode_ltl_order_intake_draft(&raw))
}

#[cfg(not(target_arch = "wasm32"))]
fn read_ltl_order_intake_draft(_key: &str) -> Option<LtlOrderIntakeDraft> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_ltl_order_intake_draft(key: &str, draft: &LtlOrderIntakeDraft) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.session_storage().ok().flatten())
    {
        if ltl_order_intake_draft_is_empty(draft) {
            let _ = storage.remove_item(key);
        } else {
            let _ = storage.set_item(key, &encode_ltl_order_intake_draft(draft));
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_ltl_order_intake_draft(_key: &str, draft: &LtlOrderIntakeDraft) {
    let _ = encode_ltl_order_intake_draft(draft);
}

#[component]
pub fn LtlOrdersPage() -> impl IntoView {
    let query = use_query_map();
    let current_sort: Memo<String> = create_memo(move |_| {
        let sort = query.get().get("sort").cloned().unwrap_or_default();
        if ltl_sortable_tokens().iter().any(|allowed| allowed == &sort) {
            sort
        } else {
            String::new()
        }
    });

    view! {
        <section class="feature-page ltl-orders-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>"LTL Orders"</h1>
                </div>
                <a class="primary-action" href=LTL_ORDER_INTAKE_BROWSER_ROUTE>"New Order"</a>
            </header>

            <section class="feature-layout ltl-orders-layout">
                <section class="work-area ltl-orders-work-area">
                    <nav class="queue-tabs" aria-label="LTL order queues">
                        {TABS.iter().enumerate().map(|(index, tab)| view! {
                            <button type="button" class:active=move || index == 0>{*tab}</button>
                        }).collect_view()}
                    </nav>

                    <div class="grid-header">
                        <div>
                            <h2>"LTL Orders"</h2>
                            <p class="ltl-orders-route-note">"Table route: /ltl-orders"</p>
                        </div>
                        <div class="grid-tools">
                            <button type="button">"Columns"</button>
                            <button type="button">"Export"</button>
                        </div>
                    </div>

                    <div class="table-wrap ltl-orders-table-wrap" aria-label="LTL order table">
                        <table class="ltl-orders-table">
                            <thead>
                                <tr>
                                    {LTL_ORDER_COLUMNS.iter().map(|column| view! {
                                        <th
                                            class:ltl-orders-numeric-column=column.numeric
                                            aria-sort=move || column.sort_key.map(|sort_key| ltl_sort_aria(sort_key, &current_sort.get())).unwrap_or("other")
                                        >
                                            {match column.sort_key {
                                                Some(sort_key) => view! {
                                                    <a class="ltl-orders-sort-header" href=move || ltl_next_sort_href(sort_key, &current_sort.get())>
                                                        {column.label}
                                                    </a>
                                                }.into_view(),
                                                None => view! { <span>{column.label}</span> }.into_view(),
                                            }}
                                        </th>
                                    }).collect_view()}
                                </tr>
                            </thead>
                            <tbody>
                                <tr>
                                    <td colspan=LTL_ORDER_COLUMNS.len().to_string() class="empty-row ltl-orders-empty-row">
                                        "No LTL orders returned"
                                    </td>
                                </tr>
                            </tbody>
                        </table>
                    </div>
                </section>

                <aside class="inspector ltl-orders-inspector" aria-label="LTL order inspector">
                    <div class="inspector-header">
                        <div>
                            <p class="eyebrow">"Inspector"</p>
                            <h2>"No selection"</h2>
                        </div>
                    </div>
                    <dl class="inspector-list">
                        {INSPECTOR.iter().map(|field| view! {
                            <div>
                                <dt>{*field}</dt>
                                <dd>"-"</dd>
                            </div>
                        }).collect_view()}
                    </dl>
                </aside>
            </section>
        </section>
    }
}

#[component]
pub fn LtlOrderIntakePage() -> impl IntoView {
    let storage_key = ltl_order_intake_storage_key(None);
    let draft = create_rw_signal(read_ltl_order_intake_draft(&storage_key).unwrap_or_default());
    let validation_errors = create_rw_signal(Vec::<&'static str>::new());
    let freight_validation_errors = create_rw_signal(Vec::<LtlFreightLineError>::new());
    let save_state = create_rw_signal(ltl_order_intake_draft_state_label(&draft.get_untracked()));

    create_effect(move |_| {
        let current = draft.get();
        write_ltl_order_intake_draft(&storage_key, &current);
        save_state.set(ltl_order_intake_draft_state_label(&current));
    });

    view! {
        <section class="feature-page ltl-orders-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>"New LTL Order"</h1>
                </div>
                <a class="primary-action" href="/ltl-orders">"Orders"</a>
            </header>

            <section class="work-area ltl-intake-shell">
                <div class="grid-header">
                    <div>
                        <h2>"Order Intake"</h2>
                        <p class="ltl-orders-route-note">{move || format!("Create route: {}", ltl_order_intake_create_route())}</p>
                    </div>
                    <div class="grid-tools">
                        <span class="ltl-intake-save-state">{move || save_state.get()}</span>
                        <button
                            type="button"
                            on:click=move |_| {
                                let current = draft.get_untracked();
                                validation_errors.set(ltl_order_intake_required_errors(&current));
                                freight_validation_errors.set(ltl_order_intake_freight_errors(&current));
                            }
                        >
                            "Validate"
                        </button>
                    </div>
                </div>

                {move || {
                    let errors = validation_errors.get();
                    let freight_errors = freight_validation_errors.get();
                    if errors.is_empty() && freight_errors.is_empty() {
                        view! { <div class="ltl-intake-validation" role="status">"Ready"</div> }.into_view()
                    } else {
                        view! {
                            <div class="ltl-intake-validation ltl-intake-validation-error" role="alert">
                                {errors.into_iter().map(|error| view! {
                                    <span>{ltl_order_intake_error_label(error)}</span>
                                }).collect_view()}
                                {freight_errors.into_iter().map(|error| view! {
                                    <span>{ltl_freight_line_error_label(&error)}</span>
                                }).collect_view()}
                            </div>
                        }.into_view()
                    }
                }}

                <div class="ltl-intake-grid">
                    <label>
                        <span>"Customer"</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().customer
                            on:input=move |event| ltl_order_intake_update_field(draft, "customer", event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"Shipper"</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().shipper
                            on:input=move |event| ltl_order_intake_update_field(draft, "shipper", event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"Consignee"</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().consignee
                            on:input=move |event| ltl_order_intake_update_field(draft, "consignee", event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"Pickup Date"</span>
                        <input
                            type="date"
                            prop:value=move || draft.get().pickup_date
                            on:input=move |event| ltl_order_intake_update_field(draft, "pickup_date", event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"Pickup Window"</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().pickup_window
                            on:input=move |event| ltl_order_intake_update_field(draft, "pickup_window", event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"Delivery Date"</span>
                        <input
                            type="date"
                            prop:value=move || draft.get().delivery_date
                            on:input=move |event| ltl_order_intake_update_field(draft, "delivery_date", event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"Delivery Window"</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().delivery_window
                            on:input=move |event| ltl_order_intake_update_field(draft, "delivery_window", event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"Pieces"</span>
                        <input
                            type="number"
                            min="0"
                            prop:value=move || draft.get().pieces
                            on:input=move |event| ltl_order_intake_update_field(draft, "pieces", event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"Weight"</span>
                        <input
                            type="number"
                            min="0"
                            prop:value=move || draft.get().weight
                            on:input=move |event| ltl_order_intake_update_field(draft, "weight", event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"Class"</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().freight_class
                            on:input=move |event| ltl_order_intake_update_field(draft, "freight_class", event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"Commodity"</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().commodity
                            on:input=move |event| ltl_order_intake_update_field(draft, "commodity", event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"Billing Terms"</span>
                        <select
                            prop:value=move || draft.get().billing_terms
                            on:change=move |event| ltl_order_intake_update_field(draft, "billing_terms", event_target_value(&event))
                        >
                            <option value="">""</option>
                            <option value="prepaid">"Prepaid"</option>
                            <option value="collect">"Collect"</option>
                            <option value="third_party">"Third Party"</option>
                        </select>
                    </label>
                    <label>
                        <span>"Accessorial Notes"</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().accessorials
                            on:input=move |event| ltl_order_intake_update_field(draft, "accessorials", event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"References"</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().references
                            on:input=move |event| ltl_order_intake_update_field(draft, "references", event_target_value(&event))
                        />
                    </label>
                    <label class="ltl-intake-wide">
                        <span>"Instructions"</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().special_instructions
                            on:input=move |event| ltl_order_intake_update_field(draft, "special_instructions", event_target_value(&event))
                        />
                    </label>
                </div>

                <section class="ltl-accessorials" aria-label="Accessorial selection">
                    <div class="ltl-accessorials-header">
                        <h3>"Accessorials"</h3>
                        <span>{move || {
                            let count = draft.get().accessorial_codes.len();
                            format!("{count} selected")
                        }}</span>
                    </div>
                    <div class="ltl-accessorial-grid">
                        {ltl_accessorial_options().iter().map(|option| {
                            let code = option.code;
                            let label = option.label;
                            let selected = move || draft.get().accessorial_codes.iter().any(|selected_code| selected_code == code);
                            view! {
                                <label class="ltl-accessorial-option" class:active=selected>
                                    <input
                                        type="checkbox"
                                        prop:checked=selected
                                        on:change=move |event| {
                                            ltl_order_intake_update_accessorial_signal(draft, code, event_target_checked(&event))
                                        }
                                    />
                                    <span>{label}</span>
                                </label>
                            }
                        }).collect_view()}
                    </div>
                </section>

                <section class="ltl-rating-workflow" aria-label="LTL rating workflow">
                    <div class="ltl-rating-header">
                        <div>
                            <h3>"Rating"</h3>
                            <span>{move || format!("Route: {}", ltl_order_rating_route())}</span>
                        </div>
                        <button
                            type="button"
                            on:click=move |_| ltl_order_intake_prepare_rating_signal(draft)
                        >
                            "Prepare Rates"
                        </button>
                    </div>
                    {move || {
                        let current = draft.get().rating_request;
                        match current {
                            Some(request) => view! {
                                <div class="ltl-rating-status">
                                    <div class="ltl-rating-summary">
                                        <span>{format!("State: {}", request.state)}</span>
                                        <span>{format!("Quote: {}", request.quote_id.unwrap_or_else(|| "-".to_string()))}</span>
                                        <span>{format!("Rate: {}", request.rate_id.unwrap_or_else(|| "-".to_string()))}</span>
                                        <span>{format!("Expires: {}", request.expires_at.unwrap_or_else(|| "-".to_string()))}</span>
                                    </div>
                                    <div class="ltl-rating-sources">
                                        {request.source_responses.into_iter().map(|response| {
                                            let label = ltl_rating_source_options()
                                                .iter()
                                                .find(|source| source.code == response.source)
                                                .map(|source| source.label)
                                                .unwrap_or("Source");
                                            view! {
                                                <div class="ltl-rating-source">
                                                    <span>{label}</span>
                                                    <strong>{response.state}</strong>
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>
                                    <div class="ltl-rate-comparison" aria-label="Rate comparison">
                                        <h4>"Rate Comparison"</h4>
                                        {if request.rate_options.is_empty() {
                                            view! {
                                                <div class="ltl-rate-comparison-empty">"No rates returned"</div>
                                            }.into_view()
                                        } else {
                                            let rows = ltl_compare_rate_options(&request.rate_options, "2026-05-28T00:00:00Z");
                                            view! {
                                                <div class="ltl-rate-comparison-grid">
                                                    {rows.into_iter().map(|row| {
                                                        let highlight = ltl_rate_comparison_highlight(&row).unwrap_or("selectable");
                                                        let blocked = !ltl_rate_selection_allowed(&row);
                                                        let rate_id = row.rate_id.clone();
                                                        view! {
                                                            <div class="ltl-rate-option" class:blocked=move || blocked>
                                                                <span>{row.carrier}</span>
                                                                <span>{row.service_level}</span>
                                                                <span>{format!("{} days", row.transit_days)}</span>
                                                                <span>{ltl_format_cents(row.cost_cents)}</span>
                                                                <span>{ltl_format_cents(row.fuel_cents)}</span>
                                                                <span>{ltl_format_cents(row.accessorial_cents)}</span>
                                                                <span>{ltl_format_cents(row.total_cents)}</span>
                                                                <span>{ltl_format_cents(row.liability_limit_cents)}</span>
                                                                <span>{format!("{}%", row.reliability_score)}</span>
                                                                <strong>{highlight}</strong>
                                                                <button
                                                                    type="button"
                                                                    prop:disabled=blocked
                                                                    on:click=move |_| ltl_order_intake_select_carrier_signal(draft, rate_id.clone())
                                                                >
                                                                    "Select"
                                                                </button>
                                                            </div>
                                                        }
                                                    }).collect_view()}
                                                </div>
                                            }.into_view()
                                        }}
                                    </div>
                                    {move || {
                                        draft.get().carrier_selection.map(|selection| view! {
                                            <div class="ltl-carrier-selection-summary" aria-label="Selected carrier">
                                                <span>{format!("Selected: {}", selection.carrier)}</span>
                                                <span>{format!("Service: {}", selection.service_level)}</span>
                                                <span>{format!("Quote: {}", selection.quote_id)}</span>
                                                <span>{format!("Rate: {}", selection.rate_id)}</span>
                                                <span>{format!("Expires: {}", selection.expires_at)}</span>
                                                <button
                                                    type="button"
                                                    on:click=move |_| ltl_order_intake_prepare_tender_signal(draft)
                                                >
                                                    "Tender"
                                                </button>
                                            </div>
                                        })
                                    }}
                                    {move || {
                                        draft.get().tender.map(|tender| view! {
                                            <div class="ltl-tender-summary" aria-label="LTL tender">
                                                <span>{format!("Tender: {}", tender.status)}</span>
                                                <span>{format!("Carrier: {}", tender.carrier)}</span>
                                                <span>{format!("Sent: {}", tender.sent_at)}</span>
                                                <span>{format!("Actor: {}", tender.actor)}</span>
                                                <span>{format!("Confirmation: {}", tender.confirmation.unwrap_or_else(|| "-".to_string()))}</span>
                                                <span>{format!("Response: {}", tender.provider_response)}</span>
                                                <button
                                                    type="button"
                                                    on:click=move |_| ltl_order_intake_generate_documents_signal(draft)
                                                >
                                                    "Documents"
                                                </button>
                                            </div>
                                        })
                                    }}
                                    {move || {
                                        draft.get().document_generation.map(|generation| view! {
                                            <div class="ltl-document-generation-summary" aria-label="Generated LTL documents">
                                                <span>{format!("PRO: {}", generation.pro_number)}</span>
                                                {generation.documents.into_iter().map(|document| view! {
                                                    <span>{format!("{}: {}", document.label, document.document_id)}</span>
                                                }).collect_view()}
                                                <button
                                                    type="button"
                                                    on:click=move |_| ltl_order_intake_manage_documents_signal(draft)
                                                >
                                                    "Manage Docs"
                                                </button>
                                                <button
                                                    type="button"
                                                    on:click=move |_| ltl_order_intake_schedule_pickup_signal(draft)
                                                >
                                                    "Schedule Pickup"
                                                </button>
                                            </div>
                                        })
                                    }}
                                    {move || {
                                        draft.get().document_management.map(|management| view! {
                                            <div class="ltl-document-management-summary" aria-label="LTL document management">
                                                <span>{format!("Docs: {}", management.documents.len())}</span>
                                                <span>{format!("Missing: {}", management.missing_required_documents.len())}</span>
                                                {management.documents.into_iter().map(|document| view! {
                                                    <span>{format!("{}: {}", document.label, document.release_state)}</span>
                                                }).collect_view()}
                                                <button
                                                    type="button"
                                                    on:click=move |_| ltl_order_intake_send_customer_notification_signal(draft)
                                                >
                                                    "Notify"
                                                </button>
                                            </div>
                                        })
                                    }}
                                    {move || {
                                        let notifications = draft.get().customer_notifications;
                                        if notifications.is_empty() {
                                            None
                                        } else {
                                            Some(view! {
                                                <div class="ltl-customer-notifications-summary" aria-label="Customer notifications">
                                                    {notifications.into_iter().map(|notification| view! {
                                                        <span>{format!("{}: {} ({})", notification.event, notification.channel, notification.audit_state)}</span>
                                                    }).collect_view()}
                                                    <button
                                                        type="button"
                                                        on:click=move |_| ltl_order_intake_request_carrier_update_signal(draft)
                                                    >
                                                        "Carrier Update"
                                                    </button>
                                                </div>
                                            })
                                        }
                                    }}
                                    {move || {
                                        let communications = draft.get().carrier_communications;
                                        if communications.is_empty() {
                                            None
                                        } else {
                                            Some(view! {
                                                <div class="ltl-carrier-communications-summary" aria-label="Carrier communications">
                                                    {communications.into_iter().map(|communication| view! {
                                                        <span>{format!("{}: {} ({})", communication.request_type, communication.response_state, communication.channel)}</span>
                                                    }).collect_view()}
                                                </div>
                                            })
                                        }
                                    }}
                                    {move || {
                                        draft.get().pickup_schedule.map(|schedule| view! {
                                            <div class="ltl-pickup-schedule-summary" aria-label="Pickup schedule">
                                                <span>{format!("Pickup: {}", schedule.pickup_date)}</span>
                                                <span>{format!("Window: {}", schedule.pickup_window)}</span>
                                                <span>{format!("Carrier: {}", schedule.carrier)}</span>
                                                <span>{format!("Contact: {}", schedule.contact)}</span>
                                                <span>{format!("Confirmation: {}", schedule.confirmation_number.unwrap_or_else(|| "-".to_string()))}</span>
                                                <span>{format!("History: {}", schedule.history.len())}</span>
                                                <button
                                                    type="button"
                                                    on:click=move |_| ltl_order_intake_find_consolidation_signal(draft)
                                                >
                                                    "Consolidation"
                                                </button>
                                            </div>
                                        })
                                    }}
                                    {move || {
                                        let candidates = draft.get().consolidation_candidates;
                                        if candidates.is_empty() {
                                            None
                                        } else {
                                            Some(view! {
                                                <div class="ltl-consolidation-summary" aria-label="Consolidation candidates">
                                                    {candidates.into_iter().map(|candidate| view! {
                                                        <span>{format!("Candidate: {} ({})", candidate.candidate_order_id, candidate.matched_on.join(", "))}</span>
                                                    }).collect_view()}
                                                    <button
                                                        type="button"
                                                        on:click=move |_| ltl_order_intake_apply_routing_guide_signal(draft)
                                                    >
                                                        "Routing Guide"
                                                    </button>
                                                </div>
                                            })
                                        }
                                    }}
                                    {move || {
                                        draft.get().routing_guide_result.map(|result| view! {
                                            <div class="ltl-routing-guide-summary" aria-label="Routing guide result">
                                                <span>{format!("Guide: {}", result.rule_id)}</span>
                                                <span>{format!("Carrier: {}", result.carrier)}</span>
                                                <span>{format!("Service: {}", result.service_level)}</span>
                                                <span>{result.explanation}</span>
                                                <button
                                                    type="button"
                                                    on:click=move |_| ltl_order_intake_calculate_eta_signal(draft)
                                                >
                                                    "ETA"
                                                </button>
                                            </div>
                                        })
                                    }}
                                    {move || {
                                        draft.get().eta.map(|eta| view! {
                                            <div class="ltl-eta-summary" aria-label="Transit ETA">
                                                <span>{format!("ETA: {}", eta.eta_date)}</span>
                                                <span>{format!("Source: {}", eta.source)}</span>
                                                <span>{format!("Confidence: {}", eta.confidence)}</span>
                                                <span>{format!("Timezone: {}", eta.timezone)}</span>
                                                <span>{format!("Skipped: {}", eta.skipped_dates.len())}</span>
                                                <button
                                                    type="button"
                                                    on:click=move |_| ltl_order_intake_add_tracking_events_signal(draft)
                                                >
                                                    "Tracking"
                                                </button>
                                            </div>
                                        })
                                    }}
                                    {move || {
                                        let events = draft.get().tracking_events;
                                        if events.is_empty() {
                                            None
                                        } else {
                                            Some(view! {
                                                <div class="ltl-tracking-events-summary" aria-label="Tracking event history">
                                                    {events.into_iter().map(|event| view! {
                                                        <span>{format!("{}: {} ({})", event.label, event.occurred_at, event.carrier_event_id.unwrap_or_else(|| "-".to_string()))}</span>
                                                    }).collect_view()}
                                                    <button
                                                        type="button"
                                                        on:click=move |_| ltl_order_intake_add_exception_signal(draft)
                                                    >
                                                        "Exception"
                                                    </button>
                                                </div>
                                            })
                                        }
                                    }}
                                    {move || {
                                        let exceptions = draft.get().exceptions;
                                        if exceptions.is_empty() {
                                            None
                                        } else {
                                            Some(view! {
                                                <div class="ltl-exceptions-summary" aria-label="Exception management">
                                                    {exceptions.into_iter().map(|exception| view! {
                                                        <span>{format!("{}: {} ({})", exception.label, exception.state, exception.owner)}</span>
                                                    }).collect_view()}
                                                </div>
                                            })
                                        }
                                    }}
                                </div>
                            }.into_view(),
                            None => view! {
                                <div class="ltl-rating-empty">
                                    {ltl_rating_source_options().iter().map(|source| view! {
                                        <span>{source.label}</span>
                                    }).collect_view()}
                                </div>
                            }.into_view(),
                        }
                    }}
                </section>

                <section class="ltl-freight-lines" aria-label="Freight line items">
                    <div class="ltl-freight-lines-header">
                        <h3>"Freight Lines"</h3>
                        <button
                            type="button"
                            on:click=move |_| draft.update(ltl_order_intake_add_freight_line)
                        >
                            "Add Freight Line"
                        </button>
                    </div>
                    {move || {
                        let lines = draft.get().freight_lines;
                        if lines.is_empty() {
                            view! {
                                <div class="ltl-freight-lines-empty">"No freight lines"</div>
                            }.into_view()
                        } else {
                            view! {
                                <div class="ltl-freight-line-list">
                                    {lines.into_iter().enumerate().map(|(index, line)| {
                                        let line_number = index + 1;
                                        view! {
                                            <section class="ltl-freight-line" aria-label=format!("Freight line {line_number}")>
                                                <header>
                                                    <h4>{format!("Line {line_number}")}</h4>
                                                    <button
                                                        type="button"
                                                        on:click=move |_| draft.update(|draft| ltl_order_intake_remove_freight_line(draft, index))
                                                    >
                                                        "Remove"
                                                    </button>
                                                </header>
                                                <div class="ltl-freight-line-grid">
                                                    <label>
                                                        <span>"Pieces"</span>
                                                        <input
                                                            type="number"
                                                            min="0"
                                                            prop:value=line.pieces
                                                            on:input=move |event| ltl_order_intake_update_line_signal(draft, index, "pieces", event_target_value(&event))
                                                        />
                                                    </label>
                                                    <label>
                                                        <span>"Package"</span>
                                                        <input
                                                            type="text"
                                                            prop:value=line.package_type
                                                            on:input=move |event| ltl_order_intake_update_line_signal(draft, index, "package_type", event_target_value(&event))
                                                        />
                                                    </label>
                                                    <label>
                                                        <span>"Weight"</span>
                                                        <input
                                                            type="number"
                                                            min="0"
                                                            prop:value=line.weight
                                                            on:input=move |event| ltl_order_intake_update_line_signal(draft, index, "weight", event_target_value(&event))
                                                        />
                                                    </label>
                                                    <label>
                                                        <span>"Length"</span>
                                                        <input
                                                            type="number"
                                                            min="0"
                                                            prop:value=line.length
                                                            on:input=move |event| ltl_order_intake_update_line_signal(draft, index, "length", event_target_value(&event))
                                                        />
                                                    </label>
                                                    <label>
                                                        <span>"Width"</span>
                                                        <input
                                                            type="number"
                                                            min="0"
                                                            prop:value=line.width
                                                            on:input=move |event| ltl_order_intake_update_line_signal(draft, index, "width", event_target_value(&event))
                                                        />
                                                    </label>
                                                    <label>
                                                        <span>"Height"</span>
                                                        <input
                                                            type="number"
                                                            min="0"
                                                            prop:value=line.height
                                                            on:input=move |event| ltl_order_intake_update_line_signal(draft, index, "height", event_target_value(&event))
                                                        />
                                                    </label>
                                                    <label>
                                                        <span>"NMFC"</span>
                                                        <input
                                                            type="text"
                                                            prop:value=line.nmfc
                                                            on:input=move |event| ltl_order_intake_update_line_signal(draft, index, "nmfc", event_target_value(&event))
                                                        />
                                                    </label>
                                                    <label>
                                                        <span>"Class"</span>
                                                        <input
                                                            type="text"
                                                            prop:value=line.freight_class
                                                            on:input=move |event| ltl_order_intake_update_line_signal(draft, index, "freight_class", event_target_value(&event))
                                                        />
                                                    </label>
                                                    <label>
                                                        <span>"Commodity"</span>
                                                        <input
                                                            type="text"
                                                            prop:value=line.commodity
                                                            on:input=move |event| ltl_order_intake_update_line_signal(draft, index, "commodity", event_target_value(&event))
                                                        />
                                                    </label>
                                                </div>
                                                <div class="ltl-freight-line-flags">
                                                    <label>
                                                        <input
                                                            type="checkbox"
                                                            prop:checked=line.stackable
                                                            on:change=move |event| ltl_order_intake_update_line_flag_signal(draft, index, "stackable", event_target_checked(&event))
                                                        />
                                                        <span>"Stackable"</span>
                                                    </label>
                                                    <label>
                                                        <input
                                                            type="checkbox"
                                                            prop:checked=line.hazardous
                                                            on:change=move |event| ltl_order_intake_update_line_flag_signal(draft, index, "hazardous", event_target_checked(&event))
                                                        />
                                                        <span>"Hazardous"</span>
                                                    </label>
                                                    <label>
                                                        <input
                                                            type="checkbox"
                                                            prop:checked=line.temperature
                                                            on:change=move |event| ltl_order_intake_update_line_flag_signal(draft, index, "temperature", event_target_checked(&event))
                                                        />
                                                        <span>"Temperature"</span>
                                                    </label>
                                                </div>
                                            </section>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_view()
                        }
                    }}
                </section>
            </section>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ltl_order_table_contract_covers_task_one_columns_and_sorts() {
        assert_eq!(
            ltl_order_column_labels(),
            vec![
                "Order",
                "Status",
                "Customer",
                "Shipper",
                "Consignee",
                "Pickup",
                "Delivery ETA",
                "Carrier",
                "PRO",
                "Pieces",
                "Weight",
                "Class",
                "Revenue",
                "Cost",
                "Margin",
                "Exception",
            ]
        );

        assert_eq!(
            ltl_sortable_column_labels(),
            vec![
                "Status",
                "Customer",
                "Pickup",
                "Delivery ETA",
                "Carrier",
                "Margin",
                "Exception",
            ]
        );
    }

    #[test]
    fn ltl_order_sort_links_route_to_ltl_orders_query() {
        assert_eq!(ltl_sort_href("status"), "/ltl-orders?sort=status_asc");
        assert_eq!(
            ltl_sort_href("delivery_eta"),
            "/ltl-orders?sort=delivery_eta_asc"
        );
        assert_eq!(
            ltl_next_sort_href("status", "status_asc"),
            "/ltl-orders?sort=status_desc"
        );
        assert_eq!(
            ltl_next_sort_href("status", "carrier_desc"),
            "/ltl-orders?sort=status_asc"
        );
        assert_eq!(ltl_sort_aria("status", "status_asc"), "ascending");
        assert_eq!(ltl_sort_aria("status", "status_desc"), "descending");
        assert_eq!(ltl_sort_aria("status", "carrier_desc"), "none");
    }

    #[test]
    fn ltl_order_intake_validates_required_fields_and_preserves_drafts() {
        let mut draft = LtlOrderIntakeDraft {
            customer: "Saber Customer".to_string(),
            shipper: "Dallas Dock".to_string(),
            consignee: "Austin Receiver".to_string(),
            pickup_date: "2026-06-01".to_string(),
            delivery_date: "2026-06-03".to_string(),
            pieces: "4".to_string(),
            weight: "1800".to_string(),
            freight_class: "70".to_string(),
            billing_terms: "prepaid".to_string(),
            ..Default::default()
        };

        assert!(ltl_order_intake_required_errors(&draft).is_empty());

        draft.customer.clear();
        assert_eq!(
            ltl_order_intake_required_errors(&draft),
            vec!["customer_required"]
        );

        let saved = encode_ltl_order_intake_draft(&draft);
        let recovered = decode_ltl_order_intake_draft(&saved).expect("draft should recover");
        assert_eq!(recovered.shipper, "Dallas Dock");
        assert_eq!(
            ltl_order_intake_storage_key(Some(" Operator@SaberTechLogistics.com ")),
            "sabertms.ltl-orders.intake-draft.operator@sabertechlogistics.com"
        );
        assert_eq!(
            ltl_order_intake_storage_key(None),
            "sabertms.ltl-orders.intake-draft.workspace"
        );
        assert_eq!(ltl_order_intake_create_route(), "/api/ltl/orders");
    }

    #[test]
    fn ltl_freight_line_items_support_multiple_handling_units_and_independent_validation() {
        let mut draft = LtlOrderIntakeDraft::default();
        ltl_order_intake_add_freight_line(&mut draft);
        ltl_order_intake_add_freight_line(&mut draft);

        ltl_order_intake_update_freight_line(&mut draft, 0, "pieces", "2".to_string());
        ltl_order_intake_update_freight_line(&mut draft, 0, "package_type", "Pallet".to_string());
        ltl_order_intake_update_freight_line(&mut draft, 0, "weight", "900".to_string());
        ltl_order_intake_update_freight_line(&mut draft, 0, "length", "48".to_string());
        ltl_order_intake_update_freight_line(&mut draft, 0, "width", "40".to_string());
        ltl_order_intake_update_freight_line(&mut draft, 0, "height", "52".to_string());
        ltl_order_intake_update_freight_line(&mut draft, 0, "nmfc", "123456".to_string());
        ltl_order_intake_update_freight_line(&mut draft, 0, "freight_class", "70".to_string());
        ltl_order_intake_update_freight_line(&mut draft, 0, "commodity", "Machinery".to_string());
        ltl_order_intake_set_freight_line_flag(&mut draft, 0, "stackable", true);
        ltl_order_intake_set_freight_line_flag(&mut draft, 0, "hazardous", true);
        ltl_order_intake_set_freight_line_flag(&mut draft, 0, "temperature", true);

        assert_eq!(draft.freight_lines.len(), 2);
        assert!(draft.freight_lines[0].stackable);
        assert!(draft.freight_lines[0].hazardous);
        assert!(draft.freight_lines[0].temperature);

        assert_eq!(
            ltl_freight_line_validation_errors(&draft.freight_lines[0], 0),
            Vec::<LtlFreightLineError>::new()
        );
        assert_eq!(
            ltl_freight_line_validation_errors(&draft.freight_lines[1], 1),
            vec![
                LtlFreightLineError::new(1, "pieces_required"),
                LtlFreightLineError::new(1, "package_type_required"),
                LtlFreightLineError::new(1, "weight_required"),
                LtlFreightLineError::new(1, "dimensions_required"),
                LtlFreightLineError::new(1, "nmfc_required"),
                LtlFreightLineError::new(1, "freight_class_required"),
                LtlFreightLineError::new(1, "commodity_required"),
            ]
        );

        let recovered = decode_ltl_order_intake_draft(&encode_ltl_order_intake_draft(&draft))
            .expect("freight lines should recover");
        assert_eq!(recovered.freight_lines.len(), 2);
        assert_eq!(recovered.freight_lines[0].nmfc, "123456");
    }

    #[test]
    fn ltl_class_nmfc_density_validation_flags_invalid_values_and_boundaries() {
        let mut line = LtlFreightLineItem {
            pieces: "1".to_string(),
            package_type: "Pallet".to_string(),
            weight: "50".to_string(),
            length: "48".to_string(),
            width: "40".to_string(),
            height: "45".to_string(),
            nmfc: "123456".to_string(),
            freight_class: "150".to_string(),
            commodity: "Fixtures".to_string(),
            ..Default::default()
        };

        assert_eq!(ltl_freight_density_pcf(&line), Some(1.0));
        assert_eq!(ltl_density_suggested_class(1.0), Some("400"));
        assert!(ltl_freight_line_validation_errors(&line, 0)
            .contains(&LtlFreightLineError::new(0, "class_density_mismatch")));

        line.freight_class = "400".to_string();
        assert!(!ltl_freight_line_validation_errors(&line, 0)
            .contains(&LtlFreightLineError::new(0, "class_density_mismatch")));

        line.freight_class = "42".to_string();
        line.nmfc = "12-A".to_string();
        line.length = "0".to_string();
        line.package_type = "Loose".to_string();
        let errors = ltl_freight_line_validation_errors(&line, 0);
        assert!(errors.contains(&LtlFreightLineError::new(0, "invalid_freight_class")));
        assert!(errors.contains(&LtlFreightLineError::new(0, "invalid_nmfc")));
        assert!(errors.contains(&LtlFreightLineError::new(0, "invalid_dimensions")));
        assert!(errors.contains(&LtlFreightLineError::new(0, "invalid_package_type")));

        assert_eq!(ltl_density_suggested_class(50.0), Some("50"));
        assert_eq!(ltl_density_suggested_class(35.0), Some("55"));
        assert_eq!(ltl_density_suggested_class(22.5), Some("65"));
        assert_eq!(ltl_density_suggested_class(15.0), Some("70"));
        assert_eq!(ltl_density_suggested_class(12.0), Some("85"));
        assert_eq!(ltl_density_suggested_class(10.0), Some("92.5"));
        assert_eq!(ltl_density_suggested_class(8.0), Some("100"));
        assert_eq!(ltl_density_suggested_class(6.0), Some("125"));
        assert_eq!(ltl_density_suggested_class(4.0), Some("175"));
        assert_eq!(ltl_density_suggested_class(2.0), Some("250"));
        assert_eq!(ltl_density_suggested_class(1.0), Some("400"));
        assert_eq!(ltl_density_suggested_class(0.5), Some("500"));
    }

    #[test]
    fn ltl_accessorial_selection_uses_stable_codes_for_rating_billing_and_audit() {
        assert_eq!(
            ltl_accessorial_options()
                .iter()
                .map(|option| (option.code, option.label))
                .collect::<Vec<_>>(),
            vec![
                ("liftgate", "Liftgate"),
                ("residential", "Residential"),
                ("inside_pickup", "Inside Pickup"),
                ("inside_delivery", "Inside Delivery"),
                ("limited_access", "Limited Access"),
                ("appointment", "Appointment"),
                ("notify_before_delivery", "Notify Before Delivery"),
                ("hazardous", "Hazardous"),
                ("sort_and_segregation", "Sort and Segregation"),
                ("freeze_protection", "Freeze Protection"),
                ("detention", "Detention"),
            ]
        );

        let mut draft = LtlOrderIntakeDraft::default();
        ltl_order_intake_set_accessorial(&mut draft, "hazardous", true);
        ltl_order_intake_set_accessorial(&mut draft, "liftgate", true);
        ltl_order_intake_set_accessorial(&mut draft, "not_supported", true);

        assert_eq!(draft.accessorial_codes, vec!["liftgate", "hazardous"]);
        assert_eq!(
            ltl_order_intake_accessorial_payload(&draft),
            vec!["liftgate", "hazardous"]
        );
        assert_eq!(
            ltl_accessorial_rating_codes(&draft),
            vec!["liftgate", "hazardous"]
        );
        assert_eq!(
            ltl_accessorial_billing_codes(&draft),
            vec!["liftgate", "hazardous"]
        );
        assert_eq!(
            ltl_accessorial_audit_changes(&[], &draft.accessorial_codes),
            vec![
                "accessorial_added:liftgate".to_string(),
                "accessorial_added:hazardous".to_string()
            ]
        );

        let before = draft.accessorial_codes.clone();
        ltl_order_intake_set_accessorial(&mut draft, "liftgate", false);
        ltl_order_intake_set_accessorial(&mut draft, "detention", true);

        assert_eq!(draft.accessorial_codes, vec!["hazardous", "detention"]);
        assert_eq!(
            ltl_accessorial_audit_changes(&before, &draft.accessorial_codes),
            vec![
                "accessorial_added:detention".to_string(),
                "accessorial_removed:liftgate".to_string()
            ]
        );
    }

    #[test]
    fn ltl_rating_workflow_tracks_sources_responses_quotes_rates_and_expiration() {
        assert_eq!(ltl_order_rating_route(), "/api/ltl/orders/rates");
        assert_eq!(
            ltl_rating_source_options()
                .iter()
                .map(|source| (source.code, source.label))
                .collect::<Vec<_>>(),
            vec![
                ("contracted_carriers", "Contracted Carriers"),
                ("carrier_apis", "Carrier APIs"),
                ("tariffs", "Tariffs"),
                ("internal_rate_tables", "Internal Rate Tables"),
            ]
        );

        let draft = LtlOrderIntakeDraft {
            customer: "Saber Customer".to_string(),
            shipper: "Dallas Dock".to_string(),
            consignee: "Austin Receiver".to_string(),
            pickup_date: "2026-06-01".to_string(),
            delivery_date: "2026-06-03".to_string(),
            pieces: "4".to_string(),
            weight: "1800".to_string(),
            freight_class: "70".to_string(),
            commodity: "Fixtures".to_string(),
            billing_terms: "prepaid".to_string(),
            ..Default::default()
        };
        let mut rating_request = ltl_order_intake_prepare_rating_request(&draft);

        assert_eq!(rating_request.state, "requested");
        assert_eq!(
            rating_request
                .source_responses
                .iter()
                .map(|response| (response.source.as_str(), response.state.as_str()))
                .collect::<Vec<_>>(),
            vec![
                ("contracted_carriers", "pending"),
                ("carrier_apis", "pending"),
                ("tariffs", "pending"),
                ("internal_rate_tables", "pending"),
            ]
        );

        ltl_order_rating_record_available(
            &mut rating_request,
            "contracted_carriers",
            "quote-100",
            "rate-200",
            "2026-06-02T12:00:00Z",
        );
        ltl_order_rating_record_unavailable(
            &mut rating_request,
            "carrier_apis",
            "provider_timeout",
        );
        ltl_order_rating_record_failed(&mut rating_request, "tariffs", "tariff_lookup_failed");

        assert_eq!(rating_request.state, "partial");
        assert_eq!(rating_request.quote_id.as_deref(), Some("quote-100"));
        assert_eq!(rating_request.rate_id.as_deref(), Some("rate-200"));
        assert_eq!(
            rating_request.expires_at.as_deref(),
            Some("2026-06-02T12:00:00Z")
        );
        assert_eq!(
            ltl_order_rating_response_state(&rating_request, "carrier_apis"),
            Some("unavailable")
        );
        assert_eq!(
            ltl_order_rating_response_state(&rating_request, "tariffs"),
            Some("failed")
        );
    }

    #[test]
    fn ltl_rate_comparison_ranks_costs_flags_expired_and_blocks_invalid_selection() {
        let rates = vec![
            LtlRateComparisonOption {
                carrier: "Carrier B".to_string(),
                service_level: "Economy".to_string(),
                transit_days: 4,
                cost_cents: 98000,
                fuel_cents: 16000,
                accessorial_cents: 9000,
                liability_limit_cents: 500000,
                reliability_score: 82,
                quote_id: "quote-b".to_string(),
                rate_id: "rate-b".to_string(),
                expires_at: "2026-06-02T12:00:00Z".to_string(),
                valid: true,
            },
            LtlRateComparisonOption {
                carrier: "Carrier A".to_string(),
                service_level: "Priority".to_string(),
                transit_days: 2,
                cost_cents: 105000,
                fuel_cents: 14000,
                accessorial_cents: 7000,
                liability_limit_cents: 750000,
                reliability_score: 94,
                quote_id: "quote-a".to_string(),
                rate_id: "rate-a".to_string(),
                expires_at: "2026-06-04T12:00:00Z".to_string(),
                valid: true,
            },
            LtlRateComparisonOption {
                carrier: "Carrier C".to_string(),
                service_level: "Standard".to_string(),
                transit_days: 3,
                cost_cents: 87000,
                fuel_cents: 11000,
                accessorial_cents: 5000,
                liability_limit_cents: 300000,
                reliability_score: 76,
                quote_id: "quote-c".to_string(),
                rate_id: "rate-c".to_string(),
                expires_at: "2026-05-01T12:00:00Z".to_string(),
                valid: true,
            },
        ];

        let comparison = ltl_compare_rate_options(&rates, "2026-06-01T00:00:00Z");

        assert_eq!(
            comparison
                .iter()
                .map(|row| (
                    row.carrier.as_str(),
                    row.service_level.as_str(),
                    row.total_cents,
                    row.transit_days,
                    row.liability_limit_cents,
                    row.reliability_score,
                    row.selection_state.as_str(),
                ))
                .collect::<Vec<_>>(),
            vec![
                ("Carrier B", "Economy", 123000, 4, 500000, 82, "selectable"),
                ("Carrier A", "Priority", 126000, 2, 750000, 94, "selectable"),
                ("Carrier C", "Standard", 103000, 3, 300000, 76, "expired"),
            ]
        );

        assert_eq!(
            ltl_rate_comparison_highlight(&comparison[2]),
            Some("expired")
        );
        assert!(ltl_rate_selection_allowed(&comparison[0]));
        assert!(!ltl_rate_selection_allowed(&comparison[2]));
    }

    #[test]
    fn ltl_carrier_selection_requires_valid_rate_override_permission_reason_and_audit() {
        assert_eq!(
            ltl_order_carrier_selection_route(":order_id"),
            "/api/ltl/orders/:order_id/carrier-selection"
        );

        let lowest = LtlRateComparisonRow {
            carrier: "Carrier B".to_string(),
            service_level: "Economy".to_string(),
            transit_days: 4,
            cost_cents: 98000,
            fuel_cents: 16000,
            accessorial_cents: 9000,
            total_cents: 123000,
            liability_limit_cents: 500000,
            reliability_score: 82,
            quote_id: "quote-b".to_string(),
            rate_id: "rate-b".to_string(),
            expires_at: "2026-06-02T12:00:00Z".to_string(),
            selection_state: "selectable".to_string(),
        };
        let preferred = LtlRateComparisonRow {
            carrier: "Carrier A".to_string(),
            service_level: "Priority".to_string(),
            transit_days: 2,
            cost_cents: 105000,
            fuel_cents: 14000,
            accessorial_cents: 7000,
            total_cents: 126000,
            liability_limit_cents: 750000,
            reliability_score: 94,
            quote_id: "quote-a".to_string(),
            rate_id: "rate-a".to_string(),
            expires_at: "2026-06-04T12:00:00Z".to_string(),
            selection_state: "selectable".to_string(),
        };
        let expired = LtlRateComparisonRow {
            carrier: "Carrier C".to_string(),
            service_level: "Standard".to_string(),
            transit_days: 3,
            cost_cents: 87000,
            fuel_cents: 11000,
            accessorial_cents: 5000,
            total_cents: 103000,
            liability_limit_cents: 300000,
            reliability_score: 76,
            quote_id: "quote-c".to_string(),
            rate_id: "rate-c".to_string(),
            expires_at: "2026-05-01T12:00:00Z".to_string(),
            selection_state: "expired".to_string(),
        };
        let rows = vec![lowest.clone(), preferred.clone(), expired.clone()];

        assert_eq!(
            ltl_select_carrier_from_rate(
                &rows,
                "rate-b",
                "lowest_cost",
                "routing_guide",
                false,
                "",
            )
            .expect("lowest cost should select")
            .carrier,
            "Carrier B"
        );
        assert_eq!(
            ltl_select_carrier_from_rate(
                &rows,
                "rate-a",
                "lowest_cost",
                "routing_guide",
                false,
                "Expedite customer request",
            )
            .unwrap_err(),
            "carrier_selection_override_permission_required"
        );
        assert_eq!(
            ltl_select_carrier_from_rate(
                &rows,
                "rate-a",
                "lowest_cost",
                "routing_guide",
                true,
                "",
            )
            .unwrap_err(),
            "carrier_selection_override_reason_required"
        );
        assert_eq!(
            ltl_select_carrier_from_rate(
                &rows,
                "rate-c",
                "lowest_cost",
                "routing_guide",
                true,
                "Testing expired",
            )
            .unwrap_err(),
            "carrier_selection_rate_invalid"
        );

        let selection = ltl_select_carrier_from_rate(
            &rows,
            "rate-a",
            "lowest_cost",
            "routing_guide",
            true,
            "Expedite customer request",
        )
        .expect("permitted override should select");

        assert_eq!(selection.carrier, "Carrier A");
        assert_eq!(selection.quote_id, "quote-a");
        assert_eq!(selection.rate_id, "rate-a");
        assert_eq!(selection.service_level, "Priority");
        assert_eq!(selection.expires_at, "2026-06-04T12:00:00Z");
        assert_eq!(
            selection.override_reason.as_deref(),
            Some("Expedite customer request")
        );
        assert_eq!(
            ltl_carrier_selection_audit_event(&selection),
            "carrier_selected:Carrier A:quote-a:rate-a:override"
        );
    }

    #[test]
    fn ltl_tender_workflow_records_status_confirmation_actor_response_and_retry_rules() {
        assert_eq!(
            ltl_order_tender_route(":order_id"),
            "/api/ltl/orders/:order_id/tenders"
        );
        assert_eq!(
            ltl_order_tender_retry_route(":order_id", ":tender_id"),
            "/api/ltl/orders/:order_id/tenders/:tender_id/retry"
        );

        let selection = LtlCarrierSelectionDraft {
            carrier: "Carrier A".to_string(),
            reason: "lowest_cost".to_string(),
            quote_id: "quote-a".to_string(),
            rate_id: "rate-a".to_string(),
            service_level: "Priority".to_string(),
            expires_at: "2026-06-04T12:00:00Z".to_string(),
            override_required: false,
            override_reason: None,
        };

        let mut tender = ltl_prepare_carrier_tender(
            &selection,
            "operator@saber.example",
            "2026-06-01T14:00:00Z",
            "provider-request-1",
        )
        .expect("selected carrier should tender");

        assert_eq!(tender.status, "sent");
        assert_eq!(tender.carrier, "Carrier A");
        assert_eq!(tender.confirmation.as_deref(), None);
        assert_eq!(tender.sent_at, "2026-06-01T14:00:00Z");
        assert_eq!(tender.actor, "operator@saber.example");
        assert_eq!(tender.provider_response, "provider-request-1");
        assert_eq!(
            ltl_tender_audit_event(&tender),
            "tender_sent:Carrier A:quote-a:rate-a:operator@saber.example"
        );

        ltl_record_tender_response(
            &mut tender,
            "accepted",
            Some("CONF-123"),
            "accepted by provider",
        );
        assert_eq!(tender.status, "accepted");
        assert_eq!(tender.confirmation.as_deref(), Some("CONF-123"));
        assert_eq!(tender.provider_response, "accepted by provider");

        ltl_record_tender_response(&mut tender, "failed", None, "provider timeout");
        assert_eq!(
            ltl_retry_failed_tender(
                &tender,
                false,
                "operator@saber.example",
                "2026-06-01T14:05:00Z",
            )
            .unwrap_err(),
            "ltl_tender_retry_not_permitted"
        );

        let retry = ltl_retry_failed_tender(
            &tender,
            true,
            "operator@saber.example",
            "2026-06-01T14:05:00Z",
        )
        .expect("permitted failed tender retry should be prepared");
        assert_eq!(retry.status, "retry_pending");
        assert_eq!(retry.retry_of.as_deref(), tender.tender_id.as_deref());
        assert_eq!(retry.actor, "operator@saber.example");
        assert_eq!(retry.sent_at, "2026-06-01T14:05:00Z");

        tender.status = "accepted".to_string();
        assert_eq!(
            ltl_retry_failed_tender(
                &tender,
                true,
                "operator@saber.example",
                "2026-06-01T14:10:00Z",
            )
            .unwrap_err(),
            "ltl_tender_retry_requires_failed_status"
        );
    }

    #[test]
    fn ltl_pro_bol_generation_links_documents_references_and_audits_regeneration() {
        assert_eq!(
            ltl_order_document_generation_route(":order_id"),
            "/api/ltl/orders/:order_id/documents/generate"
        );
        assert_eq!(
            ltl_order_document_regeneration_route(":order_id", ":document_id"),
            "/api/ltl/orders/:order_id/documents/:document_id/regenerate"
        );

        let tender = LtlTenderDraft {
            tender_id: Some("tender-rate-a".to_string()),
            carrier: "Carrier A".to_string(),
            status: "accepted".to_string(),
            confirmation: Some("CONF-123".to_string()),
            sent_at: "2026-06-01T14:00:00Z".to_string(),
            actor: "operator@saber.example".to_string(),
            provider_response: "accepted by provider".to_string(),
            quote_id: "quote-a".to_string(),
            rate_id: "rate-a".to_string(),
            service_level: "Priority".to_string(),
            retry_of: None,
        };

        let generation = ltl_generate_order_documents(
            "ltl-100",
            &tender,
            &["PO-44".to_string(), "REF-9".to_string()],
            "operator@saber.example",
            "2026-06-01T15:00:00Z",
        )
        .expect("accepted tender should generate documents");

        assert_eq!(generation.pro_number, "PRO-CONF-123");
        assert_eq!(
            generation
                .documents
                .iter()
                .map(|document| (document.document_type.as_str(), document.order_id.as_str()))
                .collect::<Vec<_>>(),
            vec![
                ("bol", "ltl-100"),
                ("shipping_labels", "ltl-100"),
                ("pallet_labels", "ltl-100"),
            ]
        );
        assert!(generation
            .documents
            .iter()
            .all(|document| document.references == vec!["PO-44", "REF-9"]));
        assert_eq!(
            ltl_document_generation_audit_event(&generation),
            "ltl_documents_generated:ltl-100:PRO-CONF-123:3:operator@saber.example"
        );

        let regenerated = ltl_regenerate_order_document(
            &generation.documents[0],
            "operator@saber.example",
            "2026-06-01T16:00:00Z",
        );
        assert_eq!(regenerated.document_type, "bol");
        assert_eq!(regenerated.generation_count, 2);
        assert_eq!(
            regenerated.regenerated_from.as_deref(),
            Some(generation.documents[0].document_id.as_str())
        );
        assert_eq!(
            ltl_document_regeneration_audit_event(&regenerated),
            "ltl_document_regenerated:ltl-100:bol:2:operator@saber.example"
        );

        let failed_tender = LtlTenderDraft {
            status: "failed".to_string(),
            ..tender
        };
        assert_eq!(
            ltl_generate_order_documents(
                "ltl-100",
                &failed_tender,
                &[],
                "operator@saber.example",
                "2026-06-01T15:00:00Z",
            )
            .unwrap_err(),
            "ltl_document_generation_requires_accepted_tender"
        );
    }

    #[test]
    fn ltl_pickup_scheduling_validates_window_carrier_requirements_history_and_audit() {
        assert_eq!(
            ltl_order_pickup_schedule_route(":order_id"),
            "/api/ltl/orders/:order_id/pickup-schedule"
        );

        let carrier = LtlCarrierSelectionDraft {
            carrier: "Carrier A".to_string(),
            reason: "lowest_cost".to_string(),
            quote_id: "quote-a".to_string(),
            rate_id: "rate-a".to_string(),
            service_level: "Priority".to_string(),
            expires_at: "2026-06-04T12:00:00Z".to_string(),
            override_required: false,
            override_reason: None,
        };

        assert_eq!(
            ltl_schedule_pickup(
                "ltl-100",
                &carrier,
                "",
                "13:00-17:00",
                "Pat Dispatcher",
                "Dock 4",
                Some("PU-123"),
                "operator@saber.example",
                "2026-06-01T12:00:00Z",
                &[],
            )
            .unwrap_err(),
            "ltl_pickup_date_required"
        );
        assert_eq!(
            ltl_schedule_pickup(
                "ltl-100",
                &carrier,
                "2026-06-02",
                "17:00-13:00",
                "Pat Dispatcher",
                "Dock 4",
                Some("PU-123"),
                "operator@saber.example",
                "2026-06-01T12:00:00Z",
                &[],
            )
            .unwrap_err(),
            "ltl_pickup_window_invalid"
        );
        assert_eq!(
            ltl_schedule_pickup(
                "ltl-100",
                &carrier,
                "2026-06-02",
                "13:00-17:00",
                "",
                "Dock 4",
                Some("PU-123"),
                "operator@saber.example",
                "2026-06-01T12:00:00Z",
                &["contact"],
            )
            .unwrap_err(),
            "ltl_pickup_contact_required"
        );

        let mut schedule = ltl_schedule_pickup(
            "ltl-100",
            &carrier,
            "2026-06-02",
            "13:00-17:00",
            "Pat Dispatcher",
            "Dock 4",
            Some("PU-123"),
            "operator@saber.example",
            "2026-06-01T12:00:00Z",
            &["contact", "confirmation"],
        )
        .expect("valid pickup should schedule");

        assert_eq!(schedule.carrier, "Carrier A");
        assert_eq!(schedule.pickup_window, "13:00-17:00");
        assert_eq!(schedule.contact, "Pat Dispatcher");
        assert_eq!(schedule.instructions, "Dock 4");
        assert_eq!(schedule.confirmation_number.as_deref(), Some("PU-123"));
        assert_eq!(schedule.history.len(), 1);
        assert_eq!(
            ltl_pickup_schedule_audit_event(&schedule),
            "ltl_pickup_scheduled:ltl-100:Carrier A:2026-06-02:13:00-17:00:operator@saber.example"
        );

        ltl_reschedule_pickup(
            &mut schedule,
            "2026-06-03",
            "09:00-12:00",
            "Dock 7",
            "operator2@saber.example",
            "2026-06-02T10:00:00Z",
        )
        .expect("valid reschedule should update history");

        assert_eq!(schedule.pickup_date, "2026-06-03");
        assert_eq!(schedule.pickup_window, "09:00-12:00");
        assert_eq!(schedule.instructions, "Dock 7");
        assert_eq!(schedule.history.len(), 2);
        assert_eq!(schedule.history[1].operation, "rescheduled");
    }

    #[test]
    fn ltl_consolidation_planning_finds_candidates_without_auto_combining_and_audits_decisions() {
        assert_eq!(
            ltl_order_consolidation_candidates_route(":order_id"),
            "/api/ltl/orders/:order_id/consolidation-candidates"
        );
        assert_eq!(
            ltl_order_consolidation_decision_route(":order_id"),
            "/api/ltl/orders/:order_id/consolidation-decisions"
        );

        let target = LtlConsolidationOrderSnapshot {
            order_id: "ltl-100".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Austin, TX".to_string(),
            pickup_date: "2026-06-02".to_string(),
            customer: "Saber Customer".to_string(),
            carrier: "Carrier A".to_string(),
            pool_point: "DFW Pool".to_string(),
        };
        let orders = vec![
            target.clone(),
            LtlConsolidationOrderSnapshot {
                order_id: "ltl-101".to_string(),
                ..target.clone()
            },
            LtlConsolidationOrderSnapshot {
                order_id: "ltl-102".to_string(),
                destination: "Houston, TX".to_string(),
                ..target.clone()
            },
        ];

        let candidates = ltl_consolidation_candidates(&target, &orders);
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].candidate_order_id, "ltl-101");
        assert_eq!(
            candidates[0].matched_on,
            vec![
                "origin",
                "destination",
                "pickup_date",
                "customer",
                "carrier",
                "pool_point"
            ]
        );
        assert_eq!(candidates[0].state, "candidate");
        assert!(!candidates[0].auto_combined);

        let decision = ltl_record_consolidation_decision(
            &target,
            &candidates[0],
            "review",
            "Same pickup lane",
            "operator@saber.example",
            "2026-06-01T13:00:00Z",
        )
        .expect("candidate decision should record");

        assert_eq!(decision.action, "review");
        assert_eq!(decision.reason, "Same pickup lane");
        assert_eq!(
            ltl_consolidation_decision_audit_event(&decision),
            "ltl_consolidation_decision:ltl-100:ltl-101:review:operator@saber.example"
        );
        assert_eq!(
            ltl_record_consolidation_decision(
                &target,
                &candidates[0],
                "",
                "Missing action",
                "operator@saber.example",
                "2026-06-01T13:00:00Z",
            )
            .unwrap_err(),
            "ltl_consolidation_decision_required"
        );
    }

    #[test]
    fn ltl_routing_guide_applies_customer_carrier_rules_explains_result_and_requires_override_reason(
    ) {
        assert_eq!(
            ltl_order_routing_guide_route(":order_id"),
            "/api/ltl/orders/:order_id/routing-guide"
        );

        let rules = vec![
            LtlRoutingGuideRule {
                rule_id: "customer-primary".to_string(),
                customer: "Saber Customer".to_string(),
                origin: "Dallas, TX".to_string(),
                destination: "Austin, TX".to_string(),
                carrier: "Carrier A".to_string(),
                service_level: "Priority".to_string(),
                priority: 1,
                active: true,
            },
            LtlRoutingGuideRule {
                rule_id: "inactive".to_string(),
                customer: "Saber Customer".to_string(),
                origin: "Dallas, TX".to_string(),
                destination: "Austin, TX".to_string(),
                carrier: "Carrier B".to_string(),
                service_level: "Economy".to_string(),
                priority: 0,
                active: false,
            },
        ];
        let shipment = LtlRoutingGuideShipment {
            customer: "Saber Customer".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Austin, TX".to_string(),
        };

        let result =
            ltl_apply_routing_guide(&shipment, &rules).expect("routing guide should match");
        assert_eq!(result.rule_id, "customer-primary");
        assert_eq!(result.carrier, "Carrier A");
        assert_eq!(result.service_level, "Priority");
        assert_eq!(
            result.explanation,
            "Matched customer-primary for Saber Customer Dallas, TX to Austin, TX"
        );

        let selected = LtlCarrierSelectionDraft {
            carrier: "Carrier B".to_string(),
            reason: "lowest_cost".to_string(),
            quote_id: "quote-b".to_string(),
            rate_id: "rate-b".to_string(),
            service_level: "Economy".to_string(),
            expires_at: "2026-06-04T12:00:00Z".to_string(),
            override_required: true,
            override_reason: None,
        };
        assert_eq!(
            ltl_validate_routing_guide_selection(&result, &selected, None).unwrap_err(),
            "ltl_routing_guide_override_reason_required"
        );
        assert_eq!(
            ltl_validate_routing_guide_selection(
                &result,
                &selected,
                Some("Customer requested cost save")
            )
            .expect("override with reason should validate"),
            "override"
        );

        let compliant = LtlCarrierSelectionDraft {
            carrier: "Carrier A".to_string(),
            service_level: "Priority".to_string(),
            override_required: false,
            ..selected
        };
        assert_eq!(
            ltl_validate_routing_guide_selection(&result, &compliant, None)
                .expect("guide carrier should validate"),
            "compliant"
        );
        assert_eq!(
            ltl_routing_guide_audit_event(&result, "operator@saber.example"),
            "ltl_routing_guide_applied:customer-primary:Carrier A:operator@saber.example"
        );
    }

    #[test]
    fn ltl_transit_eta_skips_weekends_holidays_terminal_closures_and_stores_source_confidence() {
        assert_eq!(
            ltl_order_eta_route(":order_id"),
            "/api/ltl/orders/:order_id/eta"
        );

        let input = LtlEtaInput {
            pickup_date: "2026-07-02".to_string(),
            service_days: 2,
            holidays: vec!["2026-07-03".to_string()],
            terminal_closed_weekdays: vec![6, 7],
            carrier: "Carrier A".to_string(),
            carrier_eta_date: Some("2026-07-08".to_string()),
            timezone: "America/Chicago".to_string(),
            source: "carrier_api".to_string(),
        };

        let eta = ltl_calculate_eta(&input).expect("eta should calculate");
        assert_eq!(eta.eta_date, "2026-07-07");
        assert_eq!(eta.source, "carrier_api");
        assert_eq!(eta.confidence, "high");
        assert_eq!(eta.timezone, "America/Chicago");
        assert_eq!(
            eta.skipped_dates,
            vec!["2026-07-03", "2026-07-04", "2026-07-05"]
        );

        let weekend_pickup = LtlEtaInput {
            pickup_date: "2026-07-04".to_string(),
            service_days: 1,
            holidays: vec![],
            terminal_closed_weekdays: vec![6, 7],
            carrier: "Carrier B".to_string(),
            carrier_eta_date: None,
            timezone: "America/New_York".to_string(),
            source: "terminal_schedule".to_string(),
        };
        let weekend_eta = ltl_calculate_eta(&weekend_pickup).expect("weekend pickup adjusts");
        assert_eq!(weekend_eta.eta_date, "2026-07-06");
        assert_eq!(weekend_eta.confidence, "medium");

        let invalid = LtlEtaInput {
            pickup_date: "2026/07/04".to_string(),
            ..weekend_pickup
        };
        assert_eq!(
            ltl_calculate_eta(&invalid).unwrap_err(),
            "ltl_eta_invalid_pickup_date"
        );
        assert_eq!(
            ltl_eta_audit_event(&eta, "operator@saber.example"),
            "ltl_eta_calculated:Carrier A:2026-07-07:carrier_api:high:operator@saber.example"
        );
    }

    #[test]
    fn ltl_tracking_events_preserve_provider_ids_and_render_history_in_order() {
        assert_eq!(
            ltl_order_tracking_events_route(":order_id"),
            "/api/ltl/orders/:order_id/tracking-events"
        );
        assert_eq!(
            ltl_valid_tracking_event_statuses(),
            vec![
                "pickup",
                "in_transit",
                "terminal_arrival",
                "terminal_departure",
                "out_for_delivery",
                "delivered",
                "exception",
                "refused"
            ]
        );

        let events = vec![
            LtlTrackingEventInput {
                status: "delivered".to_string(),
                occurred_at: "2026-07-07T18:20:00Z".to_string(),
                location: "Chicago, IL".to_string(),
                carrier: "Carrier A".to_string(),
                carrier_event_id: Some("carrier-delivered-77".to_string()),
                provider_event_id: Some("provider-delivered-77".to_string()),
                source: "carrier_api".to_string(),
                note: "Signed by dock".to_string(),
            },
            LtlTrackingEventInput {
                status: "pickup".to_string(),
                occurred_at: "2026-07-02T14:00:00Z".to_string(),
                location: "Dallas, TX".to_string(),
                carrier: "Carrier A".to_string(),
                carrier_event_id: Some("carrier-pickup-11".to_string()),
                provider_event_id: Some("provider-pickup-11".to_string()),
                source: "edi_214".to_string(),
                note: "Picked up".to_string(),
            },
            LtlTrackingEventInput {
                status: "terminal_arrival".to_string(),
                occurred_at: "2026-07-03T07:30:00Z".to_string(),
                location: "Memphis, TN".to_string(),
                carrier: "Carrier A".to_string(),
                carrier_event_id: Some("carrier-terminal-22".to_string()),
                provider_event_id: Some("provider-terminal-22".to_string()),
                source: "carrier_api".to_string(),
                note: "Arrived at terminal".to_string(),
            },
        ];

        let history = ltl_tracking_event_history(&events).expect("tracking history should sort");
        assert_eq!(
            history
                .iter()
                .map(|event| event.status.as_str())
                .collect::<Vec<_>>(),
            vec!["pickup", "terminal_arrival", "delivered"]
        );
        assert_eq!(history[0].label, "Picked up");
        assert_eq!(
            history[0].carrier_event_id.as_deref(),
            Some("carrier-pickup-11")
        );
        assert_eq!(
            history[0].provider_event_id.as_deref(),
            Some("provider-pickup-11")
        );

        let invalid = LtlTrackingEventInput {
            status: "arrived".to_string(),
            ..events[0].clone()
        };
        assert_eq!(
            ltl_tracking_event_history(&[invalid]).unwrap_err(),
            "ltl_tracking_event_status_invalid"
        );
        assert_eq!(
            ltl_tracking_event_audit_event(&history[0], "operator@saber.example"),
            "ltl_tracking_event_recorded:pickup:carrier-pickup-11:provider-pickup-11:operator@saber.example"
        );
    }

    #[test]
    fn ltl_exception_management_requires_owner_reason_and_audits_lifecycle() {
        assert_eq!(
            ltl_order_exceptions_route(":order_id"),
            "/api/ltl/orders/:order_id/exceptions"
        );
        assert_eq!(
            ltl_order_exception_escalation_route(":order_id", ":exception_id"),
            "/api/ltl/orders/:order_id/exceptions/:exception_id/escalations"
        );
        assert_eq!(
            ltl_order_exception_resolution_route(":order_id", ":exception_id"),
            "/api/ltl/orders/:order_id/exceptions/:exception_id/resolution"
        );
        assert_eq!(
            ltl_valid_exception_types(),
            vec![
                "missed_pickup",
                "osd",
                "reweigh",
                "reclass",
                "damage",
                "shortage",
                "refusal",
                "appointment_issue",
                "carrier_delay"
            ]
        );

        let draft = LtlExceptionInput {
            exception_type: "damage".to_string(),
            owner: "claims@saber.example".to_string(),
            reason: "Pallet crushed at terminal".to_string(),
            severity: "high".to_string(),
            carrier: "Carrier A".to_string(),
            source_event_id: Some("provider-terminal-22".to_string()),
            created_at: "2026-07-07T18:45:00Z".to_string(),
        };

        let exception = ltl_create_exception("ltl-101", &draft).expect("exception should validate");
        assert_eq!(exception.exception_id, "ltl-101-damage");
        assert_eq!(exception.label, "Damage");
        assert_eq!(exception.state, "open");
        assert_eq!(exception.owner, "claims@saber.example");

        let escalation = ltl_escalate_exception(
            &exception,
            "supervisor@saber.example",
            "Carrier response overdue",
            "2026-07-07T19:10:00Z",
        )
        .expect("escalation should validate");
        assert_eq!(escalation.state, "escalated");
        assert_eq!(
            escalation.escalated_to.as_deref(),
            Some("supervisor@saber.example")
        );

        let resolved = ltl_resolve_exception(
            &escalation,
            "Replacement approved",
            "operator@saber.example",
            "2026-07-07T20:00:00Z",
        )
        .expect("resolution should validate");
        assert_eq!(resolved.state, "resolved");
        assert_eq!(resolved.resolution.as_deref(), Some("Replacement approved"));

        let missing_owner = LtlExceptionInput {
            owner: "".to_string(),
            ..draft.clone()
        };
        assert_eq!(
            ltl_create_exception("ltl-101", &missing_owner).unwrap_err(),
            "ltl_exception_owner_required"
        );

        let missing_reason = LtlExceptionInput {
            reason: " ".to_string(),
            ..draft
        };
        assert_eq!(
            ltl_create_exception("ltl-101", &missing_reason).unwrap_err(),
            "ltl_exception_reason_required"
        );

        assert_eq!(
            ltl_exception_audit_event(&exception, "created", "operator@saber.example"),
            "ltl_exception_created:ltl-101-damage:damage:claims@saber.example:operator@saber.example"
        );
        assert_eq!(
            ltl_exception_audit_event(&escalation, "escalated", "operator@saber.example"),
            "ltl_exception_escalated:ltl-101-damage:damage:claims@saber.example:operator@saber.example"
        );
        assert_eq!(
            ltl_exception_audit_event(&resolved, "resolved", "operator@saber.example"),
            "ltl_exception_resolved:ltl-101-damage:damage:claims@saber.example:operator@saber.example"
        );
    }

    #[test]
    fn ltl_document_management_links_documents_enforces_permissions_scan_and_missing_required() {
        assert_eq!(
            ltl_order_documents_route(":order_id"),
            "/api/ltl/orders/:order_id/documents"
        );
        assert_eq!(
            ltl_order_document_link_route(":order_id", ":document_id"),
            "/api/ltl/orders/:order_id/documents/:document_id/link"
        );
        assert_eq!(
            ltl_order_document_scan_route(":order_id", ":document_id"),
            "/api/ltl/orders/:order_id/documents/:document_id/scan"
        );
        assert_eq!(
            ltl_valid_document_types(),
            vec![
                "bol",
                "pod",
                "delivery_receipt",
                "invoice",
                "claim_document",
                "photo",
                "carrier_document"
            ]
        );

        let documents = vec![
            LtlManagedDocumentInput {
                document_id: "doc-bol-1".to_string(),
                document_type: "bol".to_string(),
                label: "Bill of Lading".to_string(),
                scan_state: "clean".to_string(),
                permission: "ltl.documents.view".to_string(),
                source: "generated".to_string(),
                uploaded_by: "operator@saber.example".to_string(),
                uploaded_at: "2026-07-07T18:00:00Z".to_string(),
            },
            LtlManagedDocumentInput {
                document_id: "doc-pod-1".to_string(),
                document_type: "pod".to_string(),
                label: "Proof of Delivery".to_string(),
                scan_state: "pending".to_string(),
                permission: "ltl.documents.view".to_string(),
                source: "carrier_portal".to_string(),
                uploaded_by: "carrier@saber.example".to_string(),
                uploaded_at: "2026-07-07T19:00:00Z".to_string(),
            },
            LtlManagedDocumentInput {
                document_id: "doc-invoice-1".to_string(),
                document_type: "invoice".to_string(),
                label: "Carrier Invoice".to_string(),
                scan_state: "clean".to_string(),
                permission: "ltl.documents.financial".to_string(),
                source: "email".to_string(),
                uploaded_by: "billing@saber.example".to_string(),
                uploaded_at: "2026-07-07T20:00:00Z".to_string(),
            },
        ];

        let management = ltl_manage_documents(
            "ltl-101",
            &documents,
            &["ltl.documents.view"],
            &["bol", "pod", "delivery_receipt"],
        )
        .expect("document management should validate");
        assert_eq!(management.order_id, "ltl-101");
        assert_eq!(management.documents.len(), 3);
        assert_eq!(management.documents[0].release_state, "available");
        assert_eq!(
            management.documents[1].release_state,
            "blocked_scan_pending"
        );
        assert_eq!(management.documents[2].release_state, "restricted");
        assert_eq!(
            management.missing_required_documents,
            vec!["delivery_receipt"]
        );

        let invalid_type = LtlManagedDocumentInput {
            document_type: "packing_slip".to_string(),
            ..documents[0].clone()
        };
        assert_eq!(
            ltl_manage_documents(
                "ltl-101",
                &[invalid_type],
                &["ltl.documents.view"],
                &["bol"]
            )
            .unwrap_err(),
            "ltl_document_type_invalid"
        );
        assert_eq!(
            ltl_document_management_audit_event(&management, "operator@saber.example"),
            "ltl_documents_managed:ltl-101:3:1:operator@saber.example"
        );
    }

    #[test]
    fn ltl_customer_notifications_use_templates_or_controlled_text_and_audit_every_send() {
        assert_eq!(
            ltl_order_customer_notifications_route(":order_id"),
            "/api/ltl/orders/:order_id/customer-notifications"
        );
        assert_eq!(
            ltl_order_customer_notification_preview_route(":order_id"),
            "/api/ltl/orders/:order_id/customer-notifications/preview"
        );
        assert_eq!(
            ltl_valid_customer_notification_events(),
            vec![
                "tendered",
                "picked_up",
                "delayed",
                "out_for_delivery",
                "delivered",
                "exception"
            ]
        );

        let template = LtlCustomerNotificationTemplate {
            template_id: "tmpl-delivered".to_string(),
            event: "delivered".to_string(),
            channel: "email".to_string(),
            approved: true,
            subject: "Delivered".to_string(),
            body: "Order {{order_id}} delivered to {{customer}}".to_string(),
        };
        let request = LtlCustomerNotificationRequest {
            order_id: "ltl-101".to_string(),
            event: "delivered".to_string(),
            customer: "Saber Customer".to_string(),
            recipient: "customer@saber.example".to_string(),
            channel: "email".to_string(),
            template_id: Some("tmpl-delivered".to_string()),
            controlled_text: None,
            actor: "operator@saber.example".to_string(),
            sent_at: "2026-07-07T21:00:00Z".to_string(),
        };

        let notification =
            ltl_send_customer_notification(&request, &[template]).expect("template sends");
        assert_eq!(notification.notification_id, "ltl-101-delivered-email");
        assert_eq!(notification.template_id.as_deref(), Some("tmpl-delivered"));
        assert_eq!(
            notification.message,
            "Order ltl-101 delivered to Saber Customer"
        );
        assert_eq!(notification.audit_state, "audited");

        let controlled = LtlCustomerNotificationRequest {
            event: "delayed".to_string(),
            template_id: None,
            controlled_text: Some("Delivery delayed by terminal hold".to_string()),
            ..request.clone()
        };
        let controlled_notification =
            ltl_send_customer_notification(&controlled, &[]).expect("controlled text sends");
        assert_eq!(
            controlled_notification.message,
            "Delivery delayed by terminal hold"
        );
        assert_eq!(controlled_notification.source, "controlled_text");

        let unapproved = LtlCustomerNotificationTemplate {
            approved: false,
            ..LtlCustomerNotificationTemplate {
                template_id: "tmpl-exception".to_string(),
                event: "exception".to_string(),
                channel: "email".to_string(),
                approved: true,
                subject: "Exception".to_string(),
                body: "Exception".to_string(),
            }
        };
        let blocked = LtlCustomerNotificationRequest {
            event: "exception".to_string(),
            template_id: Some("tmpl-exception".to_string()),
            controlled_text: None,
            ..request.clone()
        };
        assert_eq!(
            ltl_send_customer_notification(&blocked, &[unapproved]).unwrap_err(),
            "ltl_customer_notification_template_not_approved"
        );

        let free_text = LtlCustomerNotificationRequest {
            event: "picked_up".to_string(),
            template_id: None,
            controlled_text: Some("Call me maybe".to_string()),
            ..request
        };
        assert_eq!(
            ltl_send_customer_notification(&free_text, &[]).unwrap_err(),
            "ltl_customer_notification_controlled_text_required"
        );

        assert_eq!(
            ltl_customer_notification_audit_event(
                &notification,
                "operator@saber.example"
            ),
            "ltl_customer_notification_sent:ltl-101-delivered-email:delivered:email:operator@saber.example"
        );
    }

    #[test]
    fn ltl_carrier_communication_tracks_requests_responses_and_rate_limits_repeats() {
        assert_eq!(
            ltl_order_carrier_communications_route(":order_id"),
            "/api/ltl/orders/:order_id/carrier-communications"
        );
        assert_eq!(
            ltl_order_carrier_communication_response_route(":order_id", ":communication_id"),
            "/api/ltl/orders/:order_id/carrier-communications/:communication_id/response"
        );
        assert_eq!(
            ltl_valid_carrier_communication_request_types(),
            vec![
                "pickup_update",
                "tracking_update",
                "document_update",
                "exception_clarification"
            ]
        );

        let request = LtlCarrierCommunicationRequest {
            order_id: "ltl-101".to_string(),
            request_type: "tracking_update".to_string(),
            channel: "email".to_string(),
            recipient: "carrier@saber.example".to_string(),
            requested_at: "2026-07-07T22:00:00Z".to_string(),
            actor: "operator@saber.example".to_string(),
            message: "Please provide current terminal status".to_string(),
        };
        let prior = vec![LtlCarrierCommunication {
            communication_id: "ltl-101-tracking_update-email-20260707T190000Z".to_string(),
            order_id: "ltl-101".to_string(),
            request_type: "tracking_update".to_string(),
            channel: "email".to_string(),
            recipient: "carrier@saber.example".to_string(),
            requested_at: "2026-07-07T19:00:00Z".to_string(),
            actor: "operator@saber.example".to_string(),
            message: "Earlier request".to_string(),
            response_state: "pending".to_string(),
            response: None,
            responded_at: None,
        }];

        let communication =
            ltl_create_carrier_communication(&request, &prior, 120).expect("outside rate limit");
        assert_eq!(
            communication.communication_id,
            "ltl-101-tracking_update-email-20260707T220000Z"
        );
        assert_eq!(communication.response_state, "pending");
        assert_eq!(communication.recipient, "carrier@saber.example");

        let responded = ltl_record_carrier_communication_response(
            &communication,
            "received",
            "Arrived terminal 22",
            "2026-07-07T22:15:00Z",
        )
        .expect("response should record");
        assert_eq!(responded.response_state, "received");
        assert_eq!(responded.response.as_deref(), Some("Arrived terminal 22"));

        let repeated = LtlCarrierCommunicationRequest {
            requested_at: "2026-07-07T21:30:00Z".to_string(),
            ..request.clone()
        };
        let recent = vec![LtlCarrierCommunication {
            requested_at: "2026-07-07T21:00:00Z".to_string(),
            ..prior[0].clone()
        }];
        assert_eq!(
            ltl_create_carrier_communication(&repeated, &recent, 120).unwrap_err(),
            "ltl_carrier_communication_rate_limited"
        );

        let invalid = LtlCarrierCommunicationRequest {
            request_type: "weather_update".to_string(),
            ..request
        };
        assert_eq!(
            ltl_create_carrier_communication(&invalid, &[], 120).unwrap_err(),
            "ltl_carrier_communication_type_invalid"
        );

        assert_eq!(
            ltl_carrier_communication_audit_event(&responded, "operator@saber.example"),
            "ltl_carrier_communication:ltl-101-tracking_update-email-20260707T220000Z:tracking_update:received:operator@saber.example"
        );
    }
}
