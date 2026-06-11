use leptos::*;
use leptos_router::use_query_map;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[cfg(target_arch = "wasm32")]
use gloo_net::http::Request;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen_futures::spawn_local;

const LTL_ORDER_INTAKE_BROWSER_ROUTE: &str = "/ltl-orders/new";
const LTL_ORDER_INTAKE_CREATE_ROUTE: &str = "/api/ltl/orders";
const LTL_ORDER_RATING_ROUTE: &str = "/api/ltl/orders/rates";
const LTL_ORDER_RATE_EXPIRATION_ROUTE_SUFFIX: &str = "rate-expiration";
const LTL_ORDER_CARRIER_SELECTION_ROUTE_SUFFIX: &str = "carrier-selection";
const LTL_ORDER_TENDER_ROUTE_SUFFIX: &str = "tenders";
const LTL_ORDER_ACCESSORIAL_EVIDENCE_ROUTE_SUFFIX: &str = "accessorial-evidence";
const LTL_ORDER_DOCUMENT_GENERATE_ROUTE_SUFFIX: &str = "documents/generate";
const LTL_ORDER_PICKUP_SCHEDULE_ROUTE_SUFFIX: &str = "pickup-schedule";
const LTL_ORDER_PICKUP_MANIFESTS_ROUTE_SUFFIX: &str = "pickup-manifests";
const LTL_ORDER_PICKUP_SIGNOFFS_ROUTE_SUFFIX: &str = "pickup-signoffs";
const LTL_ORDER_DOCK_EVENTS_ROUTE_SUFFIX: &str = "dock-events";
const LTL_ORDER_CROSSDOCK_POOL_ROUTE_SUFFIX: &str = "crossdock-pool";
const LTL_ORDER_FINAL_MILE_HANDOFFS_ROUTE_SUFFIX: &str = "final-mile-handoffs";
const LTL_ORDER_PARTIAL_DELIVERIES_ROUTE_SUFFIX: &str = "partial-deliveries";
const LTL_ORDER_REFUSED_DELIVERIES_ROUTE_SUFFIX: &str = "refused-deliveries";
const LTL_ORDER_REDELIVERIES_ROUTE_SUFFIX: &str = "redeliveries";
const LTL_ORDER_STORAGE_CHARGES_ROUTE_SUFFIX: &str = "storage-charges";
const LTL_ORDER_CONSOLIDATION_CANDIDATES_ROUTE_SUFFIX: &str = "consolidation-candidates";
const LTL_ORDER_CONSOLIDATION_DECISIONS_ROUTE_SUFFIX: &str = "consolidation-decisions";
const LTL_ORDER_ROUTING_GUIDE_ROUTE_SUFFIX: &str = "routing-guide";
const LTL_ORDER_ETA_ROUTE_SUFFIX: &str = "eta";
const LTL_ORDER_TRACKING_EVENTS_ROUTE_SUFFIX: &str = "tracking-events";
const LTL_ORDER_EXCEPTIONS_ROUTE_SUFFIX: &str = "exceptions";
const LTL_ORDER_SERVICE_CALENDAR_ROUTE_SUFFIX: &str = "service-calendar";
const LTL_ORDER_DOCUMENTS_ROUTE_SUFFIX: &str = "documents";
const LTL_ORDER_LABELS_ROUTE_SUFFIX: &str = "labels";
const LTL_ORDER_FREIGHT_HIERARCHY_ROUTE_SUFFIX: &str = "freight-hierarchy";
const LTL_ORDER_HAZMAT_DOCUMENTS_ROUTE_SUFFIX: &str = "hazmat-documents";
const LTL_ORDER_TEMPERATURE_PROTECTION_ROUTE_SUFFIX: &str = "temperature-protection";
const LTL_ORDER_TEMPERATURE_EMBARGOES_ROUTE_SUFFIX: &str = "temperature-embargoes";
const LTL_ORDER_PROVIDER_EDI_ROUTE_SUFFIX: &str = "providers/edi";
const LTL_ORDER_PROVIDER_API_ROUTE_SUFFIX: &str = "providers/api";
const LTL_ORDER_PROVIDER_HEALTH_ROUTE_SUFFIX: &str = "providers/health";
const LTL_ORDER_PROVIDER_RETRY_QUEUE_ROUTE_SUFFIX: &str = "providers/retry-queue";
const LTL_ORDER_CUSTOMER_VISIBILITY_ROUTE_SUFFIX: &str = "customer-visibility";
const LTL_ORDER_CUSTOMER_QUOTE_EXPIRATION_ROUTE_SUFFIX: &str = "customer-quote-expiration";
const LTL_ORDER_QUOTE_CONVERSION_ROUTE_SUFFIX: &str = "quotes";
const LTL_ORDER_CUSTOMER_APPROVALS_ROUTE_SUFFIX: &str = "customer-approvals";
const LTL_ORDER_MANUAL_QUOTES_ROUTE_SUFFIX: &str = "manual-quotes";
const LTL_ORDER_CUSTOMER_NOTIFICATIONS_ROUTE_SUFFIX: &str = "customer-notifications";
const LTL_ORDER_CARRIER_COMMUNICATIONS_ROUTE_SUFFIX: &str = "carrier-communications";
const LTL_ORDER_BILLING_READINESS_ROUTE_SUFFIX: &str = "billing-readiness";
const LTL_ORDER_BILLING_HANDOFF_ROUTE_SUFFIX: &str = "billing-handoff";
const LTL_ORDER_REWEIGH_RECLASS_ROUTE_SUFFIX: &str = "reweigh-reclass";
const LTL_ORDER_CLAIMS_ROUTE_SUFFIX: &str = "claims";
const LTL_ORDER_MARGIN_CONTROLS_ROUTE_SUFFIX: &str = "margin-controls";
const LTL_ORDER_EXPORT_ROUTE_SUFFIX: &str = "export";
const LTL_ORDER_CANCEL_ROUTE_SUFFIX: &str = "cancel";
const LTL_ORDER_DELETE_ROUTE_SUFFIX: &str = "delete";
const LTL_ORDER_REPORTS_ROUTE_SUFFIX: &str = "reports";
const LTL_ORDER_LIFECYCLE_TRANSITIONS_ROUTE_SUFFIX: &str = "lifecycle-transitions";
const LTL_ORDER_AUDIT_ROUTE_SUFFIX: &str = "audit";
const LTL_ORDER_SAVED_VIEWS_ROUTE_SUFFIX: &str = "saved-views";
const LTL_ORDER_BULK_ROUTE_SUFFIX: &str = "bulk";
const LTL_ORDER_BULK_EXPORT_ROUTE_SUFFIX: &str = "bulk/export";
const LTL_ORDER_BULK_PRINT_ROUTE_SUFFIX: &str = "bulk/print";
const LTL_ORDER_TERMINAL_HISTORY_ROUTE_SUFFIX: &str = "terminal-history";
const LTL_ORDER_INTERLINE_ROUTE_SUFFIX: &str = "interline-carriers";
const LTL_ORDER_TARIFF_RULES_ROUTE_SUFFIX: &str = "tariff-rules";
const LTL_ORDER_DIMENSIONAL_RATING_ROUTE_SUFFIX: &str = "dimensional-rating";
const LTL_ORDER_LINEAR_FEET_ROUTE_SUFFIX: &str = "linear-feet";
const LTL_ORDER_VOLUME_QUOTES_ROUTE_SUFFIX: &str = "volume-quotes";
const LTL_ORDER_GUARANTEED_SERVICE_ROUTE_SUFFIX: &str = "guaranteed-service";
const LTL_ORDER_LANE_RELIABILITY_ROUTE_SUFFIX: &str = "lane-reliability";
const LTL_ORDER_KPIS_ROUTE_SUFFIX: &str = "kpis";
const LTL_ORDER_CUSTOMER_SLA_RULES_ROUTE_SUFFIX: &str = "sla-rules";
const LTL_ORDER_CARRIER_SCORECARDS_ROUTE_SUFFIX: &str = "carrier-scorecards";
const LTL_ORDER_IMPORTS_ROUTE_SUFFIX: &str = "imports";
const LTL_ORDER_ROUTING_CONSTRAINTS_ROUTE_SUFFIX: &str = "routing-constraints";
const LTL_ORDER_CARRIER_CREDENTIALS_ROUTE_SUFFIX: &str = "carrier-credentials";
const LTL_ORDER_APPOINTMENTS_ROUTE_SUFFIX: &str = "appointments";
const LTL_ORDER_TERMINAL_HOLDS_ROUTE_SUFFIX: &str = "terminal-holds";
const LTL_ORDER_BLIND_SHIPMENT_ROUTE_SUFFIX: &str = "blind-shipment";
const LTL_ORDER_THIRD_PARTY_BILLING_ROUTE_SUFFIX: &str = "third-party-billing";
const LTL_ORDER_CARRIER_INVOICE_AUDIT_ROUTE_SUFFIX: &str = "carrier-invoice-audit";
const LTL_ORDER_OVERCHARGE_DISPUTES_ROUTE_SUFFIX: &str = "overcharge-disputes";
const LTL_ORDER_CUSTOMER_REBILLS_ROUTE_SUFFIX: &str = "customer-rebills";
const LTL_ORDER_INSURANCE_LIABILITY_ROUTE_SUFFIX: &str = "insurance-liability";
const LTL_ORDER_HIGH_VALUE_CONTROLS_ROUTE_SUFFIX: &str = "high-value-controls";
const LTL_ORDER_DELIVERY_RECEIPTS_ROUTE_SUFFIX: &str = "delivery-receipts";
const LTL_ORDER_OSD_DETAILS_ROUTE_SUFFIX: &str = "osd-details";
const LTL_BILLING_TERMS: &[&str] = &["prepaid", "collect", "third_party"];
const LTL_DELIVERY_RECEIPT_STATES: &[&str] = &[
    "signed",
    "short",
    "damaged",
    "clear",
    "refused",
    "exception",
];
const LTL_OSD_TYPES: &[&str] = &[
    "overage",
    "shortage",
    "damage",
    "concealed_damage",
    "refused",
    "lost",
];
const LTL_CUSTOMER_REBILL_SOURCES: &[&str] = &["reweigh", "reclass", "accessorial"];
const LTL_CUSTOMER_REBILL_APPROVAL_STATES: &[&str] = &["pending", "approved", "rejected"];
const LTL_OVERCHARGE_DISPUTE_STATUSES: &[&str] = &[
    "draft",
    "submitted",
    "carrier_review",
    "accepted",
    "denied",
    "closed",
];
const LTL_REWEIGH_RECLASS_TYPES: &[&str] = &["reweigh", "reclass"];
const LTL_REWEIGH_RECLASS_APPROVAL_STATES: &[&str] = &["pending", "approved", "rejected"];
const LTL_REWEIGH_RECLASS_DISPUTE_STATES: &[&str] = &[
    "not_disputed",
    "customer_disputed",
    "carrier_disputed",
    "resolved",
];
const LTL_CLAIM_SOURCES: &[&str] = &["damage", "shortage", "loss", "refusal"];
const LTL_CLAIM_STATUSES: &[&str] = &[
    "open",
    "carrier_review",
    "customer_review",
    "submitted",
    "approved",
    "denied",
    "closed",
];
const LTL_MARGIN_APPROVAL_STATES: &[&str] = &["not_required", "pending", "approved", "rejected"];
const LTL_AUDIT_OPERATIONS: &[&str] = &[
    "create",
    "edit",
    "rate",
    "carrier_selection",
    "tender",
    "schedule_pickup",
    "tracking_update",
    "exception",
    "document",
    "billing",
    "claim",
    "cancel",
    "delete",
];
const LTL_PERMISSION_GATES: &[LtlPermissionGate] = &[
    LtlPermissionGate {
        action: "view",
        primary: "ltl.orders.view",
        legacy: Some("search.loads"),
        route: "GET /api/ltl/orders",
        error: "ltl_permission_view_required",
    },
    LtlPermissionGate {
        action: "create",
        primary: "ltl.orders.create",
        legacy: None,
        route: "POST /api/ltl/orders",
        error: "ltl_permission_create_required",
    },
    LtlPermissionGate {
        action: "edit",
        primary: "ltl.orders.edit",
        legacy: None,
        route: "PATCH /api/ltl/orders/:order_id",
        error: "ltl_permission_edit_required",
    },
    LtlPermissionGate {
        action: "rate",
        primary: "ltl.orders.rate",
        legacy: None,
        route: "POST /api/ltl/orders/rates",
        error: "ltl_permission_rate_required",
    },
    LtlPermissionGate {
        action: "tender",
        primary: "ltl.orders.tender",
        legacy: None,
        route: "POST /api/ltl/orders/:order_id/tenders",
        error: "ltl_permission_tender_required",
    },
    LtlPermissionGate {
        action: "cancel",
        primary: "ltl.orders.cancel",
        legacy: None,
        route: "POST /api/ltl/orders/:order_id/cancel",
        error: "ltl_permission_cancel_required",
    },
    LtlPermissionGate {
        action: "generate_documents",
        primary: "ltl.orders.documents",
        legacy: Some("search.documents"),
        route: "POST /api/ltl/orders/:order_id/documents/generate",
        error: "ltl_permission_documents_required",
    },
    LtlPermissionGate {
        action: "approve_billing",
        primary: "ltl.orders.billing",
        legacy: Some("search.accounting"),
        route: "POST /api/ltl/orders/:order_id/billing-handoff",
        error: "ltl_permission_billing_required",
    },
    LtlPermissionGate {
        action: "manage_claims",
        primary: "ltl.orders.claims",
        legacy: Some("search.accounting"),
        route: "POST /api/ltl/orders/:order_id/claims",
        error: "ltl_permission_claims_required",
    },
    LtlPermissionGate {
        action: "export",
        primary: "ltl.orders.export",
        legacy: Some("search.export"),
        route: "GET /api/ltl/orders/export",
        error: "ltl_permission_export_required",
    },
    LtlPermissionGate {
        action: "admin",
        primary: "ltl.orders.admin",
        legacy: Some("search.admin"),
        route: "ALL /api/ltl/orders/*",
        error: "ltl_permission_admin_required",
    },
];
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
const LTL_TERMINAL_ROLES: &[&str] = &["origin", "destination", "intermediate"];
const LTL_TERMINAL_EVENT_TYPES: &[&str] = &[
    "terminal_arrival",
    "terminal_departure",
    "terminal_hold",
    "terminal_transfer",
    "terminal_exception",
];
const LTL_INTERLINE_HANDOFF_STATES: &[&str] =
    &["planned", "tendered", "handed_off", "accepted", "exception"];
const LTL_TARIFF_RULE_TYPES: &[&str] = &[
    "tariff",
    "deficit",
    "minimum_charge",
    "fak",
    "class_exception",
    "customer_pricing",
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
    "terminal_hold",
    "will_call",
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
const LTL_SEARCH_FILTER_KEYS: &[&str] = &[
    "q",
    "order",
    "load",
    "customer",
    "shipper",
    "consignee",
    "carrier",
    "pro",
    "bol",
    "po",
    "date",
    "status",
    "exception",
    "billing_state",
    "sort",
];
const LTL_ORDER_STATUSES: &[&str] = &[
    "draft",
    "rated",
    "tendered",
    "pickup_scheduled",
    "picked_up",
    "in_transit",
    "delivered",
    "billed",
    "billing_hold",
    "closed",
    "canceled",
];
const LTL_BILLING_STATES: &[&str] = &[
    "billing_ready",
    "billing_hold",
    "missing_document",
    "invoice_sent",
    "paid",
];
const LTL_BULK_ACTIONS: &[&str] = &[
    "assign_owner",
    "request_tracking",
    "export",
    "print_labels_bol",
    "update_status",
    "archive",
];

const TABS: &[&str] = &["Orders", "Quotes", "Pickup", "In Transit", "Exceptions"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LtlOrderColumn {
    label: &'static str,
    sort_key: Option<&'static str>,
    numeric: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LtlPermissionGate {
    action: &'static str,
    primary: &'static str,
    legacy: Option<&'static str>,
    route: &'static str,
    error: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LtlRouteContract {
    domain: &'static str,
    route: &'static str,
    methods: &'static [&'static str],
    permission: &'static str,
    request_fields: &'static str,
    response_fields: &'static str,
    stable_errors: &'static str,
    audit_required: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LtlReleaseAcceptanceChecklistItem {
    key: &'static str,
    route_scope: &'static str,
    required_evidence: &'static str,
    release_blocker: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlOrderSearchFilters {
    q: Option<String>,
    order: Option<String>,
    load: Option<String>,
    customer: Option<String>,
    shipper: Option<String>,
    consignee: Option<String>,
    carrier: Option<String>,
    pro: Option<String>,
    bol: Option<String>,
    po: Option<String>,
    date: Option<String>,
    status: Option<String>,
    exception: Option<String>,
    billing_state: Option<String>,
    sort: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlOrderApiListResponse {
    rows: Vec<LtlOrderApiRow>,
    limit: i64,
    next_cursor: Option<String>,
    sort: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlOrderApiRow {
    id: String,
    order_number: String,
    load_number: Option<String>,
    customer_name: String,
    shipper_name: String,
    consignee_name: String,
    carrier_name: Option<String>,
    pro_number: Option<String>,
    bol_number: Option<String>,
    po_number: Option<String>,
    origin_name: String,
    origin_city: Option<String>,
    origin_state: Option<String>,
    destination_name: String,
    destination_city: Option<String>,
    destination_state: Option<String>,
    pickup_at: Option<String>,
    delivery_eta_at: Option<String>,
    status: String,
    exception_state: String,
    billing_state: String,
    total_pieces: i32,
    total_weight_lbs: String,
    total_pallets: i32,
    freight_summary: Option<String>,
    updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlOrderCreateApiResponse {
    id: String,
    order_number: String,
    status: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlOperatorActionRequest {
    action: String,
    label: String,
    method: String,
    route: String,
    payload: serde_json::Value,
    csrf_header: Option<String>,
    csrf_token: Option<String>,
    idempotency_key: Option<String>,
    success_message: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
struct LtlSavedView {
    view_id: String,
    label: &'static str,
    filters: LtlOrderSearchFilters,
    user_scoped: bool,
    system: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlBulkActionRequest {
    action: String,
    order_ids: Vec<String>,
    owner: Option<String>,
    status: Option<String>,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlBulkActionFailure {
    order_id: String,
    error: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlBulkActionResult {
    action: String,
    total: usize,
    succeeded: Vec<String>,
    failed: Vec<LtlBulkActionFailure>,
    state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlLifecycleTransitionRequest {
    order_id: String,
    current_status: String,
    next_status: String,
    actor: String,
    reason: Option<String>,
    occurred_at: String,
    correlation_id: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlLifecycleTransition {
    order_id: String,
    previous_status: String,
    status: String,
    actor: String,
    reason: Option<String>,
    occurred_at: String,
    correlation_id: String,
    route: String,
    audit_state: String,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
enum LtlCancellationStage {
    BeforeTender,
    AfterTender,
    AfterPickupRequest,
    AfterPickup,
}

impl LtlCancellationStage {
    fn as_str(self) -> &'static str {
        match self {
            LtlCancellationStage::BeforeTender => "before_tender",
            LtlCancellationStage::AfterTender => "after_tender",
            LtlCancellationStage::AfterPickupRequest => "after_pickup_request",
            LtlCancellationStage::AfterPickup => "after_pickup",
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCancellationRequest {
    order_id: String,
    current_status: String,
    reason_code: String,
    reason_note: String,
    actor: String,
    occurred_at: String,
    correlation_id: String,
    carrier: Option<String>,
    tender_id: Option<String>,
    pickup_confirmation: Option<String>,
    return_required: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCancellationResult {
    order_id: String,
    previous_status: String,
    status: String,
    stage: LtlCancellationStage,
    reason_code: String,
    reason_note: String,
    actor: String,
    occurred_at: String,
    correlation_id: String,
    carrier: Option<String>,
    tender_id: Option<String>,
    pickup_confirmation: Option<String>,
    carrier_notification_state: String,
    return_required: bool,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlAccessorialEvidenceRequest {
    order_id: String,
    accessorial_code: String,
    document_ids: Vec<String>,
    photo_ids: Vec<String>,
    actor: String,
    occurred_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlAccessorialEvidence {
    order_id: String,
    accessorial_code: String,
    document_ids: Vec<String>,
    photo_ids: Vec<String>,
    document_count: usize,
    photo_count: usize,
    review_state: String,
    actor: String,
    occurred_at: String,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlAccessorialEvidenceGate {
    order_id: String,
    required_codes: Vec<String>,
    missing_evidence_codes: Vec<String>,
    blockers: Vec<String>,
    can_approve_billing: bool,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCustomerQuoteExpirationInput {
    order_id: String,
    quote_id: String,
    quote_valid_until: String,
    current_time: String,
    freight_changed: bool,
    pickup_date_changed: bool,
    accessorials_changed: bool,
    carrier_changed: bool,
    customer_approval_required: bool,
    customer_approved: bool,
    override_expired_quote: bool,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCustomerQuoteExpirationState {
    order_id: String,
    quote_id: String,
    quote_valid_until: String,
    expiration_state: String,
    rerate_required: bool,
    customer_approval_state: String,
    can_tender: bool,
    can_approve_billing: bool,
    blockers: Vec<String>,
    approved_by: Option<String>,
    approval_method: Option<String>,
    approval_note: Option<String>,
    actor: String,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlQuoteToOrderConversionInput {
    quote_id: String,
    quote_version: String,
    customer: String,
    shipper: String,
    consignee: String,
    pickup_date: String,
    freight_summary: String,
    selected_carrier: String,
    selected_service: String,
    rate_id: String,
    customer_approval_state: String,
    approved_by: Option<String>,
    approved_at: Option<String>,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlQuoteToOrderConversionResult {
    order_id: String,
    quote_id: String,
    quote_version: String,
    customer: String,
    shipper: String,
    consignee: String,
    pickup_date: String,
    freight_summary: String,
    selected_carrier: String,
    selected_service: String,
    rate_id: String,
    customer_approval_state: String,
    approved_by: Option<String>,
    approved_at: Option<String>,
    status: String,
    actor: String,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCustomerApprovalRequest {
    order_id: String,
    approval_id: String,
    approval_type: String,
    subject: String,
    required: bool,
    approval_state: String,
    approver: Option<String>,
    approved_at: Option<String>,
    approval_method: Option<String>,
    approval_note: Option<String>,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCustomerApproval {
    order_id: String,
    approval_id: String,
    approval_type: String,
    subject: String,
    required: bool,
    approval_state: String,
    approver: Option<String>,
    approved_at: Option<String>,
    approval_method: Option<String>,
    approval_note: Option<String>,
    release_state: String,
    can_tender: bool,
    can_approve_billing: bool,
    blockers: Vec<String>,
    actor: String,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCustomerApprovalReleaseGate {
    can_tender: bool,
    can_approve_billing: bool,
    blockers: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlManualQuoteRequest {
    order_id: String,
    manual_quote_id: String,
    quote_source: String,
    carrier: String,
    carrier_contact: String,
    quoted_amount_cents: i64,
    service_level: String,
    expires_at: String,
    evidence_document_ids: Vec<String>,
    evidence_note: String,
    permission_granted: bool,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlManualQuote {
    order_id: String,
    manual_quote_id: String,
    quote_source: String,
    carrier: String,
    carrier_contact: String,
    quoted_amount_cents: i64,
    service_level: String,
    expires_at: String,
    evidence_document_ids: Vec<String>,
    evidence_note: String,
    evidence_count: usize,
    quote_state: String,
    selection_state: String,
    actor: String,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlRateExpirationInput {
    order_id: String,
    quote_id: String,
    rate_id: String,
    rate_expires_at: String,
    current_time: String,
    freight_changed: bool,
    pickup_date_changed: bool,
    accessorials_changed: bool,
    carrier_changed: bool,
    quote_expiration_changed: bool,
    override_stale_or_expired_rate: bool,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlRateExpirationState {
    order_id: String,
    quote_id: String,
    rate_id: String,
    rate_expires_at: String,
    rate_state: String,
    rerate_state: String,
    change_reasons: Vec<String>,
    blockers: Vec<String>,
    can_tender: bool,
    actor: String,
    route: String,
    audit_state: String,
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
    #[serde(default)]
    billing_readiness: Option<LtlBillingReadinessState>,
    #[serde(default)]
    reweigh_reclass_changes: Vec<LtlReweighReclassChange>,
    #[serde(default)]
    claims: Vec<LtlClaim>,
    #[serde(default)]
    margin_controls: Option<LtlMarginControlState>,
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

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlDimensionalRatingInput {
    order_id: String,
    pieces: i64,
    weight_lbs: i64,
    length_in: i64,
    width_in: i64,
    height_in: i64,
    entered_class: String,
    dimensional_factor: i64,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
struct LtlDimensionalRating {
    order_id: String,
    cube_cubic_feet: f64,
    density_pcf: f64,
    dimensional_factor: i64,
    dimensional_weight_lbs: i64,
    billable_weight_lbs: i64,
    suggested_class: String,
    entered_class: String,
    class_mismatch: bool,
    review_code: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlLinearFeetInput {
    order_id: String,
    pieces: i64,
    length_in: i64,
    width_in: i64,
    height_in: i64,
    stackable: bool,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
struct LtlLinearFeetResult {
    order_id: String,
    linear_feet: f64,
    trailer_width_in: i64,
    lanes_across: i64,
    effective_handling_units: i64,
    stackable: bool,
    volume_quote_required: bool,
    partial_truckload_required: bool,
    review_code: Option<String>,
    rating_label: String,
    inspector_row: String,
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
struct LtlLaneReliabilityMetricInput {
    carrier: String,
    origin: String,
    destination: String,
    customer: String,
    terminal: String,
    exception_type: String,
    total_shipments: i32,
    on_time_shipments: i32,
    exception_shipments: i32,
    damage_shipments: i32,
    shortage_shipments: i32,
    calculation_date: String,
    source: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlLaneReliabilityMetric {
    metric_id: String,
    carrier: String,
    lane: String,
    customer: String,
    terminal: String,
    exception_type: String,
    on_time_percent: i32,
    exception_percent: i32,
    service_score: i32,
    calculation_date: String,
    source_metrics: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlKpiFilters {
    customer: String,
    carrier: String,
    lane: String,
    terminal: String,
    date_from: String,
    date_to: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlKpiReportInput {
    customer: String,
    carrier: String,
    lane: String,
    terminal: String,
    date_from: String,
    date_to: String,
    total_shipments: i32,
    on_time_pickups: i32,
    on_time_deliveries: i32,
    claims: i32,
    reweighs: i32,
    reclasses: i32,
    invoice_variances: i32,
    damaged_shipments: i32,
    carrier_scorecard: i32,
    calculation_date: String,
    source: String,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlKpiReport {
    filters: LtlKpiFilters,
    total_shipments: i32,
    on_time_pickup_rate: i32,
    on_time_delivery_rate: i32,
    claims_ratio: i32,
    reweigh_rate: i32,
    reclass_rate: i32,
    invoice_variance_rate: i32,
    damage_rate: i32,
    carrier_scorecard: i32,
    calculation_date: String,
    source: String,
    source_metrics: Vec<String>,
    actor: String,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCustomerSlaRuleInput {
    order_id: String,
    rule_id: String,
    customer: String,
    lane: String,
    service_level: String,
    accessorials: Vec<String>,
    delivery_requirement: String,
    pickup_due_at: String,
    delivery_due_at: String,
    actual_pickup_at: Option<String>,
    actual_delivery_at: Option<String>,
    calculation_date: String,
    source: String,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCustomerSlaClassification {
    order_id: String,
    rule_id: String,
    customer: String,
    lane: String,
    service_level: String,
    matched_accessorials: Vec<String>,
    delivery_requirement: String,
    pickup_sla_state: String,
    delivery_sla_state: String,
    saved_view: String,
    alert_state: String,
    billing_readiness_state: String,
    blockers: Vec<String>,
    calculation_date: String,
    source: String,
    actor: String,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCarrierScorecardInput {
    order_id: String,
    carrier_id: String,
    carrier: String,
    price_score: i32,
    service_score: i32,
    claims_score: i32,
    invoice_accuracy_score: i32,
    exception_score: i32,
    tracking_quality_score: i32,
    responsiveness_score: i32,
    calculation_date: String,
    source: String,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCarrierScorecard {
    order_id: String,
    carrier_id: String,
    carrier: String,
    overall_score: i32,
    price_score: i32,
    service_score: i32,
    claims_score: i32,
    invoice_accuracy_score: i32,
    exception_score: i32,
    tracking_quality_score: i32,
    responsiveness_score: i32,
    calculation_date: String,
    source: String,
    source_metrics: Vec<String>,
    actor: String,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlImportRequestInput {
    import_id: String,
    source: String,
    external_reference: String,
    customer: String,
    shipper: String,
    consignee: String,
    freight_summary: String,
    accessorials: Vec<String>,
    references: Vec<String>,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlImportRequest {
    import_id: String,
    source: String,
    external_reference: String,
    customer: String,
    shipper: String,
    consignee: String,
    freight_summary: String,
    accessorials: Vec<String>,
    accessorial_count: usize,
    references: Vec<String>,
    reference_count: usize,
    import_state: String,
    review_state: String,
    validation_errors: Vec<String>,
    actor: String,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlExportReportRequest {
    report_id: String,
    company_scope: String,
    requested_domains: Vec<String>,
    filters: LtlKpiFilters,
    format: String,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlExportReport {
    report_id: String,
    company_scope: String,
    exported_domains: Vec<String>,
    domain_count: usize,
    filters: LtlKpiFilters,
    format: String,
    export_state: String,
    redaction: String,
    audit_metadata: Vec<String>,
    actor: String,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlExportPrintRequest {
    company_scope: String,
    actor: String,
    order_ids: Vec<String>,
    result_count: usize,
    selected_only: bool,
    include_internal_notes: bool,
    include_margin: bool,
    workflows: Vec<String>,
    formats: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct LtlExportPrintFile {
    workflow: String,
    route: String,
    file_name: String,
    content_type: String,
    header_contract: Vec<&'static str>,
    print_ready: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
struct LtlExportPrintPackage {
    company_scope: String,
    actor: String,
    selected_order_ids: Vec<String>,
    result_count: usize,
    workflow_count: usize,
    files: Vec<LtlExportPrintFile>,
    formats: Vec<String>,
    export_state: String,
    selection_state: String,
    row_scope: String,
    redaction: String,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlObservabilitySignalInput {
    route: String,
    operation: String,
    company_scope: String,
    actor: String,
    order_id: String,
    correlation_id: String,
    result: String,
    duration_ms: u64,
    failure_kind: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlObservabilitySignal {
    event_name: String,
    log_fields: Vec<String>,
    metric_name: String,
    latency_metric_name: String,
    alert_anchor: String,
    alert_threshold: String,
    redaction: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
struct LtlVolumeQuoteRequestInput {
    order_id: String,
    customer: String,
    origin: String,
    destination: String,
    linear_feet: f64,
    weight_lbs: i64,
    freight_class: String,
    requested_by: String,
    reason: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlVolumeQuoteProviderResponseInput {
    provider: String,
    quoted_rate_cents: i64,
    expires_at: String,
    response_reference: String,
    notes: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
struct LtlVolumeQuoteWorkflow {
    volume_quote_id: String,
    order_id: String,
    customer: String,
    origin: String,
    destination: String,
    linear_feet: f64,
    weight_lbs: i64,
    freight_class: String,
    request_state: String,
    provider_response_state: String,
    approval_state: String,
    partial_truckload: bool,
    requested_by: String,
    reason: String,
    provider: Option<String>,
    quoted_rate_cents: Option<i64>,
    expires_at: Option<String>,
    response_reference: Option<String>,
    decision_by: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlGuaranteedServiceInput {
    order_id: String,
    service_level: String,
    pickup_date: String,
    requested_delivery_date: String,
    delivery_window: String,
    base_rate_cents: i64,
    carrier_supports_guaranteed: bool,
    lane_allows_guaranteed: bool,
    delivered_at: Option<String>,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlGuaranteedServiceQuote {
    order_id: String,
    service_level: String,
    guarantee_type: String,
    guaranteed: bool,
    am_delivery: bool,
    time_definite: bool,
    guaranteed_cost_cents: i64,
    total_rate_cents: i64,
    restriction_codes: Vec<String>,
    service_failure_eligible: bool,
    failure_rule: String,
    rating_label: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlTariffQuoteInput {
    order_id: String,
    customer: String,
    carrier: String,
    origin: String,
    destination: String,
    freight_class: String,
    nmfc: String,
    weight_lbs: i64,
    base_rate_cents_per_cwt: i64,
    fuel_cents: i64,
    accessorial_cents: i64,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlTariffRule {
    rule_id: String,
    rule_type: String,
    description: String,
    value: i64,
    active: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlTariffQuote {
    order_id: String,
    customer: String,
    carrier: String,
    rated_weight_lbs: i64,
    rated_class: String,
    linehaul_cents: i64,
    fuel_cents: i64,
    accessorial_cents: i64,
    total_cents: i64,
    applied_rule_ids: Vec<String>,
    explanations: Vec<String>,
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
struct LtlCustomerRoutingConstraints {
    customer: String,
    required_carriers: Vec<String>,
    required_service_levels: Vec<String>,
    required_accounts: Vec<String>,
    required_label_formats: Vec<String>,
    required_documents: Vec<String>,
    override_allowed: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCustomerRoutingSelection {
    carrier: String,
    service_level: String,
    account: String,
    label_format: String,
    documents: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCustomerRoutingConstraintResult {
    customer: String,
    compatible: bool,
    override_required: bool,
    override_permitted: bool,
    blocked_reasons: Vec<String>,
    required_documents: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCarrierCredentialInput {
    order_id: String,
    carrier: String,
    account_number: String,
    scac: String,
    api_credentials_present: bool,
    billing_account: String,
    tender_capable: bool,
    last_validated_at: String,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCarrierCredentialHealth {
    order_id: String,
    carrier: String,
    account_number: String,
    scac: String,
    billing_account: String,
    health_state: String,
    last_validated_at: String,
    tender_allowed: bool,
    blockers: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCommodityRestrictionProfile {
    commodity: String,
    hazmat: bool,
    food_grade: bool,
    temperature_controlled: bool,
    oversized: bool,
    high_value: bool,
    declared_value_cents: i64,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCarrierCommodityCapability {
    carrier: String,
    supports_hazmat: bool,
    supports_food_grade: bool,
    supports_temperature_control: bool,
    supports_oversized: bool,
    supports_high_value: bool,
    prohibited_commodities: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCommodityRestrictionResult {
    carrier: String,
    commodity: String,
    blocked: bool,
    restriction_codes: Vec<String>,
    plain_reason: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlInsuranceLiabilityInput {
    order_id: String,
    declared_value_cents: i64,
    carrier_liability_cents: i64,
    excess_insurance_cents: i64,
    high_value_threshold_cents: i64,
    approval_state: String,
    approved_by: String,
    decision_note: String,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlInsuranceLiabilityDecision {
    decision: String,
    actor: String,
    note: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlInsuranceLiabilityReview {
    review_id: String,
    order_id: String,
    declared_value_cents: i64,
    carrier_liability_cents: i64,
    excess_insurance_cents: i64,
    claim_exposure_cents: i64,
    high_value: bool,
    underinsured: bool,
    approval_required: bool,
    approval_state: String,
    approved_by: Option<String>,
    release_state: String,
    decision_history: Vec<LtlInsuranceLiabilityDecision>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlHighValueControlInput {
    order_id: String,
    declared_value_cents: i64,
    high_value_threshold_cents: i64,
    approval_state: String,
    approved_by: String,
    insurance_review: Option<LtlInsuranceLiabilityReview>,
    carrier: String,
    carrier_supports_high_value: bool,
    required_document_ids: Vec<String>,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlHighValueControlState {
    order_id: String,
    declared_value_cents: i64,
    high_value_threshold_cents: i64,
    high_value: bool,
    approval_state: String,
    approved_by: Option<String>,
    approval_complete: bool,
    insurance_review_id: Option<String>,
    insurance_review_complete: bool,
    liability_exposure_cents: i64,
    carrier: String,
    carrier_eligible: bool,
    required_document_ids: Vec<String>,
    documentation_complete: bool,
    can_tender: bool,
    release_state: String,
    blockers: Vec<String>,
    actor: String,
    route: String,
    audit_state: String,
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
struct LtlLabelFormatDefinition {
    code: String,
    label: String,
    document_type: String,
    carrier_template_required: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlLabelFormatRequest {
    order_id: String,
    carrier: String,
    pro_number: String,
    format: String,
    label_scope: String,
    piece_id: Option<String>,
    carrier_template_id: Option<String>,
    generated_document_link: String,
    actor: String,
    generated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlGeneratedLabel {
    label_id: String,
    order_id: String,
    carrier: String,
    pro_number: String,
    format: String,
    label_scope: String,
    piece_id: Option<String>,
    carrier_template_id: Option<String>,
    generated_document_link: String,
    metadata: Vec<String>,
    actor: String,
    generated_at: String,
    generation_count: u32,
    regenerated_from: Option<String>,
    label_state: String,
    last_action_at: String,
    reprint_count: u32,
    voided_by: Option<String>,
    voided_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlFreightHierarchyUnit {
    unit_id: String,
    unit_type: String,
    parent_id: Option<String>,
    piece_count: i64,
    weight_lbs: i64,
    length_in: i64,
    width_in: i64,
    height_in: i64,
    label_ids: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlFreightHierarchyInput {
    order_id: String,
    handling_units: Vec<LtlFreightHierarchyUnit>,
    freight_lines: Vec<LtlFreightLineItem>,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlFreightHierarchyState {
    order_id: String,
    unit_count: usize,
    total_pieces: i64,
    total_weight_lbs: i64,
    freight_line_pieces: i64,
    freight_line_weight_lbs: i64,
    label_ids: Vec<String>,
    validation_state: String,
    blockers: Vec<String>,
    actor: String,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlHazmatDocumentationInput {
    order_id: String,
    un_number: String,
    packing_group: String,
    hazard_class: String,
    emergency_contact: String,
    sds_document_id: String,
    hazmat_document_ids: Vec<String>,
    freight_lines: Vec<LtlFreightLineItem>,
    carrier: String,
    carrier_supports_hazmat: bool,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlHazmatDocumentationState {
    order_id: String,
    un_number: String,
    packing_group: String,
    hazard_class: String,
    emergency_contact: String,
    sds_document_id: String,
    hazmat_document_ids: Vec<String>,
    required_documents: Vec<String>,
    hazmat_required: bool,
    documentation_complete: bool,
    carrier: String,
    carrier_compatible: bool,
    validation_state: String,
    blockers: Vec<String>,
    actor: String,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlTemperatureProtectionInput {
    order_id: String,
    pickup_date: String,
    delivery_date: String,
    freeze_protection: bool,
    protect_from_heat: bool,
    reefer_required: bool,
    controlled_temperature_required: bool,
    min_temp_f: Option<i64>,
    max_temp_f: Option<i64>,
    seasonal_rule: String,
    carrier: String,
    carrier_supports_temperature_control: bool,
    freight_lines: Vec<LtlFreightLineItem>,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlTemperatureProtectionState {
    order_id: String,
    pickup_date: String,
    delivery_date: String,
    freeze_protection: bool,
    protect_from_heat: bool,
    reefer_required: bool,
    controlled_temperature_required: bool,
    min_temp_f: Option<i64>,
    max_temp_f: Option<i64>,
    seasonal_rule: String,
    applied_rules: Vec<String>,
    temperature_required: bool,
    rating_state: String,
    carrier: String,
    carrier_eligible: bool,
    validation_state: String,
    blockers: Vec<String>,
    actor: String,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlTemperatureEmbargoInput {
    order_id: String,
    embargo_id: String,
    embargo_type: String,
    embargo_source: String,
    effective_start: String,
    effective_end: String,
    affected_lanes: Vec<String>,
    shipment_lane: String,
    shipment_temperature_profile: String,
    exception_path: String,
    override_approved_by: Option<String>,
    override_reason: Option<String>,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlTemperatureEmbargoState {
    order_id: String,
    embargo_id: String,
    embargo_type: String,
    embargo_source: String,
    effective_start: String,
    effective_end: String,
    affected_lanes: Vec<String>,
    affected_lane_count: usize,
    shipment_lane: String,
    shipment_temperature_profile: String,
    incompatible_shipment: bool,
    embargo_state: String,
    exception_path: String,
    override_approved_by: Option<String>,
    override_reason: Option<String>,
    override_audit_required: bool,
    blockers: Vec<String>,
    actor: String,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlProviderIntegrationContract {
    contract_id: String,
    order_id: String,
    contract_family: String,
    operation: String,
    provider: String,
    flow: String,
    route: String,
    requested_at: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlProviderWorkflowRequest {
    order_id: String,
    company_scope: String,
    provider: String,
    carrier: String,
    rating_provider_state: String,
    tender_provider_state: String,
    tracking_provider_state: String,
    provider_health_state: String,
    credential_health: LtlCarrierCredentialHealth,
    provider_reference: String,
    raw_payload_reference: String,
    actor: String,
    idempotency_key: String,
    csrf_token: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlProviderWorkflowState {
    order_id: String,
    company_scope: String,
    provider: String,
    carrier: String,
    workflow_state: String,
    rating_route: String,
    tender_route: String,
    tracking_route: String,
    credential_route: String,
    health_route: String,
    retry_route: String,
    manual_fallback_available: bool,
    retry_required: bool,
    blockers: Vec<String>,
    provider_reference: String,
    provider_payload_redaction: String,
    safe_operator_copy: String,
    audit_references: Vec<String>,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCustomerVisibilityRequest {
    order_id: String,
    company_scope: String,
    customer: String,
    actor: String,
    consumer: String,
    order: LtlOrderApiRow,
    tracking_events: Vec<LtlTrackingEvent>,
    documents: Vec<LtlManagedDocument>,
    appointments: Vec<LtlDeliveryAppointment>,
    exceptions: Vec<LtlException>,
    billing_readiness: Option<LtlBillingReadinessState>,
    notification_body: String,
    export_format: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCustomerVisibilityContract {
    order_id: String,
    company_scope: String,
    customer: String,
    consumer: String,
    route: String,
    allowlisted_fields: Vec<String>,
    denied_fields: Vec<String>,
    customer_payload: BTreeMap<String, String>,
    export_redacted_fields: Vec<String>,
    notification_redaction: String,
    document_ids_visible: Vec<String>,
    audit_state: String,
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
struct LtlBillingReadinessInput {
    order_id: String,
    has_pod: bool,
    has_carrier_invoice: bool,
    quoted_rate_cents: Option<i64>,
    accessorials_approved: bool,
    reweigh_resolved: bool,
    reclass_resolved: bool,
    customer_billing_rules_passed: bool,
    missing_documents: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlBillingReadinessState {
    order_id: String,
    state: String,
    can_handoff: bool,
    blockers: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlBillingHandoffRequest {
    order_id: String,
    company_scope: String,
    actor: String,
    idempotency_key: String,
    csrf_token: String,
    approved_charge_ids: Vec<String>,
    accessorial_ids: Vec<String>,
    carrier_selection_id: String,
    document_ids: Vec<String>,
    label_ids: Vec<String>,
    tracking_event_ids: Vec<String>,
    audit_reference_ids: Vec<String>,
    accounting_target: String,
    include_margin: bool,
    private_note: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlBillingHandoffPackage {
    handoff_id: String,
    order_id: String,
    company_scope: String,
    actor: String,
    route: String,
    handoff_status: String,
    accounting_target: String,
    evidence_package: Vec<String>,
    evidence_count: usize,
    idempotency_key: String,
    redaction: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlThirdPartyBillingInput {
    order_id: String,
    billing_terms: String,
    payer: String,
    billing_account: String,
    third_party_payer: String,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlThirdPartyBillingState {
    order_id: String,
    billing_terms: String,
    payer: String,
    billing_account: String,
    third_party_payer: Option<String>,
    third_party_required: bool,
    validation_state: String,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCarrierInvoiceAuditInput {
    order_id: String,
    invoice_id: String,
    carrier: String,
    carrier_invoice_cents: i64,
    quoted_total_cents: i64,
    tariff_total_cents: i64,
    approved_accessorial_cents: i64,
    reweigh_adjustment_cents: i64,
    reclass_adjustment_cents: i64,
    document_ids: Vec<String>,
    matched_invoice: bool,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCarrierInvoiceAuditResult {
    order_id: String,
    invoice_id: String,
    carrier: String,
    carrier_invoice_cents: i64,
    expected_total_cents: i64,
    tariff_expected_total_cents: i64,
    overcharge_cents: i64,
    flags: Vec<String>,
    result_state: String,
    reason: String,
    document_count: usize,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlOverchargeDisputeInput {
    order_id: String,
    invoice_id: String,
    carrier: String,
    audit_result_id: String,
    dispute_amount_cents: i64,
    reason: String,
    deadline: String,
    status: String,
    evidence_documents: Vec<String>,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlOverchargeDispute {
    dispute_id: String,
    order_id: String,
    invoice_id: String,
    carrier: String,
    audit_result_id: String,
    dispute_amount_cents: i64,
    reason: String,
    deadline: String,
    status: String,
    evidence_documents: Vec<String>,
    evidence_count: usize,
    link_state: String,
    actor: String,
    status_note: Option<String>,
    updated_by: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCustomerRebillInput {
    order_id: String,
    invoice_id: String,
    source_type: String,
    carrier_cost_delta_cents: i64,
    customer_rebill_cents: i64,
    explanation: String,
    approval_state: String,
    approved_by: String,
    evidence_documents: Vec<String>,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCustomerRebill {
    rebill_id: String,
    order_id: String,
    invoice_id: String,
    source_type: String,
    carrier_cost_delta_cents: i64,
    customer_rebill_cents: i64,
    explanation: String,
    approval_state: String,
    approved_by: Option<String>,
    approval_note: Option<String>,
    evidence_documents: Vec<String>,
    evidence_count: usize,
    release_state: String,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlDeliveryReceiptInput {
    order_id: String,
    receipt_state: String,
    signer: String,
    signature_time: String,
    notation: String,
    delivery_condition: String,
    document_id: String,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlDeliveryReceipt {
    receipt_id: String,
    order_id: String,
    receipt_state: String,
    signer: String,
    signature_time: String,
    notation: Option<String>,
    delivery_condition: String,
    document_id: String,
    review_required: bool,
    review_reason: Option<String>,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlOsdDetailInput {
    order_id: String,
    osd_type: String,
    carrier: String,
    pieces_affected: i32,
    description: String,
    photos: Vec<String>,
    documents: Vec<String>,
    liability_notes: String,
    claim_id: Option<String>,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlOsdDetail {
    osd_id: String,
    order_id: String,
    osd_type: String,
    carrier: String,
    pieces_affected: i32,
    description: String,
    photos: Vec<String>,
    documents: Vec<String>,
    photo_count: usize,
    document_count: usize,
    liability_notes: String,
    claim_id: Option<String>,
    claim_link_state: String,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlReweighReclassInput {
    order_id: String,
    change_type: String,
    carrier: String,
    original_weight_lbs: i32,
    revised_weight_lbs: i32,
    original_class: String,
    revised_class: String,
    original_cost_cents: i64,
    revised_cost_cents: i64,
    revenue_cents: i64,
    evidence_documents: Vec<String>,
    approval_state: String,
    customer_dispute_state: String,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlReweighReclassChange {
    change_id: String,
    order_id: String,
    change_type: String,
    carrier: String,
    original_weight_lbs: i32,
    revised_weight_lbs: i32,
    original_class: String,
    revised_class: String,
    original_cost_cents: i64,
    revised_cost_cents: i64,
    revenue_cents: i64,
    margin_impact_cents: i64,
    evidence_documents: Vec<String>,
    approval_state: String,
    customer_dispute_state: String,
    actor: String,
    decided_by: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlClaimInput {
    order_id: String,
    source_type: String,
    carrier: String,
    claim_documents: Vec<String>,
    photos: Vec<String>,
    deadline: String,
    liability_cents: i64,
    status: String,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlClaim {
    claim_id: String,
    order_id: String,
    source_type: String,
    carrier: String,
    claim_documents: Vec<String>,
    photos: Vec<String>,
    deadline: String,
    liability_cents: i64,
    status: String,
    actor: String,
    evidence_count: usize,
    status_note: Option<String>,
    updated_by: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlMarginControlInput {
    order_id: String,
    revenue_cents: i64,
    carrier_cost_cents: i64,
    accessorial_cost_cents: i64,
    adjustment_cents: i64,
    actual_cost_cents: i64,
    approval_state: String,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlMarginControlState {
    order_id: String,
    revenue_cents: i64,
    carrier_cost_cents: i64,
    accessorial_cost_cents: i64,
    adjustment_cents: i64,
    actual_cost_cents: i64,
    expected_margin_cents: i64,
    actual_margin_cents: i64,
    expected_margin_percent_bps: i64,
    actual_margin_percent_bps: i64,
    approval_state: String,
    margin_state: String,
    can_release: bool,
    sensitive_values_restricted: bool,
    actor: String,
    approved_by: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlAuditTrailInput {
    order_id: String,
    route: String,
    operation: String,
    actor: String,
    timestamp: String,
    correlation_id: String,
    values: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlAuditTrailEvent {
    audit_id: String,
    order_id: String,
    route: String,
    operation: String,
    actor: String,
    timestamp: String,
    correlation_id: String,
    redacted_values: Vec<(String, String)>,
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
struct LtlPickupManifestOrder {
    order_id: String,
    pro_number: String,
    bol_number: String,
    pieces: i64,
    weight_lbs: i64,
    shipper: String,
    consignee: String,
    pickup_instructions: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlPickupManifestInput {
    manifest_id: String,
    carrier: String,
    pickup_date: String,
    pickup_window: String,
    actor: String,
    generated_at: String,
    orders: Vec<LtlPickupManifestOrder>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlPickupManifest {
    manifest_id: String,
    carrier: String,
    pickup_date: String,
    pickup_window: String,
    actor: String,
    generated_at: String,
    released_by: Option<String>,
    release_state: String,
    order_count: usize,
    total_pieces: i64,
    total_weight_lbs: i64,
    orders: Vec<LtlPickupManifestOrder>,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlDriverPickupSignoffInput {
    order_id: String,
    signoff_id: String,
    manifest_id: String,
    driver_name: String,
    signature_document_id: String,
    signature_image_id: String,
    signed_at: String,
    expected_piece_count: i64,
    picked_up_piece_count: i64,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlDriverPickupSignoff {
    order_id: String,
    signoff_id: String,
    manifest_id: String,
    driver_name: String,
    signature_document_id: Option<String>,
    signature_image_id: Option<String>,
    signed_at: String,
    expected_piece_count: i64,
    picked_up_piece_count: i64,
    piece_count_discrepancy: bool,
    signoff_state: String,
    release_state: String,
    blockers: Vec<String>,
    actor: String,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlDockWarehouseEventInput {
    order_id: String,
    event_id: String,
    dock_state: String,
    dock_location: String,
    handler: String,
    occurred_at: String,
    exception_reason: Option<String>,
    pickup_signoff_id: Option<String>,
    document_ids: Vec<String>,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlDockWarehouseEvent {
    order_id: String,
    event_id: String,
    dock_state: String,
    dock_location: String,
    handler: String,
    occurred_at: String,
    exception_reason: Option<String>,
    pickup_signoff_id: Option<String>,
    document_ids: Vec<String>,
    linked_to_pickup: bool,
    linked_document_count: usize,
    release_state: String,
    blockers: Vec<String>,
    actor: String,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCrossdockPoolDistributionInput {
    order_id: String,
    pool_event_id: String,
    pool_state: String,
    pool_point: String,
    crossdock_scan_id: String,
    scan_event_ids: Vec<String>,
    scanned_at: String,
    outbound_carrier: String,
    final_mile_provider: String,
    final_mile_reference: String,
    handoff_document_ids: Vec<String>,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCrossdockPoolDistribution {
    order_id: String,
    pool_event_id: String,
    pool_state: String,
    pool_point: String,
    crossdock_scan_id: String,
    scan_event_ids: Vec<String>,
    scanned_at: String,
    outbound_carrier: String,
    final_mile_provider: Option<String>,
    final_mile_reference: Option<String>,
    handoff_document_ids: Vec<String>,
    scan_event_count: usize,
    handoff_document_count: usize,
    linked_final_mile: bool,
    release_state: String,
    blockers: Vec<String>,
    actor: String,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlFinalMileHandoffInput {
    order_id: String,
    handoff_id: String,
    linehaul_carrier: String,
    final_mile_provider: String,
    provider_reference: String,
    handoff_status: String,
    handoff_at: String,
    proof_document_id: String,
    tracking_event_ids: Vec<String>,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlFinalMileHandoff {
    order_id: String,
    handoff_id: String,
    linehaul_carrier: String,
    final_mile_provider: String,
    provider_reference: String,
    handoff_status: String,
    handoff_at: String,
    proof_document_id: Option<String>,
    tracking_event_ids: Vec<String>,
    tracking_event_count: usize,
    show_in_inspector: bool,
    release_state: String,
    blockers: Vec<String>,
    actor: String,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlPartialDeliveryInput {
    order_id: String,
    partial_id: String,
    delivered_pieces: i64,
    total_pieces: i64,
    reason: String,
    followup_tracking_event_id: String,
    osd_id: Option<String>,
    claim_id: Option<String>,
    notify_customer: bool,
    customer_notification_id: Option<String>,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlPartialDelivery {
    order_id: String,
    partial_id: String,
    delivery_state: String,
    delivered_pieces: i64,
    total_pieces: i64,
    remaining_pieces: i64,
    reason: String,
    followup_tracking_event_id: Option<String>,
    osd_id: Option<String>,
    claim_id: Option<String>,
    linked_to_osd: bool,
    linked_to_claim: bool,
    customer_notification_required: bool,
    customer_notification_id: Option<String>,
    release_state: String,
    blockers: Vec<String>,
    actor: String,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlRefusedDeliveryInput {
    order_id: String,
    refusal_id: String,
    refusal_reason: String,
    disposition: String,
    return_required: bool,
    redelivery_required: bool,
    claim_id: Option<String>,
    owner: String,
    next_action: String,
    decided_at: String,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlRefusedDelivery {
    order_id: String,
    refusal_id: String,
    delivery_state: String,
    refusal_reason: String,
    disposition: String,
    return_required: bool,
    redelivery_required: bool,
    claim_id: Option<String>,
    owner: String,
    next_action: String,
    decided_at: String,
    release_state: String,
    blockers: Vec<String>,
    actor: String,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlRedeliveryInput {
    order_id: String,
    redelivery_id: String,
    appointment_date: String,
    appointment_window: String,
    fee_cents: i64,
    fee_approved_by: Option<String>,
    customer_notification_id: String,
    attempt_number: i64,
    outcome: String,
    outcome_reason: String,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlRedelivery {
    order_id: String,
    redelivery_id: String,
    appointment_date: String,
    appointment_window: String,
    fee_cents: i64,
    fee_approved: bool,
    fee_approved_by: Option<String>,
    customer_notification_id: String,
    attempt_number: i64,
    outcome: String,
    outcome_reason: String,
    release_state: String,
    blockers: Vec<String>,
    actor: String,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlStorageChargeInput {
    order_id: String,
    storage_id: String,
    terminal: String,
    storage_start: String,
    storage_end: String,
    charge_cents: i64,
    approved_by: Option<String>,
    dispute_state: String,
    evidence_document_ids: Vec<String>,
    billing_readiness_id: Option<String>,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlStorageCharge {
    order_id: String,
    storage_id: String,
    terminal: String,
    storage_start: String,
    storage_end: String,
    charge_cents: i64,
    approved_by: Option<String>,
    approval_complete: bool,
    dispute_state: String,
    evidence_document_ids: Vec<String>,
    evidence_count: usize,
    billing_readiness_id: Option<String>,
    linked_to_billing_readiness: bool,
    release_state: String,
    blockers: Vec<String>,
    actor: String,
    route: String,
    audit_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlAppointmentHistoryEntry {
    operation: String,
    appointment_date: String,
    appointment_window: String,
    contact: String,
    confirmation_number: Option<String>,
    missed_reason: Option<String>,
    actor: String,
    timestamp: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlDeliveryAppointment {
    appointment_id: String,
    order_id: String,
    appointment_date: String,
    appointment_window: String,
    contact: String,
    status: String,
    confirmation_number: Option<String>,
    missed_reason: Option<String>,
    actor: String,
    updated_at: String,
    history: Vec<LtlAppointmentHistoryEntry>,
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
struct LtlServiceCalendarInput {
    order_id: String,
    carrier: String,
    timezone: String,
    carrier_holidays: Vec<String>,
    blackout_dates: Vec<String>,
    terminal_service_weekdays: Vec<u32>,
    pickup_cutoff_time: String,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlServiceCalendar {
    calendar_id: String,
    order_id: String,
    carrier: String,
    timezone: String,
    carrier_holidays: Vec<String>,
    blackout_dates: Vec<String>,
    terminal_service_weekdays: Vec<u32>,
    pickup_cutoff_time: String,
    actor: String,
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
struct LtlTerminalEventInput {
    terminal_id: String,
    terminal_name: String,
    terminal_role: String,
    event_type: String,
    occurred_at: String,
    source_id: String,
    source: String,
    notes: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlTerminalEvent {
    terminal_id: String,
    terminal_name: String,
    terminal_role: String,
    event_type: String,
    label: String,
    occurred_at: String,
    source_id: String,
    source: String,
    notes: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlTerminalHoldInput {
    order_id: String,
    terminal_id: String,
    terminal_name: String,
    hold_reason: String,
    authorized_party: String,
    terminal_contact: String,
    will_call: bool,
    actor: String,
    held_at: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlTerminalHold {
    hold_id: String,
    order_id: String,
    terminal_id: String,
    terminal_name: String,
    hold_reason: String,
    authorized_party: String,
    terminal_contact: String,
    will_call: bool,
    release_authorized: bool,
    release_time: Option<String>,
    status: String,
    actor: String,
    history: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlBlindShipmentInput {
    order_id: String,
    blind_shipper: bool,
    blind_consignee: bool,
    actual_shipper: String,
    display_shipper: String,
    actual_consignee: String,
    display_consignee: String,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlBlindShipmentControls {
    order_id: String,
    blind_shipper: bool,
    blind_consignee: bool,
    actual_shipper: String,
    display_shipper: String,
    actual_consignee: String,
    display_consignee: String,
    visibility_rules: Vec<String>,
    restricted_document_fields: Vec<String>,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlBlindShipmentDocument {
    document_type: String,
    shipper: String,
    consignee: String,
    redacted_fields: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlInterlineCarrierInput {
    order_id: String,
    interline_carrier: String,
    handoff_point: String,
    handoff_state: String,
    interline_pro: String,
    reference_mapping: Vec<(String, String)>,
    liability_cents: i64,
    handoff_events: Vec<String>,
    documents: Vec<String>,
    actor: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlInterlineCarrier {
    interline_id: String,
    order_id: String,
    interline_carrier: String,
    handoff_point: String,
    handoff_state: String,
    interline_pro: Option<String>,
    reference_mapping: Vec<(String, String)>,
    liability_cents: i64,
    handoff_events: Vec<String>,
    documents: Vec<String>,
    actor: String,
    handoff_note: Option<String>,
    updated_by: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlExceptionInput {
    order_id: String,
    company_scope: String,
    exception_type: String,
    owner: String,
    reason: String,
    severity: String,
    carrier: String,
    source_event_id: Option<String>,
    document_ids: Vec<String>,
    next_action: String,
    due_at: String,
    created_at: String,
    actor: String,
    idempotency_key: String,
    csrf_token: String,
    internal_note: String,
    provider_payload_reference: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlException {
    exception_id: String,
    order_id: String,
    company_scope: String,
    exception_type: String,
    label: String,
    owner: String,
    reason: String,
    severity: String,
    carrier: String,
    source_event_id: Option<String>,
    document_ids: Vec<String>,
    next_action: String,
    due_at: String,
    state: String,
    created_at: String,
    actor: String,
    route: String,
    audit_state: String,
    customer_visible_summary: String,
    internal_note_redacted: String,
    provider_payload_redacted: String,
    escalated_to: Option<String>,
    escalated_reason: Option<String>,
    escalated_at: Option<String>,
    escalation_owner: Option<String>,
    resolution: Option<String>,
    resolved_by: Option<String>,
    resolved_at: Option<String>,
    audit_references: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlExceptionEscalationRequest {
    escalated_to: String,
    reason: String,
    escalated_at: String,
    actor: String,
    idempotency_key: String,
    csrf_token: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlExceptionResolutionRequest {
    resolution: String,
    resolved_by: String,
    resolved_at: String,
    actor: String,
    document_ids: Vec<String>,
    idempotency_key: String,
    csrf_token: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlExceptionCustomerView {
    exception_id: String,
    exception_type: String,
    label: String,
    state: String,
    severity: String,
    next_action: String,
    due_at: String,
    customer_visible_summary: String,
    hidden_fields: Vec<String>,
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
    LtlAccessorialOption {
        code: "storage",
        label: "Storage",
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

fn ltl_supported_search_filter_keys() -> Vec<&'static str> {
    LTL_SEARCH_FILTER_KEYS.to_vec()
}

fn ltl_percent_encode(value: &str) -> String {
    value
        .trim()
        .chars()
        .flat_map(|character| match character {
            ' ' => "%20".chars().collect::<Vec<_>>(),
            '&' => "%26".chars().collect::<Vec<_>>(),
            '=' => "%3D".chars().collect::<Vec<_>>(),
            '?' => "%3F".chars().collect::<Vec<_>>(),
            '#' => "%23".chars().collect::<Vec<_>>(),
            _ => vec![character],
        })
        .collect()
}

fn ltl_filter_pair<'a>(
    key: &'static str,
    value: &'a Option<String>,
) -> Option<(&'static str, &'a str)> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| (key, value))
}

fn ltl_order_search_filter_pairs(filters: &LtlOrderSearchFilters) -> Vec<(&'static str, &str)> {
    [
        ltl_filter_pair("q", &filters.q),
        ltl_filter_pair("order", &filters.order),
        ltl_filter_pair("load", &filters.load),
        ltl_filter_pair("customer", &filters.customer),
        ltl_filter_pair("shipper", &filters.shipper),
        ltl_filter_pair("consignee", &filters.consignee),
        ltl_filter_pair("carrier", &filters.carrier),
        ltl_filter_pair("pro", &filters.pro),
        ltl_filter_pair("bol", &filters.bol),
        ltl_filter_pair("po", &filters.po),
        ltl_filter_pair("date", &filters.date),
        ltl_filter_pair("status", &filters.status),
        ltl_filter_pair("exception", &filters.exception),
        ltl_filter_pair("billing_state", &filters.billing_state),
        ltl_filter_pair("sort", &filters.sort),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn ltl_order_query_string(filters: &LtlOrderSearchFilters) -> String {
    ltl_order_search_filter_pairs(filters)
        .into_iter()
        .map(|(key, value)| format!("{key}={}", ltl_percent_encode(value)))
        .collect::<Vec<_>>()
        .join("&")
}

fn ltl_order_search_route(filters: &LtlOrderSearchFilters) -> String {
    let query = ltl_order_query_string(filters);
    if query.is_empty() {
        ltl_order_list_route().to_string()
    } else {
        format!("{}?{query}", ltl_order_list_route())
    }
}

#[cfg(target_arch = "wasm32")]
async fn fetch_ltl_order_list(
    filters: LtlOrderSearchFilters,
) -> Result<LtlOrderApiListResponse, String> {
    let route = ltl_order_search_route(&filters);
    let response = Request::get(&route)
        .send()
        .await
        .map_err(|_| "Could not load LTL orders.".to_string())?;
    if !response.ok() {
        return Err("Could not load LTL orders.".to_string());
    }
    response
        .json::<LtlOrderApiListResponse>()
        .await
        .map_err(|_| "Could not read LTL orders.".to_string())
}

#[cfg(not(target_arch = "wasm32"))]
async fn fetch_ltl_order_list(
    _filters: LtlOrderSearchFilters,
) -> Result<LtlOrderApiListResponse, String> {
    Ok(LtlOrderApiListResponse::default())
}

#[cfg(target_arch = "wasm32")]
async fn submit_ltl_order_intake(
    draft: LtlOrderIntakeDraft,
) -> Result<LtlOrderCreateApiResponse, String> {
    let payload = ltl_order_intake_api_payload(&draft)?;
    let idempotency_key = ltl_order_intake_idempotency_key(&draft);
    let response = Request::post(ltl_order_intake_create_route())
        .header("content-type", "application/json")
        .header("x-sabertms-csrf", "ltl-orders.v1")
        .header("idempotency-key", &idempotency_key)
        .body(payload.to_string())
        .map_err(|_| "Could not prepare LTL order.".to_string())?
        .send()
        .await
        .map_err(|_| "Could not create LTL order.".to_string())?;
    if !response.ok() {
        return Err(
            "LTL order was not created. Check required fields and permissions.".to_string(),
        );
    }
    response
        .json::<LtlOrderCreateApiResponse>()
        .await
        .map_err(|_| "LTL order was created, but the response could not be read.".to_string())
}

#[cfg(not(target_arch = "wasm32"))]
async fn submit_ltl_order_intake(
    _draft: LtlOrderIntakeDraft,
) -> Result<LtlOrderCreateApiResponse, String> {
    Err("Browser session required.".to_string())
}

#[cfg(target_arch = "wasm32")]
async fn submit_ltl_operator_action(action: LtlOperatorActionRequest) -> Result<String, String> {
    let mut request = match action.method.as_str() {
        "POST" => Request::post(&action.route),
        "OPEN" => Request::get(&action.route),
        _ => return Err("Unsupported LTL action.".to_string()),
    };
    if let (Some(header), Some(token)) = (&action.csrf_header, &action.csrf_token) {
        request = request.header(header, token);
    }
    if let Some(key) = &action.idempotency_key {
        request = request.header("idempotency-key", key);
    }
    let response = if action.method == "POST" {
        request
            .header("content-type", "application/json")
            .body(action.payload.to_string())
            .map_err(|_| "Could not prepare the LTL action.".to_string())?
            .send()
            .await
    } else {
        request.send().await
    }
    .map_err(|_| "Could not send the LTL action.".to_string())?;
    if !response.ok() {
        return Err(
            "The LTL action was blocked. Review prerequisites and permissions.".to_string(),
        );
    }
    Ok(action.success_message)
}

#[cfg(not(target_arch = "wasm32"))]
async fn submit_ltl_operator_action(action: LtlOperatorActionRequest) -> Result<String, String> {
    Ok(action.success_message)
}

fn ltl_order_intake_idempotency_key(draft: &LtlOrderIntakeDraft) -> String {
    format!(
        "ltl-create:{}:{}:{}",
        ltl_idempotency_token(&draft.customer),
        ltl_idempotency_token(&draft.references),
        ltl_idempotency_token(&draft.pickup_date)
    )
}

fn ltl_idempotency_token(value: &str) -> String {
    let token: String = value
        .trim()
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.'))
        .take(32)
        .collect();
    if token.is_empty() {
        "new".to_string()
    } else {
        token
    }
}

fn ltl_order_intake_api_payload(draft: &LtlOrderIntakeDraft) -> Result<serde_json::Value, String> {
    let required = ltl_order_intake_required_errors(draft);
    let freight_errors = ltl_order_intake_freight_errors(draft);
    if !required.is_empty() || !freight_errors.is_empty() {
        return Err("Complete required LTL order fields before creating the order.".to_string());
    }
    let freight_lines = if draft.freight_lines.is_empty() {
        vec![serde_json::json!({
            "pieces": draft.pieces.parse::<i32>().unwrap_or(0),
            "package_type": "pallet",
            "weight_lbs": draft.weight.parse::<f64>().unwrap_or(0.0),
            "length_in": null,
            "width_in": null,
            "height_in": null,
            "nmfc": "manual",
            "freight_class": draft.freight_class,
            "commodity": draft.commodity,
            "stackable": false,
            "hazardous": false,
            "temperature_controlled": false
        })]
    } else {
        draft
            .freight_lines
            .iter()
            .map(|line| {
                serde_json::json!({
                    "pieces": line.pieces.parse::<i32>().unwrap_or(0),
                    "package_type": line.package_type,
                    "weight_lbs": line.weight.parse::<f64>().unwrap_or(0.0),
                    "length_in": line.length.parse::<f64>().ok(),
                    "width_in": line.width.parse::<f64>().ok(),
                    "height_in": line.height.parse::<f64>().ok(),
                    "nmfc": line.nmfc,
                    "freight_class": line.freight_class,
                    "commodity": line.commodity,
                    "stackable": line.stackable,
                    "hazardous": line.hazardous,
                    "temperature_controlled": line.temperature
                })
            })
            .collect()
    };
    let references = draft
        .references
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| serde_json::json!({"reference_type": "customer", "value": value}))
        .collect::<Vec<_>>();
    let accessorials = draft
        .accessorial_codes
        .iter()
        .map(|code| serde_json::json!({"code": code, "label": code}))
        .collect::<Vec<_>>();
    Ok(serde_json::json!({
        "customer": {"name": draft.customer},
        "shipper": {"name": draft.shipper},
        "consignee": {"name": draft.consignee},
        "pickup_date": draft.pickup_date,
        "delivery_date": draft.delivery_date,
        "origin": {"name": draft.shipper, "city": null, "state": null, "postal_code": null},
        "destination": {"name": draft.consignee, "city": null, "state": null, "postal_code": null},
        "freight_lines": freight_lines,
        "accessorials": accessorials,
        "references": references,
        "billing_terms": draft.billing_terms,
        "special_instructions": draft.special_instructions
    }))
}

fn ltl_order_browser_filter_href(filters: &LtlOrderSearchFilters) -> String {
    let query = ltl_order_query_string(filters);
    if query.is_empty() {
        "/ltl-orders".to_string()
    } else {
        format!("/ltl-orders?{query}")
    }
}

fn ltl_valid_filter_date(date: &str) -> bool {
    let trimmed = date.trim();
    trimmed.len() == 10
        && trimmed.as_bytes().get(4) == Some(&b'-')
        && trimmed.as_bytes().get(7) == Some(&b'-')
        && trimmed
            .chars()
            .enumerate()
            .all(|(index, character)| index == 4 || index == 7 || character.is_ascii_digit())
}

fn ltl_order_search_filter_errors(filters: &LtlOrderSearchFilters) -> Vec<&'static str> {
    let mut errors = Vec::new();
    if filters
        .date
        .as_deref()
        .is_some_and(|date| !date.trim().is_empty() && !ltl_valid_filter_date(date))
    {
        errors.push("ltl_filter_date_invalid");
    }
    if filters.status.as_deref().is_some_and(|status| {
        !status.trim().is_empty() && !LTL_ORDER_STATUSES.contains(&status.trim())
    }) {
        errors.push("ltl_filter_status_invalid");
    }
    if filters.exception.as_deref().is_some_and(|exception| {
        !exception.trim().is_empty() && !LTL_EXCEPTION_TYPES.contains(&exception.trim())
    }) {
        errors.push("ltl_filter_exception_invalid");
    }
    if filters
        .billing_state
        .as_deref()
        .is_some_and(|billing_state| {
            !billing_state.trim().is_empty() && !LTL_BILLING_STATES.contains(&billing_state.trim())
        })
    {
        errors.push("ltl_filter_billing_state_invalid");
    }
    if filters.sort.as_deref().is_some_and(|sort| {
        !sort.trim().is_empty()
            && !ltl_sortable_tokens()
                .iter()
                .any(|allowed| allowed == sort.trim())
    }) {
        errors.push("ltl_filter_sort_invalid");
    }
    errors
}

fn ltl_order_search_filters_valid(filters: &LtlOrderSearchFilters) -> bool {
    ltl_order_search_filter_errors(filters).is_empty()
}

fn ltl_order_default_saved_views() -> Vec<LtlSavedView> {
    vec![
        LtlSavedView {
            view_id: "open".to_string(),
            label: "Open",
            filters: LtlOrderSearchFilters {
                status: Some("rated".to_string()),
                sort: Some("pickup_asc".to_string()),
                ..Default::default()
            },
            user_scoped: false,
            system: true,
        },
        LtlSavedView {
            view_id: "needs_pickup".to_string(),
            label: "Needs Pickup",
            filters: LtlOrderSearchFilters {
                status: Some("tendered".to_string()),
                sort: Some("pickup_asc".to_string()),
                ..Default::default()
            },
            user_scoped: false,
            system: true,
        },
        LtlSavedView {
            view_id: "in_transit".to_string(),
            label: "In Transit",
            filters: LtlOrderSearchFilters {
                status: Some("in_transit".to_string()),
                sort: Some("delivery_eta_asc".to_string()),
                ..Default::default()
            },
            user_scoped: false,
            system: true,
        },
        LtlSavedView {
            view_id: "delivery_today".to_string(),
            label: "Delivery Today",
            filters: LtlOrderSearchFilters {
                q: Some("delivery_today".to_string()),
                sort: Some("delivery_eta_asc".to_string()),
                ..Default::default()
            },
            user_scoped: false,
            system: true,
        },
        LtlSavedView {
            view_id: "exceptions".to_string(),
            label: "Exceptions",
            filters: LtlOrderSearchFilters {
                exception: Some("carrier_delay".to_string()),
                sort: Some("exception_desc".to_string()),
                ..Default::default()
            },
            user_scoped: false,
            system: true,
        },
        LtlSavedView {
            view_id: "missing_pod".to_string(),
            label: "Missing POD",
            filters: LtlOrderSearchFilters {
                q: Some("pod".to_string()),
                billing_state: Some("missing_document".to_string()),
                sort: Some("delivery_eta_desc".to_string()),
                ..Default::default()
            },
            user_scoped: false,
            system: true,
        },
        LtlSavedView {
            view_id: "billing_hold".to_string(),
            label: "Billing Hold",
            filters: LtlOrderSearchFilters {
                billing_state: Some("billing_hold".to_string()),
                sort: Some("customer_asc".to_string()),
                ..Default::default()
            },
            user_scoped: false,
            system: true,
        },
        LtlSavedView {
            view_id: "claims".to_string(),
            label: "Claims",
            filters: LtlOrderSearchFilters {
                q: Some("claim".to_string()),
                sort: Some("exception_desc".to_string()),
                ..Default::default()
            },
            user_scoped: false,
            system: true,
        },
        LtlSavedView {
            view_id: "completed".to_string(),
            label: "Completed",
            filters: LtlOrderSearchFilters {
                status: Some("closed".to_string()),
                sort: Some("delivery_eta_desc".to_string()),
                ..Default::default()
            },
            user_scoped: false,
            system: true,
        },
    ]
}

fn ltl_order_saved_view(view_id: &str) -> Option<LtlSavedView> {
    ltl_order_default_saved_views()
        .into_iter()
        .find(|view| view.view_id == view_id.trim())
}

fn ltl_order_saved_view_href(view: &LtlSavedView) -> String {
    ltl_order_browser_filter_href(&view.filters)
}

fn ltl_order_saved_view_storage_key(user_email: Option<&str>) -> String {
    let user = user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "workspace".to_string());
    format!("sabertms.ltl-orders.saved-views.{user}")
}

fn ltl_validate_saved_view(view: &LtlSavedView) -> Result<(), &'static str> {
    if view.view_id.trim().is_empty() || view.label.trim().is_empty() {
        return Err("ltl_saved_view_required");
    }
    if !ltl_order_search_filters_valid(&view.filters) {
        return Err("ltl_saved_view_filter_invalid");
    }
    Ok(())
}

fn ltl_supported_bulk_actions() -> Vec<&'static str> {
    LTL_BULK_ACTIONS.to_vec()
}

fn ltl_bulk_action_permission(action: &str) -> &'static str {
    match action.trim() {
        "assign_owner" | "update_status" | "archive" => "edit",
        "request_tracking" => "view",
        "export" => "export",
        "print_labels_bol" => "generate_documents",
        _ => "admin",
    }
}

fn ltl_bulk_action_state(success_count: usize, failure_count: usize) -> String {
    match (success_count, failure_count) {
        (0, 0) => "failed",
        (_, 0) => "success",
        (0, _) => "failed",
        _ => "partial_success",
    }
    .to_string()
}

fn ltl_validate_bulk_action(
    request: &LtlBulkActionRequest,
    permissions: &[&str],
) -> Result<LtlBulkActionResult, &'static str> {
    let action = request.action.trim();
    if !LTL_BULK_ACTIONS.contains(&action) {
        return Err("ltl_bulk_action_invalid");
    }
    ltl_require_permission(ltl_bulk_action_permission(action), permissions)?;
    if request.actor.trim().is_empty() {
        return Err("ltl_bulk_actor_required");
    }
    if action == "assign_owner"
        && request
            .owner
            .as_deref()
            .map(str::trim)
            .filter(|owner| !owner.is_empty())
            .is_none()
    {
        return Err("ltl_bulk_owner_required");
    }
    if action == "update_status" {
        let Some(status) = request.status.as_deref().map(str::trim) else {
            return Err("ltl_bulk_status_required");
        };
        if !LTL_ORDER_STATUSES.contains(&status) {
            return Err("ltl_bulk_status_invalid");
        }
    }

    let mut succeeded = Vec::new();
    let mut failed = Vec::new();
    for order_id in &request.order_ids {
        let trimmed = order_id.trim();
        if trimmed.is_empty() {
            failed.push(LtlBulkActionFailure {
                order_id: trimmed.to_string(),
                error: "ltl_bulk_order_required".to_string(),
            });
        } else {
            succeeded.push(trimmed.to_string());
        }
    }

    Ok(LtlBulkActionResult {
        action: action.to_string(),
        total: request.order_ids.len(),
        state: ltl_bulk_action_state(succeeded.len(), failed.len()),
        succeeded,
        failed,
    })
}

fn ltl_bulk_action_summary(result: &LtlBulkActionResult, actor: &str) -> String {
    format!(
        "ltl_bulk:{}:{}:{}:{}",
        result.action,
        result.succeeded.len(),
        result.failed.len(),
        actor.trim()
    )
}

fn ltl_order_intake_create_route() -> &'static str {
    LTL_ORDER_INTAKE_CREATE_ROUTE
}

fn ltl_order_list_route() -> &'static str {
    "/api/ltl/orders"
}

fn ltl_order_update_route(order_id: &str) -> String {
    format!("/api/ltl/orders/{}", order_id.trim_matches('/'))
}

fn ltl_order_rating_route() -> &'static str {
    LTL_ORDER_RATING_ROUTE
}

fn ltl_order_rate_expiration_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_RATE_EXPIRATION_ROUTE_SUFFIX
    )
}

fn ltl_order_rate_rerate_route(order_id: &str) -> String {
    format!("{}/rerate", ltl_order_rate_expiration_route(order_id))
}

fn ltl_order_tariff_rules_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_TARIFF_RULES_ROUTE_SUFFIX
    )
}

fn ltl_order_tariff_quote_route(order_id: &str) -> String {
    format!("{}/quote", ltl_order_tariff_rules_route(order_id))
}

fn ltl_order_dimensional_rating_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_DIMENSIONAL_RATING_ROUTE_SUFFIX
    )
}

fn ltl_order_linear_feet_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_LINEAR_FEET_ROUTE_SUFFIX
    )
}

fn ltl_order_volume_quotes_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_VOLUME_QUOTES_ROUTE_SUFFIX
    )
}

fn ltl_order_volume_quote_response_route(order_id: &str, volume_quote_id: &str) -> String {
    format!(
        "{}/{}/response",
        ltl_order_volume_quotes_route(order_id),
        volume_quote_id.trim_matches('/')
    )
}

fn ltl_order_volume_quote_decision_route(order_id: &str, volume_quote_id: &str) -> String {
    format!(
        "{}/{}/decision",
        ltl_order_volume_quotes_route(order_id),
        volume_quote_id.trim_matches('/')
    )
}

fn ltl_order_guaranteed_service_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_GUARANTEED_SERVICE_ROUTE_SUFFIX
    )
}

fn ltl_order_guaranteed_service_failure_route(order_id: &str) -> String {
    format!("{}/failure", ltl_order_guaranteed_service_route(order_id))
}

fn ltl_order_lane_reliability_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_LANE_RELIABILITY_ROUTE_SUFFIX
    )
}

fn ltl_order_lane_reliability_refresh_route(order_id: &str) -> String {
    format!("{}/refresh", ltl_order_lane_reliability_route(order_id))
}

fn ltl_order_kpis_route() -> String {
    format!("/api/ltl/orders/{}", LTL_ORDER_KPIS_ROUTE_SUFFIX)
}

fn ltl_order_kpis_refresh_route() -> String {
    format!("{}/refresh", ltl_order_kpis_route())
}

fn ltl_order_customer_sla_rules_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_CUSTOMER_SLA_RULES_ROUTE_SUFFIX
    )
}

fn ltl_order_customer_sla_classification_route(order_id: &str) -> String {
    format!("{}/classify", ltl_order_customer_sla_rules_route(order_id))
}

fn ltl_order_carrier_scorecards_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_CARRIER_SCORECARDS_ROUTE_SUFFIX
    )
}

fn ltl_order_carrier_scorecard_refresh_route(order_id: &str, carrier_id: &str) -> String {
    format!(
        "{}/{}/refresh",
        ltl_order_carrier_scorecards_route(order_id),
        carrier_id.trim_matches('/')
    )
}

fn ltl_order_imports_route() -> String {
    format!("/api/ltl/orders/{}", LTL_ORDER_IMPORTS_ROUTE_SUFFIX)
}

fn ltl_order_import_validation_route() -> String {
    format!("{}/validate", ltl_order_imports_route())
}

fn ltl_order_import_review_route(import_id: &str) -> String {
    format!(
        "{}/{}/review",
        ltl_order_imports_route(),
        import_id.trim_matches('/')
    )
}

fn ltl_order_routing_constraints_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_ROUTING_CONSTRAINTS_ROUTE_SUFFIX
    )
}

fn ltl_order_carrier_credentials_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_CARRIER_CREDENTIALS_ROUTE_SUFFIX
    )
}

fn ltl_order_carrier_credentials_validation_route(order_id: &str) -> String {
    format!("{}/validate", ltl_order_carrier_credentials_route(order_id))
}

fn ltl_order_appointments_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_APPOINTMENTS_ROUTE_SUFFIX
    )
}

fn ltl_order_appointment_route(order_id: &str, appointment_id: &str) -> String {
    format!(
        "{}/{}",
        ltl_order_appointments_route(order_id),
        appointment_id.trim_matches('/')
    )
}

fn ltl_order_appointment_confirm_route(order_id: &str, appointment_id: &str) -> String {
    format!(
        "{}/confirm",
        ltl_order_appointment_route(order_id, appointment_id)
    )
}

fn ltl_order_appointment_cancel_route(order_id: &str, appointment_id: &str) -> String {
    format!(
        "{}/cancel",
        ltl_order_appointment_route(order_id, appointment_id)
    )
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

fn ltl_order_labels_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_LABELS_ROUTE_SUFFIX
    )
}

fn ltl_order_label_regeneration_route(order_id: &str, label_id: &str) -> String {
    format!(
        "{}/{}/regenerate",
        ltl_order_labels_route(order_id),
        label_id.trim_matches('/')
    )
}

fn ltl_order_label_void_route(order_id: &str, label_id: &str) -> String {
    format!(
        "{}/{}/void",
        ltl_order_labels_route(order_id),
        label_id.trim_matches('/')
    )
}

fn ltl_order_label_reprint_route(order_id: &str, label_id: &str) -> String {
    format!(
        "{}/{}/reprint",
        ltl_order_labels_route(order_id),
        label_id.trim_matches('/')
    )
}

fn ltl_order_freight_hierarchy_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_FREIGHT_HIERARCHY_ROUTE_SUFFIX
    )
}

fn ltl_order_hazmat_documents_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_HAZMAT_DOCUMENTS_ROUTE_SUFFIX
    )
}

fn ltl_order_hazmat_validation_route(order_id: &str) -> String {
    format!("{}/validate", ltl_order_hazmat_documents_route(order_id))
}

fn ltl_order_temperature_protection_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_TEMPERATURE_PROTECTION_ROUTE_SUFFIX
    )
}

fn ltl_order_temperature_protection_validation_route(order_id: &str) -> String {
    format!(
        "{}/validate",
        ltl_order_temperature_protection_route(order_id)
    )
}

fn ltl_order_temperature_embargoes_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_TEMPERATURE_EMBARGOES_ROUTE_SUFFIX
    )
}

fn ltl_order_temperature_embargo_override_route(order_id: &str, embargo_id: &str) -> String {
    format!(
        "{}/{}/override",
        ltl_order_temperature_embargoes_route(order_id),
        embargo_id.trim_matches('/')
    )
}

fn ltl_order_provider_edi_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_PROVIDER_EDI_ROUTE_SUFFIX
    )
}

fn ltl_order_provider_edi_transaction_route(order_id: &str, transaction: &str) -> String {
    format!(
        "{}/{}",
        ltl_order_provider_edi_route(order_id),
        transaction.trim_matches('/')
    )
}

fn ltl_order_provider_api_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_PROVIDER_API_ROUTE_SUFFIX
    )
}

fn ltl_order_provider_api_flow_route(order_id: &str, flow: &str) -> String {
    format!(
        "{}/{}",
        ltl_order_provider_api_route(order_id),
        flow.trim_matches('/')
    )
}

fn ltl_order_provider_health_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_PROVIDER_HEALTH_ROUTE_SUFFIX
    )
}

fn ltl_order_provider_retry_queue_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_PROVIDER_RETRY_QUEUE_ROUTE_SUFFIX
    )
}

fn ltl_order_customer_visibility_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_CUSTOMER_VISIBILITY_ROUTE_SUFFIX
    )
}

fn ltl_order_customer_quote_expiration_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_CUSTOMER_QUOTE_EXPIRATION_ROUTE_SUFFIX
    )
}

fn ltl_order_customer_quote_refresh_route(order_id: &str) -> String {
    format!(
        "{}/refresh",
        ltl_order_customer_quote_expiration_route(order_id)
    )
}

fn ltl_order_customer_quote_approval_route(order_id: &str) -> String {
    format!(
        "{}/approval",
        ltl_order_customer_quote_expiration_route(order_id)
    )
}

fn ltl_order_quote_conversion_route(quote_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}/convert",
        LTL_ORDER_QUOTE_CONVERSION_ROUTE_SUFFIX,
        quote_id.trim_matches('/')
    )
}

fn ltl_order_customer_approvals_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_CUSTOMER_APPROVALS_ROUTE_SUFFIX
    )
}

fn ltl_order_customer_approval_decision_route(order_id: &str, approval_id: &str) -> String {
    format!(
        "{}/{}/decision",
        ltl_order_customer_approvals_route(order_id),
        approval_id.trim_matches('/')
    )
}

fn ltl_order_manual_quotes_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_MANUAL_QUOTES_ROUTE_SUFFIX
    )
}

fn ltl_order_manual_quote_selection_route(order_id: &str, manual_quote_id: &str) -> String {
    format!(
        "{}/{}/select",
        ltl_order_manual_quotes_route(order_id),
        manual_quote_id.trim_matches('/')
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

fn ltl_order_billing_readiness_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_BILLING_READINESS_ROUTE_SUFFIX
    )
}

fn ltl_order_billing_handoff_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_BILLING_HANDOFF_ROUTE_SUFFIX
    )
}

fn ltl_order_third_party_billing_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_THIRD_PARTY_BILLING_ROUTE_SUFFIX
    )
}

fn ltl_order_third_party_billing_validation_route(order_id: &str) -> String {
    format!("{}/validate", ltl_order_third_party_billing_route(order_id))
}

fn ltl_order_carrier_invoice_audit_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_CARRIER_INVOICE_AUDIT_ROUTE_SUFFIX
    )
}

fn ltl_order_overcharge_disputes_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_OVERCHARGE_DISPUTES_ROUTE_SUFFIX
    )
}

fn ltl_order_overcharge_dispute_route(order_id: &str, dispute_id: &str) -> String {
    format!(
        "{}/{}",
        ltl_order_overcharge_disputes_route(order_id),
        dispute_id.trim_matches('/')
    )
}

fn ltl_order_customer_rebills_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_CUSTOMER_REBILLS_ROUTE_SUFFIX
    )
}

fn ltl_order_customer_rebill_approval_route(order_id: &str, rebill_id: &str) -> String {
    format!(
        "{}/{}/approval",
        ltl_order_customer_rebills_route(order_id),
        rebill_id.trim_matches('/')
    )
}

fn ltl_order_insurance_liability_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_INSURANCE_LIABILITY_ROUTE_SUFFIX
    )
}

fn ltl_order_insurance_liability_approval_route(order_id: &str) -> String {
    format!("{}/approval", ltl_order_insurance_liability_route(order_id))
}

fn ltl_order_high_value_controls_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_HIGH_VALUE_CONTROLS_ROUTE_SUFFIX
    )
}

fn ltl_order_high_value_controls_approval_route(order_id: &str) -> String {
    format!("{}/approval", ltl_order_high_value_controls_route(order_id))
}

fn ltl_order_delivery_receipts_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_DELIVERY_RECEIPTS_ROUTE_SUFFIX
    )
}

fn ltl_order_delivery_receipt_review_route(order_id: &str, receipt_id: &str) -> String {
    format!(
        "{}/{}/review",
        ltl_order_delivery_receipts_route(order_id),
        receipt_id.trim_matches('/')
    )
}

fn ltl_order_osd_details_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_OSD_DETAILS_ROUTE_SUFFIX
    )
}

fn ltl_order_osd_claim_link_route(order_id: &str, osd_id: &str) -> String {
    format!(
        "{}/{}/claim-link",
        ltl_order_osd_details_route(order_id),
        osd_id.trim_matches('/')
    )
}

fn ltl_order_reweigh_reclass_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_REWEIGH_RECLASS_ROUTE_SUFFIX
    )
}

fn ltl_order_reweigh_reclass_decision_route(order_id: &str, change_id: &str) -> String {
    format!(
        "{}/{}/decision",
        ltl_order_reweigh_reclass_route(order_id),
        change_id.trim_matches('/')
    )
}

fn ltl_order_claims_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_CLAIMS_ROUTE_SUFFIX
    )
}

fn ltl_order_claim_route(order_id: &str, claim_id: &str) -> String {
    format!(
        "{}/{}",
        ltl_order_claims_route(order_id),
        claim_id.trim_matches('/')
    )
}

fn ltl_order_claim_documents_route(order_id: &str, claim_id: &str) -> String {
    format!("{}/documents", ltl_order_claim_route(order_id, claim_id))
}

fn ltl_order_margin_controls_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_MARGIN_CONTROLS_ROUTE_SUFFIX
    )
}

fn ltl_order_margin_approval_route(order_id: &str) -> String {
    format!("{}/approval", ltl_order_margin_controls_route(order_id))
}

fn ltl_order_export_route() -> String {
    format!("/api/ltl/orders/{LTL_ORDER_EXPORT_ROUTE_SUFFIX}")
}

fn ltl_order_reports_route() -> String {
    format!("/api/ltl/orders/{LTL_ORDER_REPORTS_ROUTE_SUFFIX}")
}

fn ltl_order_report_export_route(report_id: &str) -> String {
    format!(
        "{}/{}/export",
        ltl_order_reports_route(),
        report_id.trim_matches('/')
    )
}

fn ltl_order_cancel_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_CANCEL_ROUTE_SUFFIX
    )
}

fn ltl_order_delete_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_DELETE_ROUTE_SUFFIX
    )
}

fn ltl_order_lifecycle_transition_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_LIFECYCLE_TRANSITIONS_ROUTE_SUFFIX
    )
}

fn ltl_order_accessorial_evidence_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_ACCESSORIAL_EVIDENCE_ROUTE_SUFFIX
    )
}

fn ltl_order_audit_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_AUDIT_ROUTE_SUFFIX
    )
}

fn ltl_order_audit_export_route(order_id: &str) -> String {
    format!("{}/export", ltl_order_audit_route(order_id))
}

fn ltl_order_saved_views_route() -> String {
    format!("/api/ltl/orders/{LTL_ORDER_SAVED_VIEWS_ROUTE_SUFFIX}")
}

fn ltl_order_saved_view_route(view_id: &str) -> String {
    format!(
        "{}/{}",
        ltl_order_saved_views_route(),
        view_id.trim_matches('/')
    )
}

fn ltl_order_bulk_actions_route() -> String {
    format!("/api/ltl/orders/{LTL_ORDER_BULK_ROUTE_SUFFIX}")
}

fn ltl_order_bulk_export_route() -> String {
    format!("/api/ltl/orders/{LTL_ORDER_BULK_EXPORT_ROUTE_SUFFIX}")
}

fn ltl_order_bulk_print_route() -> String {
    format!("/api/ltl/orders/{LTL_ORDER_BULK_PRINT_ROUTE_SUFFIX}")
}

fn ltl_order_terminal_history_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_TERMINAL_HISTORY_ROUTE_SUFFIX
    )
}

fn ltl_order_terminal_holds_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_TERMINAL_HOLDS_ROUTE_SUFFIX
    )
}

fn ltl_order_terminal_hold_release_route(order_id: &str, hold_id: &str) -> String {
    format!(
        "{}/{}/release",
        ltl_order_terminal_holds_route(order_id),
        hold_id.trim_matches('/')
    )
}

fn ltl_order_blind_shipment_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_BLIND_SHIPMENT_ROUTE_SUFFIX
    )
}

fn ltl_order_blind_shipment_documents_route(order_id: &str) -> String {
    format!("{}/documents", ltl_order_blind_shipment_route(order_id))
}

fn ltl_order_interline_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_INTERLINE_ROUTE_SUFFIX
    )
}

fn ltl_order_interline_handoff_route(order_id: &str, interline_id: &str) -> String {
    format!(
        "{}/{}/handoff",
        ltl_order_interline_route(order_id),
        interline_id.trim_matches('/')
    )
}

fn ltl_order_pickup_schedule_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_PICKUP_SCHEDULE_ROUTE_SUFFIX
    )
}

fn ltl_order_pickup_manifests_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_PICKUP_MANIFESTS_ROUTE_SUFFIX
    )
}

fn ltl_order_pickup_manifest_release_route(order_id: &str, manifest_id: &str) -> String {
    format!(
        "{}/{}/release",
        ltl_order_pickup_manifests_route(order_id),
        manifest_id.trim_matches('/')
    )
}

fn ltl_order_pickup_signoffs_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_PICKUP_SIGNOFFS_ROUTE_SUFFIX
    )
}

fn ltl_order_pickup_signoff_discrepancy_route(order_id: &str, signoff_id: &str) -> String {
    format!(
        "{}/{}/discrepancy",
        ltl_order_pickup_signoffs_route(order_id),
        signoff_id.trim_matches('/')
    )
}

fn ltl_order_dock_events_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_DOCK_EVENTS_ROUTE_SUFFIX
    )
}

fn ltl_order_dock_event_exception_route(order_id: &str, event_id: &str) -> String {
    format!(
        "{}/{}/exception",
        ltl_order_dock_events_route(order_id),
        event_id.trim_matches('/')
    )
}

fn ltl_order_crossdock_pool_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_CROSSDOCK_POOL_ROUTE_SUFFIX
    )
}

fn ltl_order_crossdock_pool_handoff_route(order_id: &str, pool_event_id: &str) -> String {
    format!(
        "{}/{}/handoff",
        ltl_order_crossdock_pool_route(order_id),
        pool_event_id.trim_matches('/')
    )
}

fn ltl_order_final_mile_handoffs_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_FINAL_MILE_HANDOFFS_ROUTE_SUFFIX
    )
}

fn ltl_order_final_mile_handoff_status_route(order_id: &str, handoff_id: &str) -> String {
    format!(
        "{}/{}/status",
        ltl_order_final_mile_handoffs_route(order_id),
        handoff_id.trim_matches('/')
    )
}

fn ltl_order_partial_deliveries_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_PARTIAL_DELIVERIES_ROUTE_SUFFIX
    )
}

fn ltl_order_partial_delivery_followup_route(order_id: &str, partial_id: &str) -> String {
    format!(
        "{}/{}/follow-up",
        ltl_order_partial_deliveries_route(order_id),
        partial_id.trim_matches('/')
    )
}

fn ltl_order_refused_deliveries_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_REFUSED_DELIVERIES_ROUTE_SUFFIX
    )
}

fn ltl_order_refused_delivery_disposition_route(order_id: &str, refusal_id: &str) -> String {
    format!(
        "{}/{}/disposition",
        ltl_order_refused_deliveries_route(order_id),
        refusal_id.trim_matches('/')
    )
}

fn ltl_order_redeliveries_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_REDELIVERIES_ROUTE_SUFFIX
    )
}

fn ltl_order_redelivery_outcome_route(order_id: &str, redelivery_id: &str) -> String {
    format!(
        "{}/{}/outcome",
        ltl_order_redeliveries_route(order_id),
        redelivery_id.trim_matches('/')
    )
}

fn ltl_order_storage_charges_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_STORAGE_CHARGES_ROUTE_SUFFIX
    )
}

fn ltl_order_storage_charge_dispute_route(order_id: &str, storage_id: &str) -> String {
    format!(
        "{}/{}/dispute",
        ltl_order_storage_charges_route(order_id),
        storage_id.trim_matches('/')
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

fn ltl_order_service_calendar_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_SERVICE_CALENDAR_ROUTE_SUFFIX
    )
}

fn ltl_order_service_calendar_validation_route(order_id: &str) -> String {
    format!("{}/validate", ltl_order_service_calendar_route(order_id))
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

fn ltl_permission_gates() -> &'static [LtlPermissionGate] {
    LTL_PERMISSION_GATES
}

fn ltl_permission_gate(action: &str) -> Option<LtlPermissionGate> {
    ltl_permission_gates()
        .iter()
        .copied()
        .find(|gate| gate.action == action.trim())
}

fn ltl_has_permission(permissions: &[&str], permission: &str) -> bool {
    permissions
        .iter()
        .any(|candidate| candidate.trim() == permission.trim())
}

fn ltl_action_allowed(action: &str, permissions: &[&str]) -> bool {
    if ltl_has_permission(permissions, "ltl.orders.admin")
        || ltl_has_permission(permissions, "search.admin")
    {
        return true;
    }
    let Some(gate) = ltl_permission_gate(action) else {
        return false;
    };
    ltl_has_permission(permissions, gate.primary)
        || gate
            .legacy
            .is_some_and(|legacy| ltl_has_permission(permissions, legacy))
}

fn ltl_permission_error(action: &str) -> &'static str {
    ltl_permission_gate(action)
        .map(|gate| gate.error)
        .unwrap_or("ltl_permission_action_unknown")
}

fn ltl_require_permission(action: &str, permissions: &[&str]) -> Result<(), &'static str> {
    if ltl_action_allowed(action, permissions) {
        Ok(())
    } else {
        Err(ltl_permission_error(action))
    }
}

fn ltl_operator_action_allowed(action: &str, permissions: &[&str]) -> bool {
    if ltl_has_permission(permissions, "ltl.orders.admin")
        || ltl_has_permission(permissions, "search.admin")
    {
        return true;
    }
    match action.trim() {
        "manual_quote" => ltl_has_permission(permissions, "ltl.orders.rate"),
        "select_carrier" => ltl_has_permission(permissions, "ltl.orders.select_carrier"),
        "create_tender" => ltl_has_permission(permissions, "ltl.orders.tender"),
        "schedule_appointment" => ltl_has_permission(permissions, "ltl.orders.appointments"),
        "add_tracking_event" => ltl_has_permission(permissions, "ltl.orders.tracking"),
        "generate_document" | "generate_label" => {
            ltl_has_permission(permissions, "ltl.orders.documents")
                || ltl_has_permission(permissions, "search.documents")
        }
        "review_billing_readiness" => ltl_has_permission(permissions, "ltl.orders.billing"),
        "review_audit" => ltl_has_permission(permissions, "ltl.orders.audit"),
        _ => false,
    }
}

fn ltl_operator_action_idempotency(action: &str, order: &LtlOrderApiRow) -> String {
    format!(
        "ltl-action:{}:{}:{}",
        ltl_idempotency_token(action),
        ltl_idempotency_token(&order.id),
        ltl_idempotency_token(&order.updated_at)
    )
}

fn ltl_operator_action_request(
    order: &LtlOrderApiRow,
    action: &str,
    label: &str,
    method: &str,
    route: String,
    payload: serde_json::Value,
    success_message: &str,
) -> LtlOperatorActionRequest {
    LtlOperatorActionRequest {
        action: action.to_string(),
        label: label.to_string(),
        method: method.to_string(),
        route,
        payload,
        csrf_header: Some("x-sabertms-csrf".to_string()),
        csrf_token: Some("ltl-orders.v1".to_string()),
        idempotency_key: Some(ltl_operator_action_idempotency(action, order)),
        success_message: success_message.to_string(),
    }
}

fn ltl_operator_action_workflow_requests(order: &LtlOrderApiRow) -> Vec<LtlOperatorActionRequest> {
    let carrier_name = order
        .carrier_name
        .clone()
        .filter(|carrier| !carrier.trim().is_empty())
        .unwrap_or_else(|| "Manual carrier".to_string());
    let appointment_at = order
        .pickup_at
        .clone()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "2026-06-01T12:00:00Z".to_string());
    let weight_lbs = order
        .total_weight_lbs
        .trim()
        .parse::<i64>()
        .unwrap_or_default()
        .max(0);
    let linehaul_cents = (weight_lbs * 35).max(0);
    let customer_revenue_cents = linehaul_cents + 15000;

    vec![
        ltl_operator_action_request(
            order,
            "manual_quote",
            "Add manual quote",
            "POST",
            ltl_order_manual_quotes_route(&order.id),
            serde_json::json!({
                "carrier_name": carrier_name,
                "service_level": "Standard LTL",
                "linehaul_cents": linehaul_cents,
                "fuel_cents": 0,
                "accessorial_cents": 0,
                "customer_revenue_cents": customer_revenue_cents,
                "expires_at": null,
                "transit_days": null,
                "notes": "Operator-entered local quote"
            }),
            "Manual quote recorded.",
        ),
        ltl_operator_action_request(
            order,
            "select_carrier",
            "Select carrier",
            "POST",
            ltl_order_carrier_selection_route(&order.id),
            serde_json::json!({
                "carrier_name": carrier_name,
                "manual_override": false,
                "reason": "Selected from LTL order desk"
            }),
            "Carrier selection recorded.",
        ),
        ltl_operator_action_request(
            order,
            "create_tender",
            "Create tender",
            "POST",
            ltl_order_tender_route(&order.id),
            serde_json::json!({
                "provider": "local_recorded",
                "tender_state": "pending",
                "reason": "Created from LTL order desk"
            }),
            "Tender created.",
        ),
        ltl_operator_action_request(
            order,
            "schedule_appointment",
            "Schedule appointment",
            "POST",
            ltl_order_appointments_route(&order.id),
            serde_json::json!({
                "appointment_type": "pickup",
                "appointment_at": appointment_at,
                "appointment_window_start": null,
                "appointment_window_end": null,
                "contact_name": order.shipper_name,
                "contact_phone": null,
                "confirmation_number": null,
                "timezone": "America/New_York",
                "notes": "Scheduled from LTL order desk"
            }),
            "Appointment scheduled.",
        ),
        ltl_operator_action_request(
            order,
            "add_tracking_event",
            "Add tracking event",
            "POST",
            ltl_order_tracking_events_route(&order.id),
            serde_json::json!({
                "event_type": "in_transit",
                "source": "operator",
                "event_at": "2026-06-01T12:00:00Z",
                "notes": "Operator tracking update",
                "location_name": order.origin_name,
                "city": order.origin_city,
                "state": order.origin_state,
                "correlation_id": ltl_operator_action_idempotency("add_tracking_event", order)
            }),
            "Tracking event recorded.",
        ),
        ltl_operator_action_request(
            order,
            "generate_document",
            "Generate BOL",
            "POST",
            ltl_order_document_generation_route(&order.id),
            serde_json::json!({
                "document_type": "bol",
                "file_name": format!("{}-bol.pdf", order.order_number),
                "document_state": "generated"
            }),
            "BOL generated.",
        ),
        ltl_operator_action_request(
            order,
            "generate_label",
            "Generate label",
            "POST",
            ltl_order_labels_route(&order.id),
            serde_json::json!({
                "document_type": "shipping_label",
                "file_name": format!("{}-label.pdf", order.order_number),
                "document_state": "generated"
            }),
            "Shipping label generated.",
        ),
        ltl_operator_action_request(
            order,
            "review_billing_readiness",
            "Review billing",
            "OPEN",
            ltl_order_billing_readiness_route(&order.id),
            serde_json::json!({
                "review": "billing_readiness",
                "order_id": order.id
            }),
            "Billing readiness loaded.",
        ),
        ltl_operator_action_request(
            order,
            "review_audit",
            "Review audit",
            "OPEN",
            ltl_order_audit_route(&order.id),
            serde_json::json!({
                "review": "audit",
                "order_id": order.id
            }),
            "Audit trail loaded.",
        ),
    ]
}

fn ltl_permission_route(action: &str) -> Option<&'static str> {
    ltl_permission_gate(action).map(|gate| gate.route)
}

fn ltl_visible_actions(permissions: &[&str]) -> Vec<&'static str> {
    ltl_permission_gates()
        .iter()
        .filter(|gate| ltl_action_allowed(gate.action, permissions))
        .map(|gate| gate.action)
        .collect()
}

fn ltl_lifecycle_statuses() -> Vec<&'static str> {
    vec![
        "draft",
        "rated",
        "tendered",
        "pickup_scheduled",
        "picked_up",
        "in_transit",
        "delivered",
        "billed",
        "closed",
        "canceled",
    ]
}

fn ltl_lifecycle_next_statuses(status: &str) -> Vec<&'static str> {
    match status.trim() {
        "draft" => vec!["rated", "canceled"],
        "rated" => vec!["tendered", "canceled"],
        "tendered" => vec!["pickup_scheduled", "canceled"],
        "pickup_scheduled" => vec!["picked_up", "canceled"],
        "picked_up" => vec!["in_transit", "canceled"],
        "in_transit" => vec!["delivered", "canceled"],
        "delivered" => vec!["billed", "canceled"],
        "billed" => vec!["closed"],
        "closed" | "canceled" => Vec::new(),
        _ => Vec::new(),
    }
}

fn ltl_lifecycle_transition_allowed(current_status: &str, next_status: &str) -> bool {
    let next_status = next_status.trim();
    ltl_lifecycle_next_statuses(current_status)
        .iter()
        .any(|status| *status == next_status)
}

fn ltl_apply_lifecycle_transition(
    request: &LtlLifecycleTransitionRequest,
) -> Result<LtlLifecycleTransition, &'static str> {
    let order_id = request.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_lifecycle_order_required");
    }
    let current_status = request.current_status.trim();
    let next_status = request.next_status.trim();
    if !ltl_lifecycle_statuses().contains(&current_status) {
        return Err("ltl_lifecycle_status_invalid");
    }
    if !ltl_lifecycle_statuses().contains(&next_status) {
        return Err("ltl_lifecycle_status_invalid");
    }
    if !ltl_lifecycle_transition_allowed(current_status, next_status) {
        return Err("ltl_lifecycle_transition_invalid");
    }
    let actor = request.actor.trim();
    if actor.is_empty() {
        return Err("ltl_lifecycle_actor_required");
    }
    let occurred_at = request.occurred_at.trim();
    if occurred_at.is_empty() {
        return Err("ltl_lifecycle_occurred_at_required");
    }
    let correlation_id = request.correlation_id.trim();
    if correlation_id.is_empty() {
        return Err("ltl_lifecycle_correlation_required");
    }

    Ok(LtlLifecycleTransition {
        order_id: order_id.to_string(),
        previous_status: current_status.to_string(),
        status: next_status.to_string(),
        actor: actor.to_string(),
        reason: request
            .reason
            .as_deref()
            .map(str::trim)
            .filter(|reason| !reason.is_empty())
            .map(str::to_string),
        occurred_at: occurred_at.to_string(),
        correlation_id: correlation_id.to_string(),
        route: ltl_order_lifecycle_transition_route(order_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_lifecycle_transition_audit_event(transition: &LtlLifecycleTransition) -> String {
    format!(
        "ltl_lifecycle_transition:{}:{}->{}:{}:{}",
        transition.order_id,
        transition.previous_status,
        transition.status,
        transition.actor,
        transition.correlation_id
    )
}

fn ltl_cancellation_stage(status: &str) -> Option<LtlCancellationStage> {
    match status.trim() {
        "draft" | "rated" => Some(LtlCancellationStage::BeforeTender),
        "tendered" => Some(LtlCancellationStage::AfterTender),
        "pickup_scheduled" => Some(LtlCancellationStage::AfterPickupRequest),
        "picked_up" | "in_transit" | "delivered" => Some(LtlCancellationStage::AfterPickup),
        _ => None,
    }
}

fn ltl_cancellation_requires_carrier(stage: LtlCancellationStage) -> bool {
    matches!(
        stage,
        LtlCancellationStage::AfterTender
            | LtlCancellationStage::AfterPickupRequest
            | LtlCancellationStage::AfterPickup
    )
}

fn ltl_cancellation_notification_state(stage: LtlCancellationStage) -> &'static str {
    match stage {
        LtlCancellationStage::BeforeTender => "not_required",
        LtlCancellationStage::AfterTender => "required",
        LtlCancellationStage::AfterPickupRequest => "pickup_cancellation_required",
        LtlCancellationStage::AfterPickup => "return_or_terminal_disposition_required",
    }
}

fn ltl_cancel_order(
    request: &LtlCancellationRequest,
) -> Result<LtlCancellationResult, &'static str> {
    let order_id = request.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_cancellation_order_required");
    }
    let stage =
        ltl_cancellation_stage(&request.current_status).ok_or("ltl_cancellation_status_invalid")?;
    let reason_code = request.reason_code.trim();
    if reason_code.is_empty() {
        return Err("ltl_cancellation_reason_required");
    }
    let reason_note = request.reason_note.trim();
    if reason_note.is_empty() {
        return Err("ltl_cancellation_reason_required");
    }
    let actor = request.actor.trim();
    if actor.is_empty() {
        return Err("ltl_cancellation_actor_required");
    }
    let occurred_at = request.occurred_at.trim();
    if occurred_at.is_empty() {
        return Err("ltl_cancellation_occurred_at_required");
    }
    let correlation_id = request.correlation_id.trim();
    if correlation_id.is_empty() {
        return Err("ltl_cancellation_correlation_required");
    }
    let carrier = request
        .carrier
        .as_deref()
        .map(str::trim)
        .filter(|carrier| !carrier.is_empty());
    if ltl_cancellation_requires_carrier(stage) && carrier.is_none() {
        return Err("ltl_cancellation_carrier_required");
    }
    let tender_id = request
        .tender_id
        .as_deref()
        .map(str::trim)
        .filter(|tender_id| !tender_id.is_empty());
    if matches!(
        stage,
        LtlCancellationStage::AfterTender
            | LtlCancellationStage::AfterPickupRequest
            | LtlCancellationStage::AfterPickup
    ) && tender_id.is_none()
    {
        return Err("ltl_cancellation_tender_required");
    }
    let pickup_confirmation = request
        .pickup_confirmation
        .as_deref()
        .map(str::trim)
        .filter(|pickup_confirmation| !pickup_confirmation.is_empty());
    if matches!(
        stage,
        LtlCancellationStage::AfterPickupRequest | LtlCancellationStage::AfterPickup
    ) && pickup_confirmation.is_none()
    {
        return Err("ltl_cancellation_pickup_confirmation_required");
    }
    if matches!(stage, LtlCancellationStage::AfterPickup) && !request.return_required {
        return Err("ltl_cancellation_return_required");
    }

    Ok(LtlCancellationResult {
        order_id: order_id.to_string(),
        previous_status: request.current_status.trim().to_string(),
        status: "canceled".to_string(),
        stage,
        reason_code: reason_code.to_string(),
        reason_note: reason_note.to_string(),
        actor: actor.to_string(),
        occurred_at: occurred_at.to_string(),
        correlation_id: correlation_id.to_string(),
        carrier: carrier.map(str::to_string),
        tender_id: tender_id.map(str::to_string),
        pickup_confirmation: pickup_confirmation.map(str::to_string),
        carrier_notification_state: ltl_cancellation_notification_state(stage).to_string(),
        return_required: request.return_required,
        route: ltl_order_cancel_route(order_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_cancellation_audit_event(result: &LtlCancellationResult) -> String {
    format!(
        "ltl_cancellation:{}:{}:{}:{}:{}:{}",
        result.order_id,
        result.stage.as_str(),
        result.reason_code,
        result.carrier_notification_state,
        result.actor,
        result.correlation_id
    )
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlInspectorPanelOrder {
    order_id: String,
    order_number: String,
    status: String,
    customer: String,
    carrier: String,
    service_level: String,
    pro_number: String,
    pieces: i32,
    weight_lbs: i32,
    freight_class: String,
    rate_id: String,
    rate_total_cents: i64,
    tracking_event_count: usize,
    last_tracking_event: String,
    document_count: usize,
    missing_documents: Vec<String>,
    billing_state: String,
    exception_count: usize,
    claim_count: usize,
    audit_route: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlInspectorPanelSection {
    section_key: String,
    label: String,
    rows: Vec<String>,
    actions: Vec<LtlInspectorPanelAction>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlInspectorPanelAction {
    action: String,
    route: String,
    allowed: bool,
}

fn ltl_inspector_panel_actions(permissions: &[&str]) -> Vec<LtlInspectorPanelAction> {
    [
        "view",
        "generate_documents",
        "approve_billing",
        "manage_claims",
        "export",
    ]
    .iter()
    .filter_map(|action| {
        ltl_permission_gate(action).map(|gate| LtlInspectorPanelAction {
            action: gate.action.to_string(),
            route: gate.route.to_string(),
            allowed: ltl_action_allowed(gate.action, permissions),
        })
    })
    .collect()
}

fn ltl_inspector_panel_section(
    section_key: &str,
    label: &str,
    rows: Vec<String>,
    actions: Vec<LtlInspectorPanelAction>,
) -> LtlInspectorPanelSection {
    LtlInspectorPanelSection {
        section_key: section_key.to_string(),
        label: label.to_string(),
        rows,
        actions,
    }
}

fn ltl_inspector_panel_sections(
    order: Option<&LtlInspectorPanelOrder>,
    permissions: &[&str],
) -> Vec<LtlInspectorPanelSection> {
    let Some(order) = order else {
        return Vec::new();
    };
    let actions = ltl_inspector_panel_actions(permissions);
    let action_for = |name: &str| {
        actions
            .iter()
            .filter(|action| action.action == name)
            .cloned()
            .collect::<Vec<_>>()
    };

    vec![
        ltl_inspector_panel_section(
            "summary",
            "Summary",
            vec![
                order.order_number.clone(),
                order.status.clone(),
                order.customer.clone(),
                order.carrier.clone(),
                order.service_level.clone(),
                order.pro_number.clone(),
            ],
            action_for("view"),
        ),
        ltl_inspector_panel_section(
            "freight",
            "Freight",
            vec![
                format!("{} pieces", order.pieces),
                format!("{} lb", order.weight_lbs),
                format!("Class {}", order.freight_class),
            ],
            Vec::new(),
        ),
        ltl_inspector_panel_section(
            "rates",
            "Rates",
            vec![
                order.rate_id.clone(),
                format!("${:.2}", order.rate_total_cents as f64 / 100.0),
            ],
            Vec::new(),
        ),
        ltl_inspector_panel_section(
            "tracking",
            "Tracking",
            vec![
                format!("{} events", order.tracking_event_count),
                order.last_tracking_event.clone(),
            ],
            Vec::new(),
        ),
        ltl_inspector_panel_section(
            "documents",
            "Documents",
            vec![
                format!("{} documents", order.document_count),
                ltl_inspector_missing_documents_label(&order.missing_documents),
            ],
            action_for("generate_documents"),
        ),
        ltl_inspector_panel_section(
            "billing",
            "Billing",
            vec![order.billing_state.clone()],
            action_for("approve_billing"),
        ),
        ltl_inspector_panel_section(
            "exceptions",
            "Exceptions",
            vec![format!("{} exceptions", order.exception_count)],
            Vec::new(),
        ),
        ltl_inspector_panel_section(
            "claims",
            "Claims",
            vec![format!("{} claims", order.claim_count)],
            action_for("manage_claims"),
        ),
        ltl_inspector_panel_section(
            "audit",
            "Audit",
            vec![order.audit_route.clone()],
            action_for("export"),
        ),
    ]
}

fn ltl_inspector_missing_documents_label(missing_documents: &[String]) -> String {
    if missing_documents.is_empty() {
        "Missing: none".to_string()
    } else {
        format!("Missing: {}", missing_documents.join(", "))
    }
}

fn ltl_inspector_panel_contains_placeholder(sections: &[LtlInspectorPanelSection]) -> bool {
    sections.iter().any(|section| {
        section.rows.iter().any(|row| {
            let token = row.to_ascii_lowercase();
            token.contains("placeholder")
                || token.contains("demo")
                || token.contains("no selection")
        })
    })
}

fn ltl_order_test_coverage_domains() -> Vec<&'static str> {
    vec![
        "frontend",
        "inspector_panel",
        "backend",
        "middleware",
        "permission",
        "validation",
        "lifecycle",
        "cancellation",
        "route_contract",
        "rating",
        "rate_expiration",
        "dimensional_rating",
        "linear_feet",
        "volume_quote",
        "guaranteed_service",
        "lane_reliability",
        "kpis",
        "customer_sla",
        "carrier_scorecard",
        "data_import",
        "export_reporting",
        "observability",
        "customer_routing_constraints",
        "carrier_credentials",
        "label_format",
        "freight_hierarchy",
        "hazmat_documentation",
        "temperature_protection",
        "temperature_embargo",
        "provider_integrations",
        "customer_quote_expiration",
        "quote_conversion",
        "customer_approval",
        "manual_quote",
        "appointment_management",
        "tendering",
        "exception",
        "billing",
        "audit",
        "freight_class",
        "nmfc",
        "accessorials",
        "pickup_scheduling",
        "pickup_manifest",
        "driver_pickup_signoff",
        "dock_warehouse",
        "crossdock_pool",
        "final_mile_handoff",
        "partial_delivery",
        "refused_delivery",
        "redelivery",
        "storage_charges",
        "service_calendar",
        "tracking",
        "terminal_hold",
        "blind_shipment",
        "third_party_billing",
        "carrier_invoice_audit",
        "overcharge_dispute",
        "customer_rebill",
        "insurance_liability",
        "high_value_controls",
        "delivery_receipt",
        "osd_detail",
        "reweigh",
        "reclass",
        "claims",
    ]
}

fn ltl_order_test_route_contracts() -> Vec<LtlRouteContract> {
    vec![
        LtlRouteContract {
            domain: "frontend",
            route: "/ltl-orders",
            methods: &["BROWSER"],
            permission: "ltl.orders.view",
            request_fields: "q,order,load,customer,shipper,consignee,carrier,pro,bol,po,date,status,exception,billing_state,sort",
            response_fields: "order_columns,sort_headers,filter_state,saved_views,bulk_actions,inspector_state",
            stable_errors: "ltl_filter_date_invalid,ltl_filter_status_invalid,ltl_filter_exception_invalid,ltl_filter_billing_state_invalid,ltl_filter_sort_invalid",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "inspector_panel",
            route: "/ltl-orders",
            methods: &["BROWSER"],
            permission: "ltl.orders.view,ltl.orders.documents,ltl.orders.billing,ltl.orders.claims,ltl.orders.export",
            request_fields: "selected_order_id,permissions,order_row,freight,rates,tracking,documents,billing,exceptions,claims,audit",
            response_fields: "inspector_sections,summary,freight,rates,tracking,documents,billing,exceptions,claims,audit,actions,allowed_routes",
            stable_errors: "ltl_inspector_selection_cleared,ltl_permission_documents_required,ltl_permission_billing_required,ltl_permission_claims_required,ltl_permission_export_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "backend",
            route: "/api/ltl/orders",
            methods: &["GET", "POST"],
            permission: "ltl.orders.view,ltl.orders.create",
            request_fields: "filters,sort,customer,shipper,consignee,pickup_date,delivery_date,freight_lines,accessorials,billing_terms",
            response_fields: "orders,order,filters,sort,result_count",
            stable_errors: "ltl_order_create_not_permitted,ltl_customer_required,ltl_shipper_required,ltl_consignee_required,ltl_cross_company_forbidden",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "middleware",
            route: "/api/ltl/orders/:order_id",
            methods: &["PATCH"],
            permission: "ltl.orders.edit",
            request_fields: "order_id,changed_fields,actor,idempotency_key,csrf_token",
            response_fields: "order,changed_fields,correlation_id",
            stable_errors: "ltl_permission_edit_required,ltl_idempotency_required,ltl_idempotency_conflict,ltl_csrf_required,ltl_cross_company_forbidden",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "permission",
            route: "/api/ltl/orders/export",
            methods: &["GET"],
            permission: "ltl.orders.export,search.export",
            request_fields: "filters,sort,actor",
            response_fields: "export_id,export_state,redaction",
            stable_errors: "ltl_permission_export_required,ltl_export_failed,ltl_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "export_reporting",
            route: "/api/ltl/orders/reports",
            methods: &["GET", "POST"],
            permission: "ltl.orders.export,search.export",
            request_fields: "report_id,company_scope,requested_domains,customer,carrier,lane,terminal,date_from,date_to,format,actor,idempotency_key,csrf_token",
            response_fields: "reports,report,report_id,company_scope,exported_domains,domain_count,filters,format,export_state,redaction,audit_metadata,audit_state",
            stable_errors: "ltl_report_export_permission_required,ltl_report_export_company_scope_required,ltl_report_export_id_required,ltl_report_export_domain_required,ltl_report_export_domain_invalid,ltl_report_export_format_invalid,ltl_report_export_actor_required,ltl_report_export_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "export_reporting",
            route: "/api/ltl/orders/reports/:report_id/export",
            methods: &["POST"],
            permission: "ltl.orders.export,search.export",
            request_fields: "report_id,company_scope,requested_domains,customer,carrier,lane,terminal,date_from,date_to,format,actor,idempotency_key,csrf_token",
            response_fields: "report,report_id,company_scope,exported_domains,domain_count,filters,format,export_state,redaction,audit_metadata,audit_state",
            stable_errors: "ltl_report_export_permission_required,ltl_report_export_company_scope_required,ltl_report_export_id_required,ltl_report_export_domain_required,ltl_report_export_domain_invalid,ltl_report_export_format_invalid,ltl_report_export_actor_required,ltl_report_export_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "observability",
            route: "/api/ltl/orders/rates",
            methods: &["POST"],
            permission: "ltl.orders.view,ltl.orders.rate,ltl.orders.tender,ltl.orders.tracking,ltl.orders.billing,ltl.orders.admin",
            request_fields: "route,operation,company_scope,actor,order_id,correlation_id,result,duration_ms,failure_kind",
            response_fields: "event_name,log_fields,metric_name,latency_metric_name,alert_anchor,alert_threshold,redaction",
            stable_errors: "ltl_observability_company_scope_required,ltl_observability_route_required,ltl_observability_operation_required,ltl_observability_actor_required,ltl_observability_correlation_required,ltl_observability_signal_invalid",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "validation",
            route: "/api/ltl/orders/:order_id/carrier-selection",
            methods: &["POST"],
            permission: "ltl.orders.select_carrier",
            request_fields: "order_id,carrier,reason,quote_id,rate_id,service_level,override_reason,commodity,hazmat,food_grade,temperature_controlled,oversized,high_value,declared_value_cents",
            response_fields: "selection,override_state,restriction_codes,plain_restriction_reason,audit_state",
            stable_errors: "ltl_carrier_selection_rate_required,ltl_carrier_selection_rate_expired,ltl_carrier_selection_override_reason_required,ltl_carrier_selection_commodity_restricted",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "lifecycle",
            route: "/api/ltl/orders/:order_id/lifecycle-transitions",
            methods: &["POST"],
            permission: "ltl.orders.edit,ltl.orders.cancel,ltl.orders.billing",
            request_fields: "order_id,current_status,next_status,actor,reason,occurred_at,correlation_id,idempotency_key,csrf_token",
            response_fields: "order_id,previous_status,status,route,audit_state,occurred_at,correlation_id",
            stable_errors: "ltl_lifecycle_order_required,ltl_lifecycle_status_invalid,ltl_lifecycle_transition_invalid,ltl_lifecycle_actor_required,ltl_lifecycle_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "cancellation",
            route: "/api/ltl/orders/:order_id/cancel",
            methods: &["POST"],
            permission: "ltl.orders.cancel",
            request_fields: "order_id,current_status,reason_code,reason_note,actor,occurred_at,correlation_id,carrier,tender_id,pickup_confirmation,return_required,idempotency_key,csrf_token",
            response_fields: "order_id,previous_status,status,stage,carrier_notification_state,return_required,route,audit_state,correlation_id",
            stable_errors: "ltl_cancellation_order_required,ltl_cancellation_reason_required,ltl_cancellation_status_invalid,ltl_cancellation_carrier_required,ltl_cancellation_tender_required,ltl_cancellation_pickup_confirmation_required,ltl_cancellation_return_required,ltl_cancellation_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "route_contract",
            route: "/api/ltl/orders/bulk",
            methods: &["POST"],
            permission: "ltl.orders.edit,ltl.orders.view,ltl.orders.export,ltl.orders.documents",
            request_fields: "action,order_ids,actor,owner,status,filters,idempotency_key,csrf_token",
            response_fields: "action,total,succeeded,failed,state",
            stable_errors: "ltl_bulk_action_invalid,ltl_bulk_order_required,ltl_bulk_owner_required,ltl_bulk_status_invalid,ltl_bulk_partial_failure",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "rating",
            route: "/api/ltl/orders/rates",
            methods: &["POST"],
            permission: "ltl.orders.rate",
            request_fields: "customer,shipper,consignee,pickup_date,delivery_date,freight_lines,accessorials,billing_terms",
            response_fields: "request_id,state,source_responses,quote_id,rate_id,expires_at",
            stable_errors: "ltl_rating_input_required,ltl_rating_source_unavailable,ltl_rating_provider_failed,ltl_rating_no_rates_available",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "rate_expiration",
            route: "/api/ltl/orders/:order_id/rate-expiration",
            methods: &["GET", "PUT"],
            permission: "ltl.orders.rate,ltl.orders.tender",
            request_fields: "order_id,quote_id,rate_id,rate_expires_at,current_time,freight_changed,pickup_date_changed,accessorials_changed,carrier_changed,quote_expiration_changed,override_stale_or_expired_rate,actor",
            response_fields: "rate_expiration,quote_id,rate_id,rate_state,rerate_state,change_reasons,blockers,can_tender,audit_state",
            stable_errors: "ltl_rate_expiration_order_required,ltl_rate_expiration_quote_required,ltl_rate_expiration_rate_required,ltl_rate_expiration_time_required,ltl_rate_expiration_actor_required,ltl_rate_expiration_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "rate_expiration",
            route: "/api/ltl/orders/:order_id/rate-expiration/rerate",
            methods: &["POST"],
            permission: "ltl.orders.rate",
            request_fields: "order_id,quote_id,rate_id,rate_expires_at,actor,idempotency_key,csrf_token",
            response_fields: "rate_expiration,quote_id,rate_id,rate_expires_at,rate_state,rerate_state,can_tender,audit_state",
            stable_errors: "ltl_rate_expiration_quote_required,ltl_rate_expiration_rate_required,ltl_rate_expiration_time_required,ltl_rate_expiration_actor_required,ltl_rate_rerate_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "dimensional_rating",
            route: "/api/ltl/orders/:order_id/dimensional-rating",
            methods: &["POST"],
            permission: "ltl.orders.rate",
            request_fields: "order_id,pieces,weight_lbs,length_in,width_in,height_in,entered_class,dimensional_factor,actor",
            response_fields: "dimensional_rating,cube_cubic_feet,density_pcf,dimensional_weight_lbs,billable_weight_lbs,suggested_class,class_mismatch,review_code",
            stable_errors: "ltl_dimensional_order_required,ltl_dimensional_pieces_required,ltl_dimensional_weight_required,ltl_dimensional_dimensions_required,ltl_dimensional_factor_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "linear_feet",
            route: "/api/ltl/orders/:order_id/linear-feet",
            methods: &["POST"],
            permission: "ltl.orders.rate",
            request_fields: "order_id,pieces,length_in,width_in,height_in,stackable,actor",
            response_fields: "linear_feet,trailer_width_in,lanes_across,effective_handling_units,volume_quote_required,partial_truckload_required,review_code,rating_label,inspector_row",
            stable_errors: "ltl_linear_feet_order_required,ltl_linear_feet_pieces_required,ltl_linear_feet_dimensions_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "volume_quote",
            route: "/api/ltl/orders/:order_id/volume-quotes",
            methods: &["GET", "POST"],
            permission: "ltl.orders.rate",
            request_fields: "order_id,customer,origin,destination,linear_feet,weight_lbs,freight_class,requested_by,reason",
            response_fields: "volume_quotes,volume_quote,request_state,provider_response_state,approval_state,expires_at",
            stable_errors: "ltl_volume_quote_order_required,ltl_volume_quote_threshold_required,ltl_volume_quote_weight_required,ltl_volume_quote_reason_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "volume_quote",
            route: "/api/ltl/orders/:order_id/volume-quotes/:volume_quote_id/response",
            methods: &["POST"],
            permission: "ltl.orders.rate",
            request_fields: "order_id,volume_quote_id,provider,quoted_rate_cents,expires_at,response_reference,notes",
            response_fields: "volume_quote,provider_response_state,quoted_rate_cents,expires_at,response_reference",
            stable_errors: "ltl_volume_quote_provider_required,ltl_volume_quote_rate_required,ltl_volume_quote_expiration_required,ltl_volume_quote_response_reference_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "volume_quote",
            route: "/api/ltl/orders/:order_id/volume-quotes/:volume_quote_id/decision",
            methods: &["POST"],
            permission: "ltl.orders.rate,ltl.orders.override",
            request_fields: "order_id,volume_quote_id,approval_state,actor",
            response_fields: "volume_quote,approval_state,decision_by",
            stable_errors: "ltl_volume_quote_response_required,ltl_volume_quote_approval_state_invalid,ltl_volume_quote_actor_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "guaranteed_service",
            route: "/api/ltl/orders/:order_id/guaranteed-service",
            methods: &["GET", "POST"],
            permission: "ltl.orders.rate",
            request_fields: "order_id,service_level,pickup_date,requested_delivery_date,delivery_window,base_rate_cents,carrier_supports_guaranteed,lane_allows_guaranteed,delivered_at,actor",
            response_fields: "guaranteed_service,guarantee_type,guaranteed_cost_cents,total_rate_cents,restriction_codes,service_failure_eligible,failure_rule,rating_label",
            stable_errors: "ltl_guaranteed_order_required,ltl_guaranteed_date_required,ltl_guaranteed_service_level_invalid,ltl_guaranteed_delivery_window_required,ltl_guaranteed_base_rate_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "guaranteed_service",
            route: "/api/ltl/orders/:order_id/guaranteed-service/failure",
            methods: &["GET", "POST"],
            permission: "ltl.orders.rate,ltl.orders.claims",
            request_fields: "order_id,service_level,requested_delivery_date,delivery_window,delivered_at,actor",
            response_fields: "service_failure_eligible,failure_rule,credit_state,claim_deadline",
            stable_errors: "ltl_guaranteed_failure_not_eligible,ltl_guaranteed_failure_delivery_required,ltl_guaranteed_failure_actor_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "lane_reliability",
            route: "/api/ltl/orders/:order_id/lane-reliability",
            methods: &["GET"],
            permission: "ltl.orders.rate,ltl.orders.view",
            request_fields: "order_id,carrier,origin,destination,customer,terminal,exception_type,calculation_date",
            response_fields: "lane_reliability,metric_id,carrier,lane,customer,terminal,exception_type,on_time_percent,exception_percent,service_score,calculation_date,source_metrics",
            stable_errors: "ltl_lane_reliability_order_required,ltl_lane_reliability_carrier_required,ltl_lane_reliability_lane_required,ltl_lane_reliability_shipments_required,ltl_lane_reliability_metric_invalid",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "lane_reliability",
            route: "/api/ltl/orders/:order_id/lane-reliability/refresh",
            methods: &["POST"],
            permission: "ltl.orders.rate",
            request_fields: "order_id,carrier,origin,destination,customer,terminal,exception_type,total_shipments,on_time_shipments,exception_shipments,damage_shipments,shortage_shipments,calculation_date,source",
            response_fields: "lane_reliability,service_score,source_metrics,calculation_date,rate_comparison_reliability_score",
            stable_errors: "ltl_lane_reliability_order_required,ltl_lane_reliability_source_required,ltl_lane_reliability_shipments_required,ltl_lane_reliability_metric_invalid",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "kpis",
            route: "/api/ltl/orders/kpis",
            methods: &["GET"],
            permission: "ltl.orders.view,ltl.orders.analytics",
            request_fields: "customer,carrier,lane,terminal,date_from,date_to,calculation_date,source",
            response_fields: "kpis,filters,total_shipments,on_time_pickup_rate,on_time_delivery_rate,claims_ratio,reweigh_rate,reclass_rate,invoice_variance_rate,damage_rate,carrier_scorecard,calculation_date,source,source_metrics,audit_state",
            stable_errors: "ltl_kpi_filter_required,ltl_kpi_date_range_required,ltl_kpi_date_invalid,ltl_kpi_calculation_date_required,ltl_kpi_source_required,ltl_kpi_actor_required,ltl_kpi_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "kpis",
            route: "/api/ltl/orders/kpis/refresh",
            methods: &["POST"],
            permission: "ltl.orders.analytics,ltl.orders.admin",
            request_fields: "customer,carrier,lane,terminal,date_from,date_to,total_shipments,on_time_pickups,on_time_deliveries,claims,reweighs,reclasses,invoice_variances,damaged_shipments,carrier_scorecard,calculation_date,source,actor,idempotency_key,csrf_token",
            response_fields: "kpis,filters,total_shipments,on_time_pickup_rate,on_time_delivery_rate,claims_ratio,reweigh_rate,reclass_rate,invoice_variance_rate,damage_rate,carrier_scorecard,calculation_date,source,source_metrics,audit_state",
            stable_errors: "ltl_kpi_filter_required,ltl_kpi_date_range_required,ltl_kpi_date_invalid,ltl_kpi_shipments_required,ltl_kpi_metric_invalid,ltl_kpi_calculation_date_required,ltl_kpi_source_required,ltl_kpi_actor_required,ltl_kpi_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "customer_sla",
            route: "/api/ltl/orders/:order_id/sla-rules",
            methods: &["GET", "POST"],
            permission: "ltl.orders.view,ltl.orders.analytics,ltl.orders.billing",
            request_fields: "order_id,rule_id,customer,lane,service_level,accessorials,delivery_requirement,pickup_due_at,delivery_due_at,calculation_date,source,actor,idempotency_key,csrf_token",
            response_fields: "sla_rules,sla_classification,rule_id,customer,lane,service_level,matched_accessorials,delivery_requirement,pickup_sla_state,delivery_sla_state,saved_view,alert_state,billing_readiness_state,blockers,calculation_date,source,audit_state",
            stable_errors: "ltl_customer_sla_order_required,ltl_customer_sla_rule_required,ltl_customer_sla_customer_required,ltl_customer_sla_lane_required,ltl_customer_sla_service_level_required,ltl_customer_sla_accessorial_required,ltl_customer_sla_delivery_requirement_required,ltl_customer_sla_pickup_due_required,ltl_customer_sla_delivery_due_required,ltl_customer_sla_calculation_date_required,ltl_customer_sla_source_required,ltl_customer_sla_actor_required,ltl_customer_sla_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "customer_sla",
            route: "/api/ltl/orders/:order_id/sla-rules/classify",
            methods: &["POST"],
            permission: "ltl.orders.analytics,ltl.orders.billing,ltl.orders.admin",
            request_fields: "order_id,rule_id,customer,lane,service_level,accessorials,delivery_requirement,pickup_due_at,delivery_due_at,actual_pickup_at,actual_delivery_at,calculation_date,source,actor,idempotency_key,csrf_token",
            response_fields: "sla_classification,rule_id,customer,lane,service_level,matched_accessorials,delivery_requirement,pickup_sla_state,delivery_sla_state,saved_view,alert_state,billing_readiness_state,blockers,calculation_date,source,audit_state",
            stable_errors: "ltl_customer_sla_order_required,ltl_customer_sla_rule_required,ltl_customer_sla_customer_required,ltl_customer_sla_lane_required,ltl_customer_sla_service_level_required,ltl_customer_sla_accessorial_required,ltl_customer_sla_delivery_requirement_required,ltl_customer_sla_pickup_due_required,ltl_customer_sla_delivery_due_required,ltl_customer_sla_calculation_date_required,ltl_customer_sla_source_required,ltl_customer_sla_actor_required,ltl_customer_sla_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "carrier_scorecard",
            route: "/api/ltl/orders/:order_id/carrier-scorecards",
            methods: &["GET", "POST"],
            permission: "ltl.orders.rate,ltl.orders.analytics,ltl.orders.select_carrier",
            request_fields: "order_id,carrier_id,carrier,price_score,service_score,claims_score,invoice_accuracy_score,exception_score,tracking_quality_score,responsiveness_score,calculation_date,source,actor,idempotency_key,csrf_token",
            response_fields: "carrier_scorecards,carrier_scorecard,carrier_id,carrier,overall_score,price_score,service_score,claims_score,invoice_accuracy_score,exception_score,tracking_quality_score,responsiveness_score,calculation_date,source,source_metrics,rate_comparison_reliability_score,audit_state",
            stable_errors: "ltl_carrier_scorecard_order_required,ltl_carrier_scorecard_id_required,ltl_carrier_scorecard_carrier_required,ltl_carrier_scorecard_metric_invalid,ltl_carrier_scorecard_calculation_date_required,ltl_carrier_scorecard_source_required,ltl_carrier_scorecard_actor_required,ltl_carrier_scorecard_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "carrier_scorecard",
            route: "/api/ltl/orders/:order_id/carrier-scorecards/:carrier_id/refresh",
            methods: &["POST"],
            permission: "ltl.orders.analytics,ltl.orders.rate,ltl.orders.admin",
            request_fields: "order_id,carrier_id,carrier,price_score,service_score,claims_score,invoice_accuracy_score,exception_score,tracking_quality_score,responsiveness_score,calculation_date,source,actor,idempotency_key,csrf_token",
            response_fields: "carrier_scorecard,carrier_id,carrier,overall_score,price_score,service_score,claims_score,invoice_accuracy_score,exception_score,tracking_quality_score,responsiveness_score,calculation_date,source,source_metrics,rate_comparison_reliability_score,audit_state",
            stable_errors: "ltl_carrier_scorecard_order_required,ltl_carrier_scorecard_id_required,ltl_carrier_scorecard_carrier_required,ltl_carrier_scorecard_metric_invalid,ltl_carrier_scorecard_calculation_date_required,ltl_carrier_scorecard_source_required,ltl_carrier_scorecard_actor_required,ltl_carrier_scorecard_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "data_import",
            route: "/api/ltl/orders/imports",
            methods: &["GET", "POST"],
            permission: "ltl.orders.create,ltl.orders.import",
            request_fields: "import_id,source,external_reference,customer,shipper,consignee,freight_summary,accessorials,references,actor,idempotency_key,csrf_token",
            response_fields: "imports,import,import_id,source,external_reference,customer,shipper,consignee,freight_summary,accessorials,accessorial_count,references,reference_count,import_state,review_state,validation_errors,audit_state",
            stable_errors: "ltl_import_id_required,ltl_import_source_invalid,ltl_import_external_reference_required,ltl_import_customer_required,ltl_import_shipper_required,ltl_import_consignee_required,ltl_import_freight_required,ltl_import_accessorial_required,ltl_import_reference_required,ltl_import_actor_required,ltl_import_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "data_import",
            route: "/api/ltl/orders/imports/validate",
            methods: &["POST"],
            permission: "ltl.orders.create,ltl.orders.import",
            request_fields: "import_id,source,external_reference,customer,shipper,consignee,freight_summary,accessorials,references,actor,idempotency_key,csrf_token",
            response_fields: "import,import_id,source,import_state,review_state,validation_errors,accessorial_count,reference_count,audit_state",
            stable_errors: "ltl_import_id_required,ltl_import_source_invalid,ltl_import_external_reference_required,ltl_import_actor_required,ltl_import_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "data_import",
            route: "/api/ltl/orders/imports/:import_id/review",
            methods: &["POST"],
            permission: "ltl.orders.create,ltl.orders.import,ltl.orders.admin",
            request_fields: "import_id,validation_errors,review_owner,review_note,actor,idempotency_key,csrf_token",
            response_fields: "import,import_id,import_state,review_state,validation_errors,review_owner,audit_state",
            stable_errors: "ltl_import_id_required,ltl_import_review_required,ltl_import_actor_required,ltl_import_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "customer_routing_constraints",
            route: "/api/ltl/orders/:order_id/routing-constraints",
            methods: &["GET", "POST"],
            permission: "ltl.orders.routing_constraints,ltl.orders.select_carrier,ltl.orders.override",
            request_fields: "order_id,customer,required_carriers,required_service_levels,required_accounts,required_label_formats,required_documents,override_allowed,carrier,service_level,account,label_format,documents,override_reason",
            response_fields: "routing_constraints,customer,compatible,override_required,override_permitted,blocked_reasons,required_documents,audit_state",
            stable_errors: "ltl_routing_constraints_order_required,ltl_routing_constraints_customer_required,ltl_routing_constraints_carrier_required,ltl_routing_constraints_service_level_required,ltl_routing_constraints_account_required,ltl_routing_constraints_label_required,ltl_routing_constraints_document_required,ltl_routing_constraints_override_required,ltl_routing_constraints_override_not_permitted",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "carrier_credentials",
            route: "/api/ltl/orders/:order_id/carrier-credentials",
            methods: &["GET"],
            permission: "ltl.orders.tender,ltl.orders.view",
            request_fields: "order_id,carrier,account_number,scac,billing_account,last_validated_at",
            response_fields: "carrier_credentials,carrier,account_number,scac,billing_account,health_state,last_validated_at,tender_allowed,blockers",
            stable_errors: "ltl_carrier_credentials_order_required,ltl_carrier_credentials_carrier_required,ltl_carrier_credentials_account_required,ltl_carrier_credentials_scac_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "carrier_credentials",
            route: "/api/ltl/orders/:order_id/carrier-credentials/validate",
            methods: &["POST"],
            permission: "ltl.orders.tender",
            request_fields: "order_id,carrier,account_number,scac,api_credentials_present,billing_account,tender_capable,last_validated_at,actor",
            response_fields: "carrier_credentials,health_state,last_validated_at,tender_allowed,blockers,audit_state",
            stable_errors: "ltl_carrier_credentials_order_required,ltl_carrier_credentials_carrier_required,ltl_carrier_credentials_account_required,ltl_carrier_credentials_invalid,ltl_carrier_credentials_tender_blocked",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "appointment_management",
            route: "/api/ltl/orders/:order_id/appointments",
            methods: &["GET", "POST"],
            permission: "ltl.orders.appointments",
            request_fields: "order_id,appointment_date,appointment_window,contact,confirmation_number,actor",
            response_fields: "appointments,appointment,status,confirmation_number,missed_reason,history",
            stable_errors: "ltl_appointment_order_required,ltl_appointment_date_required,ltl_appointment_window_invalid,ltl_appointment_contact_required,ltl_appointment_actor_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "appointment_management",
            route: "/api/ltl/orders/:order_id/appointments/:appointment_id",
            methods: &["PATCH"],
            permission: "ltl.orders.appointments",
            request_fields: "order_id,appointment_id,appointment_date,appointment_window,contact,actor",
            response_fields: "appointment,status,history",
            stable_errors: "ltl_appointment_not_found,ltl_appointment_date_required,ltl_appointment_window_invalid,ltl_appointment_contact_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "appointment_management",
            route: "/api/ltl/orders/:order_id/appointments/:appointment_id/confirm",
            methods: &["POST"],
            permission: "ltl.orders.appointments",
            request_fields: "order_id,appointment_id,confirmation_number,actor",
            response_fields: "appointment,status,confirmation_number,history",
            stable_errors: "ltl_appointment_confirmation_required,ltl_appointment_actor_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "appointment_management",
            route: "/api/ltl/orders/:order_id/appointments/:appointment_id/cancel",
            methods: &["POST"],
            permission: "ltl.orders.appointments",
            request_fields: "order_id,appointment_id,missed_reason,actor",
            response_fields: "appointment,status,missed_reason,history",
            stable_errors: "ltl_appointment_missed_reason_required,ltl_appointment_actor_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "tendering",
            route: "/api/ltl/orders/:order_id/tenders",
            methods: &["POST"],
            permission: "ltl.orders.tender",
            request_fields: "order_id,carrier,quote_id,rate_id,service_level,actor",
            response_fields: "tender_id,status,confirmation,provider_response,sent_at",
            stable_errors: "ltl_tender_carrier_selection_required,ltl_tender_provider_required,ltl_tender_send_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "exception",
            route: "/api/ltl/orders/:order_id/exceptions",
            methods: &["GET", "POST"],
            permission: "ltl.orders.exceptions",
            request_fields: "order_id,exception_type,owner,reason,severity,carrier,source_event_id,created_at",
            response_fields: "exceptions,exception,lifecycle_state",
            stable_errors: "ltl_exception_type_invalid,ltl_exception_owner_required,ltl_exception_reason_required,ltl_exception_created_at_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "billing",
            route: "/api/ltl/orders/:order_id/billing-readiness",
            methods: &["GET"],
            permission: "ltl.orders.billing,search.accounting",
            request_fields: "order_id,documents,rating,accessorials,reweigh,reclass,customer_billing_rules",
            response_fields: "billing_readiness,state,blockers,checked_items",
            stable_errors: "ltl_billing_order_required,ltl_billing_handoff_blocked,ltl_billing_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "billing",
            route: "/api/ltl/orders/:order_id/billing-handoff",
            methods: &["POST"],
            permission: "ltl.orders.billing,search.accounting",
            request_fields: "order_id,company_scope,actor,idempotency_key,csrf_token,approved_charge_ids,accessorial_ids,carrier_selection_id,document_ids,label_ids,tracking_event_ids,audit_reference_ids,accounting_target",
            response_fields: "handoff_id,order_id,company_scope,handoff_status,accounting_target,evidence_package,evidence_count,redaction,audit_state",
            stable_errors: "ltl_billing_handoff_permission_required,ltl_billing_handoff_blocked,ltl_billing_handoff_csrf_required,ltl_billing_handoff_idempotency_required,ltl_billing_handoff_duplicate,ltl_billing_handoff_charge_required,ltl_billing_handoff_carrier_selection_required,ltl_billing_handoff_document_required,ltl_billing_handoff_label_required,ltl_billing_handoff_tracking_required,ltl_billing_handoff_audit_reference_required,ltl_billing_handoff_accounting_target_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "audit",
            route: "/api/ltl/orders/:order_id/audit",
            methods: &["GET"],
            permission: "ltl.orders.view",
            request_fields: "order_id,operation,actor,correlation_id",
            response_fields: "audit_events,redacted_values",
            stable_errors: "ltl_audit_order_required,ltl_audit_route_required,ltl_audit_operation_invalid,ltl_audit_correlation_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "freight_class",
            route: "/api/ltl/orders",
            methods: &["POST"],
            permission: "ltl.orders.create",
            request_fields: "freight_lines.freight_class,freight_lines.weight,freight_lines.length,freight_lines.width,freight_lines.height",
            response_fields: "order,freight_lines,class_density_review",
            stable_errors: "ltl_freight_line_class_required,ltl_invalid_freight_class,ltl_class_density_mismatch",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "nmfc",
            route: "/api/ltl/orders",
            methods: &["POST"],
            permission: "ltl.orders.create",
            request_fields: "freight_lines.nmfc,freight_lines.commodity",
            response_fields: "order,freight_lines,nmfc_validation",
            stable_errors: "ltl_freight_line_nmfc_required,ltl_invalid_nmfc,ltl_freight_line_commodity_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "accessorials",
            route: "/api/ltl/orders",
            methods: &["POST"],
            permission: "ltl.orders.create",
            request_fields: "accessorials,accessorial_notes",
            response_fields: "order,selected_accessorials,audit_deltas",
            stable_errors: "ltl_invalid_accessorial,ltl_accessorial_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "accessorials",
            route: "/api/ltl/orders/:order_id/accessorial-evidence",
            methods: &["GET", "POST"],
            permission: "ltl.orders.billing,ltl.orders.documents",
            request_fields: "order_id,accessorial_code,document_ids,photo_ids,actor,occurred_at",
            response_fields: "accessorial_evidence,required_codes,missing_evidence_codes,blockers,can_approve_billing,audit_state",
            stable_errors: "ltl_accessorial_evidence_order_required,ltl_accessorial_evidence_code_invalid,ltl_accessorial_evidence_required,ltl_accessorial_evidence_actor_required,ltl_accessorial_evidence_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "pickup_scheduling",
            route: "/api/ltl/orders/:order_id/pickup-schedule",
            methods: &["POST"],
            permission: "ltl.orders.pickup_schedule",
            request_fields: "order_id,carrier,pickup_date,pickup_window,contact,instructions,confirmation_number,actor",
            response_fields: "pickup_schedule,history,confirmation_number",
            stable_errors: "ltl_pickup_carrier_required,ltl_pickup_date_required,ltl_pickup_window_invalid,ltl_pickup_contact_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "pickup_manifest",
            route: "/api/ltl/orders/:order_id/pickup-manifests",
            methods: &["GET", "POST"],
            permission: "ltl.orders.pickup_schedule,ltl.orders.documents",
            request_fields: "manifest_id,carrier,pickup_date,pickup_window,orders,order_id,pro_number,bol_number,pieces,weight_lbs,shipper,consignee,pickup_instructions,actor,generated_at,idempotency_key,csrf_token",
            response_fields: "pickup_manifest,manifest_id,carrier,pickup_date,pickup_window,order_count,total_pieces,total_weight_lbs,orders,release_state,audit_state",
            stable_errors: "ltl_pickup_manifest_id_required,ltl_pickup_manifest_carrier_required,ltl_pickup_manifest_date_required,ltl_pickup_manifest_window_invalid,ltl_pickup_manifest_order_required,ltl_pickup_manifest_pro_required,ltl_pickup_manifest_bol_required,ltl_pickup_manifest_pieces_invalid,ltl_pickup_manifest_weight_invalid,ltl_pickup_manifest_party_required,ltl_pickup_manifest_actor_required,ltl_pickup_manifest_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "pickup_manifest",
            route: "/api/ltl/orders/:order_id/pickup-manifests/:manifest_id/release",
            methods: &["POST"],
            permission: "ltl.orders.pickup_schedule,ltl.orders.documents",
            request_fields: "order_id,manifest_id,released_by,idempotency_key,csrf_token",
            response_fields: "pickup_manifest,manifest_id,release_state,released_by,audit_state",
            stable_errors: "ltl_pickup_manifest_id_required,ltl_pickup_manifest_release_actor_required,ltl_pickup_manifest_release_failed,ltl_pickup_manifest_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "driver_pickup_signoff",
            route: "/api/ltl/orders/:order_id/pickup-signoffs",
            methods: &["GET", "POST"],
            permission: "ltl.orders.pickup_schedule,ltl.orders.documents",
            request_fields: "order_id,signoff_id,manifest_id,driver_name,signature_document_id,signature_image_id,signed_at,expected_piece_count,picked_up_piece_count,actor,idempotency_key,csrf_token",
            response_fields: "pickup_signoff,signoff_id,driver_name,signature_document_id,signature_image_id,signed_at,expected_piece_count,picked_up_piece_count,piece_count_discrepancy,release_state,blockers,audit_state",
            stable_errors: "ltl_pickup_signoff_order_required,ltl_pickup_signoff_id_required,ltl_pickup_signoff_driver_required,ltl_pickup_signoff_signature_required,ltl_pickup_signoff_time_required,ltl_pickup_signoff_piece_count_invalid,ltl_pickup_signoff_actor_required,ltl_pickup_signoff_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "driver_pickup_signoff",
            route: "/api/ltl/orders/:order_id/pickup-signoffs/:signoff_id/discrepancy",
            methods: &["POST"],
            permission: "ltl.orders.pickup_schedule,ltl.orders.exceptions",
            request_fields: "order_id,signoff_id,expected_piece_count,picked_up_piece_count,discrepancy_note,actor,idempotency_key,csrf_token",
            response_fields: "pickup_signoff,signoff_id,piece_count_discrepancy,release_state,blockers,audit_state",
            stable_errors: "ltl_pickup_signoff_id_required,ltl_pickup_signoff_discrepancy_required,ltl_pickup_signoff_actor_required,ltl_pickup_signoff_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "dock_warehouse",
            route: "/api/ltl/orders/:order_id/dock-events",
            methods: &["GET", "POST"],
            permission: "ltl.orders.pickup_schedule,ltl.orders.exceptions,ltl.orders.documents",
            request_fields: "order_id,event_id,dock_state,dock_location,handler,occurred_at,exception_reason,pickup_signoff_id,document_ids,actor,idempotency_key,csrf_token",
            response_fields: "dock_events,dock_event,event_id,dock_state,dock_location,handler,occurred_at,exception_reason,pickup_signoff_id,document_ids,linked_to_pickup,linked_document_count,release_state,blockers,audit_state",
            stable_errors: "ltl_dock_order_required,ltl_dock_event_required,ltl_dock_state_invalid,ltl_dock_location_required,ltl_dock_handler_required,ltl_dock_time_required,ltl_dock_exception_reason_required,ltl_dock_actor_required,ltl_dock_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "dock_warehouse",
            route: "/api/ltl/orders/:order_id/dock-events/:event_id/exception",
            methods: &["POST"],
            permission: "ltl.orders.exceptions,ltl.orders.pickup_schedule",
            request_fields: "order_id,event_id,dock_state,exception_reason,handler,occurred_at,actor,idempotency_key,csrf_token",
            response_fields: "dock_event,event_id,dock_state,exception_reason,release_state,blockers,audit_state",
            stable_errors: "ltl_dock_event_required,ltl_dock_exception_reason_required,ltl_dock_actor_required,ltl_dock_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "crossdock_pool",
            route: "/api/ltl/orders/:order_id/crossdock-pool",
            methods: &["GET", "POST"],
            permission: "ltl.orders.consolidation,ltl.orders.tracking,ltl.orders.documents",
            request_fields: "order_id,pool_event_id,pool_state,pool_point,crossdock_scan_id,scan_event_ids,scanned_at,outbound_carrier,final_mile_provider,final_mile_reference,handoff_document_ids,actor,idempotency_key,csrf_token",
            response_fields: "crossdock_pool,crossdock_pool_event,pool_event_id,pool_state,pool_point,crossdock_scan_id,scan_event_ids,scan_event_count,scanned_at,outbound_carrier,final_mile_provider,final_mile_reference,handoff_document_ids,handoff_document_count,linked_final_mile,release_state,blockers,audit_state",
            stable_errors: "ltl_crossdock_order_required,ltl_crossdock_event_required,ltl_crossdock_state_invalid,ltl_crossdock_pool_point_required,ltl_crossdock_scan_required,ltl_crossdock_scan_time_required,ltl_crossdock_outbound_carrier_required,ltl_crossdock_final_mile_provider_required,ltl_crossdock_final_mile_reference_required,ltl_crossdock_handoff_document_required,ltl_crossdock_actor_required,ltl_crossdock_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "crossdock_pool",
            route: "/api/ltl/orders/:order_id/crossdock-pool/:pool_event_id/handoff",
            methods: &["POST"],
            permission: "ltl.orders.consolidation,ltl.orders.documents,ltl.orders.tracking",
            request_fields: "order_id,pool_event_id,pool_state,pool_point,crossdock_scan_id,scanned_at,outbound_carrier,final_mile_provider,final_mile_reference,handoff_document_ids,actor,idempotency_key,csrf_token",
            response_fields: "crossdock_pool_event,pool_event_id,pool_state,pool_point,outbound_carrier,final_mile_provider,final_mile_reference,handoff_document_ids,handoff_document_count,release_state,blockers,audit_state",
            stable_errors: "ltl_crossdock_event_required,ltl_crossdock_final_mile_provider_required,ltl_crossdock_final_mile_reference_required,ltl_crossdock_handoff_document_required,ltl_crossdock_actor_required,ltl_crossdock_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "final_mile_handoff",
            route: "/api/ltl/orders/:order_id/final-mile-handoffs",
            methods: &["GET", "POST"],
            permission: "ltl.orders.tracking,ltl.orders.documents,ltl.orders.exceptions",
            request_fields: "order_id,handoff_id,linehaul_carrier,final_mile_provider,provider_reference,handoff_status,handoff_at,proof_document_id,tracking_event_ids,actor,idempotency_key,csrf_token",
            response_fields: "final_mile_handoffs,final_mile_handoff,handoff_id,linehaul_carrier,final_mile_provider,provider_reference,handoff_status,handoff_at,proof_document_id,tracking_event_ids,tracking_event_count,show_in_inspector,release_state,blockers,audit_state",
            stable_errors: "ltl_final_mile_order_required,ltl_final_mile_handoff_required,ltl_final_mile_linehaul_carrier_required,ltl_final_mile_provider_required,ltl_final_mile_provider_must_differ,ltl_final_mile_reference_required,ltl_final_mile_status_invalid,ltl_final_mile_time_required,ltl_final_mile_proof_required,ltl_final_mile_actor_required,ltl_final_mile_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "final_mile_handoff",
            route: "/api/ltl/orders/:order_id/final-mile-handoffs/:handoff_id/status",
            methods: &["POST"],
            permission: "ltl.orders.tracking,ltl.orders.documents,ltl.orders.exceptions",
            request_fields: "order_id,handoff_id,handoff_status,handoff_at,proof_document_id,tracking_event_ids,actor,idempotency_key,csrf_token",
            response_fields: "final_mile_handoff,handoff_id,handoff_status,handoff_at,proof_document_id,tracking_event_ids,tracking_event_count,show_in_inspector,release_state,blockers,audit_state",
            stable_errors: "ltl_final_mile_handoff_required,ltl_final_mile_status_invalid,ltl_final_mile_time_required,ltl_final_mile_proof_required,ltl_final_mile_actor_required,ltl_final_mile_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "partial_delivery",
            route: "/api/ltl/orders/:order_id/partial-deliveries",
            methods: &["GET", "POST"],
            permission: "ltl.orders.tracking,ltl.orders.claims,ltl.orders.exceptions",
            request_fields: "order_id,partial_id,delivered_pieces,total_pieces,reason,followup_tracking_event_id,osd_id,claim_id,notify_customer,customer_notification_id,actor,idempotency_key,csrf_token",
            response_fields: "partial_deliveries,partial_delivery,partial_id,delivery_state,delivered_pieces,total_pieces,remaining_pieces,reason,followup_tracking_event_id,osd_id,claim_id,linked_to_osd,linked_to_claim,customer_notification_required,customer_notification_id,release_state,blockers,audit_state",
            stable_errors: "ltl_partial_delivery_order_required,ltl_partial_delivery_id_required,ltl_partial_delivery_piece_count_invalid,ltl_partial_delivery_reason_required,ltl_partial_delivery_followup_required,ltl_partial_delivery_notification_required,ltl_partial_delivery_actor_required,ltl_partial_delivery_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "partial_delivery",
            route: "/api/ltl/orders/:order_id/partial-deliveries/:partial_id/follow-up",
            methods: &["POST"],
            permission: "ltl.orders.tracking,ltl.orders.claims,ltl.orders.exceptions",
            request_fields: "order_id,partial_id,followup_tracking_event_id,osd_id,claim_id,notify_customer,customer_notification_id,actor,idempotency_key,csrf_token",
            response_fields: "partial_delivery,partial_id,followup_tracking_event_id,osd_id,claim_id,linked_to_osd,linked_to_claim,customer_notification_required,customer_notification_id,release_state,blockers,audit_state",
            stable_errors: "ltl_partial_delivery_id_required,ltl_partial_delivery_followup_required,ltl_partial_delivery_notification_required,ltl_partial_delivery_actor_required,ltl_partial_delivery_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "refused_delivery",
            route: "/api/ltl/orders/:order_id/refused-deliveries",
            methods: &["GET", "POST"],
            permission: "ltl.orders.tracking,ltl.orders.claims,ltl.orders.exceptions",
            request_fields: "order_id,refusal_id,refusal_reason,disposition,return_required,redelivery_required,claim_id,owner,next_action,decided_at,actor,idempotency_key,csrf_token",
            response_fields: "refused_deliveries,refused_delivery,refusal_id,delivery_state,refusal_reason,disposition,return_required,redelivery_required,claim_id,owner,next_action,decided_at,release_state,blockers,audit_state",
            stable_errors: "ltl_refused_delivery_order_required,ltl_refused_delivery_id_required,ltl_refused_delivery_reason_required,ltl_refused_delivery_disposition_invalid,ltl_refused_delivery_return_required,ltl_refused_delivery_redelivery_required,ltl_refused_delivery_claim_required,ltl_refused_delivery_owner_required,ltl_refused_delivery_next_action_required,ltl_refused_delivery_decision_time_required,ltl_refused_delivery_actor_required,ltl_refused_delivery_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "refused_delivery",
            route: "/api/ltl/orders/:order_id/refused-deliveries/:refusal_id/disposition",
            methods: &["POST"],
            permission: "ltl.orders.tracking,ltl.orders.claims,ltl.orders.exceptions",
            request_fields: "order_id,refusal_id,disposition,return_required,redelivery_required,claim_id,owner,next_action,decided_at,actor,idempotency_key,csrf_token",
            response_fields: "refused_delivery,refusal_id,disposition,return_required,redelivery_required,claim_id,owner,next_action,release_state,blockers,audit_state",
            stable_errors: "ltl_refused_delivery_id_required,ltl_refused_delivery_disposition_invalid,ltl_refused_delivery_return_required,ltl_refused_delivery_redelivery_required,ltl_refused_delivery_claim_required,ltl_refused_delivery_owner_required,ltl_refused_delivery_next_action_required,ltl_refused_delivery_actor_required,ltl_refused_delivery_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "redelivery",
            route: "/api/ltl/orders/:order_id/redeliveries",
            methods: &["GET", "POST"],
            permission: "ltl.orders.tracking,ltl.orders.appointments,ltl.orders.billing",
            request_fields: "order_id,redelivery_id,appointment_date,appointment_window,fee_cents,fee_approved_by,customer_notification_id,attempt_number,outcome,outcome_reason,actor,idempotency_key,csrf_token",
            response_fields: "redeliveries,redelivery,redelivery_id,appointment_date,appointment_window,fee_cents,fee_approved,fee_approved_by,customer_notification_id,attempt_number,outcome,outcome_reason,release_state,blockers,audit_state",
            stable_errors: "ltl_redelivery_order_required,ltl_redelivery_id_required,ltl_redelivery_appointment_date_required,ltl_redelivery_appointment_window_invalid,ltl_redelivery_fee_invalid,ltl_redelivery_fee_approval_required,ltl_redelivery_notification_required,ltl_redelivery_attempt_invalid,ltl_redelivery_outcome_invalid,ltl_redelivery_outcome_reason_required,ltl_redelivery_actor_required,ltl_redelivery_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "redelivery",
            route: "/api/ltl/orders/:order_id/redeliveries/:redelivery_id/outcome",
            methods: &["POST"],
            permission: "ltl.orders.tracking,ltl.orders.appointments,ltl.orders.billing",
            request_fields: "order_id,redelivery_id,attempt_number,outcome,outcome_reason,customer_notification_id,actor,idempotency_key,csrf_token",
            response_fields: "redelivery,redelivery_id,attempt_number,outcome,outcome_reason,customer_notification_id,release_state,blockers,audit_state",
            stable_errors: "ltl_redelivery_id_required,ltl_redelivery_notification_required,ltl_redelivery_attempt_invalid,ltl_redelivery_outcome_invalid,ltl_redelivery_outcome_reason_required,ltl_redelivery_actor_required,ltl_redelivery_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "storage_charges",
            route: "/api/ltl/orders/:order_id/storage-charges",
            methods: &["GET", "POST"],
            permission: "ltl.orders.billing,ltl.orders.documents",
            request_fields: "order_id,storage_id,terminal,storage_start,storage_end,charge_cents,approved_by,dispute_state,evidence_document_ids,billing_readiness_id,actor,idempotency_key,csrf_token",
            response_fields: "storage_charges,storage_charge,storage_id,terminal,storage_start,storage_end,charge_cents,approved_by,approval_complete,dispute_state,evidence_document_ids,evidence_count,billing_readiness_id,linked_to_billing_readiness,release_state,blockers,audit_state",
            stable_errors: "ltl_storage_charge_order_required,ltl_storage_charge_id_required,ltl_storage_charge_terminal_required,ltl_storage_charge_start_required,ltl_storage_charge_end_required,ltl_storage_charge_amount_invalid,ltl_storage_charge_approval_required,ltl_storage_charge_dispute_state_invalid,ltl_storage_charge_evidence_required,ltl_storage_charge_actor_required,ltl_storage_charge_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "storage_charges",
            route: "/api/ltl/orders/:order_id/storage-charges/:storage_id/dispute",
            methods: &["POST"],
            permission: "ltl.orders.billing,ltl.orders.documents",
            request_fields: "order_id,storage_id,dispute_state,evidence_document_ids,actor,idempotency_key,csrf_token",
            response_fields: "storage_charge,storage_id,dispute_state,evidence_document_ids,evidence_count,release_state,blockers,audit_state",
            stable_errors: "ltl_storage_charge_id_required,ltl_storage_charge_dispute_state_invalid,ltl_storage_charge_evidence_required,ltl_storage_charge_actor_required,ltl_storage_charge_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "service_calendar",
            route: "/api/ltl/orders/:order_id/service-calendar",
            methods: &["GET", "POST"],
            permission: "ltl.orders.pickup_schedule,ltl.orders.rate",
            request_fields: "order_id,carrier,timezone,carrier_holidays,blackout_dates,terminal_service_weekdays,pickup_cutoff_time,actor",
            response_fields: "service_calendar,calendar_id,carrier_holidays,blackout_dates,terminal_service_weekdays,pickup_cutoff_time,timezone",
            stable_errors: "ltl_service_calendar_order_required,ltl_service_calendar_carrier_required,ltl_service_calendar_timezone_required,ltl_service_calendar_date_invalid,ltl_service_calendar_weekday_invalid,ltl_service_calendar_cutoff_invalid",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "service_calendar",
            route: "/api/ltl/orders/:order_id/service-calendar/validate",
            methods: &["POST"],
            permission: "ltl.orders.pickup_schedule,ltl.orders.rate",
            request_fields: "order_id,pickup_date,pickup_window,rating_context,eta_context,service_calendar",
            response_fields: "service_calendar_validation,rating_state,pickup_state,eta_date,skipped_dates",
            stable_errors: "ltl_service_calendar_closed,ltl_service_calendar_pickup_cutoff_missed,ltl_pickup_window_invalid,ltl_eta_invalid_pickup_date",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "tracking",
            route: "/api/ltl/orders/:order_id/tracking-events",
            methods: &["GET", "POST"],
            permission: "ltl.orders.tracking",
            request_fields: "order_id,status,occurred_at,location,carrier,carrier_event_id,provider_event_id,source,note",
            response_fields: "tracking_events,tracking_event,history_order",
            stable_errors: "ltl_tracking_event_status_invalid,ltl_tracking_event_occurred_at_required,ltl_tracking_event_carrier_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "terminal_hold",
            route: "/api/ltl/orders/:order_id/terminal-holds",
            methods: &["GET", "POST"],
            permission: "ltl.orders.tracking",
            request_fields: "order_id,terminal_id,terminal_name,hold_reason,authorized_party,terminal_contact,will_call,actor,held_at",
            response_fields: "terminal_holds,terminal_hold,hold_id,status,release_authorized,release_time,history",
            stable_errors: "ltl_terminal_hold_order_required,ltl_terminal_hold_terminal_required,ltl_terminal_hold_reason_required,ltl_terminal_hold_authorized_party_required,ltl_terminal_hold_contact_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "terminal_hold",
            route: "/api/ltl/orders/:order_id/terminal-holds/:hold_id/release",
            methods: &["POST"],
            permission: "ltl.orders.tracking",
            request_fields: "order_id,hold_id,release_time,actor",
            response_fields: "terminal_hold,status,release_authorized,release_time,history",
            stable_errors: "ltl_terminal_hold_release_not_authorized,ltl_terminal_hold_release_time_required,ltl_terminal_hold_actor_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "blind_shipment",
            route: "/api/ltl/orders/:order_id/blind-shipment",
            methods: &["GET", "PUT"],
            permission: "ltl.orders.documents",
            request_fields: "order_id,blind_shipper,blind_consignee,actual_shipper,display_shipper,actual_consignee,display_consignee,actor",
            response_fields: "blind_shipment,visibility_rules,restricted_document_fields",
            stable_errors: "ltl_blind_order_required,ltl_blind_actual_shipper_required,ltl_blind_display_shipper_required,ltl_blind_actual_consignee_required,ltl_blind_display_consignee_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "blind_shipment",
            route: "/api/ltl/orders/:order_id/blind-shipment/documents",
            methods: &["POST"],
            permission: "ltl.orders.documents,search.documents",
            request_fields: "order_id,document_type,viewer,blind_shipment",
            response_fields: "document,redacted_fields,shipper,consignee",
            stable_errors: "ltl_blind_document_type_required,ltl_blind_document_viewer_required,ltl_blind_document_restricted_party_redacted",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "third_party_billing",
            route: "/api/ltl/orders/:order_id/third-party-billing",
            methods: &["GET", "PUT"],
            permission: "ltl.orders.billing,search.accounting",
            request_fields: "order_id,billing_terms,payer,billing_account,third_party_payer,actor",
            response_fields: "third_party_billing,billing_terms,payer,billing_account,third_party_payer,validation_state",
            stable_errors: "ltl_billing_order_required,ltl_billing_terms_invalid,ltl_billing_payer_required,ltl_billing_account_required,ltl_third_party_payer_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "third_party_billing",
            route: "/api/ltl/orders/:order_id/third-party-billing/validate",
            methods: &["POST"],
            permission: "ltl.orders.billing,search.accounting",
            request_fields: "order_id,billing_terms,payer,billing_account,third_party_payer,actor",
            response_fields: "third_party_billing,validation_state,billing_account",
            stable_errors: "ltl_billing_account_required,ltl_billing_account_not_found,ltl_billing_payer_required,ltl_billing_terms_invalid",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "carrier_invoice_audit",
            route: "/api/ltl/orders/:order_id/carrier-invoice-audit",
            methods: &["GET", "POST"],
            permission: "ltl.orders.billing,search.accounting",
            request_fields: "order_id,invoice_id,carrier,carrier_invoice_cents,quoted_total_cents,tariff_total_cents,approved_accessorial_cents,reweigh_adjustment_cents,reclass_adjustment_cents,document_ids,matched_invoice,actor",
            response_fields: "carrier_invoice_audit,expected_total_cents,tariff_expected_total_cents,overcharge_cents,flags,result_state,reason",
            stable_errors: "ltl_carrier_invoice_order_required,ltl_carrier_invoice_id_required,ltl_carrier_invoice_carrier_required,ltl_carrier_invoice_amount_invalid,ltl_carrier_invoice_actor_required,ltl_carrier_invoice_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "overcharge_dispute",
            route: "/api/ltl/orders/:order_id/overcharge-disputes",
            methods: &["GET", "POST"],
            permission: "ltl.orders.billing,search.accounting",
            request_fields: "order_id,invoice_id,carrier,audit_result_id,dispute_amount_cents,reason,deadline,status,evidence_documents,actor",
            response_fields: "overcharge_disputes,overcharge_dispute,dispute_id,invoice_id,dispute_amount_cents,deadline,status,evidence_count,link_state",
            stable_errors: "ltl_overcharge_dispute_order_required,ltl_overcharge_dispute_invoice_required,ltl_overcharge_dispute_amount_required,ltl_overcharge_dispute_reason_required,ltl_overcharge_dispute_deadline_required,ltl_overcharge_dispute_evidence_required,ltl_overcharge_dispute_status_invalid",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "overcharge_dispute",
            route: "/api/ltl/orders/:order_id/overcharge-disputes/:dispute_id",
            methods: &["PATCH"],
            permission: "ltl.orders.billing,search.accounting",
            request_fields: "order_id,dispute_id,status,status_note,actor",
            response_fields: "overcharge_dispute,dispute_id,status,status_note,updated_by",
            stable_errors: "ltl_overcharge_dispute_status_invalid,ltl_overcharge_dispute_status_note_required,ltl_overcharge_dispute_actor_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "customer_rebill",
            route: "/api/ltl/orders/:order_id/customer-rebills",
            methods: &["GET", "POST"],
            permission: "ltl.orders.billing,search.accounting",
            request_fields: "order_id,invoice_id,source_type,carrier_cost_delta_cents,customer_rebill_cents,explanation,approval_state,approved_by,evidence_documents,actor",
            response_fields: "customer_rebills,customer_rebill,rebill_id,invoice_id,source_type,customer_rebill_cents,approval_state,release_state,evidence_count",
            stable_errors: "ltl_customer_rebill_order_required,ltl_customer_rebill_invoice_required,ltl_customer_rebill_source_invalid,ltl_customer_rebill_amount_required,ltl_customer_rebill_explanation_required,ltl_customer_rebill_evidence_required,ltl_customer_rebill_approval_state_invalid",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "customer_rebill",
            route: "/api/ltl/orders/:order_id/customer-rebills/:rebill_id/approval",
            methods: &["POST"],
            permission: "ltl.orders.billing,search.accounting",
            request_fields: "order_id,rebill_id,approval_state,approved_by,approval_note",
            response_fields: "customer_rebill,rebill_id,approval_state,approved_by,release_state",
            stable_errors: "ltl_customer_rebill_approval_state_invalid,ltl_customer_rebill_approver_required,ltl_customer_rebill_approval_note_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "insurance_liability",
            route: "/api/ltl/orders/:order_id/insurance-liability",
            methods: &["GET", "POST"],
            permission: "ltl.orders.claims,search.accounting",
            request_fields: "order_id,declared_value_cents,carrier_liability_cents,excess_insurance_cents,high_value_threshold_cents,approval_state,approved_by,decision_note,actor",
            response_fields: "insurance_liability,review_id,declared_value_cents,carrier_liability_cents,excess_insurance_cents,claim_exposure_cents,high_value,underinsured,approval_required,release_state,decision_history",
            stable_errors: "ltl_insurance_liability_order_required,ltl_insurance_liability_amount_invalid,ltl_insurance_liability_approval_state_invalid,ltl_insurance_liability_decision_note_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "insurance_liability",
            route: "/api/ltl/orders/:order_id/insurance-liability/approval",
            methods: &["POST"],
            permission: "ltl.orders.claims,search.accounting",
            request_fields: "order_id,approval_state,approved_by,decision_note",
            response_fields: "insurance_liability,review_id,approval_state,approved_by,release_state,decision_history",
            stable_errors: "ltl_insurance_liability_approval_state_invalid,ltl_insurance_liability_approver_required,ltl_insurance_liability_decision_note_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "high_value_controls",
            route: "/api/ltl/orders/:order_id/high-value-controls",
            methods: &["GET", "PUT"],
            permission: "ltl.orders.claims,ltl.orders.tender,ltl.orders.documents",
            request_fields: "order_id,declared_value_cents,high_value_threshold_cents,approval_state,approved_by,insurance_review,carrier,carrier_supports_high_value,required_document_ids,actor,idempotency_key,csrf_token",
            response_fields: "high_value_controls,declared_value_cents,liability_exposure_cents,high_value,approval_complete,insurance_review_complete,carrier_eligible,documentation_complete,can_tender,release_state,blockers,audit_state",
            stable_errors: "ltl_high_value_order_required,ltl_high_value_amount_invalid,ltl_high_value_approval_required,ltl_high_value_insurance_review_required,ltl_high_value_carrier_ineligible,ltl_high_value_documentation_required,ltl_high_value_actor_required,ltl_high_value_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "high_value_controls",
            route: "/api/ltl/orders/:order_id/high-value-controls/approval",
            methods: &["POST"],
            permission: "ltl.orders.claims,ltl.orders.tender,ltl.orders.admin",
            request_fields: "order_id,approval_state,approved_by,decision_note,idempotency_key,csrf_token",
            response_fields: "high_value_controls,approval_state,approved_by,release_state,can_tender,blockers,audit_state",
            stable_errors: "ltl_high_value_approval_required,ltl_high_value_approver_required,ltl_high_value_decision_note_required,ltl_high_value_idempotency_required,ltl_high_value_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "delivery_receipt",
            route: "/api/ltl/orders/:order_id/delivery-receipts",
            methods: &["GET", "POST"],
            permission: "ltl.orders.claims,search.accounting",
            request_fields: "order_id,receipt_state,signer,signature_time,notation,delivery_condition,document_id,actor",
            response_fields: "delivery_receipts,delivery_receipt,receipt_id,receipt_state,signer,signature_time,notation,delivery_condition,review_required,review_reason",
            stable_errors: "ltl_delivery_receipt_order_required,ltl_delivery_receipt_state_invalid,ltl_delivery_receipt_signer_required,ltl_delivery_receipt_signature_time_required,ltl_delivery_receipt_condition_required,ltl_delivery_receipt_document_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "delivery_receipt",
            route: "/api/ltl/orders/:order_id/delivery-receipts/:receipt_id/review",
            methods: &["POST"],
            permission: "ltl.orders.claims,search.accounting",
            request_fields: "order_id,receipt_id,review_state,review_reason,actor",
            response_fields: "delivery_receipt,receipt_id,review_required,review_reason",
            stable_errors: "ltl_delivery_receipt_review_required,ltl_delivery_receipt_actor_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "osd_detail",
            route: "/api/ltl/orders/:order_id/osd-details",
            methods: &["GET", "POST"],
            permission: "ltl.orders.claims,search.accounting",
            request_fields: "order_id,osd_type,carrier,pieces_affected,description,photos,documents,liability_notes,claim_id,actor",
            response_fields: "osd_details,osd_detail,osd_id,osd_type,pieces_affected,photo_count,document_count,liability_notes,claim_link_state",
            stable_errors: "ltl_osd_order_required,ltl_osd_type_invalid,ltl_osd_carrier_required,ltl_osd_pieces_required,ltl_osd_description_required,ltl_osd_evidence_required,ltl_osd_liability_notes_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "osd_detail",
            route: "/api/ltl/orders/:order_id/osd-details/:osd_id/claim-link",
            methods: &["POST"],
            permission: "ltl.orders.claims,search.accounting",
            request_fields: "order_id,osd_id,claim_id,actor",
            response_fields: "osd_detail,osd_id,claim_id,claim_link_state",
            stable_errors: "ltl_osd_claim_required,ltl_osd_actor_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "reweigh",
            route: "/api/ltl/orders/:order_id/reweigh-reclass",
            methods: &["POST"],
            permission: "ltl.orders.reweigh_reclass",
            request_fields: "order_id,change_type,carrier,evidence_documents,revised_weight,margin_impact_cents,actor",
            response_fields: "change_id,change_type,approval_state,customer_dispute_state",
            stable_errors: "ltl_reweigh_reclass_type_invalid,ltl_reweigh_reclass_carrier_required,ltl_reweigh_reclass_evidence_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "reclass",
            route: "/api/ltl/orders/:order_id/reweigh-reclass/:change_id/decision",
            methods: &["POST"],
            permission: "ltl.orders.reweigh_reclass",
            request_fields: "order_id,change_id,approval_state,customer_dispute_state,decided_by",
            response_fields: "change_id,approval_state,customer_dispute_state,decided_by",
            stable_errors: "ltl_reweigh_reclass_approval_state_invalid,ltl_reweigh_reclass_dispute_state_invalid,ltl_reweigh_reclass_decision_actor_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "claims",
            route: "/api/ltl/orders/:order_id/claims",
            methods: &["GET", "POST"],
            permission: "ltl.orders.claims,search.accounting",
            request_fields: "order_id,source_type,carrier,claim_documents,photos,deadline,liability_cents,status,actor",
            response_fields: "claims,claim,evidence_count,status_note",
            stable_errors: "ltl_claim_source_invalid,ltl_claim_document_required,ltl_claim_deadline_required,ltl_claim_status_invalid",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "route_contract",
            route: "/api/ltl/orders/:order_id/documents/generate",
            methods: &["POST"],
            permission: "ltl.orders.documents,search.documents",
            request_fields: "order_id,tender_id,document_types,actor,idempotency_key,csrf_token",
            response_fields: "documents,pro_number,bol_number,labels",
            stable_errors: "ltl_document_generation_not_permitted,ltl_document_generation_requires_accepted_tender,ltl_document_generation_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "label_format",
            route: "/api/ltl/orders/:order_id/labels",
            methods: &["GET", "POST"],
            permission: "ltl.orders.documents,search.documents",
            request_fields: "order_id,carrier,pro_number,format,label_scope,piece_id,carrier_template_id,generated_document_link,actor,generated_at",
            response_fields: "labels,label_id,format,label_scope,piece_id,carrier_template_id,generated_document_link,metadata,generation_count",
            stable_errors: "ltl_label_order_required,ltl_label_carrier_required,ltl_label_pro_required,ltl_label_format_invalid,ltl_label_carrier_template_required,ltl_label_document_link_required",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "label_format",
            route: "/api/ltl/orders/:order_id/labels/:label_id/regenerate",
            methods: &["POST"],
            permission: "ltl.orders.documents,search.documents",
            request_fields: "order_id,label_id,format,label_scope,piece_id,carrier_template_id,actor,generated_at",
            response_fields: "label,label_id,regenerated_from,generation_count,generated_document_link,metadata",
            stable_errors: "ltl_label_order_required,ltl_label_id_required,ltl_label_format_invalid,ltl_label_regeneration_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "label_format",
            route: "/api/ltl/orders/:order_id/labels/:label_id/void",
            methods: &["POST"],
            permission: "ltl.orders.documents,search.documents",
            request_fields: "order_id,label_id,piece_id,format,actor,voided_at,idempotency_key,csrf_token",
            response_fields: "label,label_id,piece_id,format,label_state,voided_by,voided_at,audit_state",
            stable_errors: "ltl_label_order_required,ltl_label_id_required,ltl_label_piece_required,ltl_label_actor_required,ltl_label_time_required,ltl_label_void_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "label_format",
            route: "/api/ltl/orders/:order_id/labels/:label_id/reprint",
            methods: &["POST"],
            permission: "ltl.orders.documents,search.documents",
            request_fields: "order_id,label_id,piece_id,format,actor,reprinted_at,idempotency_key,csrf_token",
            response_fields: "label,label_id,piece_id,format,label_state,reprint_count,last_action_at,audit_state",
            stable_errors: "ltl_label_order_required,ltl_label_id_required,ltl_label_piece_required,ltl_label_actor_required,ltl_label_time_required,ltl_label_reprint_voided,ltl_label_reprint_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "freight_hierarchy",
            route: "/api/ltl/orders/:order_id/freight-hierarchy",
            methods: &["GET", "PUT"],
            permission: "ltl.orders.edit,ltl.orders.documents",
            request_fields: "order_id,handling_units,unit_id,unit_type,parent_id,piece_count,weight_lbs,length_in,width_in,height_in,label_ids,freight_lines,actor,idempotency_key,csrf_token",
            response_fields: "freight_hierarchy,unit_count,total_pieces,total_weight_lbs,freight_line_pieces,freight_line_weight_lbs,label_ids,validation_state,blockers,audit_state",
            stable_errors: "ltl_freight_hierarchy_order_required,ltl_freight_hierarchy_unit_required,ltl_freight_hierarchy_unit_type_invalid,ltl_freight_hierarchy_parent_missing,ltl_freight_hierarchy_piece_total_mismatch,ltl_freight_hierarchy_weight_total_mismatch,ltl_freight_hierarchy_actor_required,ltl_freight_hierarchy_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "hazmat_documentation",
            route: "/api/ltl/orders/:order_id/hazmat-documents",
            methods: &["GET", "PUT"],
            permission: "ltl.orders.edit,ltl.orders.documents,ltl.orders.tender",
            request_fields: "order_id,un_number,packing_group,hazard_class,emergency_contact,sds_document_id,hazmat_document_ids,freight_lines,carrier,carrier_supports_hazmat,actor,idempotency_key,csrf_token",
            response_fields: "hazmat_documentation,hazmat_required,documentation_complete,carrier_compatible,required_documents,validation_state,blockers,audit_state",
            stable_errors: "ltl_hazmat_order_required,ltl_hazmat_un_number_required,ltl_hazmat_packing_group_required,ltl_hazmat_hazard_class_required,ltl_hazmat_emergency_contact_required,ltl_hazmat_sds_required,ltl_hazmat_document_required,ltl_hazmat_carrier_incompatible,ltl_hazmat_actor_required,ltl_hazmat_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "hazmat_documentation",
            route: "/api/ltl/orders/:order_id/hazmat-documents/validate",
            methods: &["POST"],
            permission: "ltl.orders.rate,ltl.orders.tender,ltl.orders.admin",
            request_fields: "order_id,un_number,packing_group,hazard_class,emergency_contact,sds_document_id,hazmat_document_ids,freight_lines,carrier,carrier_supports_hazmat,actor,idempotency_key,csrf_token",
            response_fields: "hazmat_documentation,hazmat_required,documentation_complete,carrier_compatible,required_documents,validation_state,blockers,audit_state",
            stable_errors: "ltl_hazmat_order_required,ltl_hazmat_un_number_required,ltl_hazmat_packing_group_required,ltl_hazmat_hazard_class_required,ltl_hazmat_emergency_contact_required,ltl_hazmat_sds_required,ltl_hazmat_document_required,ltl_hazmat_carrier_incompatible,ltl_hazmat_actor_required,ltl_hazmat_validation_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "temperature_protection",
            route: "/api/ltl/orders/:order_id/temperature-protection",
            methods: &["GET", "PUT"],
            permission: "ltl.orders.edit,ltl.orders.rate,ltl.orders.tender",
            request_fields: "order_id,pickup_date,delivery_date,freeze_protection,protect_from_heat,reefer_required,controlled_temperature_required,min_temp_f,max_temp_f,seasonal_rule,carrier,carrier_supports_temperature_control,freight_lines,actor,idempotency_key,csrf_token",
            response_fields: "temperature_protection,temperature_required,rating_state,carrier_eligible,applied_rules,validation_state,blockers,audit_state",
            stable_errors: "ltl_temperature_order_required,ltl_temperature_pickup_required,ltl_temperature_delivery_required,ltl_temperature_range_required,ltl_temperature_range_invalid,ltl_temperature_seasonal_rule_invalid,ltl_temperature_carrier_incompatible,ltl_temperature_actor_required,ltl_temperature_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "temperature_protection",
            route: "/api/ltl/orders/:order_id/temperature-protection/validate",
            methods: &["POST"],
            permission: "ltl.orders.rate,ltl.orders.tender,ltl.orders.admin",
            request_fields: "order_id,pickup_date,delivery_date,freeze_protection,protect_from_heat,reefer_required,controlled_temperature_required,min_temp_f,max_temp_f,seasonal_rule,carrier,carrier_supports_temperature_control,freight_lines,actor,idempotency_key,csrf_token",
            response_fields: "temperature_protection,temperature_required,rating_state,carrier_eligible,applied_rules,validation_state,blockers,audit_state",
            stable_errors: "ltl_temperature_order_required,ltl_temperature_pickup_required,ltl_temperature_delivery_required,ltl_temperature_range_required,ltl_temperature_range_invalid,ltl_temperature_seasonal_rule_invalid,ltl_temperature_carrier_incompatible,ltl_temperature_actor_required,ltl_temperature_validation_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "temperature_embargo",
            route: "/api/ltl/orders/:order_id/temperature-embargoes",
            methods: &["GET", "POST"],
            permission: "ltl.orders.edit,ltl.orders.rate,ltl.orders.tender",
            request_fields: "order_id,embargo_id,embargo_type,embargo_source,effective_start,effective_end,affected_lanes,shipment_lane,shipment_temperature_profile,exception_path,override_approved_by,override_reason,actor,idempotency_key,csrf_token",
            response_fields: "temperature_embargoes,temperature_embargo,embargo_id,embargo_type,embargo_source,effective_start,effective_end,affected_lanes,affected_lane_count,shipment_lane,shipment_temperature_profile,incompatible_shipment,embargo_state,exception_path,override_approved_by,override_reason,override_audit_required,blockers,audit_state",
            stable_errors: "ltl_temperature_embargo_order_required,ltl_temperature_embargo_id_required,ltl_temperature_embargo_type_invalid,ltl_temperature_embargo_source_required,ltl_temperature_embargo_effective_start_required,ltl_temperature_embargo_effective_end_required,ltl_temperature_embargo_lane_required,ltl_temperature_embargo_shipment_lane_required,ltl_temperature_embargo_profile_required,ltl_temperature_embargo_exception_path_required,ltl_temperature_embargo_override_reason_required,ltl_temperature_embargo_actor_required,ltl_temperature_embargo_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "temperature_embargo",
            route: "/api/ltl/orders/:order_id/temperature-embargoes/:embargo_id/override",
            methods: &["POST"],
            permission: "ltl.orders.override,ltl.orders.admin",
            request_fields: "order_id,embargo_id,override_approved_by,override_reason,actor,idempotency_key,csrf_token",
            response_fields: "temperature_embargo,embargo_id,embargo_state,exception_path,override_approved_by,override_reason,override_audit_required,blockers,audit_state",
            stable_errors: "ltl_temperature_embargo_order_required,ltl_temperature_embargo_id_required,ltl_temperature_embargo_override_approver_required,ltl_temperature_embargo_override_reason_required,ltl_temperature_embargo_actor_required,ltl_temperature_embargo_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "provider_integrations",
            route: "/api/ltl/orders/:order_id/providers/edi",
            methods: &["GET", "POST"],
            permission: "ltl.orders.integrations,ltl.orders.tender",
            request_fields: "order_id,provider,transactions,actor,idempotency_key,csrf_token",
            response_fields: "provider_contracts,edi_transactions,contract_id,route,audit_state",
            stable_errors: "ltl_provider_order_required,ltl_provider_required,ltl_provider_edi_transaction_invalid,ltl_provider_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "provider_integrations",
            route: "/api/ltl/orders/:order_id/providers/edi/:transaction",
            methods: &["POST"],
            permission: "ltl.orders.integrations,ltl.orders.tender",
            request_fields: "order_id,transaction,provider,payload_reference,actor,idempotency_key,csrf_token",
            response_fields: "provider_contract,transaction,provider_acknowledgement,audit_state",
            stable_errors: "ltl_provider_order_required,ltl_provider_required,ltl_provider_edi_transaction_invalid,ltl_provider_dispatch_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "provider_integrations",
            route: "/api/ltl/orders/:order_id/providers/api/:flow",
            methods: &["GET", "POST"],
            permission: "ltl.orders.integrations,ltl.orders.rate,ltl.orders.pickup_schedule,ltl.orders.tracking,ltl.orders.documents,ltl.orders.billing",
            request_fields: "order_id,flow,provider,payload_reference,actor,idempotency_key,csrf_token",
            response_fields: "provider_contract,api_flow,provider_response_reference,audit_state",
            stable_errors: "ltl_provider_order_required,ltl_provider_required,ltl_provider_api_flow_invalid,ltl_provider_dispatch_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "customer_quote_expiration",
            route: "/api/ltl/orders/:order_id/customer-quote-expiration",
            methods: &["GET", "PUT"],
            permission: "ltl.orders.rate,ltl.orders.tender,ltl.orders.billing",
            request_fields: "order_id,quote_id,quote_valid_until,current_time,freight_changed,pickup_date_changed,accessorials_changed,carrier_changed,customer_approval_required,customer_approved,override_expired_quote,actor",
            response_fields: "customer_quote,expiration_state,rerate_required,customer_approval_state,can_tender,can_approve_billing,blockers,audit_state",
            stable_errors: "ltl_customer_quote_order_required,ltl_customer_quote_id_required,ltl_customer_quote_expiration_required,ltl_customer_quote_current_time_required,ltl_customer_quote_actor_required,ltl_customer_quote_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "customer_quote_expiration",
            route: "/api/ltl/orders/:order_id/customer-quote-expiration/refresh",
            methods: &["POST"],
            permission: "ltl.orders.rate",
            request_fields: "order_id,quote_id,quote_valid_until,actor,idempotency_key,csrf_token",
            response_fields: "customer_quote,quote_id,quote_valid_until,expiration_state,rerate_required,blockers,audit_state",
            stable_errors: "ltl_customer_quote_id_required,ltl_customer_quote_expiration_required,ltl_customer_quote_actor_required,ltl_customer_quote_refresh_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "customer_quote_expiration",
            route: "/api/ltl/orders/:order_id/customer-quote-expiration/approval",
            methods: &["POST"],
            permission: "ltl.orders.tender,ltl.orders.billing",
            request_fields: "order_id,quote_id,approval_state,approved_by,approval_method,approval_note,idempotency_key,csrf_token",
            response_fields: "customer_quote,customer_approval_state,approved_by,approval_method,can_tender,can_approve_billing,audit_state",
            stable_errors: "ltl_customer_quote_approval_state_invalid,ltl_customer_quote_approver_required,ltl_customer_quote_approval_method_required,ltl_customer_quote_approval_note_required,ltl_customer_quote_approval_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "quote_conversion",
            route: "/api/ltl/orders/quotes/:quote_id/convert",
            methods: &["POST"],
            permission: "ltl.orders.create,ltl.orders.rate",
            request_fields: "quote_id,quote_version,customer,shipper,consignee,pickup_date,freight_summary,selected_carrier,selected_service,rate_id,customer_approval_state,approved_by,approved_at,actor,idempotency_key,csrf_token",
            response_fields: "order,order_id,quote_id,quote_version,customer_approval_state,selected_service,selected_carrier,rate_id,status,audit_state",
            stable_errors: "ltl_quote_conversion_quote_required,ltl_quote_conversion_version_required,ltl_quote_conversion_customer_required,ltl_quote_conversion_shipper_required,ltl_quote_conversion_consignee_required,ltl_quote_conversion_pickup_required,ltl_quote_conversion_freight_required,ltl_quote_conversion_carrier_required,ltl_quote_conversion_service_required,ltl_quote_conversion_rate_required,ltl_quote_conversion_customer_approval_required,ltl_quote_conversion_actor_required,ltl_quote_conversion_duplicate,ltl_quote_conversion_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "customer_approval",
            route: "/api/ltl/orders/:order_id/customer-approvals",
            methods: &["GET", "POST"],
            permission: "ltl.orders.tender,ltl.orders.billing,ltl.orders.rate",
            request_fields: "order_id,approval_id,approval_type,subject,required,approval_state,approver,approved_at,approval_method,approval_note,actor,idempotency_key,csrf_token",
            response_fields: "customer_approvals,approval_id,approval_type,approval_state,approver,approved_at,approval_method,approval_note,release_state,can_tender,can_approve_billing,blockers,audit_state",
            stable_errors: "ltl_customer_approval_order_required,ltl_customer_approval_id_required,ltl_customer_approval_type_invalid,ltl_customer_approval_subject_required,ltl_customer_approval_state_invalid,ltl_customer_approval_actor_required,ltl_customer_approval_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "customer_approval",
            route: "/api/ltl/orders/:order_id/customer-approvals/:approval_id/decision",
            methods: &["POST"],
            permission: "ltl.orders.tender,ltl.orders.billing",
            request_fields: "order_id,approval_id,approval_state,approver,approved_at,approval_method,approval_note,idempotency_key,csrf_token",
            response_fields: "customer_approval,approval_state,approver,approved_at,approval_method,approval_note,release_state,can_tender,can_approve_billing,blockers,audit_state",
            stable_errors: "ltl_customer_approval_id_required,ltl_customer_approval_state_invalid,ltl_customer_approval_approver_required,ltl_customer_approval_time_required,ltl_customer_approval_method_required,ltl_customer_approval_note_required,ltl_customer_approval_decision_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "manual_quote",
            route: "/api/ltl/orders/:order_id/manual-quotes",
            methods: &["GET", "POST"],
            permission: "ltl.orders.rate,ltl.orders.override",
            request_fields: "order_id,manual_quote_id,quote_source,carrier,carrier_contact,quoted_amount_cents,service_level,expires_at,evidence_document_ids,evidence_note,actor,idempotency_key,csrf_token",
            response_fields: "manual_quotes,manual_quote_id,quote_source,carrier,carrier_contact,quoted_amount_cents,service_level,expires_at,evidence_count,quote_state,selection_state,audit_state",
            stable_errors: "ltl_manual_quote_permission_required,ltl_manual_quote_order_required,ltl_manual_quote_id_required,ltl_manual_quote_source_invalid,ltl_manual_quote_carrier_required,ltl_manual_quote_contact_required,ltl_manual_quote_amount_required,ltl_manual_quote_service_required,ltl_manual_quote_expiration_required,ltl_manual_quote_evidence_required,ltl_manual_quote_actor_required,ltl_manual_quote_audit_failed",
            audit_required: true,
        },
        LtlRouteContract {
            domain: "manual_quote",
            route: "/api/ltl/orders/:order_id/manual-quotes/:manual_quote_id/select",
            methods: &["POST"],
            permission: "ltl.orders.rate,ltl.orders.override",
            request_fields: "order_id,manual_quote_id,selected_at,actor,idempotency_key,csrf_token",
            response_fields: "manual_quote,manual_quote_id,quote_source,carrier,quoted_amount_cents,service_level,selection_state,audit_state",
            stable_errors: "ltl_manual_quote_order_required,ltl_manual_quote_id_required,ltl_manual_quote_selection_time_required,ltl_manual_quote_actor_required,ltl_manual_quote_expired,ltl_manual_quote_selection_failed",
            audit_required: true,
        },
    ]
}

fn ltl_release_acceptance_checklist_doc_route() -> &'static str {
    "docs/ltl-release-acceptance-checklist.md"
}

fn ltl_release_acceptance_checklist() -> Vec<LtlReleaseAcceptanceChecklistItem> {
    vec![
        LtlReleaseAcceptanceChecklistItem {
            key: "route_docs",
            route_scope: "ltl_orders",
            required_evidence: "apiroutes.md includes every LTL browser and API route, method, permission, request field, response field, stable error, and audit requirement.",
            release_blocker: true,
        },
        LtlReleaseAcceptanceChecklistItem {
            key: "tests",
            route_scope: "ltl_orders",
            required_evidence: "cargo test focused LTL route, workflow, frontend, and contract suites pass with no ignored release-blocking tests.",
            release_blocker: true,
        },
        LtlReleaseAcceptanceChecklistItem {
            key: "permissions",
            route_scope: "ltl_orders",
            required_evidence: "Permission checks cover view, create, edit, rate, tender, pickup, tracking, documents, billing, claims, export, integrations, and admin bypass.",
            release_blocker: true,
        },
        LtlReleaseAcceptanceChecklistItem {
            key: "migrations",
            route_scope: "ltl_orders",
            required_evidence: "Database migrations, rollback notes, tenant indexes, and backup or restore evidence are verified before production release.",
            release_blocker: true,
        },
        LtlReleaseAcceptanceChecklistItem {
            key: "rating",
            route_scope: "ltl_orders",
            required_evidence: "Rating evidence covers tariff, dimensional, linear-feet, volume, guaranteed service, lane reliability, provider, and customer quote expiration workflows.",
            release_blocker: true,
        },
        LtlReleaseAcceptanceChecklistItem {
            key: "tendering",
            route_scope: "ltl_orders",
            required_evidence: "Tendering evidence covers carrier selection, customer approval, quote validity, EDI/API dispatch, retry, cancellation, and lifecycle transition guards.",
            release_blocker: true,
        },
        LtlReleaseAcceptanceChecklistItem {
            key: "documents",
            route_scope: "ltl_orders",
            required_evidence: "Document evidence covers BOL, labels, managed documents, regeneration, uploads, links, scans, accessorial proof, and safe redaction.",
            release_blocker: true,
        },
        LtlReleaseAcceptanceChecklistItem {
            key: "tracking",
            route_scope: "ltl_orders",
            required_evidence: "Tracking evidence covers tracking events, ETA, terminal history, terminal holds, blind shipment controls, provider updates, and customer-safe visibility.",
            release_blocker: true,
        },
        LtlReleaseAcceptanceChecklistItem {
            key: "billing",
            route_scope: "ltl_orders",
            required_evidence: "Billing evidence covers readiness, billing handoff, third-party billing, carrier invoice audit, overcharge disputes, customer rebills, insurance, and delivery receipts.",
            release_blocker: true,
        },
        LtlReleaseAcceptanceChecklistItem {
            key: "claims",
            route_scope: "ltl_orders",
            required_evidence: "Claims evidence covers OS&D records, delivery receipt review, reweigh and reclass decisions, claim documents, claim updates, and claim audit events.",
            release_blocker: true,
        },
        LtlReleaseAcceptanceChecklistItem {
            key: "audit",
            route_scope: "ltl_orders",
            required_evidence: "Audit evidence covers actor, company, route, operation, correlation id, idempotency key, changed fields, redaction, and export metadata.",
            release_blocker: true,
        },
        LtlReleaseAcceptanceChecklistItem {
            key: "smoke_checks",
            route_scope: "ltl_orders",
            required_evidence: "Smoke checks cover authenticated page load, auth rejection, company scope, read routes, mutation denial, document generation, tender, billing, claims, and audit export.",
            release_blocker: true,
        },
        LtlReleaseAcceptanceChecklistItem {
            key: "production_signoff",
            route_scope: "ltl_orders",
            required_evidence: "Release owner, operations, QA, security, billing, and business signoff confirm every checklist item has current evidence.",
            release_blocker: true,
        },
    ]
}

fn ltl_release_acceptance_missing_blockers(
    checklist: &[LtlReleaseAcceptanceChecklistItem],
    verified_keys: &[&str],
) -> Vec<&'static str> {
    checklist
        .iter()
        .filter(|item| item.release_blocker && !verified_keys.contains(&item.key))
        .map(|item| item.key)
        .collect()
}

fn ltl_required_audit_operations() -> Vec<&'static str> {
    LTL_AUDIT_OPERATIONS.to_vec()
}

fn ltl_valid_audit_operation(operation: &str) -> bool {
    LTL_AUDIT_OPERATIONS.contains(&operation.trim())
}

fn ltl_audit_value_requires_redaction(key: &str) -> bool {
    let normalized = key.trim().to_ascii_lowercase();
    [
        "token",
        "secret",
        "password",
        "credential",
        "authorization",
        "api_key",
        "claim_strategy",
        "pricing",
        "margin",
        "rate",
        "invoice",
        "billing_rule",
        "provider_payload",
    ]
    .iter()
    .any(|needle| normalized.contains(needle))
}

fn ltl_redact_audit_values(values: &[(String, String)]) -> Vec<(String, String)> {
    values
        .iter()
        .map(|(key, value)| {
            let redacted_value = if ltl_audit_value_requires_redaction(key) {
                "[redacted]".to_string()
            } else {
                value.trim().to_string()
            };
            (key.trim().to_string(), redacted_value)
        })
        .collect()
}

fn ltl_create_audit_trail_event(
    input: &LtlAuditTrailInput,
) -> Result<LtlAuditTrailEvent, &'static str> {
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_audit_order_required");
    }
    let route = input.route.trim();
    if route.is_empty() {
        return Err("ltl_audit_route_required");
    }
    let operation = input.operation.trim();
    if !ltl_valid_audit_operation(operation) {
        return Err("ltl_audit_operation_invalid");
    }
    let actor = input.actor.trim();
    if actor.is_empty() {
        return Err("ltl_audit_actor_required");
    }
    let timestamp = input.timestamp.trim();
    if timestamp.is_empty() {
        return Err("ltl_audit_timestamp_required");
    }
    let correlation_id = input.correlation_id.trim();
    if correlation_id.is_empty() {
        return Err("ltl_audit_correlation_required");
    }

    Ok(LtlAuditTrailEvent {
        audit_id: format!("{order_id}-{operation}-{correlation_id}"),
        order_id: order_id.to_string(),
        route: route.to_string(),
        operation: operation.to_string(),
        actor: actor.to_string(),
        timestamp: timestamp.to_string(),
        correlation_id: correlation_id.to_string(),
        redacted_values: ltl_redact_audit_values(&input.values),
    })
}

fn ltl_audit_trail_summary(event: &LtlAuditTrailEvent) -> String {
    format!(
        "ltl_audit:{}:{}:{}:{}:{}",
        event.order_id, event.operation, event.route, event.actor, event.correlation_id
    )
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

fn ltl_accessorial_evidence_required_codes() -> Vec<&'static str> {
    vec![
        "detention",
        "liftgate",
        "residential",
        "inside_delivery",
        "appointment",
        "storage",
        "sort_and_segregation",
    ]
}

fn ltl_accessorial_requires_evidence(code: &str) -> bool {
    ltl_accessorial_evidence_required_codes()
        .iter()
        .any(|required| *required == code.trim())
}

fn ltl_record_accessorial_evidence(
    request: &LtlAccessorialEvidenceRequest,
) -> Result<LtlAccessorialEvidence, &'static str> {
    let order_id = request.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_accessorial_evidence_order_required");
    }
    let accessorial_code = request.accessorial_code.trim();
    if !ltl_valid_accessorial_code(accessorial_code) {
        return Err("ltl_accessorial_evidence_code_invalid");
    }
    let document_ids = ltl_trimmed_nonempty_documents(&request.document_ids);
    let photo_ids = ltl_trimmed_nonempty_documents(&request.photo_ids);
    if ltl_accessorial_requires_evidence(accessorial_code)
        && document_ids.is_empty()
        && photo_ids.is_empty()
    {
        return Err("ltl_accessorial_evidence_required");
    }
    let actor = request.actor.trim();
    if actor.is_empty() {
        return Err("ltl_accessorial_evidence_actor_required");
    }
    let occurred_at = request.occurred_at.trim();
    if occurred_at.is_empty() {
        return Err("ltl_accessorial_evidence_time_required");
    }

    Ok(LtlAccessorialEvidence {
        order_id: order_id.to_string(),
        accessorial_code: accessorial_code.to_string(),
        document_count: document_ids.len(),
        photo_count: photo_ids.len(),
        document_ids,
        photo_ids,
        review_state: "evidence_linked".to_string(),
        actor: actor.to_string(),
        occurred_at: occurred_at.to_string(),
        route: ltl_order_accessorial_evidence_route(order_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_evaluate_accessorial_evidence_gate(
    order_id: &str,
    selected_accessorials: &[String],
    evidence: &[LtlAccessorialEvidence],
    actor: &str,
) -> Result<LtlAccessorialEvidenceGate, &'static str> {
    let order_id = order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_accessorial_evidence_order_required");
    }
    let actor = actor.trim();
    if actor.is_empty() {
        return Err("ltl_accessorial_evidence_actor_required");
    }
    let required_codes = selected_accessorials
        .iter()
        .map(|code| code.trim())
        .filter(|code| ltl_accessorial_requires_evidence(code))
        .map(str::to_string)
        .collect::<Vec<_>>();
    let missing_evidence_codes = required_codes
        .iter()
        .filter(|code| {
            !evidence.iter().any(|item| {
                item.order_id == order_id
                    && item.accessorial_code == **code
                    && (item.document_count > 0 || item.photo_count > 0)
            })
        })
        .cloned()
        .collect::<Vec<_>>();
    let blockers = missing_evidence_codes
        .iter()
        .map(|code| format!("accessorial_evidence_missing:{code}"))
        .collect::<Vec<_>>();

    Ok(LtlAccessorialEvidenceGate {
        order_id: order_id.to_string(),
        required_codes,
        can_approve_billing: blockers.is_empty(),
        missing_evidence_codes,
        blockers,
        actor: actor.to_string(),
    })
}

fn ltl_accessorial_evidence_audit_event(evidence: &LtlAccessorialEvidence) -> String {
    format!(
        "ltl_accessorial_evidence:{}:{}:{}:{}",
        evidence.order_id,
        evidence.accessorial_code,
        evidence.document_count + evidence.photo_count,
        evidence.actor
    )
}

fn ltl_customer_quote_changed(input: &LtlCustomerQuoteExpirationInput) -> bool {
    input.freight_changed
        || input.pickup_date_changed
        || input.accessorials_changed
        || input.carrier_changed
}

fn ltl_evaluate_customer_quote_expiration(
    input: &LtlCustomerQuoteExpirationInput,
) -> Result<LtlCustomerQuoteExpirationState, &'static str> {
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_customer_quote_order_required");
    }
    let quote_id = input.quote_id.trim();
    if quote_id.is_empty() {
        return Err("ltl_customer_quote_id_required");
    }
    let quote_valid_until = input.quote_valid_until.trim();
    if quote_valid_until.is_empty() {
        return Err("ltl_customer_quote_expiration_required");
    }
    let current_time = input.current_time.trim();
    if current_time.is_empty() {
        return Err("ltl_customer_quote_current_time_required");
    }
    let actor = input.actor.trim();
    if actor.is_empty() {
        return Err("ltl_customer_quote_actor_required");
    }

    let changed = ltl_customer_quote_changed(input);
    let expired = quote_valid_until <= current_time;
    let rerate_required = changed || expired;
    let expiration_state = if expired && input.override_expired_quote {
        "expired_override"
    } else if expired {
        "expired"
    } else if changed {
        "stale"
    } else {
        "active"
    };
    let customer_approval_state = if input.customer_approved {
        "approved"
    } else if input.customer_approval_required {
        "approval_required"
    } else {
        "not_required"
    };

    let mut blockers = Vec::new();
    if expired && !input.override_expired_quote {
        blockers.push("customer_quote_expired".to_string());
    } else if changed {
        blockers.push("customer_quote_rerate_required".to_string());
    }
    if input.customer_approval_required && !input.customer_approved {
        blockers.push("customer_approval_required".to_string());
    }

    Ok(LtlCustomerQuoteExpirationState {
        order_id: order_id.to_string(),
        quote_id: quote_id.to_string(),
        quote_valid_until: quote_valid_until.to_string(),
        expiration_state: expiration_state.to_string(),
        rerate_required,
        customer_approval_state: customer_approval_state.to_string(),
        can_tender: !blockers.iter().any(|blocker| {
            blocker == "customer_quote_expired" || blocker == "customer_quote_rerate_required"
        }),
        can_approve_billing: blockers.is_empty(),
        blockers,
        approved_by: None,
        approval_method: None,
        approval_note: None,
        actor: actor.to_string(),
        route: ltl_order_customer_quote_expiration_route(order_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_refresh_customer_quote(
    state: &LtlCustomerQuoteExpirationState,
    quote_id: &str,
    quote_valid_until: &str,
    actor: &str,
) -> Result<LtlCustomerQuoteExpirationState, &'static str> {
    let quote_id = quote_id.trim();
    if quote_id.is_empty() {
        return Err("ltl_customer_quote_id_required");
    }
    let quote_valid_until = quote_valid_until.trim();
    if quote_valid_until.is_empty() {
        return Err("ltl_customer_quote_expiration_required");
    }
    let actor = actor.trim();
    if actor.is_empty() {
        return Err("ltl_customer_quote_actor_required");
    }

    Ok(LtlCustomerQuoteExpirationState {
        order_id: state.order_id.clone(),
        quote_id: quote_id.to_string(),
        quote_valid_until: quote_valid_until.to_string(),
        expiration_state: "active".to_string(),
        rerate_required: false,
        customer_approval_state: if state.customer_approval_state == "not_required" {
            "not_required".to_string()
        } else {
            "approval_required".to_string()
        },
        can_tender: true,
        can_approve_billing: state.customer_approval_state == "not_required",
        blockers: if state.customer_approval_state == "not_required" {
            Vec::new()
        } else {
            vec!["customer_approval_required".to_string()]
        },
        approved_by: None,
        approval_method: None,
        approval_note: None,
        actor: actor.to_string(),
        route: ltl_order_customer_quote_refresh_route(&state.order_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_record_customer_quote_approval(
    state: &LtlCustomerQuoteExpirationState,
    approval_state: &str,
    approved_by: &str,
    approval_method: &str,
    approval_note: &str,
) -> Result<LtlCustomerQuoteExpirationState, &'static str> {
    let approval_state = approval_state.trim();
    if approval_state != "approved" {
        return Err("ltl_customer_quote_approval_state_invalid");
    }
    let approved_by = approved_by.trim();
    if approved_by.is_empty() {
        return Err("ltl_customer_quote_approver_required");
    }
    let approval_method = approval_method.trim();
    if approval_method.is_empty() {
        return Err("ltl_customer_quote_approval_method_required");
    }
    let approval_note = approval_note.trim();
    if approval_note.is_empty() {
        return Err("ltl_customer_quote_approval_note_required");
    }

    let mut next = state.clone();
    next.customer_approval_state = approval_state.to_string();
    next.can_tender = !matches!(next.expiration_state.as_str(), "expired" | "stale");
    next.can_approve_billing = next.can_tender;
    next.blockers.clear();
    next.approved_by = Some(approved_by.to_string());
    next.approval_method = Some(approval_method.to_string());
    next.approval_note = Some(approval_note.to_string());
    next.actor = approved_by.to_string();
    next.route = ltl_order_customer_quote_approval_route(&state.order_id);
    Ok(next)
}

fn ltl_customer_quote_expiration_audit_event(
    state: &LtlCustomerQuoteExpirationState,
    operation: &str,
) -> String {
    format!(
        "ltl_customer_quote_{}:{}:{}:{}:{}",
        operation.trim(),
        state.order_id,
        state.quote_id,
        state.expiration_state,
        state.actor
    )
}

fn ltl_convert_quote_to_order(
    input: &LtlQuoteToOrderConversionInput,
) -> Result<LtlQuoteToOrderConversionResult, &'static str> {
    let quote_id = input.quote_id.trim();
    if quote_id.is_empty() {
        return Err("ltl_quote_conversion_quote_required");
    }
    let quote_version = input.quote_version.trim();
    if quote_version.is_empty() {
        return Err("ltl_quote_conversion_version_required");
    }
    if input.customer.trim().is_empty() {
        return Err("ltl_quote_conversion_customer_required");
    }
    if input.shipper.trim().is_empty() {
        return Err("ltl_quote_conversion_shipper_required");
    }
    if input.consignee.trim().is_empty() {
        return Err("ltl_quote_conversion_consignee_required");
    }
    if input.pickup_date.trim().is_empty() {
        return Err("ltl_quote_conversion_pickup_required");
    }
    if input.freight_summary.trim().is_empty() {
        return Err("ltl_quote_conversion_freight_required");
    }
    if input.selected_carrier.trim().is_empty() {
        return Err("ltl_quote_conversion_carrier_required");
    }
    if input.selected_service.trim().is_empty() {
        return Err("ltl_quote_conversion_service_required");
    }
    if input.rate_id.trim().is_empty() {
        return Err("ltl_quote_conversion_rate_required");
    }
    if input.customer_approval_state.trim() != "approved" {
        return Err("ltl_quote_conversion_customer_approval_required");
    }
    if input.actor.trim().is_empty() {
        return Err("ltl_quote_conversion_actor_required");
    }

    let order_id = format!(
        "ltl-from-{}-{}",
        quote_id.replace('/', "-"),
        quote_version.replace('/', "-")
    );
    Ok(LtlQuoteToOrderConversionResult {
        order_id,
        quote_id: quote_id.to_string(),
        quote_version: quote_version.to_string(),
        customer: input.customer.trim().to_string(),
        shipper: input.shipper.trim().to_string(),
        consignee: input.consignee.trim().to_string(),
        pickup_date: input.pickup_date.trim().to_string(),
        freight_summary: input.freight_summary.trim().to_string(),
        selected_carrier: input.selected_carrier.trim().to_string(),
        selected_service: input.selected_service.trim().to_string(),
        rate_id: input.rate_id.trim().to_string(),
        customer_approval_state: input.customer_approval_state.trim().to_string(),
        approved_by: input.approved_by.clone(),
        approved_at: input.approved_at.clone(),
        status: "draft".to_string(),
        actor: input.actor.trim().to_string(),
        route: ltl_order_quote_conversion_route(quote_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_quote_to_order_conversion_audit_event(result: &LtlQuoteToOrderConversionResult) -> String {
    format!(
        "ltl_quote_to_order_conversion:{}:{}:{}:{}:{}:{}",
        result.quote_id,
        result.quote_version,
        result.order_id,
        result.selected_service,
        result.customer_approval_state,
        result.actor
    )
}

fn ltl_customer_approval_type_valid(approval_type: &str) -> bool {
    matches!(
        approval_type.trim(),
        "quote" | "carrier" | "service_level" | "accessorial" | "rebill"
    )
}

fn ltl_customer_approval_state_valid(approval_state: &str) -> bool {
    matches!(
        approval_state.trim(),
        "pending" | "approved" | "rejected" | "not_required"
    )
}

fn ltl_customer_approval_blocker(approval_type: &str) -> String {
    format!("customer_approval_required:{}", approval_type.trim())
}

fn ltl_record_customer_approval(
    request: &LtlCustomerApprovalRequest,
) -> Result<LtlCustomerApproval, &'static str> {
    let order_id = request.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_customer_approval_order_required");
    }
    let approval_id = request.approval_id.trim();
    if approval_id.is_empty() {
        return Err("ltl_customer_approval_id_required");
    }
    let approval_type = request.approval_type.trim();
    if !ltl_customer_approval_type_valid(approval_type) {
        return Err("ltl_customer_approval_type_invalid");
    }
    if request.subject.trim().is_empty() {
        return Err("ltl_customer_approval_subject_required");
    }
    let approval_state = request.approval_state.trim();
    if !ltl_customer_approval_state_valid(approval_state) {
        return Err("ltl_customer_approval_state_invalid");
    }
    if request.actor.trim().is_empty() {
        return Err("ltl_customer_approval_actor_required");
    }

    let blocked =
        request.required && approval_state != "approved" && approval_state != "not_required";
    let blockers = if blocked {
        vec![ltl_customer_approval_blocker(approval_type)]
    } else {
        Vec::new()
    };
    Ok(LtlCustomerApproval {
        order_id: order_id.to_string(),
        approval_id: approval_id.to_string(),
        approval_type: approval_type.to_string(),
        subject: request.subject.trim().to_string(),
        required: request.required,
        approval_state: approval_state.to_string(),
        approver: request.approver.clone(),
        approved_at: request.approved_at.clone(),
        approval_method: request.approval_method.clone(),
        approval_note: request.approval_note.clone(),
        release_state: if blocked { "blocked" } else { "released" }.to_string(),
        can_tender: !blocked,
        can_approve_billing: !blocked,
        blockers,
        actor: request.actor.trim().to_string(),
        route: ltl_order_customer_approvals_route(order_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_decide_customer_approval(
    approval: &LtlCustomerApproval,
    approval_state: &str,
    approver: &str,
    approved_at: &str,
    approval_method: &str,
    approval_note: &str,
) -> Result<LtlCustomerApproval, &'static str> {
    let approval_state = approval_state.trim();
    if !ltl_customer_approval_state_valid(approval_state) || approval_state == "pending" {
        return Err("ltl_customer_approval_state_invalid");
    }
    let approver = approver.trim();
    if approver.is_empty() {
        return Err("ltl_customer_approval_approver_required");
    }
    let approved_at = approved_at.trim();
    if approved_at.is_empty() {
        return Err("ltl_customer_approval_time_required");
    }
    let approval_method = approval_method.trim();
    if approval_method.is_empty() {
        return Err("ltl_customer_approval_method_required");
    }
    let approval_note = approval_note.trim();
    if approval_note.is_empty() {
        return Err("ltl_customer_approval_note_required");
    }

    let blocked =
        approval.required && approval_state != "approved" && approval_state != "not_required";
    let mut next = approval.clone();
    next.approval_state = approval_state.to_string();
    next.approver = Some(approver.to_string());
    next.approved_at = Some(approved_at.to_string());
    next.approval_method = Some(approval_method.to_string());
    next.approval_note = Some(approval_note.to_string());
    next.release_state = if blocked { "blocked" } else { "released" }.to_string();
    next.can_tender = !blocked;
    next.can_approve_billing = !blocked;
    next.blockers = if blocked {
        vec![ltl_customer_approval_blocker(&approval.approval_type)]
    } else {
        Vec::new()
    };
    next.actor = approver.to_string();
    next.route =
        ltl_order_customer_approval_decision_route(&approval.order_id, &approval.approval_id);
    Ok(next)
}

fn ltl_customer_approval_release_gate(
    approvals: &[LtlCustomerApproval],
) -> LtlCustomerApprovalReleaseGate {
    let blockers = approvals
        .iter()
        .flat_map(|approval| approval.blockers.clone())
        .collect::<Vec<_>>();
    LtlCustomerApprovalReleaseGate {
        can_tender: blockers.is_empty(),
        can_approve_billing: blockers.is_empty(),
        blockers,
    }
}

fn ltl_customer_approval_audit_event(approval: &LtlCustomerApproval, operation: &str) -> String {
    format!(
        "ltl_customer_approval_{}:{}:{}:{}:{}:{}",
        operation.trim(),
        approval.order_id,
        approval.approval_id,
        approval.approval_type,
        approval.approval_state,
        approval.actor
    )
}

fn ltl_manual_quote_source_valid(quote_source: &str) -> bool {
    matches!(quote_source.trim(), "spot_quote" | "manual_quote")
}

fn ltl_record_manual_quote(
    request: &LtlManualQuoteRequest,
) -> Result<LtlManualQuote, &'static str> {
    if !request.permission_granted {
        return Err("ltl_manual_quote_permission_required");
    }
    let order_id = request.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_manual_quote_order_required");
    }
    let manual_quote_id = request.manual_quote_id.trim();
    if manual_quote_id.is_empty() {
        return Err("ltl_manual_quote_id_required");
    }
    let quote_source = request.quote_source.trim();
    if !ltl_manual_quote_source_valid(quote_source) {
        return Err("ltl_manual_quote_source_invalid");
    }
    if request.carrier.trim().is_empty() {
        return Err("ltl_manual_quote_carrier_required");
    }
    if request.carrier_contact.trim().is_empty() {
        return Err("ltl_manual_quote_contact_required");
    }
    if request.quoted_amount_cents <= 0 {
        return Err("ltl_manual_quote_amount_required");
    }
    if request.service_level.trim().is_empty() {
        return Err("ltl_manual_quote_service_required");
    }
    if request.expires_at.trim().is_empty() {
        return Err("ltl_manual_quote_expiration_required");
    }
    let evidence_count =
        if request.evidence_document_ids.is_empty() && !request.evidence_note.trim().is_empty() {
            1
        } else {
            request.evidence_document_ids.len()
        };
    if evidence_count == 0 {
        return Err("ltl_manual_quote_evidence_required");
    }
    if request.actor.trim().is_empty() {
        return Err("ltl_manual_quote_actor_required");
    }

    Ok(LtlManualQuote {
        order_id: order_id.to_string(),
        manual_quote_id: manual_quote_id.to_string(),
        quote_source: quote_source.to_string(),
        carrier: request.carrier.trim().to_string(),
        carrier_contact: request.carrier_contact.trim().to_string(),
        quoted_amount_cents: request.quoted_amount_cents,
        service_level: request.service_level.trim().to_string(),
        expires_at: request.expires_at.trim().to_string(),
        evidence_document_ids: request.evidence_document_ids.clone(),
        evidence_note: request.evidence_note.trim().to_string(),
        evidence_count,
        quote_state: "available".to_string(),
        selection_state: "not_selected".to_string(),
        actor: request.actor.trim().to_string(),
        route: ltl_order_manual_quotes_route(order_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_select_manual_quote(
    quote: &LtlManualQuote,
    selected_at: &str,
    actor: &str,
) -> Result<LtlManualQuote, &'static str> {
    if quote.order_id.trim().is_empty() {
        return Err("ltl_manual_quote_order_required");
    }
    if quote.manual_quote_id.trim().is_empty() {
        return Err("ltl_manual_quote_id_required");
    }
    if selected_at.trim().is_empty() {
        return Err("ltl_manual_quote_selection_time_required");
    }
    let actor = actor.trim();
    if actor.is_empty() {
        return Err("ltl_manual_quote_actor_required");
    }

    let mut selected = quote.clone();
    selected.selection_state = "selected".to_string();
    selected.actor = actor.to_string();
    selected.route =
        ltl_order_manual_quote_selection_route(&quote.order_id, &quote.manual_quote_id);
    Ok(selected)
}

fn ltl_manual_quote_audit_event(quote: &LtlManualQuote, operation: &str) -> String {
    format!(
        "ltl_manual_quote_{}:{}:{}:{}:{}:{}:{}",
        operation.trim(),
        quote.order_id,
        quote.manual_quote_id,
        quote.quote_source,
        quote.carrier,
        quote.quoted_amount_cents,
        quote.actor
    )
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

fn ltl_create_volume_quote_request(
    input: &LtlVolumeQuoteRequestInput,
) -> Result<LtlVolumeQuoteWorkflow, &'static str> {
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_volume_quote_order_required");
    }
    if input.customer.trim().is_empty() {
        return Err("ltl_volume_quote_customer_required");
    }
    if input.origin.trim().is_empty() || input.destination.trim().is_empty() {
        return Err("ltl_volume_quote_lane_required");
    }
    if input.linear_feet < 12.0 {
        return Err("ltl_volume_quote_threshold_required");
    }
    if input.weight_lbs <= 0 {
        return Err("ltl_volume_quote_weight_required");
    }
    if input.requested_by.trim().is_empty() {
        return Err("ltl_volume_quote_actor_required");
    }
    if input.reason.trim().is_empty() {
        return Err("ltl_volume_quote_reason_required");
    }

    Ok(LtlVolumeQuoteWorkflow {
        volume_quote_id: format!("{}-volume-quote", order_id),
        order_id: order_id.to_string(),
        customer: input.customer.trim().to_string(),
        origin: input.origin.trim().to_string(),
        destination: input.destination.trim().to_string(),
        linear_feet: ltl_round_one(input.linear_feet),
        weight_lbs: input.weight_lbs,
        freight_class: input.freight_class.trim().to_string(),
        request_state: "requested".to_string(),
        provider_response_state: "pending".to_string(),
        approval_state: "pending".to_string(),
        partial_truckload: input.linear_feet >= 20.0,
        requested_by: input.requested_by.trim().to_string(),
        reason: input.reason.trim().to_string(),
        provider: None,
        quoted_rate_cents: None,
        expires_at: None,
        response_reference: None,
        decision_by: None,
    })
}

fn ltl_record_volume_quote_provider_response(
    workflow: &LtlVolumeQuoteWorkflow,
    response: &LtlVolumeQuoteProviderResponseInput,
) -> Result<LtlVolumeQuoteWorkflow, &'static str> {
    if response.provider.trim().is_empty() {
        return Err("ltl_volume_quote_provider_required");
    }
    if response.quoted_rate_cents <= 0 {
        return Err("ltl_volume_quote_rate_required");
    }
    if response.expires_at.trim().is_empty() {
        return Err("ltl_volume_quote_expiration_required");
    }
    if response.response_reference.trim().is_empty() {
        return Err("ltl_volume_quote_response_reference_required");
    }

    let mut next = workflow.clone();
    next.provider_response_state = "quoted".to_string();
    next.approval_state = "approval_required".to_string();
    next.provider = Some(response.provider.trim().to_string());
    next.quoted_rate_cents = Some(response.quoted_rate_cents);
    next.expires_at = Some(response.expires_at.trim().to_string());
    next.response_reference = Some(response.response_reference.trim().to_string());
    Ok(next)
}

fn ltl_valid_volume_quote_approval_state(state: &str) -> bool {
    matches!(state.trim(), "approved" | "rejected" | "expired")
}

fn ltl_decide_volume_quote(
    workflow: &LtlVolumeQuoteWorkflow,
    approval_state: &str,
    actor: &str,
) -> Result<LtlVolumeQuoteWorkflow, &'static str> {
    if workflow.provider_response_state != "quoted" || workflow.quoted_rate_cents.is_none() {
        return Err("ltl_volume_quote_response_required");
    }
    if !ltl_valid_volume_quote_approval_state(approval_state) {
        return Err("ltl_volume_quote_approval_state_invalid");
    }
    if actor.trim().is_empty() {
        return Err("ltl_volume_quote_actor_required");
    }

    let mut next = workflow.clone();
    next.approval_state = approval_state.trim().to_string();
    next.decision_by = Some(actor.trim().to_string());
    Ok(next)
}

fn ltl_volume_quote_audit_event(
    workflow: &LtlVolumeQuoteWorkflow,
    operation: &str,
    actor: &str,
) -> String {
    format!(
        "ltl_volume_quote_{}:{}:{:.1}:{}:{}",
        operation.trim(),
        workflow.volume_quote_id,
        workflow.linear_feet,
        workflow.approval_state,
        actor.trim()
    )
}

fn ltl_volume_quote_decision_audit_event(workflow: &LtlVolumeQuoteWorkflow) -> String {
    format!(
        "ltl_volume_quote_decision:{}:{}:{}:{}:{}",
        workflow.volume_quote_id,
        workflow.approval_state,
        workflow.decision_by.as_deref().unwrap_or(""),
        workflow.quoted_rate_cents.unwrap_or_default(),
        workflow.expires_at.as_deref().unwrap_or("")
    )
}

fn ltl_guaranteed_service_profile(service_level: &str) -> Option<(&'static str, bool, bool, i64)> {
    match service_level.trim() {
        "guaranteed" => Some(("guaranteed_delivery", false, false, 10)),
        "guaranteed_am" => Some(("am_delivery", true, true, 15)),
        "time_definite" => Some(("time_definite", false, true, 20)),
        _ => None,
    }
}

fn ltl_apply_guaranteed_service(
    input: &LtlGuaranteedServiceInput,
) -> Result<LtlGuaranteedServiceQuote, &'static str> {
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_guaranteed_order_required");
    }
    if input.pickup_date.trim().is_empty() || input.requested_delivery_date.trim().is_empty() {
        return Err("ltl_guaranteed_date_required");
    }
    let Some((guarantee_type, am_delivery, time_definite, surcharge_percent)) =
        ltl_guaranteed_service_profile(&input.service_level)
    else {
        return Err("ltl_guaranteed_service_level_invalid");
    };
    if time_definite && input.delivery_window.trim().is_empty() {
        return Err("ltl_guaranteed_delivery_window_required");
    }
    if input.base_rate_cents <= 0 {
        return Err("ltl_guaranteed_base_rate_required");
    }

    let mut restriction_codes = Vec::new();
    if !input.carrier_supports_guaranteed {
        restriction_codes.push("carrier_guaranteed_unavailable".to_string());
    }
    if !input.lane_allows_guaranteed {
        restriction_codes.push("lane_guaranteed_restricted".to_string());
    }

    let guaranteed = restriction_codes.is_empty();
    let guaranteed_cost_cents = if guaranteed {
        input.base_rate_cents * surcharge_percent / 100
    } else {
        0
    };
    let total_rate_cents = input.base_rate_cents + guaranteed_cost_cents;
    let service_failure_eligible = guaranteed
        && input
            .delivered_at
            .as_deref()
            .is_some_and(|delivered_at| delivered_at.trim() > input.requested_delivery_date.trim());
    let failure_rule = if service_failure_eligible && am_delivery {
        "missed_am_delivery_window"
    } else if service_failure_eligible && time_definite {
        "missed_time_definite_window"
    } else if service_failure_eligible {
        "missed_guaranteed_delivery_date"
    } else {
        "not_eligible"
    };
    let rating_label = if guaranteed_cost_cents > 0 {
        format!(
            "{} +{}",
            match guarantee_type {
                "am_delivery" => "Guaranteed AM",
                "time_definite" => "Time-definite",
                _ => "Guaranteed",
            },
            ltl_money(guaranteed_cost_cents)
        )
    } else {
        "Guaranteed unavailable".to_string()
    };

    Ok(LtlGuaranteedServiceQuote {
        order_id: order_id.to_string(),
        service_level: input.service_level.trim().to_string(),
        guarantee_type: guarantee_type.to_string(),
        guaranteed,
        am_delivery,
        time_definite,
        guaranteed_cost_cents,
        total_rate_cents,
        restriction_codes,
        service_failure_eligible,
        failure_rule: failure_rule.to_string(),
        rating_label,
    })
}

fn ltl_guaranteed_service_audit_event(quote: &LtlGuaranteedServiceQuote, actor: &str) -> String {
    format!(
        "ltl_guaranteed_service:{}:{}:{}:{}:{}",
        quote.order_id,
        quote.service_level,
        quote.total_rate_cents,
        if quote.service_failure_eligible {
            "eligible"
        } else {
            "not_eligible"
        },
        actor.trim()
    )
}

fn ltl_money(cents: i64) -> String {
    format!("${}.{:02}", cents / 100, cents.abs() % 100)
}

fn ltl_apply_tariff_rules(
    input: &LtlTariffQuoteInput,
    rules: &[LtlTariffRule],
) -> Result<LtlTariffQuote, &'static str> {
    if input.order_id.trim().is_empty() {
        return Err("ltl_tariff_order_required");
    }
    if input.carrier.trim().is_empty() {
        return Err("ltl_tariff_carrier_required");
    }
    if input.weight_lbs <= 0 {
        return Err("ltl_tariff_weight_required");
    }
    if input.base_rate_cents_per_cwt <= 0 {
        return Err("ltl_tariff_rate_required");
    }

    let mut rated_weight_lbs = input.weight_lbs;
    let mut rated_class = input.freight_class.trim().to_string();
    let mut customer_multiplier_percent = 100;
    let mut minimum_charge_cents = 0;
    let mut applied_rule_ids = Vec::new();
    let mut explanations = Vec::new();

    for rule in rules.iter().filter(|rule| rule.active) {
        let rule_type = rule.rule_type.trim();
        if !LTL_TARIFF_RULE_TYPES.contains(&rule_type) {
            return Err("ltl_tariff_rule_type_invalid");
        }
        applied_rule_ids.push(rule.rule_id.trim().to_string());
        match rule_type {
            "tariff" => explanations.push(format!(
                "Applied tariff {} for {}",
                rule.rule_id.trim(),
                input.carrier.trim()
            )),
            "deficit" => {
                if rule.value > rated_weight_lbs {
                    explanations.push(format!(
                        "Deficit rated from {} lb to {} lb",
                        rated_weight_lbs, rule.value
                    ));
                    rated_weight_lbs = rule.value;
                }
            }
            "minimum_charge" => {
                minimum_charge_cents = minimum_charge_cents.max(rule.value);
                explanations.push(format!(
                    "Minimum charge checked at {}",
                    ltl_money(rule.value)
                ));
            }
            "fak" => {
                explanations.push(format!("FAK class {} rated as {}", rated_class, rule.value));
                rated_class = rule.value.to_string();
            }
            "class_exception" => {
                explanations.push(format!(
                    "Class exception for NMFC {} rated as {}",
                    input.nmfc.trim(),
                    rule.value
                ));
                rated_class = rule.value.to_string();
            }
            "customer_pricing" => {
                customer_multiplier_percent = rule.value;
                explanations.push(format!("Customer pricing applied at {}%", rule.value));
            }
            _ => {}
        }
    }

    let mut linehaul_cents = (rated_weight_lbs * input.base_rate_cents_per_cwt + 99) / 100;
    linehaul_cents = linehaul_cents.max(minimum_charge_cents);
    linehaul_cents = linehaul_cents * customer_multiplier_percent / 100;
    let total_cents = linehaul_cents + input.fuel_cents + input.accessorial_cents;

    Ok(LtlTariffQuote {
        order_id: input.order_id.trim().to_string(),
        customer: input.customer.trim().to_string(),
        carrier: input.carrier.trim().to_string(),
        rated_weight_lbs,
        rated_class,
        linehaul_cents,
        fuel_cents: input.fuel_cents,
        accessorial_cents: input.accessorial_cents,
        total_cents,
        applied_rule_ids,
        explanations,
    })
}

fn ltl_tariff_quote_audit_event(quote: &LtlTariffQuote, actor: &str) -> String {
    format!(
        "ltl_tariff_quote:{}:{}:{}:{}:{}",
        quote.order_id,
        quote.carrier,
        quote.total_cents,
        quote.applied_rule_ids.len(),
        actor.trim()
    )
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
        "restricted" => Some("restricted"),
        _ => None,
    }
}

fn ltl_rate_selection_allowed(row: &LtlRateComparisonRow) -> bool {
    row.selection_state == "selectable"
}

fn ltl_rate_expiration_change_reasons(input: &LtlRateExpirationInput) -> Vec<String> {
    let mut reasons = Vec::new();
    if input.freight_changed {
        reasons.push("freight_changed".to_string());
    }
    if input.pickup_date_changed {
        reasons.push("pickup_date_changed".to_string());
    }
    if input.accessorials_changed {
        reasons.push("accessorials_changed".to_string());
    }
    if input.carrier_changed {
        reasons.push("carrier_changed".to_string());
    }
    if input.quote_expiration_changed {
        reasons.push("quote_expiration_changed".to_string());
    }
    reasons
}

fn ltl_evaluate_rate_expiration(
    input: &LtlRateExpirationInput,
) -> Result<LtlRateExpirationState, &'static str> {
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_rate_expiration_order_required");
    }
    let quote_id = input.quote_id.trim();
    if quote_id.is_empty() {
        return Err("ltl_rate_expiration_quote_required");
    }
    let rate_id = input.rate_id.trim();
    if rate_id.is_empty() {
        return Err("ltl_rate_expiration_rate_required");
    }
    if input.rate_expires_at.trim().is_empty() || input.current_time.trim().is_empty() {
        return Err("ltl_rate_expiration_time_required");
    }
    if input.actor.trim().is_empty() {
        return Err("ltl_rate_expiration_actor_required");
    }

    let change_reasons = ltl_rate_expiration_change_reasons(input);
    let expired = input.rate_expires_at.as_str() <= input.current_time.as_str();
    let stale = !change_reasons.is_empty();
    let blocked = (expired || stale) && !input.override_stale_or_expired_rate;
    let rate_state = if expired && input.override_stale_or_expired_rate {
        "expired_override"
    } else if stale && input.override_stale_or_expired_rate {
        "stale_override"
    } else if expired {
        "expired"
    } else if stale {
        "stale"
    } else {
        "active"
    };
    let rerate_state = if stale || expired {
        "rerate_required"
    } else {
        "current"
    };
    let blockers = if blocked && expired {
        vec!["rate_expired".to_string()]
    } else if blocked && stale {
        vec!["rate_rerate_required".to_string()]
    } else {
        Vec::new()
    };

    Ok(LtlRateExpirationState {
        order_id: order_id.to_string(),
        quote_id: quote_id.to_string(),
        rate_id: rate_id.to_string(),
        rate_expires_at: input.rate_expires_at.trim().to_string(),
        rate_state: rate_state.to_string(),
        rerate_state: rerate_state.to_string(),
        change_reasons,
        blockers,
        can_tender: !blocked,
        actor: input.actor.trim().to_string(),
        route: ltl_order_rate_expiration_route(order_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_record_rate_rerate(
    state: &LtlRateExpirationState,
    quote_id: &str,
    rate_id: &str,
    rate_expires_at: &str,
    actor: &str,
) -> Result<LtlRateExpirationState, &'static str> {
    let quote_id = quote_id.trim();
    if quote_id.is_empty() {
        return Err("ltl_rate_expiration_quote_required");
    }
    let rate_id = rate_id.trim();
    if rate_id.is_empty() {
        return Err("ltl_rate_expiration_rate_required");
    }
    let rate_expires_at = rate_expires_at.trim();
    if rate_expires_at.is_empty() {
        return Err("ltl_rate_expiration_time_required");
    }
    let actor = actor.trim();
    if actor.is_empty() {
        return Err("ltl_rate_expiration_actor_required");
    }

    Ok(LtlRateExpirationState {
        order_id: state.order_id.clone(),
        quote_id: quote_id.to_string(),
        rate_id: rate_id.to_string(),
        rate_expires_at: rate_expires_at.to_string(),
        rate_state: "active".to_string(),
        rerate_state: "refreshed".to_string(),
        change_reasons: Vec::new(),
        blockers: Vec::new(),
        can_tender: true,
        actor: actor.to_string(),
        route: ltl_order_rate_rerate_route(&state.order_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_rate_expiration_audit_event(state: &LtlRateExpirationState, operation: &str) -> String {
    format!(
        "ltl_rate_expiration_{}:{}:{}:{}:{}:{}",
        operation.trim(),
        state.order_id,
        state.quote_id,
        state.rate_id,
        state.rate_state,
        state.actor
    )
}

fn ltl_lowest_cost_rate_id(rows: &[LtlRateComparisonRow]) -> Option<&str> {
    rows.iter()
        .filter(|row| ltl_rate_selection_allowed(row))
        .min_by_key(|row| row.total_cents)
        .map(|row| row.rate_id.as_str())
}

fn ltl_percentage(numerator: i32, denominator: i32) -> i32 {
    if denominator <= 0 {
        0
    } else {
        (numerator * 100 + denominator / 2) / denominator
    }
}

fn ltl_calculate_lane_reliability_metric(
    input: &LtlLaneReliabilityMetricInput,
) -> Result<LtlLaneReliabilityMetric, &'static str> {
    let carrier = input.carrier.trim();
    if carrier.is_empty() {
        return Err("ltl_lane_reliability_carrier_required");
    }
    let origin = input.origin.trim();
    let destination = input.destination.trim();
    if origin.is_empty() || destination.is_empty() {
        return Err("ltl_lane_reliability_lane_required");
    }
    if input.total_shipments <= 0 {
        return Err("ltl_lane_reliability_shipments_required");
    }
    if input.on_time_shipments < 0
        || input.exception_shipments < 0
        || input.damage_shipments < 0
        || input.shortage_shipments < 0
        || input.on_time_shipments > input.total_shipments
        || input.exception_shipments > input.total_shipments
        || input.damage_shipments > input.total_shipments
        || input.shortage_shipments > input.total_shipments
    {
        return Err("ltl_lane_reliability_metric_invalid");
    }
    let calculation_date = input.calculation_date.trim();
    if calculation_date.is_empty() || ltl_parse_date_parts(calculation_date).is_none() {
        return Err("ltl_lane_reliability_calculation_date_required");
    }
    let source = input.source.trim();
    if source.is_empty() {
        return Err("ltl_lane_reliability_source_required");
    }

    let on_time_percent = ltl_percentage(input.on_time_shipments, input.total_shipments);
    let exception_percent = ltl_percentage(input.exception_shipments, input.total_shipments);
    let service_score = (on_time_percent
        - input.exception_shipments
        - input.damage_shipments
        - input.shortage_shipments)
        .clamp(0, 100);
    let lane = format!("{origin} -> {destination}");

    Ok(LtlLaneReliabilityMetric {
        metric_id: format!("{carrier}-{origin}-{destination}-reliability"),
        carrier: carrier.to_string(),
        lane,
        customer: input.customer.trim().to_string(),
        terminal: input.terminal.trim().to_string(),
        exception_type: input.exception_type.trim().to_string(),
        on_time_percent,
        exception_percent,
        service_score,
        calculation_date: calculation_date.to_string(),
        source_metrics: vec![
            format!("total_shipments={}", input.total_shipments),
            format!("on_time_shipments={}", input.on_time_shipments),
            format!("exception_shipments={}", input.exception_shipments),
            format!("damage_shipments={}", input.damage_shipments),
            format!("shortage_shipments={}", input.shortage_shipments),
            format!("source={source}"),
        ],
    })
}

fn ltl_apply_lane_reliability_to_rate_rows(
    rows: &mut [LtlRateComparisonRow],
    metrics: &[LtlLaneReliabilityMetric],
) {
    for row in rows {
        if let Some(metric) = metrics.iter().find(|metric| metric.carrier == row.carrier) {
            row.reliability_score = metric.service_score;
        }
    }
}

fn ltl_lane_reliability_audit_event(
    metric: &LtlLaneReliabilityMetric,
    operation: &str,
    actor: &str,
) -> String {
    format!(
        "ltl_lane_reliability_{}:{}:{}:{}:{}:{}:{}",
        operation.trim(),
        metric.metric_id,
        metric.carrier,
        metric.lane,
        metric.service_score,
        metric.calculation_date,
        actor.trim()
    )
}

fn ltl_commodity_is_prohibited(commodity: &str, prohibited_commodities: &[String]) -> bool {
    let commodity = commodity.trim().to_ascii_lowercase();
    prohibited_commodities
        .iter()
        .any(|prohibited| prohibited.trim().eq_ignore_ascii_case(&commodity))
}

fn ltl_evaluate_commodity_restrictions(
    profile: &LtlCommodityRestrictionProfile,
    capability: &LtlCarrierCommodityCapability,
) -> Result<LtlCommodityRestrictionResult, &'static str> {
    let commodity = profile.commodity.trim();
    if commodity.is_empty() {
        return Err("ltl_commodity_restriction_commodity_required");
    }
    let carrier = capability.carrier.trim();
    if carrier.is_empty() {
        return Err("ltl_commodity_restriction_carrier_required");
    }

    let mut restriction_codes = Vec::new();
    let mut reasons = Vec::new();

    if profile.hazmat && !capability.supports_hazmat {
        restriction_codes.push("hazmat_not_supported".to_string());
        reasons.push("hazmat not supported".to_string());
    }
    if profile.food_grade && !capability.supports_food_grade {
        restriction_codes.push("food_grade_not_supported".to_string());
        reasons.push("food grade not supported".to_string());
    }
    if profile.temperature_controlled && !capability.supports_temperature_control {
        restriction_codes.push("temperature_not_supported".to_string());
        reasons.push("temperature control not supported".to_string());
    }
    if profile.oversized && !capability.supports_oversized {
        restriction_codes.push("oversized_not_supported".to_string());
        reasons.push("oversized freight not supported".to_string());
    }
    if (profile.high_value || profile.declared_value_cents > 0) && !capability.supports_high_value {
        restriction_codes.push("high_value_not_supported".to_string());
        reasons.push("high value freight not supported".to_string());
    }
    if ltl_commodity_is_prohibited(commodity, &capability.prohibited_commodities) {
        restriction_codes.push("commodity_prohibited".to_string());
        reasons.push(format!("{commodity} is prohibited"));
    }

    let blocked = !restriction_codes.is_empty();
    let plain_reason = if blocked {
        format!("{carrier} cannot be selected: {}.", reasons.join("; "))
    } else {
        format!("{carrier} accepts {commodity}.")
    };

    Ok(LtlCommodityRestrictionResult {
        carrier: carrier.to_string(),
        commodity: commodity.to_string(),
        blocked,
        restriction_codes,
        plain_reason,
    })
}

fn ltl_apply_commodity_restrictions_to_rate(
    row: &LtlRateComparisonRow,
    profile: &LtlCommodityRestrictionProfile,
    capability: &LtlCarrierCommodityCapability,
) -> Result<LtlRateComparisonRow, &'static str> {
    let restriction = ltl_evaluate_commodity_restrictions(profile, capability)?;
    let mut restricted = row.clone();
    if restriction.blocked {
        restricted.selection_state = "restricted".to_string();
    }
    Ok(restricted)
}

fn ltl_valid_insurance_liability_approval_state(state: &str) -> bool {
    matches!(state.trim(), "pending" | "approved" | "rejected")
}

fn ltl_insurance_liability_release_state(approval_required: bool, approval_state: &str) -> String {
    if approval_required && approval_state != "approved" {
        "approval_required".to_string()
    } else {
        "insurance_clear".to_string()
    }
}

fn ltl_create_insurance_liability_review(
    input: &LtlInsuranceLiabilityInput,
) -> Result<LtlInsuranceLiabilityReview, &'static str> {
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_insurance_liability_order_required");
    }
    if input.declared_value_cents < 0
        || input.carrier_liability_cents < 0
        || input.excess_insurance_cents < 0
        || input.high_value_threshold_cents < 0
    {
        return Err("ltl_insurance_liability_amount_invalid");
    }

    let approval_state = input.approval_state.trim();
    if !ltl_valid_insurance_liability_approval_state(approval_state) {
        return Err("ltl_insurance_liability_approval_state_invalid");
    }

    let actor = input.actor.trim();
    if actor.is_empty() {
        return Err("ltl_insurance_liability_actor_required");
    }

    let decision_note = input.decision_note.trim();
    if decision_note.is_empty() {
        return Err("ltl_insurance_liability_decision_note_required");
    }

    let approved_by = input
        .approved_by
        .trim()
        .is_empty()
        .then(|| None)
        .unwrap_or_else(|| Some(input.approved_by.trim().to_string()));
    if approval_state == "approved" && approved_by.is_none() {
        return Err("ltl_insurance_liability_approver_required");
    }

    let covered_cents = input.carrier_liability_cents + input.excess_insurance_cents;
    let claim_exposure_cents = (input.declared_value_cents - covered_cents).max(0);
    let high_value = input.high_value_threshold_cents > 0
        && input.declared_value_cents >= input.high_value_threshold_cents;
    let underinsured = claim_exposure_cents > 0;
    let approval_required = high_value || underinsured;
    let release_state = ltl_insurance_liability_release_state(approval_required, approval_state);

    Ok(LtlInsuranceLiabilityReview {
        review_id: format!("{order_id}-insurance-liability"),
        order_id: order_id.to_string(),
        declared_value_cents: input.declared_value_cents,
        carrier_liability_cents: input.carrier_liability_cents,
        excess_insurance_cents: input.excess_insurance_cents,
        claim_exposure_cents,
        high_value,
        underinsured,
        approval_required,
        approval_state: approval_state.to_string(),
        approved_by,
        release_state,
        decision_history: vec![LtlInsuranceLiabilityDecision {
            decision: approval_state.to_string(),
            actor: actor.to_string(),
            note: decision_note.to_string(),
        }],
    })
}

fn ltl_record_insurance_liability_decision(
    review: &LtlInsuranceLiabilityReview,
    approval_state: &str,
    approved_by: &str,
    decision_note: &str,
) -> Result<LtlInsuranceLiabilityReview, &'static str> {
    let approval_state = approval_state.trim();
    if !ltl_valid_insurance_liability_approval_state(approval_state) {
        return Err("ltl_insurance_liability_approval_state_invalid");
    }
    let approved_by = approved_by.trim();
    if approved_by.is_empty() {
        return Err("ltl_insurance_liability_approver_required");
    }
    let decision_note = decision_note.trim();
    if decision_note.is_empty() {
        return Err("ltl_insurance_liability_decision_note_required");
    }

    let mut next = review.clone();
    next.approval_state = approval_state.to_string();
    next.approved_by = Some(approved_by.to_string());
    next.release_state =
        ltl_insurance_liability_release_state(next.approval_required, approval_state);
    next.decision_history.push(LtlInsuranceLiabilityDecision {
        decision: approval_state.to_string(),
        actor: approved_by.to_string(),
        note: decision_note.to_string(),
    });
    Ok(next)
}

fn ltl_insurance_liability_audit_event(
    review: &LtlInsuranceLiabilityReview,
    operation: &str,
    actor: &str,
) -> String {
    format!(
        "ltl_insurance_liability_{}:{}:{}:{}:{}:{}:{}",
        operation.trim(),
        review.review_id,
        review.order_id,
        review.declared_value_cents,
        review.claim_exposure_cents,
        review.approval_state,
        actor.trim()
    )
}

fn ltl_evaluate_high_value_controls(
    input: &LtlHighValueControlInput,
) -> Result<LtlHighValueControlState, &'static str> {
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_high_value_order_required");
    }
    if input.declared_value_cents < 0 || input.high_value_threshold_cents < 0 {
        return Err("ltl_high_value_amount_invalid");
    }
    let actor = input.actor.trim();
    if actor.is_empty() {
        return Err("ltl_high_value_actor_required");
    }

    let high_value = input.high_value_threshold_cents > 0
        && input.declared_value_cents >= input.high_value_threshold_cents;
    let approved_by = if input.approved_by.trim().is_empty() {
        None
    } else {
        Some(input.approved_by.trim().to_string())
    };
    let approval_complete =
        !high_value || (input.approval_state.trim() == "approved" && approved_by.is_some());
    let insurance_review_complete = input
        .insurance_review
        .as_ref()
        .map(|review| {
            review.order_id == order_id
                && review.high_value == high_value
                && review.release_state == "insurance_clear"
        })
        .unwrap_or(!high_value);
    let liability_exposure_cents = input
        .insurance_review
        .as_ref()
        .map(|review| review.claim_exposure_cents)
        .unwrap_or(input.declared_value_cents);
    let carrier_eligible = !high_value || input.carrier_supports_high_value;
    let required_document_ids = input
        .required_document_ids
        .iter()
        .map(|document_id| document_id.trim().to_string())
        .filter(|document_id| !document_id.is_empty())
        .collect::<Vec<_>>();
    let documentation_complete = !high_value || !required_document_ids.is_empty();

    let mut blockers = Vec::new();
    if !approval_complete {
        blockers.push("high_value_approval_required".to_string());
    }
    if !insurance_review_complete {
        blockers.push("high_value_insurance_review_required".to_string());
    }
    if !carrier_eligible {
        blockers.push("high_value_carrier_ineligible".to_string());
    }
    if !documentation_complete {
        blockers.push("high_value_documentation_required".to_string());
    }
    let can_tender = blockers.is_empty();
    let release_state = if can_tender {
        "high_value_clear"
    } else {
        "high_value_blocked"
    }
    .to_string();

    Ok(LtlHighValueControlState {
        order_id: order_id.to_string(),
        declared_value_cents: input.declared_value_cents,
        high_value_threshold_cents: input.high_value_threshold_cents,
        high_value,
        approval_state: input.approval_state.trim().to_string(),
        approved_by,
        approval_complete,
        insurance_review_id: input
            .insurance_review
            .as_ref()
            .map(|review| review.review_id.clone()),
        insurance_review_complete,
        liability_exposure_cents,
        carrier: input.carrier.trim().to_string(),
        carrier_eligible,
        required_document_ids,
        documentation_complete,
        can_tender,
        release_state,
        blockers,
        actor: actor.to_string(),
        route: ltl_order_high_value_controls_route(order_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_high_value_controls_audit_event(
    state: &LtlHighValueControlState,
    operation: &str,
) -> String {
    format!(
        "ltl_high_value_{}:{}:{}:{}:{}:{}",
        operation.trim(),
        state.order_id,
        state.declared_value_cents,
        state.liability_exposure_cents,
        state.release_state,
        state.actor
    )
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

fn ltl_validate_carrier_credentials(
    input: &LtlCarrierCredentialInput,
) -> Result<LtlCarrierCredentialHealth, &'static str> {
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_carrier_credentials_order_required");
    }
    let carrier = input.carrier.trim();
    if carrier.is_empty() {
        return Err("ltl_carrier_credentials_carrier_required");
    }
    let account_number = input.account_number.trim();
    if account_number.is_empty() {
        return Err("ltl_carrier_credentials_account_required");
    }

    let scac = input.scac.trim();
    let billing_account = input.billing_account.trim();
    let mut blockers = Vec::new();
    if scac.is_empty() {
        blockers.push("scac_missing".to_string());
    }
    if !input.api_credentials_present {
        blockers.push("api_credentials_missing".to_string());
    }
    if billing_account.is_empty() {
        blockers.push("billing_account_missing".to_string());
    }
    if !input.tender_capable {
        blockers.push("tender_capability_missing".to_string());
    }

    let tender_allowed = blockers.is_empty();
    Ok(LtlCarrierCredentialHealth {
        order_id: order_id.to_string(),
        carrier: carrier.to_string(),
        account_number: account_number.to_string(),
        scac: scac.to_string(),
        billing_account: billing_account.to_string(),
        health_state: if tender_allowed { "valid" } else { "invalid" }.to_string(),
        last_validated_at: input.last_validated_at.trim().to_string(),
        tender_allowed,
        blockers,
    })
}

fn ltl_carrier_credential_tender_gate(
    health: &LtlCarrierCredentialHealth,
) -> Result<(), &'static str> {
    if health.tender_allowed && health.health_state == "valid" {
        Ok(())
    } else {
        Err("ltl_carrier_credentials_invalid")
    }
}

fn ltl_carrier_credential_audit_event(
    health: &LtlCarrierCredentialHealth,
    operation: &str,
    actor: &str,
) -> String {
    format!(
        "ltl_carrier_credentials_{}:{}:{}:{}:{}:{}:{}",
        operation.trim(),
        health.order_id,
        health.carrier,
        health.health_state,
        health.blockers.len(),
        health.last_validated_at,
        actor.trim()
    )
}

fn ltl_list_contains_case_insensitive(values: &[String], selected: &str) -> bool {
    values
        .iter()
        .any(|value| value.trim().eq_ignore_ascii_case(selected.trim()))
}

fn ltl_missing_required_values(required: &[String], present: &[String]) -> Vec<String> {
    required
        .iter()
        .filter_map(|required_value| {
            let required_value = required_value.trim();
            if required_value.is_empty()
                || present
                    .iter()
                    .any(|value| value.trim().eq_ignore_ascii_case(required_value))
            {
                None
            } else {
                Some(required_value.to_string())
            }
        })
        .collect()
}

fn ltl_evaluate_customer_routing_constraints(
    constraints: &LtlCustomerRoutingConstraints,
    selection: &LtlCustomerRoutingSelection,
    has_override_permission: bool,
    override_reason: &str,
) -> LtlCustomerRoutingConstraintResult {
    let mut blocked_reasons = Vec::new();

    if !constraints.required_carriers.is_empty()
        && !ltl_list_contains_case_insensitive(&constraints.required_carriers, &selection.carrier)
    {
        blocked_reasons.push("carrier_not_allowed".to_string());
    }
    if !constraints.required_service_levels.is_empty()
        && !ltl_list_contains_case_insensitive(
            &constraints.required_service_levels,
            &selection.service_level,
        )
    {
        blocked_reasons.push("service_level_not_allowed".to_string());
    }
    if !constraints.required_accounts.is_empty()
        && !ltl_list_contains_case_insensitive(&constraints.required_accounts, &selection.account)
    {
        blocked_reasons.push("account_not_allowed".to_string());
    }
    if !constraints.required_label_formats.is_empty()
        && !ltl_list_contains_case_insensitive(
            &constraints.required_label_formats,
            &selection.label_format,
        )
    {
        blocked_reasons.push("label_format_not_allowed".to_string());
    }

    let required_documents =
        ltl_missing_required_values(&constraints.required_documents, &selection.documents);
    if !required_documents.is_empty() {
        blocked_reasons.push("required_document_missing".to_string());
    }

    let override_required = !blocked_reasons.is_empty();
    let override_permitted = override_required
        && constraints.override_allowed
        && has_override_permission
        && !override_reason.trim().is_empty();

    LtlCustomerRoutingConstraintResult {
        customer: constraints.customer.trim().to_string(),
        compatible: !override_required || override_permitted,
        override_required,
        override_permitted,
        blocked_reasons,
        required_documents,
    }
}

fn ltl_customer_routing_constraint_audit_event(
    result: &LtlCustomerRoutingConstraintResult,
    actor: &str,
) -> String {
    let state = if result.compatible {
        if result.override_required {
            "override"
        } else {
            "compliant"
        }
    } else {
        "blocked"
    };
    format!(
        "ltl_routing_constraints:{}:{}:{}:{}",
        result.customer,
        state,
        result.blocked_reasons.join("|"),
        actor.trim()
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

fn ltl_supported_label_formats() -> Vec<LtlLabelFormatDefinition> {
    vec![
        LtlLabelFormatDefinition {
            code: "4x6".to_string(),
            label: "4x6 Shipping Label".to_string(),
            document_type: "shipping_label".to_string(),
            carrier_template_required: false,
        },
        LtlLabelFormatDefinition {
            code: "8.5x11".to_string(),
            label: "8.5x11 Shipping Label".to_string(),
            document_type: "shipping_label".to_string(),
            carrier_template_required: false,
        },
        LtlLabelFormatDefinition {
            code: "pallet".to_string(),
            label: "Pallet Label".to_string(),
            document_type: "pallet_label".to_string(),
            carrier_template_required: false,
        },
        LtlLabelFormatDefinition {
            code: "carton".to_string(),
            label: "Carton Label".to_string(),
            document_type: "carton_label".to_string(),
            carrier_template_required: false,
        },
        LtlLabelFormatDefinition {
            code: "carrier_specific".to_string(),
            label: "Carrier-Specific Label".to_string(),
            document_type: "carrier_label".to_string(),
            carrier_template_required: true,
        },
    ]
}

fn ltl_label_format_definition(format: &str) -> Option<LtlLabelFormatDefinition> {
    ltl_supported_label_formats()
        .into_iter()
        .find(|definition| definition.code.eq_ignore_ascii_case(format.trim()))
}

fn ltl_generate_label_with_format(
    request: &LtlLabelFormatRequest,
) -> Result<LtlGeneratedLabel, &'static str> {
    let order_id = request.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_label_order_required");
    }
    let carrier = request.carrier.trim();
    if carrier.is_empty() {
        return Err("ltl_label_carrier_required");
    }
    let pro_number = request.pro_number.trim();
    if pro_number.is_empty() {
        return Err("ltl_label_pro_required");
    }
    let definition =
        ltl_label_format_definition(&request.format).ok_or("ltl_label_format_invalid")?;
    let template_id = request
        .carrier_template_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if definition.carrier_template_required && template_id.is_none() {
        return Err("ltl_label_carrier_template_required");
    }
    let label_scope = request.label_scope.trim();
    if label_scope.is_empty() {
        return Err("ltl_label_scope_required");
    }
    let generated_document_link = request.generated_document_link.trim();
    if generated_document_link.is_empty() {
        return Err("ltl_label_document_link_required");
    }
    let piece_token = request
        .piece_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(label_scope);

    Ok(LtlGeneratedLabel {
        label_id: format!("{order_id}-label-{}-{piece_token}-1", definition.code),
        order_id: order_id.to_string(),
        carrier: carrier.to_string(),
        pro_number: pro_number.to_string(),
        format: definition.code.to_string(),
        label_scope: label_scope.to_string(),
        piece_id: request
            .piece_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string),
        carrier_template_id: template_id.map(str::to_string),
        generated_document_link: generated_document_link.to_string(),
        metadata: vec![format!("carrier={carrier}"), format!("pro={pro_number}")],
        actor: request.actor.trim().to_string(),
        generated_at: request.generated_at.trim().to_string(),
        generation_count: 1,
        regenerated_from: None,
        label_state: "generated".to_string(),
        last_action_at: request.generated_at.trim().to_string(),
        reprint_count: 0,
        voided_by: None,
        voided_at: None,
    })
}

fn ltl_regenerate_label_format(
    label: &LtlGeneratedLabel,
    actor: &str,
    generated_at: &str,
) -> LtlGeneratedLabel {
    let mut regenerated = label.clone();
    regenerated.regenerated_from = Some(label.label_id.clone());
    regenerated.generation_count = label.generation_count + 1;
    regenerated.label_id = format!(
        "{}-label-{}-{}-{}",
        label.order_id,
        label.format,
        label
            .piece_id
            .as_deref()
            .unwrap_or(label.label_scope.as_str()),
        regenerated.generation_count
    );
    regenerated.actor = actor.trim().to_string();
    regenerated.generated_at = generated_at.trim().to_string();
    regenerated.label_state = "regenerated".to_string();
    regenerated.last_action_at = generated_at.trim().to_string();
    regenerated
}

fn ltl_label_format_audit_event(label: &LtlGeneratedLabel, operation: &str, actor: &str) -> String {
    format!(
        "ltl_label_{}:{}:{}:{}:{}:{}",
        operation.trim(),
        label.order_id,
        label.label_id,
        label.format,
        label.label_scope,
        actor.trim()
    )
}

fn ltl_generate_multi_piece_labels(
    requests: &[LtlLabelFormatRequest],
) -> Result<Vec<LtlGeneratedLabel>, &'static str> {
    let base = requests.first().ok_or("ltl_label_piece_required")?;
    requests
        .iter()
        .map(|request| {
            let normalized = LtlLabelFormatRequest {
                order_id: if request.order_id.trim().is_empty() {
                    base.order_id.clone()
                } else {
                    request.order_id.clone()
                },
                carrier: if request.carrier.trim().is_empty() {
                    base.carrier.clone()
                } else {
                    request.carrier.clone()
                },
                pro_number: if request.pro_number.trim().is_empty() {
                    base.pro_number.clone()
                } else {
                    request.pro_number.clone()
                },
                format: if request.format.trim().is_empty() {
                    base.format.clone()
                } else {
                    request.format.clone()
                },
                label_scope: if request.label_scope.trim().is_empty() {
                    base.label_scope.clone()
                } else {
                    request.label_scope.clone()
                },
                piece_id: request.piece_id.clone().or_else(|| base.piece_id.clone()),
                carrier_template_id: request
                    .carrier_template_id
                    .clone()
                    .or_else(|| base.carrier_template_id.clone()),
                generated_document_link: if request.generated_document_link.trim().is_empty() {
                    base.generated_document_link.clone()
                } else {
                    request.generated_document_link.clone()
                },
                actor: if request.actor.trim().is_empty() {
                    base.actor.clone()
                } else {
                    request.actor.clone()
                },
                generated_at: if request.generated_at.trim().is_empty() {
                    base.generated_at.clone()
                } else {
                    request.generated_at.clone()
                },
            };
            if normalized
                .piece_id
                .as_deref()
                .unwrap_or("")
                .trim()
                .is_empty()
            {
                return Err("ltl_label_piece_required");
            }
            ltl_generate_label_with_format(&normalized)
        })
        .collect()
}

fn ltl_label_can_reprint(label: &LtlGeneratedLabel) -> bool {
    label.label_state != "voided"
}

fn ltl_label_lifecycle_action(
    label: &LtlGeneratedLabel,
    action: &str,
    actor: &str,
    occurred_at: &str,
) -> Result<LtlGeneratedLabel, &'static str> {
    let actor = actor.trim();
    if actor.is_empty() {
        return Err("ltl_label_actor_required");
    }
    let occurred_at = occurred_at.trim();
    if occurred_at.is_empty() {
        return Err("ltl_label_time_required");
    }
    match action.trim() {
        "regenerate" => Ok(ltl_regenerate_label_format(label, actor, occurred_at)),
        "reprint" => {
            if !ltl_label_can_reprint(label) {
                return Err("ltl_label_reprint_voided");
            }
            let mut reprinted = label.clone();
            reprinted.label_state = "reprinted".to_string();
            reprinted.reprint_count += 1;
            reprinted.actor = actor.to_string();
            reprinted.last_action_at = occurred_at.to_string();
            Ok(reprinted)
        }
        "void" => {
            let mut voided = label.clone();
            voided.label_state = "voided".to_string();
            voided.actor = actor.to_string();
            voided.last_action_at = occurred_at.to_string();
            voided.voided_by = Some(actor.to_string());
            voided.voided_at = Some(occurred_at.to_string());
            Ok(voided)
        }
        _ => Err("ltl_label_lifecycle_action_invalid"),
    }
}

fn ltl_label_lifecycle_audit_event(label: &LtlGeneratedLabel, operation: &str) -> String {
    format!(
        "ltl_label_{}:{}:{}:{}:{}:{}:{}",
        operation.trim(),
        label.order_id,
        label.label_id,
        label
            .piece_id
            .as_deref()
            .unwrap_or(label.label_scope.as_str()),
        label.format,
        label.actor,
        label.last_action_at
    )
}

fn ltl_freight_hierarchy_unit_type_valid(unit_type: &str) -> bool {
    matches!(unit_type.trim(), "pallet" | "carton" | "piece")
}

fn ltl_freight_hierarchy_line_total(
    freight_lines: &[LtlFreightLineItem],
    field: &str,
) -> Result<i64, &'static str> {
    freight_lines
        .iter()
        .map(|line| {
            let value = if field == "pieces" {
                line.pieces.trim()
            } else {
                line.weight.trim()
            };
            value
                .parse::<i64>()
                .map_err(|_| "ltl_freight_hierarchy_total_invalid")
        })
        .sum()
}

fn ltl_validate_freight_hierarchy(
    input: &LtlFreightHierarchyInput,
) -> Result<LtlFreightHierarchyState, &'static str> {
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_freight_hierarchy_order_required");
    }
    if input.handling_units.is_empty() {
        return Err("ltl_freight_hierarchy_unit_required");
    }
    if input.actor.trim().is_empty() {
        return Err("ltl_freight_hierarchy_actor_required");
    }

    let unit_ids = input
        .handling_units
        .iter()
        .map(|unit| unit.unit_id.trim().to_string())
        .collect::<Vec<_>>();
    for unit in &input.handling_units {
        if unit.unit_id.trim().is_empty()
            || unit.piece_count <= 0
            || unit.weight_lbs <= 0
            || unit.length_in <= 0
            || unit.width_in <= 0
            || unit.height_in <= 0
        {
            return Err("ltl_freight_hierarchy_unit_required");
        }
        if !ltl_freight_hierarchy_unit_type_valid(&unit.unit_type) {
            return Err("ltl_freight_hierarchy_unit_type_invalid");
        }
        if let Some(parent_id) = unit.parent_id.as_deref() {
            if !unit_ids.iter().any(|id| id == parent_id.trim()) {
                return Err("ltl_freight_hierarchy_parent_missing");
            }
        }
    }

    let top_level_units = input
        .handling_units
        .iter()
        .filter(|unit| unit.parent_id.as_deref().unwrap_or("").trim().is_empty())
        .collect::<Vec<_>>();
    let total_pieces = top_level_units.iter().map(|unit| unit.piece_count).sum();
    let total_weight_lbs = top_level_units.iter().map(|unit| unit.weight_lbs).sum();
    let freight_line_pieces = ltl_freight_hierarchy_line_total(&input.freight_lines, "pieces")?;
    let freight_line_weight_lbs = ltl_freight_hierarchy_line_total(&input.freight_lines, "weight")?;
    let mut blockers = Vec::new();
    if total_pieces != freight_line_pieces {
        blockers.push("freight_hierarchy_piece_total_mismatch".to_string());
    }
    if total_weight_lbs != freight_line_weight_lbs {
        blockers.push("freight_hierarchy_weight_total_mismatch".to_string());
    }
    let label_ids = input
        .handling_units
        .iter()
        .flat_map(|unit| unit.label_ids.clone())
        .collect::<Vec<_>>();

    Ok(LtlFreightHierarchyState {
        order_id: order_id.to_string(),
        unit_count: input.handling_units.len(),
        total_pieces,
        total_weight_lbs,
        freight_line_pieces,
        freight_line_weight_lbs,
        label_ids,
        validation_state: if blockers.is_empty() {
            "valid"
        } else {
            "blocked"
        }
        .to_string(),
        blockers,
        actor: input.actor.trim().to_string(),
        route: ltl_order_freight_hierarchy_route(order_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_freight_hierarchy_audit_event(state: &LtlFreightHierarchyState, operation: &str) -> String {
    format!(
        "ltl_freight_hierarchy_{}:{}:{}:{}:{}:{}:{}",
        operation.trim(),
        state.order_id,
        state.unit_count,
        state.total_pieces,
        state.total_weight_lbs,
        state.validation_state,
        state.actor
    )
}

fn ltl_validate_hazmat_documentation(
    input: &LtlHazmatDocumentationInput,
) -> Result<LtlHazmatDocumentationState, &'static str> {
    let order_id = input.order_id.trim();
    let un_number = input.un_number.trim();
    let packing_group = input.packing_group.trim();
    let hazard_class = input.hazard_class.trim();
    let emergency_contact = input.emergency_contact.trim();
    let actor = input.actor.trim();
    if order_id.is_empty() {
        return Err("ltl_hazmat_order_required");
    }
    if actor.is_empty() {
        return Err("ltl_hazmat_actor_required");
    }

    let hazmat_required = input.freight_lines.iter().any(|line| line.hazardous);
    let mut blockers = Vec::new();
    let mut required_documents = Vec::new();
    if hazmat_required {
        required_documents.push("sds".to_string());
        required_documents.push("hazmat_declaration".to_string());
        if un_number.is_empty() {
            return Err("ltl_hazmat_un_number_required");
        }
        if packing_group.is_empty() {
            return Err("ltl_hazmat_packing_group_required");
        }
        if hazard_class.is_empty() {
            return Err("ltl_hazmat_hazard_class_required");
        }
        if emergency_contact.is_empty() {
            return Err("ltl_hazmat_emergency_contact_required");
        }
        if input.sds_document_id.trim().is_empty() {
            blockers.push("hazmat_sds_required".to_string());
        }
        if input
            .hazmat_document_ids
            .iter()
            .all(|document_id| document_id.trim().is_empty())
        {
            blockers.push("hazmat_document_required".to_string());
        }
        if !input.carrier_supports_hazmat {
            blockers.push("hazmat_carrier_incompatible".to_string());
        }
    }

    let validation_state = if blockers.is_empty() {
        "valid".to_string()
    } else {
        "blocked".to_string()
    };
    let documentation_complete = hazmat_required
        && !blockers.iter().any(|blocker| {
            blocker == "hazmat_sds_required" || blocker == "hazmat_document_required"
        });

    Ok(LtlHazmatDocumentationState {
        order_id: order_id.to_string(),
        un_number: un_number.to_string(),
        packing_group: packing_group.to_string(),
        hazard_class: hazard_class.to_string(),
        emergency_contact: emergency_contact.to_string(),
        sds_document_id: input.sds_document_id.trim().to_string(),
        hazmat_document_ids: input
            .hazmat_document_ids
            .iter()
            .map(|document_id| document_id.trim().to_string())
            .filter(|document_id| !document_id.is_empty())
            .collect(),
        required_documents,
        hazmat_required,
        documentation_complete,
        carrier: input.carrier.trim().to_string(),
        carrier_compatible: !hazmat_required || input.carrier_supports_hazmat,
        validation_state,
        blockers,
        actor: actor.to_string(),
        route: ltl_order_hazmat_validation_route(order_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_hazmat_documentation_audit_event(
    state: &LtlHazmatDocumentationState,
    operation: &str,
) -> String {
    format!(
        "ltl_hazmat_{}:{}:{}:{}:{}:{}:{}",
        operation.trim(),
        state.order_id,
        state.un_number,
        state.hazard_class,
        state.packing_group,
        state.validation_state,
        state.actor
    )
}

fn ltl_temperature_seasonal_rule_valid(rule: &str) -> bool {
    matches!(
        rule.trim(),
        "" | "none"
            | "winter_freeze"
            | "summer_heat"
            | "reefer_required"
            | "controlled_temperature"
    )
}

fn ltl_validate_temperature_protection(
    input: &LtlTemperatureProtectionInput,
) -> Result<LtlTemperatureProtectionState, &'static str> {
    let order_id = input.order_id.trim();
    let pickup_date = input.pickup_date.trim();
    let delivery_date = input.delivery_date.trim();
    let seasonal_rule = input.seasonal_rule.trim();
    let actor = input.actor.trim();
    if order_id.is_empty() {
        return Err("ltl_temperature_order_required");
    }
    if pickup_date.is_empty() {
        return Err("ltl_temperature_pickup_required");
    }
    if delivery_date.is_empty() {
        return Err("ltl_temperature_delivery_required");
    }
    if actor.is_empty() {
        return Err("ltl_temperature_actor_required");
    }
    if !ltl_temperature_seasonal_rule_valid(seasonal_rule) {
        return Err("ltl_temperature_seasonal_rule_invalid");
    }
    if let (Some(min_temp), Some(max_temp)) = (input.min_temp_f, input.max_temp_f) {
        if min_temp > max_temp {
            return Err("ltl_temperature_range_invalid");
        }
    }

    let temperature_required = input.freeze_protection
        || input.protect_from_heat
        || input.reefer_required
        || input.controlled_temperature_required
        || input.freight_lines.iter().any(|line| line.temperature);
    let mut blockers = Vec::new();
    if temperature_required && (input.min_temp_f.is_none() || input.max_temp_f.is_none()) {
        blockers.push("temperature_range_required".to_string());
    }
    if temperature_required && !input.carrier_supports_temperature_control {
        blockers.push("temperature_carrier_incompatible".to_string());
    }

    let mut applied_rules = Vec::new();
    if temperature_required && !seasonal_rule.is_empty() && seasonal_rule != "none" {
        applied_rules.push(seasonal_rule.to_string());
    }
    let rating_state = if temperature_required {
        "temperature_protected"
    } else {
        "standard"
    }
    .to_string();
    let validation_state = if blockers.is_empty() {
        "valid"
    } else {
        "blocked"
    }
    .to_string();

    Ok(LtlTemperatureProtectionState {
        order_id: order_id.to_string(),
        pickup_date: pickup_date.to_string(),
        delivery_date: delivery_date.to_string(),
        freeze_protection: input.freeze_protection,
        protect_from_heat: input.protect_from_heat,
        reefer_required: input.reefer_required,
        controlled_temperature_required: input.controlled_temperature_required,
        min_temp_f: input.min_temp_f,
        max_temp_f: input.max_temp_f,
        seasonal_rule: seasonal_rule.to_string(),
        applied_rules,
        temperature_required,
        rating_state,
        carrier: input.carrier.trim().to_string(),
        carrier_eligible: !temperature_required || input.carrier_supports_temperature_control,
        validation_state,
        blockers,
        actor: actor.to_string(),
        route: ltl_order_temperature_protection_validation_route(order_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_temperature_protection_audit_event(
    state: &LtlTemperatureProtectionState,
    operation: &str,
) -> String {
    format!(
        "ltl_temperature_{}:{}:{}:{}:{}:{}",
        operation.trim(),
        state.order_id,
        state.seasonal_rule,
        state.rating_state,
        state.validation_state,
        state.actor
    )
}

fn ltl_temperature_embargo_type_valid(embargo_type: &str) -> bool {
    matches!(embargo_type.trim(), "freeze" | "heat" | "seasonal")
}

fn ltl_temperature_embargo_profile_incompatible(embargo_type: &str, profile: &str) -> bool {
    matches!(
        (embargo_type.trim(), profile.trim()),
        ("freeze", "freeze_sensitive")
            | ("freeze", "temperature_sensitive")
            | ("heat", "heat_sensitive")
            | ("heat", "temperature_sensitive")
            | ("seasonal", "freeze_sensitive")
            | ("seasonal", "heat_sensitive")
            | ("seasonal", "temperature_sensitive")
    )
}

fn ltl_evaluate_temperature_embargo(
    input: &LtlTemperatureEmbargoInput,
) -> Result<LtlTemperatureEmbargoState, &'static str> {
    let order_id = input.order_id.trim();
    let embargo_id = input.embargo_id.trim();
    let embargo_type = input.embargo_type.trim();
    let embargo_source = input.embargo_source.trim();
    let effective_start = input.effective_start.trim();
    let effective_end = input.effective_end.trim();
    let shipment_lane = input.shipment_lane.trim();
    let shipment_temperature_profile = input.shipment_temperature_profile.trim();
    let exception_path = input.exception_path.trim();
    let actor = input.actor.trim();
    if order_id.is_empty() {
        return Err("ltl_temperature_embargo_order_required");
    }
    if embargo_id.is_empty() {
        return Err("ltl_temperature_embargo_id_required");
    }
    if !ltl_temperature_embargo_type_valid(embargo_type) {
        return Err("ltl_temperature_embargo_type_invalid");
    }
    if embargo_source.is_empty() {
        return Err("ltl_temperature_embargo_source_required");
    }
    if effective_start.is_empty() {
        return Err("ltl_temperature_embargo_effective_start_required");
    }
    if effective_end.is_empty() {
        return Err("ltl_temperature_embargo_effective_end_required");
    }
    if shipment_lane.is_empty() {
        return Err("ltl_temperature_embargo_shipment_lane_required");
    }
    if shipment_temperature_profile.is_empty() {
        return Err("ltl_temperature_embargo_profile_required");
    }
    if exception_path.is_empty() {
        return Err("ltl_temperature_embargo_exception_path_required");
    }
    if actor.is_empty() {
        return Err("ltl_temperature_embargo_actor_required");
    }

    let affected_lanes = input
        .affected_lanes
        .iter()
        .map(|lane| lane.trim())
        .filter(|lane| !lane.is_empty())
        .map(str::to_string)
        .collect::<Vec<_>>();
    if affected_lanes.is_empty() {
        return Err("ltl_temperature_embargo_lane_required");
    }

    let override_approved_by = input
        .override_approved_by
        .as_ref()
        .map(|approver| approver.trim())
        .filter(|approver| !approver.is_empty())
        .map(str::to_string);
    let override_reason = input
        .override_reason
        .as_ref()
        .map(|reason| reason.trim())
        .filter(|reason| !reason.is_empty())
        .map(str::to_string);
    if override_approved_by.is_some() && override_reason.is_none() {
        return Err("ltl_temperature_embargo_override_reason_required");
    }

    let lane_affected = affected_lanes.iter().any(|lane| lane == shipment_lane);
    let incompatible_shipment = lane_affected
        && ltl_temperature_embargo_profile_incompatible(embargo_type, shipment_temperature_profile);
    let override_audit_required = incompatible_shipment && override_approved_by.is_some();
    let mut blockers = Vec::new();
    let embargo_state = if override_audit_required {
        "override_approved"
    } else if incompatible_shipment {
        blockers.push("temperature_embargo_active".to_string());
        "blocked"
    } else {
        "clear"
    }
    .to_string();

    Ok(LtlTemperatureEmbargoState {
        order_id: order_id.to_string(),
        embargo_id: embargo_id.to_string(),
        embargo_type: embargo_type.to_string(),
        embargo_source: embargo_source.to_string(),
        effective_start: effective_start.to_string(),
        effective_end: effective_end.to_string(),
        affected_lane_count: affected_lanes.len(),
        affected_lanes,
        shipment_lane: shipment_lane.to_string(),
        shipment_temperature_profile: shipment_temperature_profile.to_string(),
        incompatible_shipment,
        embargo_state,
        exception_path: exception_path.to_string(),
        override_approved_by,
        override_reason,
        override_audit_required,
        blockers,
        actor: actor.to_string(),
        route: ltl_order_temperature_embargoes_route(order_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_temperature_embargo_audit_event(
    state: &LtlTemperatureEmbargoState,
    operation: &str,
) -> String {
    format!(
        "ltl_temperature_embargo_{}:{}:{}:{}:{}:{}",
        operation.trim(),
        state.embargo_id,
        state.order_id,
        state.embargo_type,
        state.embargo_state,
        state.actor
    )
}

fn ltl_kpi_filter_value_required(value: &str) -> bool {
    !value.trim().is_empty()
}

fn ltl_kpi_metric_valid(value: i32, total_shipments: i32) -> bool {
    value >= 0 && value <= total_shipments
}

fn ltl_calculate_kpi_report(input: &LtlKpiReportInput) -> Result<LtlKpiReport, &'static str> {
    let customer = input.customer.trim();
    let carrier = input.carrier.trim();
    let lane = input.lane.trim();
    let terminal = input.terminal.trim();
    if !ltl_kpi_filter_value_required(customer)
        || !ltl_kpi_filter_value_required(carrier)
        || !ltl_kpi_filter_value_required(lane)
        || !ltl_kpi_filter_value_required(terminal)
    {
        return Err("ltl_kpi_filter_required");
    }

    let date_from = input.date_from.trim();
    let date_to = input.date_to.trim();
    if date_from.is_empty() || date_to.is_empty() {
        return Err("ltl_kpi_date_range_required");
    }
    if ltl_parse_date_parts(date_from).is_none() || ltl_parse_date_parts(date_to).is_none() {
        return Err("ltl_kpi_date_invalid");
    }
    if input.total_shipments <= 0 {
        return Err("ltl_kpi_shipments_required");
    }
    if !ltl_kpi_metric_valid(input.on_time_pickups, input.total_shipments)
        || !ltl_kpi_metric_valid(input.on_time_deliveries, input.total_shipments)
        || !ltl_kpi_metric_valid(input.claims, input.total_shipments)
        || !ltl_kpi_metric_valid(input.reweighs, input.total_shipments)
        || !ltl_kpi_metric_valid(input.reclasses, input.total_shipments)
        || !ltl_kpi_metric_valid(input.invoice_variances, input.total_shipments)
        || !ltl_kpi_metric_valid(input.damaged_shipments, input.total_shipments)
        || !(0..=100).contains(&input.carrier_scorecard)
    {
        return Err("ltl_kpi_metric_invalid");
    }

    let calculation_date = input.calculation_date.trim();
    if calculation_date.is_empty() || ltl_parse_date_parts(calculation_date).is_none() {
        return Err("ltl_kpi_calculation_date_required");
    }
    let source = input.source.trim();
    if source.is_empty() {
        return Err("ltl_kpi_source_required");
    }
    let actor = input.actor.trim();
    if actor.is_empty() {
        return Err("ltl_kpi_actor_required");
    }

    Ok(LtlKpiReport {
        filters: LtlKpiFilters {
            customer: customer.to_string(),
            carrier: carrier.to_string(),
            lane: lane.to_string(),
            terminal: terminal.to_string(),
            date_from: date_from.to_string(),
            date_to: date_to.to_string(),
        },
        total_shipments: input.total_shipments,
        on_time_pickup_rate: ltl_percentage(input.on_time_pickups, input.total_shipments),
        on_time_delivery_rate: ltl_percentage(input.on_time_deliveries, input.total_shipments),
        claims_ratio: ltl_percentage(input.claims, input.total_shipments),
        reweigh_rate: ltl_percentage(input.reweighs, input.total_shipments),
        reclass_rate: ltl_percentage(input.reclasses, input.total_shipments),
        invoice_variance_rate: ltl_percentage(input.invoice_variances, input.total_shipments),
        damage_rate: ltl_percentage(input.damaged_shipments, input.total_shipments),
        carrier_scorecard: input.carrier_scorecard,
        calculation_date: calculation_date.to_string(),
        source: source.to_string(),
        source_metrics: vec![
            format!("total_shipments={}", input.total_shipments),
            format!("on_time_pickups={}", input.on_time_pickups),
            format!("on_time_deliveries={}", input.on_time_deliveries),
            format!("claims={}", input.claims),
            format!("reweighs={}", input.reweighs),
            format!("reclasses={}", input.reclasses),
            format!("invoice_variances={}", input.invoice_variances),
            format!("damaged_shipments={}", input.damaged_shipments),
            format!("carrier_scorecard={}", input.carrier_scorecard),
            format!("source={source}"),
        ],
        actor: actor.to_string(),
        route: ltl_order_kpis_refresh_route(),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_kpi_report_audit_event(report: &LtlKpiReport, operation: &str) -> String {
    format!(
        "ltl_kpi_{}:{}:{}:{}:{}:{}:{}:{}",
        operation.trim(),
        report.filters.customer,
        report.filters.carrier,
        report.filters.lane,
        report.filters.date_from,
        report.filters.date_to,
        report.calculation_date,
        report.actor
    )
}

fn ltl_sla_timestamp_state(actual: &Option<String>, due_at: &str) -> String {
    match actual.as_ref().map(|value| value.trim()) {
        Some(actual_at) if !actual_at.is_empty() && actual_at <= due_at => "met".to_string(),
        Some(actual_at) if !actual_at.is_empty() => "missed".to_string(),
        _ => "pending".to_string(),
    }
}

fn ltl_classify_customer_sla_rule(
    input: &LtlCustomerSlaRuleInput,
) -> Result<LtlCustomerSlaClassification, &'static str> {
    let order_id = input.order_id.trim();
    let rule_id = input.rule_id.trim();
    let customer = input.customer.trim();
    let lane = input.lane.trim();
    let service_level = input.service_level.trim();
    let delivery_requirement = input.delivery_requirement.trim();
    let pickup_due_at = input.pickup_due_at.trim();
    let delivery_due_at = input.delivery_due_at.trim();
    let calculation_date = input.calculation_date.trim();
    let source = input.source.trim();
    let actor = input.actor.trim();
    if order_id.is_empty() {
        return Err("ltl_customer_sla_order_required");
    }
    if rule_id.is_empty() {
        return Err("ltl_customer_sla_rule_required");
    }
    if customer.is_empty() {
        return Err("ltl_customer_sla_customer_required");
    }
    if lane.is_empty() {
        return Err("ltl_customer_sla_lane_required");
    }
    if service_level.is_empty() {
        return Err("ltl_customer_sla_service_level_required");
    }
    let mut matched_accessorials = input
        .accessorials
        .iter()
        .map(|accessorial| accessorial.trim())
        .filter(|accessorial| !accessorial.is_empty())
        .map(str::to_string)
        .collect::<Vec<_>>();
    if matched_accessorials.is_empty() {
        return Err("ltl_customer_sla_accessorial_required");
    }
    matched_accessorials.sort();
    if delivery_requirement.is_empty() {
        return Err("ltl_customer_sla_delivery_requirement_required");
    }
    if pickup_due_at.is_empty() {
        return Err("ltl_customer_sla_pickup_due_required");
    }
    if delivery_due_at.is_empty() {
        return Err("ltl_customer_sla_delivery_due_required");
    }
    if calculation_date.is_empty() || ltl_parse_date_parts(calculation_date).is_none() {
        return Err("ltl_customer_sla_calculation_date_required");
    }
    if source.is_empty() {
        return Err("ltl_customer_sla_source_required");
    }
    if actor.is_empty() {
        return Err("ltl_customer_sla_actor_required");
    }

    let pickup_sla_state = ltl_sla_timestamp_state(&input.actual_pickup_at, pickup_due_at);
    let delivery_sla_state = ltl_sla_timestamp_state(&input.actual_delivery_at, delivery_due_at);
    let mut blockers = Vec::new();
    if pickup_sla_state == "missed" {
        blockers.push("sla_pickup_missed".to_string());
    }
    if delivery_sla_state == "missed" {
        blockers.push("sla_delivery_missed".to_string());
    }
    let saved_view = if !blockers.is_empty() {
        "sla_missed"
    } else if pickup_sla_state == "pending" || delivery_sla_state == "pending" {
        "sla_watch"
    } else {
        "sla_on_track"
    };
    let alert_state = if blockers.is_empty() {
        "clear"
    } else {
        "alert_required"
    };
    let billing_readiness_state = if blockers.is_empty() {
        "billing_ready"
    } else {
        "billing_hold"
    };

    Ok(LtlCustomerSlaClassification {
        order_id: order_id.to_string(),
        rule_id: rule_id.to_string(),
        customer: customer.to_string(),
        lane: lane.to_string(),
        service_level: service_level.to_string(),
        matched_accessorials,
        delivery_requirement: delivery_requirement.to_string(),
        pickup_sla_state,
        delivery_sla_state,
        saved_view: saved_view.to_string(),
        alert_state: alert_state.to_string(),
        billing_readiness_state: billing_readiness_state.to_string(),
        blockers,
        calculation_date: calculation_date.to_string(),
        source: source.to_string(),
        actor: actor.to_string(),
        route: ltl_order_customer_sla_classification_route(order_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_customer_sla_audit_event(
    classification: &LtlCustomerSlaClassification,
    operation: &str,
) -> String {
    format!(
        "ltl_customer_sla_{}:{}:{}:{}:{}:{}:{}",
        operation.trim(),
        classification.rule_id,
        classification.order_id,
        classification.customer,
        classification.delivery_sla_state,
        classification.billing_readiness_state,
        classification.actor
    )
}

fn ltl_scorecard_metric_valid(score: i32) -> bool {
    (0..=100).contains(&score)
}

fn ltl_calculate_carrier_scorecard(
    input: &LtlCarrierScorecardInput,
) -> Result<LtlCarrierScorecard, &'static str> {
    let order_id = input.order_id.trim();
    let carrier_id = input.carrier_id.trim();
    let carrier = input.carrier.trim();
    let calculation_date = input.calculation_date.trim();
    let source = input.source.trim();
    let actor = input.actor.trim();
    if order_id.is_empty() {
        return Err("ltl_carrier_scorecard_order_required");
    }
    if carrier_id.is_empty() {
        return Err("ltl_carrier_scorecard_id_required");
    }
    if carrier.is_empty() {
        return Err("ltl_carrier_scorecard_carrier_required");
    }
    if !ltl_scorecard_metric_valid(input.price_score)
        || !ltl_scorecard_metric_valid(input.service_score)
        || !ltl_scorecard_metric_valid(input.claims_score)
        || !ltl_scorecard_metric_valid(input.invoice_accuracy_score)
        || !ltl_scorecard_metric_valid(input.exception_score)
        || !ltl_scorecard_metric_valid(input.tracking_quality_score)
        || !ltl_scorecard_metric_valid(input.responsiveness_score)
    {
        return Err("ltl_carrier_scorecard_metric_invalid");
    }
    if calculation_date.is_empty() || ltl_parse_date_parts(calculation_date).is_none() {
        return Err("ltl_carrier_scorecard_calculation_date_required");
    }
    if source.is_empty() {
        return Err("ltl_carrier_scorecard_source_required");
    }
    if actor.is_empty() {
        return Err("ltl_carrier_scorecard_actor_required");
    }

    let total = input.price_score
        + input.service_score
        + input.claims_score
        + input.invoice_accuracy_score
        + input.exception_score
        + input.tracking_quality_score
        + input.responsiveness_score;
    let overall_score = ltl_percentage(total, 700);

    Ok(LtlCarrierScorecard {
        order_id: order_id.to_string(),
        carrier_id: carrier_id.to_string(),
        carrier: carrier.to_string(),
        overall_score,
        price_score: input.price_score,
        service_score: input.service_score,
        claims_score: input.claims_score,
        invoice_accuracy_score: input.invoice_accuracy_score,
        exception_score: input.exception_score,
        tracking_quality_score: input.tracking_quality_score,
        responsiveness_score: input.responsiveness_score,
        calculation_date: calculation_date.to_string(),
        source: source.to_string(),
        source_metrics: vec![
            format!("price_score={}", input.price_score),
            format!("service_score={}", input.service_score),
            format!("claims_score={}", input.claims_score),
            format!("invoice_accuracy_score={}", input.invoice_accuracy_score),
            format!("exception_score={}", input.exception_score),
            format!("tracking_quality_score={}", input.tracking_quality_score),
            format!("responsiveness_score={}", input.responsiveness_score),
            format!("source={source}"),
        ],
        actor: actor.to_string(),
        route: ltl_order_carrier_scorecard_refresh_route(order_id, carrier_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_apply_carrier_scorecards_to_rate_rows(
    rows: &mut [LtlRateComparisonRow],
    scorecards: &[LtlCarrierScorecard],
) {
    for row in rows {
        if let Some(scorecard) = scorecards
            .iter()
            .find(|scorecard| scorecard.carrier == row.carrier)
        {
            row.reliability_score = scorecard.overall_score;
        }
    }
}

fn ltl_carrier_scorecard_audit_event(scorecard: &LtlCarrierScorecard, operation: &str) -> String {
    format!(
        "ltl_carrier_scorecard_{}:{}:{}:{}:{}:{}:{}",
        operation.trim(),
        scorecard.carrier_id,
        scorecard.order_id,
        scorecard.carrier,
        scorecard.overall_score,
        scorecard.calculation_date,
        scorecard.actor
    )
}

fn ltl_import_source_valid(source: &str) -> bool {
    matches!(source.trim(), "csv" | "api" | "customer_portal")
}

fn ltl_clean_non_empty_values(values: &[String]) -> Vec<String> {
    values
        .iter()
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .collect()
}

fn ltl_validate_import_request(
    input: &LtlImportRequestInput,
) -> Result<LtlImportRequest, &'static str> {
    let import_id = input.import_id.trim();
    let source = input.source.trim();
    let external_reference = input.external_reference.trim();
    let actor = input.actor.trim();
    if import_id.is_empty() {
        return Err("ltl_import_id_required");
    }
    if !ltl_import_source_valid(source) {
        return Err("ltl_import_source_invalid");
    }
    if external_reference.is_empty() {
        return Err("ltl_import_external_reference_required");
    }
    if actor.is_empty() {
        return Err("ltl_import_actor_required");
    }

    let customer = input.customer.trim();
    let shipper = input.shipper.trim();
    let consignee = input.consignee.trim();
    let freight_summary = input.freight_summary.trim();
    let accessorials = ltl_clean_non_empty_values(&input.accessorials);
    let references = ltl_clean_non_empty_values(&input.references);
    let mut validation_errors = Vec::new();
    if customer.is_empty() {
        validation_errors.push("ltl_import_customer_required".to_string());
    }
    if shipper.is_empty() {
        validation_errors.push("ltl_import_shipper_required".to_string());
    }
    if consignee.is_empty() {
        validation_errors.push("ltl_import_consignee_required".to_string());
    }
    if freight_summary.is_empty() {
        validation_errors.push("ltl_import_freight_required".to_string());
    }
    if accessorials.is_empty() {
        validation_errors.push("ltl_import_accessorial_required".to_string());
    }
    if references.is_empty() {
        validation_errors.push("ltl_import_reference_required".to_string());
    }
    let import_state = if validation_errors.is_empty() {
        "ready_to_create"
    } else {
        "needs_review"
    };
    let review_state = if validation_errors.is_empty() {
        "clear"
    } else {
        "routed_to_review"
    };

    Ok(LtlImportRequest {
        import_id: import_id.to_string(),
        source: source.to_string(),
        external_reference: external_reference.to_string(),
        customer: customer.to_string(),
        shipper: shipper.to_string(),
        consignee: consignee.to_string(),
        freight_summary: freight_summary.to_string(),
        accessorial_count: accessorials.len(),
        accessorials,
        reference_count: references.len(),
        references,
        import_state: import_state.to_string(),
        review_state: review_state.to_string(),
        validation_errors,
        actor: actor.to_string(),
        route: ltl_order_import_validation_route(),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_import_audit_event(import: &LtlImportRequest, operation: &str) -> String {
    format!(
        "ltl_import_{}:{}:{}:{}:{}:{}",
        operation.trim(),
        import.import_id,
        import.source,
        import.import_state,
        import.review_state,
        import.actor
    )
}

fn ltl_report_export_domain_valid(domain: &str) -> bool {
    matches!(
        domain.trim(),
        "orders" | "rates" | "tracking" | "billing" | "exceptions" | "claims" | "kpis"
    )
}

fn ltl_report_export_format_valid(format: &str) -> bool {
    matches!(format.trim(), "csv" | "xlsx" | "json")
}

fn ltl_report_export_allowed(permissions: &[&str]) -> bool {
    ltl_has_permission(permissions, "ltl.orders.export")
        || ltl_has_permission(permissions, "search.export")
        || ltl_has_permission(permissions, "ltl.orders.admin")
        || ltl_has_permission(permissions, "search.admin")
}

fn ltl_prepare_export_report(
    request: &LtlExportReportRequest,
    permissions: &[&str],
) -> Result<LtlExportReport, &'static str> {
    if !ltl_report_export_allowed(permissions) {
        return Err("ltl_report_export_permission_required");
    }
    let report_id = request.report_id.trim();
    let company_scope = request.company_scope.trim();
    let format = request.format.trim();
    let actor = request.actor.trim();
    if company_scope.is_empty() {
        return Err("ltl_report_export_company_scope_required");
    }
    if report_id.is_empty() {
        return Err("ltl_report_export_id_required");
    }
    let exported_domains = ltl_clean_non_empty_values(&request.requested_domains);
    if exported_domains.is_empty() {
        return Err("ltl_report_export_domain_required");
    }
    if exported_domains
        .iter()
        .any(|domain| !ltl_report_export_domain_valid(domain))
    {
        return Err("ltl_report_export_domain_invalid");
    }
    if !ltl_report_export_format_valid(format) {
        return Err("ltl_report_export_format_invalid");
    }
    if actor.is_empty() {
        return Err("ltl_report_export_actor_required");
    }

    let filters = LtlKpiFilters {
        customer: request.filters.customer.trim().to_string(),
        carrier: request.filters.carrier.trim().to_string(),
        lane: request.filters.lane.trim().to_string(),
        terminal: request.filters.terminal.trim().to_string(),
        date_from: request.filters.date_from.trim().to_string(),
        date_to: request.filters.date_to.trim().to_string(),
    };
    let domain_list = exported_domains.join(",");

    Ok(LtlExportReport {
        report_id: report_id.to_string(),
        company_scope: company_scope.to_string(),
        domain_count: exported_domains.len(),
        exported_domains,
        filters: filters.clone(),
        format: format.to_string(),
        export_state: "ready".to_string(),
        redaction: "financial_and_private_notes_redacted".to_string(),
        audit_metadata: vec![
            format!("company_scope={company_scope}"),
            format!("domains={domain_list}"),
            format!("format={format}"),
            format!("customer={}", filters.customer),
            format!("carrier={}", filters.carrier),
            format!("date_range={}..{}", filters.date_from, filters.date_to),
        ],
        actor: actor.to_string(),
        route: ltl_order_report_export_route(report_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_export_report_audit_event(report: &LtlExportReport, operation: &str) -> String {
    format!(
        "ltl_report_{}:{}:{}:{}:{}:{}",
        operation.trim(),
        report.report_id,
        report.company_scope,
        report.domain_count,
        report.format,
        report.actor
    )
}

fn ltl_export_print_workflow_valid(workflow: &str) -> bool {
    matches!(
        workflow.trim(),
        "order_list"
            | "order_detail"
            | "bol"
            | "labels"
            | "billing_packet"
            | "audit_history"
    )
}

fn ltl_export_print_format_valid(format: &str) -> bool {
    matches!(format.trim(), "csv" | "xlsx" | "pdf")
}

fn ltl_export_print_allowed(permissions: &[&str]) -> bool {
    ltl_report_export_allowed(permissions)
}

fn ltl_unique_order_ids(order_ids: &[String]) -> Vec<String> {
    order_ids
        .iter()
        .map(|id| id.trim())
        .filter(|id| !id.is_empty())
        .fold(Vec::new(), |mut ids, id| {
            if !ids.iter().any(|existing| existing == id) {
                ids.push(id.to_string());
            }
            ids
        })
}

fn ltl_export_print_file(workflow: &str) -> Option<LtlExportPrintFile> {
    match workflow.trim() {
        "order_list" => Some(LtlExportPrintFile {
            workflow: "order_list".to_string(),
            route: ltl_order_export_route(),
            file_name: "ltl-orders.csv".to_string(),
            content_type: "text/csv".to_string(),
            header_contract: vec![
                "Order",
                "Status",
                "Customer",
                "Shipper",
                "Consignee",
                "Pickup",
                "Delivery ETA",
                "Carrier",
                "PRO",
            ],
            print_ready: false,
        }),
        "order_detail" => Some(LtlExportPrintFile {
            workflow: "order_detail".to_string(),
            route: ltl_order_bulk_export_route(),
            file_name: "ltl-selected-order-details.xlsx".to_string(),
            content_type: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
                .to_string(),
            header_contract: vec![
                "Order",
                "Stops",
                "Freight",
                "Rates",
                "Tracking",
                "Documents",
                "Exceptions",
                "Audit",
            ],
            print_ready: false,
        }),
        "bol" => Some(LtlExportPrintFile {
            workflow: "bol".to_string(),
            route: ltl_order_bulk_print_route(),
            file_name: "ltl-bol-packet.pdf".to_string(),
            content_type: "application/pdf".to_string(),
            header_contract: vec![
                "BOL Number",
                "Shipper",
                "Consignee",
                "Carrier",
                "Freight",
                "References",
            ],
            print_ready: true,
        }),
        "labels" => Some(LtlExportPrintFile {
            workflow: "labels".to_string(),
            route: ltl_order_bulk_print_route(),
            file_name: "ltl-labels.pdf".to_string(),
            content_type: "application/pdf".to_string(),
            header_contract: vec!["PRO", "Piece", "Carrier", "Service", "Barcode"],
            print_ready: true,
        }),
        "billing_packet" => Some(LtlExportPrintFile {
            workflow: "billing_packet".to_string(),
            route: ltl_order_bulk_export_route(),
            file_name: "ltl-billing-packet.pdf".to_string(),
            content_type: "application/pdf".to_string(),
            header_contract: vec![
                "Order",
                "Charges",
                "Documents",
                "Approvals",
                "Audit References",
            ],
            print_ready: true,
        }),
        "audit_history" => Some(LtlExportPrintFile {
            workflow: "audit_history".to_string(),
            route: ltl_order_audit_export_route(":order_id"),
            file_name: "ltl-audit-history.csv".to_string(),
            content_type: "text/csv".to_string(),
            header_contract: vec![
                "Timestamp",
                "Actor",
                "Operation",
                "Route",
                "Correlation ID",
            ],
            print_ready: false,
        }),
        _ => None,
    }
}

fn ltl_prepare_export_print_package(
    request: &LtlExportPrintRequest,
    permissions: &[&str],
) -> Result<LtlExportPrintPackage, &'static str> {
    if !ltl_export_print_allowed(permissions) {
        return Err("ltl_export_print_permission_required");
    }

    let company_scope = request.company_scope.trim();
    let actor = request.actor.trim();
    if company_scope.is_empty() {
        return Err("ltl_export_print_company_scope_required");
    }
    if actor.is_empty() {
        return Err("ltl_export_print_actor_required");
    }

    let workflows = ltl_clean_non_empty_values(&request.workflows);
    if workflows.is_empty() {
        return Err("ltl_export_print_workflow_required");
    }
    if workflows
        .iter()
        .any(|workflow| !ltl_export_print_workflow_valid(workflow))
    {
        return Err("ltl_export_print_workflow_invalid");
    }

    let formats = ltl_clean_non_empty_values(&request.formats);
    if formats.is_empty() {
        return Err("ltl_export_print_format_required");
    }
    if formats
        .iter()
        .any(|format| !ltl_export_print_format_valid(format))
    {
        return Err("ltl_export_print_format_invalid");
    }

    let selected_order_ids = ltl_unique_order_ids(&request.order_ids);
    let files = workflows
        .iter()
        .filter_map(|workflow| ltl_export_print_file(workflow))
        .collect::<Vec<_>>();

    Ok(LtlExportPrintPackage {
        company_scope: company_scope.to_string(),
        actor: actor.to_string(),
        selected_order_ids,
        result_count: request.result_count,
        workflow_count: files.len(),
        files,
        formats,
        export_state: "ready".to_string(),
        selection_state: if request.selected_only {
            "selected_rows".to_string()
        } else {
            "all_filtered_rows".to_string()
        },
        row_scope: if request.result_count == 0 {
            "empty_result".to_string()
        } else if request.result_count > 10000 {
            "large_result_streaming".to_string()
        } else {
            "bounded_result".to_string()
        },
        redaction: "internal_notes_margin_cost_private_contacts_audit_internals_provider_payloads_credentials_cross_company_redacted".to_string(),
        route: ltl_order_bulk_export_route(),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_export_print_audit_event(package: &LtlExportPrintPackage, operation: &str) -> String {
    format!(
        "ltl_{}:{}:{}:{}:{}:{}",
        operation.trim(),
        package.company_scope,
        package.workflow_count,
        package.selected_order_ids.len(),
        package.row_scope,
        package.actor
    )
}

fn ltl_observability_route_coverage() -> Vec<&'static str> {
    vec![
        "/api/ltl/orders/rates",
        "/api/ltl/orders/:order_id/tenders",
        "/api/ltl/orders/:order_id/pickup-schedule",
        "/api/ltl/orders/:order_id/tracking-events",
        "/api/ltl/orders/:order_id/carrier-invoice-audit",
        "/api/ltl/orders/:order_id/providers/api/:flow",
    ]
}

fn ltl_observability_metric_for(signal: &str) -> Option<&'static str> {
    match signal.trim() {
        "rating_failure" => Some("ltl_rating_failures_total"),
        "tender_failure" => Some("ltl_tender_failures_total"),
        "pickup_failure" => Some("ltl_pickup_failures_total"),
        "stale_tracking" => Some("ltl_stale_tracking_total"),
        "invoice_mismatch" => Some("ltl_invoice_mismatch_total"),
        "provider_latency" => Some("ltl_provider_latency_ms"),
        _ => None,
    }
}

fn ltl_observability_alert_for(signal: &str) -> Option<(&'static str, &'static str)> {
    match signal.trim() {
        "rating_failure" => Some(("repeated-ltl-rating-failures", "3 failures in 15 minutes")),
        "tender_failure" => Some(("repeated-ltl-tender-failures", "3 failures in 15 minutes")),
        "pickup_failure" => Some(("repeated-ltl-pickup-failures", "3 failures in 15 minutes")),
        "stale_tracking" => Some(("stale-ltl-tracking-spike", "10 stale updates in 30 minutes")),
        "invoice_mismatch" => Some(("ltl-invoice-mismatch-spike", "5 mismatches in 30 minutes")),
        "provider_latency" => Some((
            "slow-ltl-provider-latency",
            "p95 over 3000ms for 15 minutes",
        )),
        _ => None,
    }
}

fn ltl_prepare_observability_signal(
    input: &LtlObservabilitySignalInput,
) -> Result<LtlObservabilitySignal, &'static str> {
    let route = input.route.trim();
    let operation = input.operation.trim();
    let company_scope = input.company_scope.trim();
    let actor = input.actor.trim();
    let order_id = input.order_id.trim();
    let correlation_id = input.correlation_id.trim();
    let result = input.result.trim();
    let failure_kind = input.failure_kind.trim();

    if company_scope.is_empty() {
        return Err("ltl_observability_company_scope_required");
    }
    if route.is_empty() {
        return Err("ltl_observability_route_required");
    }
    if operation.is_empty() {
        return Err("ltl_observability_operation_required");
    }
    if actor.is_empty() {
        return Err("ltl_observability_actor_required");
    }
    if correlation_id.is_empty() {
        return Err("ltl_observability_correlation_required");
    }
    let Some(metric_name) = ltl_observability_metric_for(failure_kind) else {
        return Err("ltl_observability_signal_invalid");
    };
    let Some((alert_anchor, alert_threshold)) = ltl_observability_alert_for(failure_kind) else {
        return Err("ltl_observability_signal_invalid");
    };

    Ok(LtlObservabilitySignal {
        event_name: "ltl_orders.route".to_string(),
        log_fields: vec![
            "source=saber_tms".to_string(),
            "scope=ltl_orders".to_string(),
            format!("route={route}"),
            format!("operation={operation}"),
            format!("company={company_scope}"),
            format!("actor={actor}"),
            format!("order_id={order_id}"),
            format!("correlation_id={correlation_id}"),
            format!("result={result}"),
            format!("duration_ms={}", input.duration_ms),
            format!("failure_kind={failure_kind}"),
        ],
        metric_name: metric_name.to_string(),
        latency_metric_name: "ltl_provider_latency_ms".to_string(),
        alert_anchor: alert_anchor.to_string(),
        alert_threshold: alert_threshold.to_string(),
        redaction: "provider_payloads_financials_private_notes_redacted".to_string(),
    })
}

fn ltl_supported_edi_transactions() -> Vec<&'static str> {
    vec!["204", "990", "214", "210"]
}

fn ltl_supported_provider_api_flows() -> Vec<&'static str> {
    vec!["rating", "pickup", "tracking", "documents", "invoicing"]
}

fn ltl_provider_integration_contract(
    order_id: &str,
    contract_family: &str,
    operation: &str,
    provider: &str,
    flow: &str,
    requested_at: &str,
) -> Result<LtlProviderIntegrationContract, &'static str> {
    let order_id = order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_provider_order_required");
    }
    let provider = provider.trim();
    if provider.is_empty() {
        return Err("ltl_provider_required");
    }
    let contract_family = contract_family.trim();
    let operation = operation.trim();
    let route = match contract_family {
        "edi" => {
            if !ltl_supported_edi_transactions().contains(&operation) {
                return Err("ltl_provider_edi_transaction_invalid");
            }
            ltl_order_provider_edi_transaction_route(order_id, operation)
        }
        "api" => {
            if !ltl_supported_provider_api_flows().contains(&operation) {
                return Err("ltl_provider_api_flow_invalid");
            }
            ltl_order_provider_api_flow_route(order_id, operation)
        }
        _ => return Err("ltl_provider_family_invalid"),
    };

    Ok(LtlProviderIntegrationContract {
        contract_id: format!("{order_id}-{contract_family}-{operation}"),
        order_id: order_id.to_string(),
        contract_family: contract_family.to_string(),
        operation: operation.to_string(),
        provider: provider.to_string(),
        flow: flow.trim().to_string(),
        route,
        requested_at: requested_at.trim().to_string(),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_provider_integration_audit_event(
    contract: &LtlProviderIntegrationContract,
    operation: &str,
    actor: &str,
) -> String {
    format!(
        "ltl_provider_integration_{}:{}:{}:{}:{}:{}:{}",
        operation.trim(),
        contract.contract_id,
        contract.contract_family,
        contract.operation,
        contract.provider,
        contract.audit_state,
        actor.trim()
    )
}

fn ltl_provider_workflow_allowed(permissions: &[&str]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.trim(),
            "ltl.orders.integrations" | "ltl.orders.admin" | "search.admin"
        )
    })
}

fn ltl_provider_workflow_state_valid(state: &str) -> bool {
    matches!(
        state.trim(),
        "available" | "accepted" | "queued" | "unavailable" | "failed" | "healthy" | "degraded"
    )
}

fn ltl_connect_provider_workflow(
    request: &LtlProviderWorkflowRequest,
    permissions: &[&str],
    prior_idempotency_keys: &[String],
) -> Result<LtlProviderWorkflowState, &'static str> {
    if !ltl_provider_workflow_allowed(permissions) {
        return Err("ltl_provider_workflow_not_permitted");
    }
    if request.csrf_token.trim() != "ltl-orders.v1" {
        return Err("ltl_provider_workflow_csrf_required");
    }
    if request.idempotency_key.trim().is_empty() {
        return Err("ltl_provider_workflow_idempotency_required");
    }
    if prior_idempotency_keys
        .iter()
        .any(|key| key == request.idempotency_key.trim())
    {
        return Err("ltl_provider_workflow_idempotency_conflict");
    }
    let order_id = request.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_provider_workflow_order_required");
    }
    if request.company_scope.trim().is_empty() {
        return Err("ltl_provider_workflow_company_scope_required");
    }
    if request.company_scope.trim() != "Saber Logistics" {
        return Err("ltl_provider_workflow_cross_company_forbidden");
    }
    if request.provider.trim().is_empty() {
        return Err("ltl_provider_workflow_provider_required");
    }
    if request.carrier.trim().is_empty() {
        return Err("ltl_provider_workflow_carrier_required");
    }
    if request.actor.trim().is_empty() {
        return Err("ltl_provider_workflow_actor_required");
    }
    if request.provider_reference.trim().is_empty() {
        return Err("ltl_provider_workflow_reference_required");
    }
    for state in [
        &request.rating_provider_state,
        &request.tender_provider_state,
        &request.tracking_provider_state,
        &request.provider_health_state,
    ] {
        if !ltl_provider_workflow_state_valid(state) {
            return Err("ltl_provider_workflow_state_invalid");
        }
    }

    let mut blockers = Vec::new();
    if request.provider_health_state.trim() == "degraded" {
        blockers.push("provider_health_degraded".to_string());
    }
    if request.rating_provider_state.trim() != "available" {
        blockers.push(format!(
            "rating_provider_{}",
            request.rating_provider_state.trim()
        ));
    }
    if request.tracking_provider_state.trim() != "available" {
        blockers.push(format!(
            "tracking_provider_{}",
            request.tracking_provider_state.trim()
        ));
    }
    blockers.extend(request.credential_health.blockers.clone());

    let credential_blocked = !request.credential_health.tender_allowed;
    let workflow_state = if credential_blocked {
        "credential_blocked"
    } else if blockers.is_empty() && request.tender_provider_state.trim() == "accepted" {
        "provider_connected"
    } else {
        "manual_fallback"
    }
    .to_string();
    let manual_fallback_available = workflow_state != "provider_connected";
    let retry_required = request.provider_health_state.trim() == "degraded"
        || matches!(
            request.rating_provider_state.trim(),
            "unavailable" | "failed"
        )
        || matches!(
            request.tender_provider_state.trim(),
            "queued" | "unavailable" | "failed"
        )
        || matches!(
            request.tracking_provider_state.trim(),
            "unavailable" | "failed"
        );
    let safe_operator_copy = match workflow_state.as_str() {
        "provider_connected" => {
            "Provider connected. Rating, tendering, and tracking are available.".to_string()
        }
        "credential_blocked" => {
            "Provider credentials need attention. Use manual fallback until credentials are valid."
                .to_string()
        }
        _ => {
            "Provider is degraded. Use manual rating, tendering, and tracking fallback while retry stays queued."
                .to_string()
        }
    };

    Ok(LtlProviderWorkflowState {
        order_id: order_id.to_string(),
        company_scope: request.company_scope.trim().to_string(),
        provider: request.provider.trim().to_string(),
        carrier: request.carrier.trim().to_string(),
        workflow_state,
        rating_route: LTL_ORDER_RATING_ROUTE.to_string(),
        tender_route: ltl_order_tender_route(order_id),
        tracking_route: ltl_order_tracking_events_route(order_id),
        credential_route: ltl_order_carrier_credentials_validation_route(order_id),
        health_route: ltl_order_provider_health_route(order_id),
        retry_route: ltl_order_provider_retry_queue_route(order_id),
        manual_fallback_available,
        retry_required,
        blockers,
        provider_reference: request.provider_reference.trim().to_string(),
        provider_payload_redaction: "[redacted]".to_string(),
        safe_operator_copy,
        audit_references: vec![format!(
            "{}:{}:{}",
            if manual_fallback_available {
                "provider_fallback"
            } else {
                "provider_connected"
            },
            request.actor.trim(),
            request.idempotency_key.trim()
        )],
        actor: request.actor.trim().to_string(),
    })
}

fn ltl_provider_workflow_audit_event(
    workflow: &LtlProviderWorkflowState,
    operation: &str,
) -> String {
    format!(
        "ltl_provider_workflow_{}:{}:{}:{}:{}:{}:{}",
        operation.trim(),
        workflow.order_id,
        workflow.company_scope,
        workflow.provider,
        workflow.workflow_state,
        workflow.blockers.len(),
        workflow.actor
    )
}

fn ltl_customer_visibility_allowed(permissions: &[&str]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.trim(),
            "ltl.orders.customer_visibility" | "ltl.orders.admin" | "search.admin"
        )
    })
}

fn ltl_customer_visibility_allowlisted_fields() -> Vec<String> {
    vec![
        "order_number",
        "load_number",
        "customer_name",
        "shipper_name",
        "consignee_name",
        "carrier_name",
        "pro_number",
        "bol_number",
        "po_number",
        "origin_city_state",
        "destination_city_state",
        "pickup_at",
        "delivery_eta_at",
        "status",
        "exception_state",
        "freight_summary",
        "tracking_events",
        "customer_documents",
        "appointments",
        "customer_exception_summary",
        "billing_readiness_state",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

fn ltl_customer_visibility_denied_fields() -> Vec<String> {
    vec![
        "internal_notes",
        "exact_cost",
        "margin",
        "private_contacts",
        "audit_internals",
        "override_details",
        "raw_provider_payloads",
        "restricted_carrier_details",
        "billing_blocker_codes",
        "document_scan_internals",
        "provider_event_ids",
        "appointment_contact_details",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

fn ltl_city_state(city: &Option<String>, state: &Option<String>, fallback: &str) -> String {
    match (city.as_deref(), state.as_deref()) {
        (Some(city), Some(state)) if !city.trim().is_empty() && !state.trim().is_empty() => {
            format!("{}, {}", city.trim(), state.trim())
        }
        _ => fallback.trim().to_string(),
    }
}

fn ltl_customer_visible_document_ids(documents: &[LtlManagedDocument]) -> Vec<String> {
    documents
        .iter()
        .filter(|document| {
            document.permission.trim() == "customer_visible"
                && document.release_state.trim() == "released"
                && document.scan_state.trim() == "clean"
        })
        .map(|document| document.document_id.trim().to_string())
        .filter(|document_id| !document_id.is_empty())
        .collect()
}

fn ltl_customer_visibility_contract(
    request: &LtlCustomerVisibilityRequest,
    permissions: &[&str],
) -> Result<LtlCustomerVisibilityContract, &'static str> {
    if !ltl_customer_visibility_allowed(permissions) {
        return Err("ltl_customer_visibility_not_permitted");
    }
    let order_id = request.order_id.trim();
    let company_scope = request.company_scope.trim();
    let customer = request.customer.trim();
    let consumer = request.consumer.trim();
    if order_id.is_empty() || request.order.id.trim() != order_id {
        return Err("ltl_customer_visibility_order_required");
    }
    if company_scope.is_empty() {
        return Err("ltl_customer_visibility_company_scope_required");
    }
    if company_scope != "Saber Logistics" {
        return Err("ltl_customer_visibility_cross_company_forbidden");
    }
    if customer.is_empty() || request.order.customer_name.trim() != customer {
        return Err("ltl_customer_visibility_customer_required");
    }
    if request.actor.trim().is_empty() {
        return Err("ltl_customer_visibility_actor_required");
    }
    if !matches!(consumer, "customer_portal" | "export" | "notification") {
        return Err("ltl_customer_visibility_consumer_invalid");
    }
    if !matches!(request.export_format.trim(), "csv" | "xlsx" | "pdf") {
        return Err("ltl_customer_visibility_export_format_invalid");
    }

    let visible_documents = ltl_customer_visible_document_ids(&request.documents);
    let mut customer_payload = BTreeMap::new();
    customer_payload.insert(
        "order_number".to_string(),
        request.order.order_number.trim().to_string(),
    );
    if let Some(load_number) = request.order.load_number.as_deref() {
        customer_payload.insert("load_number".to_string(), load_number.trim().to_string());
    }
    customer_payload.insert("customer".to_string(), customer.to_string());
    customer_payload.insert("shipper".to_string(), request.order.shipper_name.trim().to_string());
    customer_payload.insert(
        "consignee".to_string(),
        request.order.consignee_name.trim().to_string(),
    );
    if let Some(carrier) = request.order.carrier_name.as_deref() {
        customer_payload.insert("carrier".to_string(), carrier.trim().to_string());
    }
    customer_payload.insert(
        "origin".to_string(),
        ltl_city_state(
            &request.order.origin_city,
            &request.order.origin_state,
            &request.order.origin_name,
        ),
    );
    customer_payload.insert(
        "destination".to_string(),
        ltl_city_state(
            &request.order.destination_city,
            &request.order.destination_state,
            &request.order.destination_name,
        ),
    );
    customer_payload.insert("status".to_string(), request.order.status.trim().to_string());
    customer_payload.insert(
        "exception_state".to_string(),
        request.order.exception_state.trim().to_string(),
    );
    if let Some(pickup_at) = request.order.pickup_at.as_deref() {
        customer_payload.insert("pickup_at".to_string(), pickup_at.trim().to_string());
    }
    if let Some(delivery_eta_at) = request.order.delivery_eta_at.as_deref() {
        customer_payload.insert(
            "delivery_eta_at".to_string(),
            delivery_eta_at.trim().to_string(),
        );
    }
    if let Some(freight_summary) = request.order.freight_summary.as_deref() {
        customer_payload.insert(
            "freight_summary".to_string(),
            freight_summary.trim().to_string(),
        );
    }
    customer_payload.insert(
        "tracking_event_count".to_string(),
        request.tracking_events.len().to_string(),
    );
    customer_payload.insert("document_count".to_string(), visible_documents.len().to_string());
    customer_payload.insert(
        "appointment_count".to_string(),
        request.appointments.len().to_string(),
    );
    if let Some(exception) = request.exceptions.first() {
        customer_payload.insert(
            "exception_summary".to_string(),
            exception.customer_visible_summary.trim().to_string(),
        );
    }
    if let Some(readiness) = &request.billing_readiness {
        customer_payload.insert("billing_readiness".to_string(), readiness.state.trim().to_string());
    }

    Ok(LtlCustomerVisibilityContract {
        order_id: order_id.to_string(),
        company_scope: company_scope.to_string(),
        customer: customer.to_string(),
        consumer: consumer.to_string(),
        route: ltl_order_customer_visibility_route(order_id),
        allowlisted_fields: ltl_customer_visibility_allowlisted_fields(),
        denied_fields: ltl_customer_visibility_denied_fields(),
        customer_payload,
        export_redacted_fields: ltl_customer_visibility_denied_fields(),
        notification_redaction:
            "customer-visible template content only; internal notes, margin, cost, provider payloads, contacts, and audit fields removed"
                .to_string(),
        document_ids_visible: visible_documents,
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_customer_visibility_audit_event(contract: &LtlCustomerVisibilityContract) -> String {
    format!(
        "ltl_customer_visibility:{}:{}:{}:{}:{}:{}:{}:{}",
        contract.order_id,
        contract.company_scope,
        contract.customer,
        contract.consumer,
        contract
            .customer_payload
            .get("tracking_event_count")
            .map(String::as_str)
            .unwrap_or("0"),
        contract.document_ids_visible.len(),
        contract
            .customer_payload
            .get("appointment_count")
            .map(String::as_str)
            .unwrap_or("0"),
        usize::from(contract.customer_payload.contains_key("exception_summary"))
    )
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

fn ltl_apply_blind_shipment_controls(
    input: &LtlBlindShipmentInput,
) -> Result<LtlBlindShipmentControls, &'static str> {
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_blind_order_required");
    }
    if input.actor.trim().is_empty() {
        return Err("ltl_blind_actor_required");
    }
    if input.blind_shipper {
        if input.actual_shipper.trim().is_empty() {
            return Err("ltl_blind_actual_shipper_required");
        }
        if input.display_shipper.trim().is_empty() {
            return Err("ltl_blind_display_shipper_required");
        }
    }
    if input.blind_consignee {
        if input.actual_consignee.trim().is_empty() {
            return Err("ltl_blind_actual_consignee_required");
        }
        if input.display_consignee.trim().is_empty() {
            return Err("ltl_blind_display_consignee_required");
        }
    }

    let mut visibility_rules = vec![
        "customer:actual_parties".to_string(),
        "internal:actual_parties".to_string(),
    ];
    let mut restricted_document_fields = Vec::new();
    if input.blind_shipper || input.blind_consignee {
        visibility_rules.push("carrier:display_parties".to_string());
    }
    if input.blind_consignee {
        visibility_rules.push("consignee:display_shipper".to_string());
    }
    if input.blind_shipper {
        restricted_document_fields.push("actual_shipper".to_string());
    }
    if input.blind_consignee {
        restricted_document_fields.push("actual_consignee".to_string());
    }

    Ok(LtlBlindShipmentControls {
        order_id: order_id.to_string(),
        blind_shipper: input.blind_shipper,
        blind_consignee: input.blind_consignee,
        actual_shipper: input.actual_shipper.trim().to_string(),
        display_shipper: input.display_shipper.trim().to_string(),
        actual_consignee: input.actual_consignee.trim().to_string(),
        display_consignee: input.display_consignee.trim().to_string(),
        visibility_rules,
        restricted_document_fields,
        actor: input.actor.trim().to_string(),
    })
}

fn ltl_blind_party_for_viewer<'a>(
    controls: &'a LtlBlindShipmentControls,
    viewer: &str,
    party: &str,
) -> Option<&'a str> {
    match (viewer.trim(), party.trim()) {
        ("customer" | "internal", "shipper") => Some(&controls.actual_shipper),
        ("customer" | "internal", "consignee") => Some(&controls.actual_consignee),
        ("carrier" | "consignee", "shipper") if controls.blind_shipper => {
            Some(&controls.display_shipper)
        }
        ("carrier", "consignee") if controls.blind_consignee => Some(&controls.display_consignee),
        (_, "shipper") => Some(&controls.actual_shipper),
        (_, "consignee") => Some(&controls.actual_consignee),
        _ => None,
    }
}

fn ltl_blind_shipment_external_document(
    controls: &LtlBlindShipmentControls,
    document_type: &str,
) -> LtlBlindShipmentDocument {
    LtlBlindShipmentDocument {
        document_type: document_type.trim().to_string(),
        shipper: if controls.blind_shipper {
            controls.display_shipper.clone()
        } else {
            controls.actual_shipper.clone()
        },
        consignee: if controls.blind_consignee {
            controls.display_consignee.clone()
        } else {
            controls.actual_consignee.clone()
        },
        redacted_fields: controls.restricted_document_fields.clone(),
    }
}

fn ltl_blind_shipment_audit_event(controls: &LtlBlindShipmentControls) -> String {
    format!(
        "ltl_blind_shipment:{}:shipper={}:consignee={}:{}",
        controls.order_id, controls.blind_shipper, controls.blind_consignee, controls.actor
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

fn ltl_evaluate_billing_readiness(
    input: &LtlBillingReadinessInput,
) -> Result<LtlBillingReadinessState, &'static str> {
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_billing_order_required");
    }

    let mut blockers = Vec::new();
    if !input.has_pod {
        blockers.push("pod_missing".to_string());
    }
    if !input.has_carrier_invoice {
        blockers.push("carrier_invoice_missing".to_string());
    }
    if input.quoted_rate_cents.is_none() {
        blockers.push("quoted_rate_missing".to_string());
    }
    if !input.accessorials_approved {
        blockers.push("accessorials_unapproved".to_string());
    }
    if !input.reweigh_resolved {
        blockers.push("reweigh_unresolved".to_string());
    }
    if !input.reclass_resolved {
        blockers.push("reclass_unresolved".to_string());
    }
    if !input.customer_billing_rules_passed {
        blockers.push("customer_billing_rule_failed".to_string());
    }
    blockers.extend(
        input
            .missing_documents
            .iter()
            .map(|document| document.trim())
            .filter(|document| !document.is_empty())
            .map(|document| format!("missing_document:{document}")),
    );

    let can_handoff = blockers.is_empty();
    Ok(LtlBillingReadinessState {
        order_id: order_id.to_string(),
        state: if can_handoff {
            "billing_ready".to_string()
        } else if blockers
            .iter()
            .all(|blocker| blocker.starts_with("missing_document:"))
        {
            "missing_document".to_string()
        } else {
            "billing_hold".to_string()
        },
        can_handoff,
        blockers,
    })
}

fn ltl_billing_handoff(
    readiness: &LtlBillingReadinessState,
    actor: &str,
) -> Result<String, &'static str> {
    if !readiness.can_handoff {
        return Err("ltl_billing_handoff_blocked");
    }
    Ok(format!(
        "ltl_billing_handoff:{}:{}:{}",
        readiness.order_id,
        readiness.state,
        actor.trim()
    ))
}

fn ltl_billing_handoff_allowed(permissions: &[&str]) -> bool {
    ltl_has_permission(permissions, "ltl.orders.billing")
        || ltl_has_permission(permissions, "search.accounting")
        || ltl_has_permission(permissions, "ltl.orders.admin")
        || ltl_has_permission(permissions, "search.admin")
}

fn ltl_create_billing_handoff_package(
    request: &LtlBillingHandoffRequest,
    readiness: &LtlBillingReadinessState,
    permissions: &[&str],
    prior_idempotency_keys: &[String],
) -> Result<LtlBillingHandoffPackage, &'static str> {
    if !ltl_billing_handoff_allowed(permissions) {
        return Err("ltl_billing_handoff_permission_required");
    }
    if !readiness.can_handoff {
        return Err("ltl_billing_handoff_blocked");
    }

    let order_id = request.order_id.trim();
    let company_scope = request.company_scope.trim();
    let actor = request.actor.trim();
    let idempotency_key = request.idempotency_key.trim();
    let csrf_token = request.csrf_token.trim();
    let carrier_selection_id = request.carrier_selection_id.trim();
    let accounting_target = request.accounting_target.trim();

    if order_id.is_empty() || readiness.order_id != order_id {
        return Err("ltl_billing_order_required");
    }
    if company_scope.is_empty() {
        return Err("ltl_billing_handoff_company_scope_required");
    }
    if actor.is_empty() {
        return Err("ltl_billing_handoff_actor_required");
    }
    if csrf_token != "ltl-orders.v1" {
        return Err("ltl_billing_handoff_csrf_required");
    }
    if idempotency_key.is_empty() {
        return Err("ltl_billing_handoff_idempotency_required");
    }
    if prior_idempotency_keys
        .iter()
        .any(|key| key.trim() == idempotency_key)
    {
        return Err("ltl_billing_handoff_duplicate");
    }
    if ltl_clean_non_empty_values(&request.approved_charge_ids).is_empty() {
        return Err("ltl_billing_handoff_charge_required");
    }
    if carrier_selection_id.is_empty() {
        return Err("ltl_billing_handoff_carrier_selection_required");
    }
    if ltl_clean_non_empty_values(&request.document_ids).is_empty() {
        return Err("ltl_billing_handoff_document_required");
    }
    if ltl_clean_non_empty_values(&request.label_ids).is_empty() {
        return Err("ltl_billing_handoff_label_required");
    }
    if ltl_clean_non_empty_values(&request.tracking_event_ids).is_empty() {
        return Err("ltl_billing_handoff_tracking_required");
    }
    if ltl_clean_non_empty_values(&request.audit_reference_ids).is_empty() {
        return Err("ltl_billing_handoff_audit_reference_required");
    }
    if accounting_target.is_empty() {
        return Err("ltl_billing_handoff_accounting_target_required");
    }

    let approved_charge_count = ltl_clean_non_empty_values(&request.approved_charge_ids).len();
    let accessorial_count = ltl_clean_non_empty_values(&request.accessorial_ids).len();
    let document_count = ltl_clean_non_empty_values(&request.document_ids).len();
    let label_count = ltl_clean_non_empty_values(&request.label_ids).len();
    let tracking_count = ltl_clean_non_empty_values(&request.tracking_event_ids).len();
    let audit_reference_count = ltl_clean_non_empty_values(&request.audit_reference_ids).len();
    let evidence_package = vec![
        format!("charges={approved_charge_count}"),
        format!("accessorials={accessorial_count}"),
        format!("carrier_selection={carrier_selection_id}"),
        format!("documents={document_count}"),
        format!("labels={label_count}"),
        format!("tracking_events={tracking_count}"),
        format!("audit_references={audit_reference_count}"),
    ];

    Ok(LtlBillingHandoffPackage {
        handoff_id: format!("{order_id}-handoff-{idempotency_key}"),
        order_id: order_id.to_string(),
        company_scope: company_scope.to_string(),
        actor: actor.to_string(),
        route: ltl_order_billing_handoff_route(order_id),
        handoff_status: "ready_for_accounting".to_string(),
        accounting_target: accounting_target.to_string(),
        evidence_count: evidence_package.len(),
        evidence_package,
        idempotency_key: idempotency_key.to_string(),
        redaction: "margin_cost_private_notes_provider_payloads_credentials_customer_billing_rules_redacted".to_string(),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_billing_handoff_audit_event(package: &LtlBillingHandoffPackage, operation: &str) -> String {
    format!(
        "ltl_billing_handoff_{}:{}:{}:{}:{}:{}",
        operation.trim(),
        package.order_id,
        package.company_scope,
        package.handoff_status,
        package.evidence_count,
        package.actor
    )
}

fn ltl_billing_readiness_audit_event(readiness: &LtlBillingReadinessState, actor: &str) -> String {
    format!(
        "ltl_billing_readiness:{}:{}:{}:{}",
        readiness.order_id,
        readiness.state,
        readiness.blockers.len(),
        actor.trim()
    )
}

fn ltl_valid_billing_terms(value: &str) -> bool {
    LTL_BILLING_TERMS.contains(&value.trim())
}

fn ltl_apply_third_party_billing(
    input: &LtlThirdPartyBillingInput,
) -> Result<LtlThirdPartyBillingState, &'static str> {
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_billing_order_required");
    }

    let billing_terms = input.billing_terms.trim();
    if !ltl_valid_billing_terms(billing_terms) {
        return Err("ltl_billing_terms_invalid");
    }

    let payer = input.payer.trim();
    if payer.is_empty() {
        return Err("ltl_billing_payer_required");
    }

    let billing_account = input.billing_account.trim();
    if billing_account.is_empty() {
        return Err("ltl_billing_account_required");
    }

    let third_party_required = billing_terms == "third_party";
    let third_party_payer = input.third_party_payer.trim();
    if third_party_required && third_party_payer.is_empty() {
        return Err("ltl_third_party_payer_required");
    }

    Ok(LtlThirdPartyBillingState {
        order_id: order_id.to_string(),
        billing_terms: billing_terms.to_string(),
        payer: payer.to_string(),
        billing_account: billing_account.to_string(),
        third_party_payer: if third_party_payer.is_empty() {
            None
        } else {
            Some(third_party_payer.to_string())
        },
        third_party_required,
        validation_state: "valid".to_string(),
        actor: input.actor.trim().to_string(),
    })
}

fn ltl_validate_third_party_billing_account(
    state: &LtlThirdPartyBillingState,
    valid_accounts: &[&str],
) -> Result<(), &'static str> {
    let billing_account = state.billing_account.trim();
    if billing_account.is_empty() {
        return Err("ltl_billing_account_required");
    }
    if !valid_accounts
        .iter()
        .any(|account| account.trim() == billing_account)
    {
        return Err("ltl_billing_account_not_found");
    }
    Ok(())
}

fn ltl_third_party_billing_audit_event(
    before: &LtlThirdPartyBillingState,
    after: &LtlThirdPartyBillingState,
    actor: &str,
) -> String {
    format!(
        "ltl_third_party_billing_changed:{}:{}->{}:{}->{}:{}->{}:{}",
        after.order_id,
        before.billing_terms,
        after.billing_terms,
        before.payer,
        after.payer,
        before.billing_account,
        after.billing_account,
        actor.trim()
    )
}

fn ltl_audit_carrier_invoice(
    input: &LtlCarrierInvoiceAuditInput,
) -> Result<LtlCarrierInvoiceAuditResult, &'static str> {
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_carrier_invoice_order_required");
    }

    let invoice_id = input.invoice_id.trim();
    if invoice_id.is_empty() {
        return Err("ltl_carrier_invoice_id_required");
    }

    let carrier = input.carrier.trim();
    if carrier.is_empty() {
        return Err("ltl_carrier_invoice_carrier_required");
    }

    if input.carrier_invoice_cents < 0
        || input.quoted_total_cents < 0
        || input.tariff_total_cents < 0
        || input.approved_accessorial_cents < 0
        || input.reweigh_adjustment_cents < 0
        || input.reclass_adjustment_cents < 0
    {
        return Err("ltl_carrier_invoice_amount_invalid");
    }

    let actor = input.actor.trim();
    if actor.is_empty() {
        return Err("ltl_carrier_invoice_actor_required");
    }

    let adjustments = input.approved_accessorial_cents
        + input.reweigh_adjustment_cents
        + input.reclass_adjustment_cents;
    let expected_total_cents = input.quoted_total_cents + adjustments;
    let tariff_expected_total_cents = input.tariff_total_cents + adjustments;
    let mut flags = Vec::new();
    let overcharge_cents = (input.carrier_invoice_cents - expected_total_cents).max(0);

    if overcharge_cents > 0 {
        flags.push(format!("overcharge:{overcharge_cents}"));
    }

    let tariff_delta = (input.quoted_total_cents - input.tariff_total_cents).abs();
    if tariff_delta > 0 {
        flags.push(format!("tariff_mismatch:{tariff_delta}"));
    }

    let document_count = input
        .document_ids
        .iter()
        .filter(|document_id| !document_id.trim().is_empty())
        .count();
    if document_count == 0 {
        flags.push("missing_documents".to_string());
    }
    if !input.matched_invoice {
        flags.push("unmatched_invoice".to_string());
    }

    let result_state = if flags.is_empty() {
        "matched"
    } else {
        "review_required"
    };
    let reason = if flags.is_empty() {
        "carrier_invoice_matches_quote_tariff_and_adjustments".to_string()
    } else {
        flags.join(",")
    };

    Ok(LtlCarrierInvoiceAuditResult {
        order_id: order_id.to_string(),
        invoice_id: invoice_id.to_string(),
        carrier: carrier.to_string(),
        carrier_invoice_cents: input.carrier_invoice_cents,
        expected_total_cents,
        tariff_expected_total_cents,
        overcharge_cents,
        flags,
        result_state: result_state.to_string(),
        reason,
        document_count,
        actor: actor.to_string(),
    })
}

fn ltl_carrier_invoice_audit_event(result: &LtlCarrierInvoiceAuditResult, actor: &str) -> String {
    format!(
        "ltl_carrier_invoice_audit:{}:{}:{}:{}:{}:{}",
        result.order_id,
        result.invoice_id,
        result.result_state,
        result.flags.len(),
        result.overcharge_cents,
        actor.trim()
    )
}

fn ltl_valid_overcharge_dispute_status(status: &str) -> bool {
    LTL_OVERCHARGE_DISPUTE_STATUSES.contains(&status.trim())
}

fn ltl_create_overcharge_dispute(
    input: &LtlOverchargeDisputeInput,
) -> Result<LtlOverchargeDispute, &'static str> {
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_overcharge_dispute_order_required");
    }

    let invoice_id = input.invoice_id.trim();
    if invoice_id.is_empty() {
        return Err("ltl_overcharge_dispute_invoice_required");
    }

    let carrier = input.carrier.trim();
    if carrier.is_empty() {
        return Err("ltl_overcharge_dispute_carrier_required");
    }

    if input.dispute_amount_cents <= 0 {
        return Err("ltl_overcharge_dispute_amount_required");
    }

    let reason = input.reason.trim();
    if reason.is_empty() {
        return Err("ltl_overcharge_dispute_reason_required");
    }

    let deadline = input.deadline.trim();
    if deadline.is_empty() {
        return Err("ltl_overcharge_dispute_deadline_required");
    }

    let status = input.status.trim();
    if !ltl_valid_overcharge_dispute_status(status) {
        return Err("ltl_overcharge_dispute_status_invalid");
    }

    let evidence_documents = ltl_trimmed_nonempty_documents(&input.evidence_documents);
    if evidence_documents.is_empty() {
        return Err("ltl_overcharge_dispute_evidence_required");
    }

    let actor = input.actor.trim();
    if actor.is_empty() {
        return Err("ltl_overcharge_dispute_actor_required");
    }

    Ok(LtlOverchargeDispute {
        dispute_id: format!("{order_id}-{invoice_id}-overcharge-dispute"),
        order_id: order_id.to_string(),
        invoice_id: invoice_id.to_string(),
        carrier: carrier.to_string(),
        audit_result_id: input.audit_result_id.trim().to_string(),
        dispute_amount_cents: input.dispute_amount_cents,
        reason: reason.to_string(),
        deadline: deadline.to_string(),
        status: status.to_string(),
        evidence_count: evidence_documents.len(),
        evidence_documents,
        link_state: "linked_to_ltl_order_and_invoice".to_string(),
        actor: actor.to_string(),
        status_note: None,
        updated_by: None,
    })
}

fn ltl_update_overcharge_dispute_status(
    dispute: &LtlOverchargeDispute,
    status: &str,
    status_note: &str,
    actor: &str,
) -> Result<LtlOverchargeDispute, &'static str> {
    let status = status.trim();
    if !ltl_valid_overcharge_dispute_status(status) {
        return Err("ltl_overcharge_dispute_status_invalid");
    }
    let status_note = status_note.trim();
    if status_note.is_empty() {
        return Err("ltl_overcharge_dispute_status_note_required");
    }
    let actor = actor.trim();
    if actor.is_empty() {
        return Err("ltl_overcharge_dispute_actor_required");
    }

    let mut next = dispute.clone();
    next.status = status.to_string();
    next.status_note = Some(status_note.to_string());
    next.updated_by = Some(actor.to_string());
    Ok(next)
}

fn ltl_overcharge_dispute_audit_event(
    dispute: &LtlOverchargeDispute,
    operation: &str,
    actor: &str,
) -> String {
    format!(
        "ltl_overcharge_dispute_{}:{}:{}:{}:{}:{}:{}",
        operation.trim(),
        dispute.dispute_id,
        dispute.order_id,
        dispute.invoice_id,
        dispute.status,
        dispute.dispute_amount_cents,
        actor.trim()
    )
}

fn ltl_valid_customer_rebill_source(source_type: &str) -> bool {
    LTL_CUSTOMER_REBILL_SOURCES.contains(&source_type.trim())
}

fn ltl_valid_customer_rebill_approval_state(approval_state: &str) -> bool {
    LTL_CUSTOMER_REBILL_APPROVAL_STATES.contains(&approval_state.trim())
}

fn ltl_create_customer_rebill(
    input: &LtlCustomerRebillInput,
) -> Result<LtlCustomerRebill, &'static str> {
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_customer_rebill_order_required");
    }

    let invoice_id = input.invoice_id.trim();
    if invoice_id.is_empty() {
        return Err("ltl_customer_rebill_invoice_required");
    }

    let source_type = input.source_type.trim();
    if !ltl_valid_customer_rebill_source(source_type) {
        return Err("ltl_customer_rebill_source_invalid");
    }

    if input.carrier_cost_delta_cents <= 0 || input.customer_rebill_cents <= 0 {
        return Err("ltl_customer_rebill_amount_required");
    }

    let explanation = input.explanation.trim();
    if explanation.is_empty() {
        return Err("ltl_customer_rebill_explanation_required");
    }

    let approval_state = input.approval_state.trim();
    if !ltl_valid_customer_rebill_approval_state(approval_state) {
        return Err("ltl_customer_rebill_approval_state_invalid");
    }

    let approved_by = input.approved_by.trim();
    if approval_state == "approved" && approved_by.is_empty() {
        return Err("ltl_customer_rebill_approver_required");
    }

    let evidence_documents = ltl_trimmed_nonempty_documents(&input.evidence_documents);
    if evidence_documents.is_empty() {
        return Err("ltl_customer_rebill_evidence_required");
    }

    let actor = input.actor.trim();
    if actor.is_empty() {
        return Err("ltl_customer_rebill_actor_required");
    }

    Ok(LtlCustomerRebill {
        rebill_id: format!("{order_id}-{invoice_id}-{source_type}-rebill"),
        order_id: order_id.to_string(),
        invoice_id: invoice_id.to_string(),
        source_type: source_type.to_string(),
        carrier_cost_delta_cents: input.carrier_cost_delta_cents,
        customer_rebill_cents: input.customer_rebill_cents,
        explanation: explanation.to_string(),
        approval_state: approval_state.to_string(),
        approved_by: if approved_by.is_empty() {
            None
        } else {
            Some(approved_by.to_string())
        },
        approval_note: None,
        evidence_count: evidence_documents.len(),
        evidence_documents,
        release_state: if approval_state == "approved" {
            "rebill_ready".to_string()
        } else {
            "approval_required".to_string()
        },
        actor: actor.to_string(),
    })
}

fn ltl_approve_customer_rebill(
    rebill: &LtlCustomerRebill,
    approval_state: &str,
    approved_by: &str,
    approval_note: &str,
) -> Result<LtlCustomerRebill, &'static str> {
    let approval_state = approval_state.trim();
    if !ltl_valid_customer_rebill_approval_state(approval_state) {
        return Err("ltl_customer_rebill_approval_state_invalid");
    }
    let approved_by = approved_by.trim();
    if approved_by.is_empty() {
        return Err("ltl_customer_rebill_approver_required");
    }
    let approval_note = approval_note.trim();
    if approval_note.is_empty() {
        return Err("ltl_customer_rebill_approval_note_required");
    }

    let mut next = rebill.clone();
    next.approval_state = approval_state.to_string();
    next.approved_by = Some(approved_by.to_string());
    next.approval_note = Some(approval_note.to_string());
    next.release_state = if approval_state == "approved" {
        "rebill_ready".to_string()
    } else {
        "approval_required".to_string()
    };
    Ok(next)
}

fn ltl_customer_rebill_audit_event(
    rebill: &LtlCustomerRebill,
    operation: &str,
    actor: &str,
) -> String {
    format!(
        "ltl_customer_rebill_{}:{}:{}:{}:{}:{}:{}",
        operation.trim(),
        rebill.rebill_id,
        rebill.order_id,
        rebill.invoice_id,
        rebill.approval_state,
        rebill.customer_rebill_cents,
        actor.trim()
    )
}

fn ltl_valid_delivery_receipt_states() -> Vec<&'static str> {
    LTL_DELIVERY_RECEIPT_STATES.to_vec()
}

fn ltl_valid_delivery_receipt_state(receipt_state: &str) -> bool {
    LTL_DELIVERY_RECEIPT_STATES.contains(&receipt_state.trim())
}

fn ltl_delivery_receipt_review_reason(
    receipt_state: &str,
    notation: &Option<String>,
) -> Option<String> {
    match receipt_state {
        "signed" | "clear" => None,
        "short" if notation.is_none() => Some("unclear_receipt".to_string()),
        "short" => Some("short_delivery".to_string()),
        "damaged" if notation.is_none() => Some("unclear_receipt".to_string()),
        "damaged" => Some("damaged_delivery".to_string()),
        "refused" if notation.is_none() => Some("unclear_receipt".to_string()),
        "refused" => Some("refused_delivery".to_string()),
        "exception" if notation.is_none() => Some("unclear_receipt".to_string()),
        "exception" => Some("delivery_exception".to_string()),
        _ => Some("unclear_receipt".to_string()),
    }
}

fn ltl_parse_delivery_receipt(
    input: &LtlDeliveryReceiptInput,
) -> Result<LtlDeliveryReceipt, &'static str> {
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_delivery_receipt_order_required");
    }

    let receipt_state = input.receipt_state.trim();
    if !ltl_valid_delivery_receipt_state(receipt_state) {
        return Err("ltl_delivery_receipt_state_invalid");
    }

    let signer = input.signer.trim();
    if signer.is_empty() {
        return Err("ltl_delivery_receipt_signer_required");
    }

    let signature_time = input.signature_time.trim();
    if signature_time.is_empty() {
        return Err("ltl_delivery_receipt_signature_time_required");
    }

    let delivery_condition = input.delivery_condition.trim();
    if delivery_condition.is_empty() {
        return Err("ltl_delivery_receipt_condition_required");
    }

    let document_id = input.document_id.trim();
    if document_id.is_empty() {
        return Err("ltl_delivery_receipt_document_required");
    }

    let actor = input.actor.trim();
    if actor.is_empty() {
        return Err("ltl_delivery_receipt_actor_required");
    }

    let notation = match input.notation.trim() {
        "" => None,
        notation => Some(notation.to_string()),
    };
    let review_reason = ltl_delivery_receipt_review_reason(receipt_state, &notation);
    let review_required = review_reason.is_some();

    Ok(LtlDeliveryReceipt {
        receipt_id: format!("{order_id}-delivery-receipt-{document_id}"),
        order_id: order_id.to_string(),
        receipt_state: receipt_state.to_string(),
        signer: signer.to_string(),
        signature_time: signature_time.to_string(),
        notation,
        delivery_condition: delivery_condition.to_string(),
        document_id: document_id.to_string(),
        review_required,
        review_reason,
        actor: actor.to_string(),
    })
}

fn ltl_delivery_receipt_audit_event(
    receipt: &LtlDeliveryReceipt,
    operation: &str,
    actor: &str,
) -> String {
    let review_state = if receipt.review_required {
        "review_required"
    } else {
        "review_clear"
    };
    format!(
        "ltl_delivery_receipt_{}:{}:{}:{}:{}:{}",
        operation.trim(),
        receipt.receipt_id,
        receipt.order_id,
        receipt.receipt_state,
        review_state,
        actor.trim()
    )
}

fn ltl_valid_osd_types() -> Vec<&'static str> {
    LTL_OSD_TYPES.to_vec()
}

fn ltl_valid_osd_type(osd_type: &str) -> bool {
    LTL_OSD_TYPES.contains(&osd_type.trim())
}

fn ltl_osd_claim_link_state(claim_id: &Option<String>) -> String {
    if claim_id
        .as_ref()
        .is_some_and(|claim_id| !claim_id.trim().is_empty())
    {
        "linked_to_claim".to_string()
    } else {
        "claim_link_available".to_string()
    }
}

fn ltl_create_osd_detail(input: &LtlOsdDetailInput) -> Result<LtlOsdDetail, &'static str> {
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_osd_order_required");
    }

    let osd_type = input.osd_type.trim();
    if !ltl_valid_osd_type(osd_type) {
        return Err("ltl_osd_type_invalid");
    }

    let carrier = input.carrier.trim();
    if carrier.is_empty() {
        return Err("ltl_osd_carrier_required");
    }

    if input.pieces_affected <= 0 {
        return Err("ltl_osd_pieces_required");
    }

    let description = input.description.trim();
    if description.is_empty() {
        return Err("ltl_osd_description_required");
    }

    let liability_notes = input.liability_notes.trim();
    if liability_notes.is_empty() {
        return Err("ltl_osd_liability_notes_required");
    }

    let photos = ltl_trimmed_nonempty_documents(&input.photos);
    let documents = ltl_trimmed_nonempty_documents(&input.documents);
    if photos.is_empty() && documents.is_empty() {
        return Err("ltl_osd_evidence_required");
    }

    let actor = input.actor.trim();
    if actor.is_empty() {
        return Err("ltl_osd_actor_required");
    }

    let claim_id = input
        .claim_id
        .as_ref()
        .map(|claim_id| claim_id.trim())
        .filter(|claim_id| !claim_id.is_empty())
        .map(str::to_string);

    Ok(LtlOsdDetail {
        osd_id: format!("{order_id}-{osd_type}-osd"),
        order_id: order_id.to_string(),
        osd_type: osd_type.to_string(),
        carrier: carrier.to_string(),
        pieces_affected: input.pieces_affected,
        description: description.to_string(),
        photo_count: photos.len(),
        document_count: documents.len(),
        photos,
        documents,
        liability_notes: liability_notes.to_string(),
        claim_link_state: ltl_osd_claim_link_state(&claim_id),
        claim_id,
        actor: actor.to_string(),
    })
}

fn ltl_link_osd_detail_to_claim(
    detail: &LtlOsdDetail,
    claim_id: &str,
    actor: &str,
) -> Result<LtlOsdDetail, &'static str> {
    let claim_id = claim_id.trim();
    if claim_id.is_empty() {
        return Err("ltl_osd_claim_required");
    }
    let actor = actor.trim();
    if actor.is_empty() {
        return Err("ltl_osd_actor_required");
    }

    let mut next = detail.clone();
    next.claim_id = Some(claim_id.to_string());
    next.claim_link_state = "linked_to_claim".to_string();
    next.actor = actor.to_string();
    Ok(next)
}

fn ltl_osd_detail_audit_event(detail: &LtlOsdDetail, operation: &str, actor: &str) -> String {
    format!(
        "ltl_osd_detail_{}:{}:{}:{}:{}:{}:{}",
        operation.trim(),
        detail.osd_id,
        detail.order_id,
        detail.osd_type,
        detail.pieces_affected,
        detail.claim_link_state,
        actor.trim()
    )
}

fn ltl_valid_reweigh_reclass_type(change_type: &str) -> bool {
    LTL_REWEIGH_RECLASS_TYPES.contains(&change_type.trim())
}

fn ltl_valid_reweigh_reclass_approval_state(state: &str) -> bool {
    LTL_REWEIGH_RECLASS_APPROVAL_STATES.contains(&state.trim())
}

fn ltl_valid_reweigh_reclass_dispute_state(state: &str) -> bool {
    LTL_REWEIGH_RECLASS_DISPUTE_STATES.contains(&state.trim())
}

fn ltl_create_reweigh_reclass_change(
    input: &LtlReweighReclassInput,
) -> Result<LtlReweighReclassChange, &'static str> {
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_reweigh_reclass_order_required");
    }

    let change_type = input.change_type.trim();
    if !ltl_valid_reweigh_reclass_type(change_type) {
        return Err("ltl_reweigh_reclass_type_invalid");
    }
    if input.carrier.trim().is_empty() {
        return Err("ltl_reweigh_reclass_carrier_required");
    }
    if !ltl_valid_reweigh_reclass_approval_state(&input.approval_state) {
        return Err("ltl_reweigh_reclass_approval_state_invalid");
    }
    if !ltl_valid_reweigh_reclass_dispute_state(&input.customer_dispute_state) {
        return Err("ltl_reweigh_reclass_dispute_state_invalid");
    }

    let evidence_documents: Vec<String> = input
        .evidence_documents
        .iter()
        .map(|document| document.trim())
        .filter(|document| !document.is_empty())
        .map(str::to_string)
        .collect();
    if evidence_documents.is_empty() {
        return Err("ltl_reweigh_reclass_evidence_required");
    }

    Ok(LtlReweighReclassChange {
        change_id: format!("{order_id}-{change_type}"),
        order_id: order_id.to_string(),
        change_type: change_type.to_string(),
        carrier: input.carrier.trim().to_string(),
        original_weight_lbs: input.original_weight_lbs,
        revised_weight_lbs: input.revised_weight_lbs,
        original_class: input.original_class.trim().to_string(),
        revised_class: input.revised_class.trim().to_string(),
        original_cost_cents: input.original_cost_cents,
        revised_cost_cents: input.revised_cost_cents,
        revenue_cents: input.revenue_cents,
        margin_impact_cents: input.original_cost_cents - input.revised_cost_cents,
        evidence_documents,
        approval_state: input.approval_state.trim().to_string(),
        customer_dispute_state: input.customer_dispute_state.trim().to_string(),
        actor: input.actor.trim().to_string(),
        decided_by: None,
    })
}

fn ltl_decide_reweigh_reclass_change(
    change: &LtlReweighReclassChange,
    approval_state: &str,
    customer_dispute_state: &str,
    actor: &str,
) -> Result<LtlReweighReclassChange, &'static str> {
    if !ltl_valid_reweigh_reclass_approval_state(approval_state) {
        return Err("ltl_reweigh_reclass_approval_state_invalid");
    }
    if !ltl_valid_reweigh_reclass_dispute_state(customer_dispute_state) {
        return Err("ltl_reweigh_reclass_dispute_state_invalid");
    }
    if actor.trim().is_empty() {
        return Err("ltl_reweigh_reclass_decision_actor_required");
    }

    let mut next = change.clone();
    next.approval_state = approval_state.trim().to_string();
    next.customer_dispute_state = customer_dispute_state.trim().to_string();
    next.decided_by = Some(actor.trim().to_string());
    Ok(next)
}

fn ltl_reweigh_reclass_audit_event(change: &LtlReweighReclassChange, operation: &str) -> String {
    format!(
        "ltl_reweigh_reclass_{}:{}:{}:{}:{}:{}",
        operation.trim(),
        change.change_id,
        change.change_type,
        change.approval_state,
        change.customer_dispute_state,
        change.decided_by.as_deref().unwrap_or(&change.actor)
    )
}

fn ltl_valid_claim_sources() -> Vec<&'static str> {
    LTL_CLAIM_SOURCES.to_vec()
}

fn ltl_valid_claim_source(source_type: &str) -> bool {
    LTL_CLAIM_SOURCES.contains(&source_type.trim())
}

fn ltl_valid_claim_status(status: &str) -> bool {
    LTL_CLAIM_STATUSES.contains(&status.trim())
}

fn ltl_trimmed_nonempty_documents(documents: &[String]) -> Vec<String> {
    documents
        .iter()
        .map(|document| document.trim())
        .filter(|document| !document.is_empty())
        .map(str::to_string)
        .collect()
}

fn ltl_create_claim(input: &LtlClaimInput) -> Result<LtlClaim, &'static str> {
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_claim_order_required");
    }
    let source_type = input.source_type.trim();
    if !ltl_valid_claim_source(source_type) {
        return Err("ltl_claim_source_invalid");
    }
    if input.carrier.trim().is_empty() {
        return Err("ltl_claim_carrier_required");
    }
    if input.deadline.trim().is_empty() {
        return Err("ltl_claim_deadline_required");
    }
    if input.liability_cents < 0 {
        return Err("ltl_claim_liability_invalid");
    }
    if !ltl_valid_claim_status(&input.status) {
        return Err("ltl_claim_status_invalid");
    }

    let claim_documents = ltl_trimmed_nonempty_documents(&input.claim_documents);
    let photos = ltl_trimmed_nonempty_documents(&input.photos);
    let evidence_count = claim_documents.len() + photos.len();
    if evidence_count == 0 {
        return Err("ltl_claim_document_required");
    }

    Ok(LtlClaim {
        claim_id: format!("{order_id}-{source_type}-claim"),
        order_id: order_id.to_string(),
        source_type: source_type.to_string(),
        carrier: input.carrier.trim().to_string(),
        claim_documents,
        photos,
        deadline: input.deadline.trim().to_string(),
        liability_cents: input.liability_cents,
        status: input.status.trim().to_string(),
        actor: input.actor.trim().to_string(),
        evidence_count,
        status_note: None,
        updated_by: None,
    })
}

fn ltl_update_claim_status(
    claim: &LtlClaim,
    status: &str,
    note: &str,
    actor: &str,
) -> Result<LtlClaim, &'static str> {
    if !ltl_valid_claim_status(status) {
        return Err("ltl_claim_status_invalid");
    }
    if note.trim().is_empty() {
        return Err("ltl_claim_status_note_required");
    }
    if actor.trim().is_empty() {
        return Err("ltl_claim_actor_required");
    }

    let mut next = claim.clone();
    next.status = status.trim().to_string();
    next.status_note = Some(note.trim().to_string());
    next.updated_by = Some(actor.trim().to_string());
    Ok(next)
}

fn ltl_claim_audit_event(claim: &LtlClaim, operation: &str, actor: &str) -> String {
    format!(
        "ltl_claim_{}:{}:{}:{}:{}:{}",
        operation.trim(),
        claim.claim_id,
        claim.order_id,
        claim.source_type,
        claim.status,
        actor.trim()
    )
}

fn ltl_valid_margin_approval_state(state: &str) -> bool {
    LTL_MARGIN_APPROVAL_STATES.contains(&state.trim())
}

fn ltl_user_can_view_margin(permissions: &[&str]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.trim(),
            "ltl.margin.view"
                | "ltl.orders.billing"
                | "ltl.orders.admin"
                | "search.accounting"
                | "search.admin"
        )
    })
}

fn ltl_margin_percent_bps(margin_cents: i64, revenue_cents: i64) -> i64 {
    if revenue_cents <= 0 {
        0
    } else {
        (margin_cents * 10_000) / revenue_cents
    }
}

fn ltl_evaluate_margin_controls(
    input: &LtlMarginControlInput,
    permissions: &[&str],
) -> Result<LtlMarginControlState, &'static str> {
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_margin_order_required");
    }
    if input.revenue_cents < 0
        || input.carrier_cost_cents < 0
        || input.accessorial_cost_cents < 0
        || input.actual_cost_cents < 0
    {
        return Err("ltl_margin_amount_invalid");
    }
    if !ltl_valid_margin_approval_state(&input.approval_state) {
        return Err("ltl_margin_approval_state_invalid");
    }

    let expected_margin_cents =
        input.revenue_cents - input.carrier_cost_cents - input.accessorial_cost_cents
            + input.adjustment_cents;
    let actual_margin_cents = input.revenue_cents - input.actual_cost_cents;
    let margin_state = if actual_margin_cents < 0 {
        "negative_margin"
    } else if ltl_margin_percent_bps(actual_margin_cents, input.revenue_cents) < 500 {
        "approval_required"
    } else {
        "healthy"
    };
    let approval_state = if margin_state == "healthy" {
        "not_required"
    } else {
        input.approval_state.trim()
    };
    let can_release = margin_state == "healthy" || approval_state == "approved";

    Ok(LtlMarginControlState {
        order_id: order_id.to_string(),
        revenue_cents: input.revenue_cents,
        carrier_cost_cents: input.carrier_cost_cents,
        accessorial_cost_cents: input.accessorial_cost_cents,
        adjustment_cents: input.adjustment_cents,
        actual_cost_cents: input.actual_cost_cents,
        expected_margin_cents,
        actual_margin_cents,
        expected_margin_percent_bps: ltl_margin_percent_bps(
            expected_margin_cents,
            input.revenue_cents,
        ),
        actual_margin_percent_bps: ltl_margin_percent_bps(actual_margin_cents, input.revenue_cents),
        approval_state: approval_state.to_string(),
        margin_state: margin_state.to_string(),
        can_release,
        sensitive_values_restricted: !ltl_user_can_view_margin(permissions),
        actor: input.actor.trim().to_string(),
        approved_by: None,
    })
}

fn ltl_margin_visible_value(state: &LtlMarginControlState, cents: i64) -> String {
    if state.sensitive_values_restricted {
        "Restricted".to_string()
    } else {
        ltl_format_cents(cents)
    }
}

fn ltl_approve_margin_controls(
    state: &LtlMarginControlState,
    approval_state: &str,
    actor: &str,
) -> Result<LtlMarginControlState, &'static str> {
    if !ltl_valid_margin_approval_state(approval_state) || approval_state == "not_required" {
        return Err("ltl_margin_approval_state_invalid");
    }
    if actor.trim().is_empty() {
        return Err("ltl_margin_approval_actor_required");
    }

    let mut next = state.clone();
    next.approval_state = approval_state.trim().to_string();
    next.can_release = next.margin_state == "healthy" || next.approval_state == "approved";
    next.approved_by = Some(actor.trim().to_string());
    Ok(next)
}

fn ltl_margin_controls_audit_event(
    state: &LtlMarginControlState,
    operation: &str,
    actor: &str,
) -> String {
    format!(
        "ltl_margin_{}:{}:{}:{}:{}:{}",
        operation.trim(),
        state.order_id,
        state.approval_state,
        state.expected_margin_cents,
        state.actual_margin_cents,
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

fn ltl_validate_pickup_manifest_order(
    order: &LtlPickupManifestOrder,
) -> Result<LtlPickupManifestOrder, &'static str> {
    if order.order_id.trim().is_empty() {
        return Err("ltl_pickup_manifest_order_required");
    }
    if order.pro_number.trim().is_empty() {
        return Err("ltl_pickup_manifest_pro_required");
    }
    if order.bol_number.trim().is_empty() {
        return Err("ltl_pickup_manifest_bol_required");
    }
    if order.pieces <= 0 {
        return Err("ltl_pickup_manifest_pieces_invalid");
    }
    if order.weight_lbs <= 0 {
        return Err("ltl_pickup_manifest_weight_invalid");
    }
    if order.shipper.trim().is_empty() || order.consignee.trim().is_empty() {
        return Err("ltl_pickup_manifest_party_required");
    }

    Ok(LtlPickupManifestOrder {
        order_id: order.order_id.trim().to_string(),
        pro_number: order.pro_number.trim().to_string(),
        bol_number: order.bol_number.trim().to_string(),
        pieces: order.pieces,
        weight_lbs: order.weight_lbs,
        shipper: order.shipper.trim().to_string(),
        consignee: order.consignee.trim().to_string(),
        pickup_instructions: order.pickup_instructions.trim().to_string(),
    })
}

fn ltl_build_pickup_manifest(
    input: &LtlPickupManifestInput,
) -> Result<LtlPickupManifest, &'static str> {
    let manifest_id = input.manifest_id.trim();
    if manifest_id.is_empty() {
        return Err("ltl_pickup_manifest_id_required");
    }
    let carrier = input.carrier.trim();
    if carrier.is_empty() {
        return Err("ltl_pickup_manifest_carrier_required");
    }
    let pickup_date = input.pickup_date.trim();
    if pickup_date.is_empty() {
        return Err("ltl_pickup_manifest_date_required");
    }
    if !ltl_valid_pickup_window(&input.pickup_window) {
        return Err("ltl_pickup_manifest_window_invalid");
    }
    if input.actor.trim().is_empty() {
        return Err("ltl_pickup_manifest_actor_required");
    }
    if input.orders.is_empty() {
        return Err("ltl_pickup_manifest_order_required");
    }

    let orders = input
        .orders
        .iter()
        .map(ltl_validate_pickup_manifest_order)
        .collect::<Result<Vec<_>, _>>()?;
    let total_pieces = orders.iter().map(|order| order.pieces).sum();
    let total_weight_lbs = orders.iter().map(|order| order.weight_lbs).sum();
    Ok(LtlPickupManifest {
        manifest_id: manifest_id.to_string(),
        carrier: carrier.to_string(),
        pickup_date: pickup_date.to_string(),
        pickup_window: input.pickup_window.trim().to_string(),
        actor: input.actor.trim().to_string(),
        generated_at: input.generated_at.trim().to_string(),
        released_by: None,
        release_state: "generated".to_string(),
        order_count: orders.len(),
        total_pieces,
        total_weight_lbs,
        orders,
        route: ltl_order_pickup_manifests_route(":order_id"),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_release_pickup_manifest(
    manifest: &LtlPickupManifest,
    released_by: &str,
) -> Result<LtlPickupManifest, &'static str> {
    let released_by = released_by.trim();
    if released_by.is_empty() {
        return Err("ltl_pickup_manifest_release_actor_required");
    }
    let mut released = manifest.clone();
    released.released_by = Some(released_by.to_string());
    released.actor = released_by.to_string();
    released.release_state = "released".to_string();
    Ok(released)
}

fn ltl_pickup_manifest_audit_event(manifest: &LtlPickupManifest, operation: &str) -> String {
    format!(
        "ltl_pickup_manifest_{}:{}:{}:{}:{}:{}:{}",
        operation.trim(),
        manifest.manifest_id,
        manifest.carrier,
        manifest.order_count,
        manifest.total_pieces,
        manifest.total_weight_lbs,
        manifest.actor
    )
}

fn ltl_record_driver_pickup_signoff(
    input: &LtlDriverPickupSignoffInput,
) -> Result<LtlDriverPickupSignoff, &'static str> {
    let order_id = input.order_id.trim();
    let signoff_id = input.signoff_id.trim();
    let driver_name = input.driver_name.trim();
    let signed_at = input.signed_at.trim();
    let actor = input.actor.trim();
    if order_id.is_empty() {
        return Err("ltl_pickup_signoff_order_required");
    }
    if signoff_id.is_empty() {
        return Err("ltl_pickup_signoff_id_required");
    }
    if driver_name.is_empty() {
        return Err("ltl_pickup_signoff_driver_required");
    }
    let signature_document_id = input.signature_document_id.trim();
    let signature_image_id = input.signature_image_id.trim();
    if signature_document_id.is_empty() && signature_image_id.is_empty() {
        return Err("ltl_pickup_signoff_signature_required");
    }
    if signed_at.is_empty() {
        return Err("ltl_pickup_signoff_time_required");
    }
    if input.expected_piece_count < 0 || input.picked_up_piece_count < 0 {
        return Err("ltl_pickup_signoff_piece_count_invalid");
    }
    if actor.is_empty() {
        return Err("ltl_pickup_signoff_actor_required");
    }

    let piece_count_discrepancy = input.expected_piece_count != input.picked_up_piece_count;
    let blockers = if piece_count_discrepancy {
        vec!["pickup_piece_count_discrepancy".to_string()]
    } else {
        Vec::new()
    };
    let release_state = if piece_count_discrepancy {
        "discrepancy_flagged"
    } else {
        "pickup_signed"
    }
    .to_string();

    Ok(LtlDriverPickupSignoff {
        order_id: order_id.to_string(),
        signoff_id: signoff_id.to_string(),
        manifest_id: input.manifest_id.trim().to_string(),
        driver_name: driver_name.to_string(),
        signature_document_id: (!signature_document_id.is_empty())
            .then(|| signature_document_id.to_string()),
        signature_image_id: (!signature_image_id.is_empty())
            .then(|| signature_image_id.to_string()),
        signed_at: signed_at.to_string(),
        expected_piece_count: input.expected_piece_count,
        picked_up_piece_count: input.picked_up_piece_count,
        piece_count_discrepancy,
        signoff_state: "signed".to_string(),
        release_state,
        blockers,
        actor: actor.to_string(),
        route: ltl_order_pickup_signoffs_route(order_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_driver_pickup_signoff_audit_event(
    signoff: &LtlDriverPickupSignoff,
    operation: &str,
) -> String {
    format!(
        "ltl_pickup_signoff_{}:{}:{}:{}:{}:{}:{}:{}",
        operation.trim(),
        signoff.signoff_id,
        signoff.order_id,
        signoff.driver_name,
        signoff.expected_piece_count,
        signoff.picked_up_piece_count,
        signoff.release_state,
        signoff.actor
    )
}

fn ltl_dock_state_valid(state: &str) -> bool {
    matches!(
        state.trim(),
        "staged" | "ready_for_pickup" | "loaded" | "short_loaded" | "refused_at_dock"
    )
}

fn ltl_dock_state_requires_exception(state: &str) -> bool {
    matches!(state.trim(), "short_loaded" | "refused_at_dock")
}

fn ltl_record_dock_warehouse_event(
    input: &LtlDockWarehouseEventInput,
) -> Result<LtlDockWarehouseEvent, &'static str> {
    let order_id = input.order_id.trim();
    let event_id = input.event_id.trim();
    let dock_state = input.dock_state.trim();
    let dock_location = input.dock_location.trim();
    let handler = input.handler.trim();
    let occurred_at = input.occurred_at.trim();
    let actor = input.actor.trim();
    if order_id.is_empty() {
        return Err("ltl_dock_order_required");
    }
    if event_id.is_empty() {
        return Err("ltl_dock_event_required");
    }
    if !ltl_dock_state_valid(dock_state) {
        return Err("ltl_dock_state_invalid");
    }
    if dock_location.is_empty() {
        return Err("ltl_dock_location_required");
    }
    if handler.is_empty() {
        return Err("ltl_dock_handler_required");
    }
    if occurred_at.is_empty() {
        return Err("ltl_dock_time_required");
    }
    if actor.is_empty() {
        return Err("ltl_dock_actor_required");
    }

    let exception_reason = input
        .exception_reason
        .as_deref()
        .map(str::trim)
        .filter(|reason| !reason.is_empty())
        .map(str::to_string);
    if ltl_dock_state_requires_exception(dock_state) && exception_reason.is_none() {
        return Err("ltl_dock_exception_reason_required");
    }
    let document_ids = input
        .document_ids
        .iter()
        .map(|document_id| document_id.trim().to_string())
        .filter(|document_id| !document_id.is_empty())
        .collect::<Vec<_>>();
    let pickup_signoff_id = input
        .pickup_signoff_id
        .as_deref()
        .map(str::trim)
        .filter(|signoff_id| !signoff_id.is_empty())
        .map(str::to_string);
    let exceptional = ltl_dock_state_requires_exception(dock_state);
    let blockers = if exceptional {
        vec!["dock_exception_followup_required".to_string()]
    } else {
        Vec::new()
    };
    let release_state = match dock_state {
        "staged" => "dock_staged",
        "ready_for_pickup" => "dock_ready",
        "loaded" => "dock_loaded",
        _ => "dock_exception",
    }
    .to_string();

    Ok(LtlDockWarehouseEvent {
        order_id: order_id.to_string(),
        event_id: event_id.to_string(),
        dock_state: dock_state.to_string(),
        dock_location: dock_location.to_string(),
        handler: handler.to_string(),
        occurred_at: occurred_at.to_string(),
        exception_reason,
        linked_to_pickup: pickup_signoff_id.is_some(),
        pickup_signoff_id,
        linked_document_count: document_ids.len(),
        document_ids,
        release_state,
        blockers,
        actor: actor.to_string(),
        route: ltl_order_dock_events_route(order_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_dock_warehouse_audit_event(event: &LtlDockWarehouseEvent, operation: &str) -> String {
    format!(
        "ltl_dock_event_{}:{}:{}:{}:{}:{}",
        operation.trim(),
        event.event_id,
        event.order_id,
        event.dock_state,
        event.dock_location,
        event.actor
    )
}

fn ltl_crossdock_pool_state_valid(state: &str) -> bool {
    matches!(
        state.trim(),
        "pool_received" | "crossdock_scanned" | "outbound_loaded" | "final_mile_handoff"
    )
}

fn ltl_record_crossdock_pool_distribution(
    input: &LtlCrossdockPoolDistributionInput,
) -> Result<LtlCrossdockPoolDistribution, &'static str> {
    let order_id = input.order_id.trim();
    let pool_event_id = input.pool_event_id.trim();
    let pool_state = input.pool_state.trim();
    let pool_point = input.pool_point.trim();
    let crossdock_scan_id = input.crossdock_scan_id.trim();
    let scanned_at = input.scanned_at.trim();
    let outbound_carrier = input.outbound_carrier.trim();
    let actor = input.actor.trim();

    if order_id.is_empty() {
        return Err("ltl_crossdock_order_required");
    }
    if pool_event_id.is_empty() {
        return Err("ltl_crossdock_event_required");
    }
    if !ltl_crossdock_pool_state_valid(pool_state) {
        return Err("ltl_crossdock_state_invalid");
    }
    if pool_point.is_empty() {
        return Err("ltl_crossdock_pool_point_required");
    }
    if crossdock_scan_id.is_empty() {
        return Err("ltl_crossdock_scan_required");
    }
    if scanned_at.is_empty() {
        return Err("ltl_crossdock_scan_time_required");
    }
    if outbound_carrier.is_empty() {
        return Err("ltl_crossdock_outbound_carrier_required");
    }
    if actor.is_empty() {
        return Err("ltl_crossdock_actor_required");
    }

    let scan_event_ids = input
        .scan_event_ids
        .iter()
        .map(|scan_event_id| scan_event_id.trim().to_string())
        .filter(|scan_event_id| !scan_event_id.is_empty())
        .collect::<Vec<_>>();
    let final_mile_provider = input.final_mile_provider.trim();
    let final_mile_reference = input.final_mile_reference.trim();
    let handoff_document_ids = input
        .handoff_document_ids
        .iter()
        .map(|document_id| document_id.trim().to_string())
        .filter(|document_id| !document_id.is_empty())
        .collect::<Vec<_>>();

    let linked_final_mile = pool_state == "final_mile_handoff";
    if linked_final_mile && final_mile_provider.is_empty() {
        return Err("ltl_crossdock_final_mile_provider_required");
    }
    if linked_final_mile && final_mile_reference.is_empty() {
        return Err("ltl_crossdock_final_mile_reference_required");
    }
    if linked_final_mile && handoff_document_ids.is_empty() {
        return Err("ltl_crossdock_handoff_document_required");
    }

    let release_state = match pool_state {
        "pool_received" => "pool_received",
        "crossdock_scanned" => "pool_crossdock_scanned",
        "outbound_loaded" => "pool_outbound_loaded",
        _ => "pool_final_mile_handoff_ready",
    }
    .to_string();

    Ok(LtlCrossdockPoolDistribution {
        order_id: order_id.to_string(),
        pool_event_id: pool_event_id.to_string(),
        pool_state: pool_state.to_string(),
        pool_point: pool_point.to_string(),
        crossdock_scan_id: crossdock_scan_id.to_string(),
        scan_event_count: scan_event_ids.len(),
        scan_event_ids,
        scanned_at: scanned_at.to_string(),
        outbound_carrier: outbound_carrier.to_string(),
        final_mile_provider: (!final_mile_provider.is_empty())
            .then(|| final_mile_provider.to_string()),
        final_mile_reference: (!final_mile_reference.is_empty())
            .then(|| final_mile_reference.to_string()),
        handoff_document_count: handoff_document_ids.len(),
        handoff_document_ids,
        linked_final_mile,
        release_state,
        blockers: Vec::new(),
        actor: actor.to_string(),
        route: ltl_order_crossdock_pool_route(order_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_crossdock_pool_audit_event(
    distribution: &LtlCrossdockPoolDistribution,
    operation: &str,
) -> String {
    format!(
        "ltl_crossdock_pool_{}:{}:{}:{}:{}:{}:{}",
        operation.trim(),
        distribution.pool_event_id,
        distribution.order_id,
        distribution.pool_state,
        distribution.pool_point,
        distribution.outbound_carrier,
        distribution.actor
    )
}

fn ltl_final_mile_status_valid(status: &str) -> bool {
    matches!(
        status.trim(),
        "scheduled" | "handed_off" | "in_transit" | "out_for_delivery" | "delivered" | "exception"
    )
}

fn ltl_record_final_mile_handoff(
    input: &LtlFinalMileHandoffInput,
) -> Result<LtlFinalMileHandoff, &'static str> {
    let order_id = input.order_id.trim();
    let handoff_id = input.handoff_id.trim();
    let linehaul_carrier = input.linehaul_carrier.trim();
    let final_mile_provider = input.final_mile_provider.trim();
    let provider_reference = input.provider_reference.trim();
    let handoff_status = input.handoff_status.trim();
    let handoff_at = input.handoff_at.trim();
    let proof_document_id = input.proof_document_id.trim();
    let actor = input.actor.trim();

    if order_id.is_empty() {
        return Err("ltl_final_mile_order_required");
    }
    if handoff_id.is_empty() {
        return Err("ltl_final_mile_handoff_required");
    }
    if linehaul_carrier.is_empty() {
        return Err("ltl_final_mile_linehaul_carrier_required");
    }
    if final_mile_provider.is_empty() {
        return Err("ltl_final_mile_provider_required");
    }
    if final_mile_provider.eq_ignore_ascii_case(linehaul_carrier) {
        return Err("ltl_final_mile_provider_must_differ");
    }
    if provider_reference.is_empty() {
        return Err("ltl_final_mile_reference_required");
    }
    if !ltl_final_mile_status_valid(handoff_status) {
        return Err("ltl_final_mile_status_invalid");
    }
    if handoff_at.is_empty() {
        return Err("ltl_final_mile_time_required");
    }
    if proof_document_id.is_empty() {
        return Err("ltl_final_mile_proof_required");
    }
    if actor.is_empty() {
        return Err("ltl_final_mile_actor_required");
    }

    let tracking_event_ids = input
        .tracking_event_ids
        .iter()
        .map(|tracking_event_id| tracking_event_id.trim().to_string())
        .filter(|tracking_event_id| !tracking_event_id.is_empty())
        .collect::<Vec<_>>();
    let release_state = match handoff_status {
        "delivered" => "final_mile_delivered",
        "exception" => "final_mile_exception",
        _ => "final_mile_active",
    }
    .to_string();
    let blockers = if handoff_status == "exception" {
        vec!["final_mile_exception_followup_required".to_string()]
    } else {
        Vec::new()
    };

    Ok(LtlFinalMileHandoff {
        order_id: order_id.to_string(),
        handoff_id: handoff_id.to_string(),
        linehaul_carrier: linehaul_carrier.to_string(),
        final_mile_provider: final_mile_provider.to_string(),
        provider_reference: provider_reference.to_string(),
        handoff_status: handoff_status.to_string(),
        handoff_at: handoff_at.to_string(),
        proof_document_id: Some(proof_document_id.to_string()),
        tracking_event_count: tracking_event_ids.len(),
        tracking_event_ids,
        show_in_inspector: true,
        release_state,
        blockers,
        actor: actor.to_string(),
        route: ltl_order_final_mile_handoffs_route(order_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_final_mile_handoff_audit_event(handoff: &LtlFinalMileHandoff, operation: &str) -> String {
    format!(
        "ltl_final_mile_{}:{}:{}:{}:{}:{}:{}",
        operation.trim(),
        handoff.handoff_id,
        handoff.order_id,
        handoff.final_mile_provider,
        handoff.provider_reference,
        handoff.handoff_status,
        handoff.actor
    )
}

fn ltl_record_partial_delivery(
    input: &LtlPartialDeliveryInput,
) -> Result<LtlPartialDelivery, &'static str> {
    let order_id = input.order_id.trim();
    let partial_id = input.partial_id.trim();
    let reason = input.reason.trim();
    let followup_tracking_event_id = input.followup_tracking_event_id.trim();
    let actor = input.actor.trim();

    if order_id.is_empty() {
        return Err("ltl_partial_delivery_order_required");
    }
    if partial_id.is_empty() {
        return Err("ltl_partial_delivery_id_required");
    }
    if input.total_pieces <= 0
        || input.delivered_pieces <= 0
        || input.delivered_pieces >= input.total_pieces
    {
        return Err("ltl_partial_delivery_piece_count_invalid");
    }
    if reason.is_empty() {
        return Err("ltl_partial_delivery_reason_required");
    }
    if followup_tracking_event_id.is_empty() {
        return Err("ltl_partial_delivery_followup_required");
    }
    if input.notify_customer
        && input
            .customer_notification_id
            .as_deref()
            .map(str::trim)
            .filter(|notification_id| !notification_id.is_empty())
            .is_none()
    {
        return Err("ltl_partial_delivery_notification_required");
    }
    if actor.is_empty() {
        return Err("ltl_partial_delivery_actor_required");
    }

    let osd_id = input
        .osd_id
        .as_deref()
        .map(str::trim)
        .filter(|osd_id| !osd_id.is_empty())
        .map(str::to_string);
    let claim_id = input
        .claim_id
        .as_deref()
        .map(str::trim)
        .filter(|claim_id| !claim_id.is_empty())
        .map(str::to_string);
    let customer_notification_id = input
        .customer_notification_id
        .as_deref()
        .map(str::trim)
        .filter(|notification_id| !notification_id.is_empty())
        .map(str::to_string);
    let remaining_pieces = input.total_pieces - input.delivered_pieces;

    Ok(LtlPartialDelivery {
        order_id: order_id.to_string(),
        partial_id: partial_id.to_string(),
        delivery_state: "partial_delivered".to_string(),
        delivered_pieces: input.delivered_pieces,
        total_pieces: input.total_pieces,
        remaining_pieces,
        reason: reason.to_string(),
        followup_tracking_event_id: Some(followup_tracking_event_id.to_string()),
        linked_to_osd: osd_id.is_some(),
        linked_to_claim: claim_id.is_some(),
        osd_id,
        claim_id,
        customer_notification_required: input.notify_customer,
        customer_notification_id,
        release_state: "partial_delivery_followup_required".to_string(),
        blockers: vec!["partial_delivery_remaining_pieces_open".to_string()],
        actor: actor.to_string(),
        route: ltl_order_partial_deliveries_route(order_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_partial_delivery_audit_event(partial: &LtlPartialDelivery, operation: &str) -> String {
    format!(
        "ltl_partial_delivery_{}:{}:{}:{}:{}:{}:{}",
        operation.trim(),
        partial.partial_id,
        partial.order_id,
        partial.delivered_pieces,
        partial.total_pieces,
        partial.remaining_pieces,
        partial.actor
    )
}

fn ltl_refused_delivery_disposition_valid(disposition: &str) -> bool {
    matches!(
        disposition.trim(),
        "return_to_shipper" | "redelivery" | "claim" | "hold_at_terminal" | "dispose"
    )
}

fn ltl_record_refused_delivery(
    input: &LtlRefusedDeliveryInput,
) -> Result<LtlRefusedDelivery, &'static str> {
    let order_id = input.order_id.trim();
    let refusal_id = input.refusal_id.trim();
    let refusal_reason = input.refusal_reason.trim();
    let disposition = input.disposition.trim();
    let owner = input.owner.trim();
    let next_action = input.next_action.trim();
    let decided_at = input.decided_at.trim();
    let actor = input.actor.trim();

    if order_id.is_empty() {
        return Err("ltl_refused_delivery_order_required");
    }
    if refusal_id.is_empty() {
        return Err("ltl_refused_delivery_id_required");
    }
    if refusal_reason.is_empty() {
        return Err("ltl_refused_delivery_reason_required");
    }
    if !ltl_refused_delivery_disposition_valid(disposition) {
        return Err("ltl_refused_delivery_disposition_invalid");
    }
    if disposition == "return_to_shipper" && !input.return_required {
        return Err("ltl_refused_delivery_return_required");
    }
    if disposition == "redelivery" && !input.redelivery_required {
        return Err("ltl_refused_delivery_redelivery_required");
    }
    let claim_id = input
        .claim_id
        .as_deref()
        .map(str::trim)
        .filter(|claim_id| !claim_id.is_empty())
        .map(str::to_string);
    if disposition == "claim" && claim_id.is_none() {
        return Err("ltl_refused_delivery_claim_required");
    }
    if owner.is_empty() {
        return Err("ltl_refused_delivery_owner_required");
    }
    if next_action.is_empty() {
        return Err("ltl_refused_delivery_next_action_required");
    }
    if decided_at.is_empty() {
        return Err("ltl_refused_delivery_decision_time_required");
    }
    if actor.is_empty() {
        return Err("ltl_refused_delivery_actor_required");
    }

    let (release_state, blockers) = match disposition {
        "return_to_shipper" => (
            "refusal_return_pending",
            vec!["refusal_return_followup_required".to_string()],
        ),
        "redelivery" => (
            "refusal_redelivery_pending",
            vec!["refusal_redelivery_followup_required".to_string()],
        ),
        "claim" => (
            "refusal_claim_pending",
            vec!["refusal_claim_followup_required".to_string()],
        ),
        "hold_at_terminal" => (
            "refusal_terminal_hold_pending",
            vec!["refusal_terminal_followup_required".to_string()],
        ),
        _ => (
            "refusal_disposition_pending",
            vec!["refusal_disposition_followup_required".to_string()],
        ),
    };

    Ok(LtlRefusedDelivery {
        order_id: order_id.to_string(),
        refusal_id: refusal_id.to_string(),
        delivery_state: "refused_delivery".to_string(),
        refusal_reason: refusal_reason.to_string(),
        disposition: disposition.to_string(),
        return_required: input.return_required,
        redelivery_required: input.redelivery_required,
        claim_id,
        owner: owner.to_string(),
        next_action: next_action.to_string(),
        decided_at: decided_at.to_string(),
        release_state: release_state.to_string(),
        blockers,
        actor: actor.to_string(),
        route: ltl_order_refused_deliveries_route(order_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_refused_delivery_audit_event(refusal: &LtlRefusedDelivery, operation: &str) -> String {
    format!(
        "ltl_refused_delivery_{}:{}:{}:{}:{}:{}",
        operation.trim(),
        refusal.refusal_id,
        refusal.order_id,
        refusal.disposition,
        refusal.owner,
        refusal.actor
    )
}

fn ltl_redelivery_outcome_valid(outcome: &str) -> bool {
    matches!(
        outcome.trim(),
        "scheduled" | "attempted" | "delivered" | "failed" | "canceled"
    )
}

fn ltl_schedule_redelivery(input: &LtlRedeliveryInput) -> Result<LtlRedelivery, &'static str> {
    let order_id = input.order_id.trim();
    let redelivery_id = input.redelivery_id.trim();
    let appointment_date = input.appointment_date.trim();
    let appointment_window = input.appointment_window.trim();
    let customer_notification_id = input.customer_notification_id.trim();
    let outcome = input.outcome.trim();
    let outcome_reason = input.outcome_reason.trim();
    let actor = input.actor.trim();

    if order_id.is_empty() {
        return Err("ltl_redelivery_order_required");
    }
    if redelivery_id.is_empty() {
        return Err("ltl_redelivery_id_required");
    }
    if appointment_date.is_empty() {
        return Err("ltl_redelivery_appointment_date_required");
    }
    if !ltl_valid_pickup_window(appointment_window) {
        return Err("ltl_redelivery_appointment_window_invalid");
    }
    if input.fee_cents < 0 {
        return Err("ltl_redelivery_fee_invalid");
    }
    let fee_approved_by = input
        .fee_approved_by
        .as_deref()
        .map(str::trim)
        .filter(|approver| !approver.is_empty())
        .map(str::to_string);
    if input.fee_cents > 0 && fee_approved_by.is_none() {
        return Err("ltl_redelivery_fee_approval_required");
    }
    if customer_notification_id.is_empty() {
        return Err("ltl_redelivery_notification_required");
    }
    if input.attempt_number <= 0 {
        return Err("ltl_redelivery_attempt_invalid");
    }
    if !ltl_redelivery_outcome_valid(outcome) {
        return Err("ltl_redelivery_outcome_invalid");
    }
    if outcome_reason.is_empty() {
        return Err("ltl_redelivery_outcome_reason_required");
    }
    if actor.is_empty() {
        return Err("ltl_redelivery_actor_required");
    }

    let (release_state, blockers) = match outcome {
        "delivered" => ("redelivery_completed", Vec::new()),
        "failed" => (
            "redelivery_failed",
            vec!["redelivery_followup_required".to_string()],
        ),
        "canceled" => ("redelivery_canceled", Vec::new()),
        _ => ("redelivery_scheduled", Vec::new()),
    };

    Ok(LtlRedelivery {
        order_id: order_id.to_string(),
        redelivery_id: redelivery_id.to_string(),
        appointment_date: appointment_date.to_string(),
        appointment_window: appointment_window.to_string(),
        fee_cents: input.fee_cents,
        fee_approved: input.fee_cents == 0 || fee_approved_by.is_some(),
        fee_approved_by,
        customer_notification_id: customer_notification_id.to_string(),
        attempt_number: input.attempt_number,
        outcome: outcome.to_string(),
        outcome_reason: outcome_reason.to_string(),
        release_state: release_state.to_string(),
        blockers,
        actor: actor.to_string(),
        route: ltl_order_redeliveries_route(order_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_redelivery_audit_event(redelivery: &LtlRedelivery, operation: &str) -> String {
    format!(
        "ltl_redelivery_{}:{}:{}:{}:{}:{}:{}",
        operation.trim(),
        redelivery.redelivery_id,
        redelivery.order_id,
        redelivery.outcome,
        redelivery.attempt_number,
        redelivery.fee_cents,
        redelivery.actor
    )
}

fn ltl_storage_charge_dispute_state_valid(state: &str) -> bool {
    matches!(
        state.trim(),
        "not_disputed" | "customer_disputed" | "carrier_disputed" | "resolved"
    )
}

fn ltl_record_storage_charge(
    input: &LtlStorageChargeInput,
) -> Result<LtlStorageCharge, &'static str> {
    let order_id = input.order_id.trim();
    let storage_id = input.storage_id.trim();
    let terminal = input.terminal.trim();
    let storage_start = input.storage_start.trim();
    let storage_end = input.storage_end.trim();
    let dispute_state = input.dispute_state.trim();
    let actor = input.actor.trim();

    if order_id.is_empty() {
        return Err("ltl_storage_charge_order_required");
    }
    if storage_id.is_empty() {
        return Err("ltl_storage_charge_id_required");
    }
    if terminal.is_empty() {
        return Err("ltl_storage_charge_terminal_required");
    }
    if storage_start.is_empty() {
        return Err("ltl_storage_charge_start_required");
    }
    if storage_end.is_empty() {
        return Err("ltl_storage_charge_end_required");
    }
    if input.charge_cents <= 0 {
        return Err("ltl_storage_charge_amount_invalid");
    }
    if !ltl_storage_charge_dispute_state_valid(dispute_state) {
        return Err("ltl_storage_charge_dispute_state_invalid");
    }
    let approved_by = input
        .approved_by
        .as_deref()
        .map(str::trim)
        .filter(|approver| !approver.is_empty())
        .map(str::to_string);
    if dispute_state == "not_disputed" && approved_by.is_none() {
        return Err("ltl_storage_charge_approval_required");
    }
    let evidence_document_ids = input
        .evidence_document_ids
        .iter()
        .map(|document_id| document_id.trim().to_string())
        .filter(|document_id| !document_id.is_empty())
        .collect::<Vec<_>>();
    if evidence_document_ids.is_empty() {
        return Err("ltl_storage_charge_evidence_required");
    }
    if actor.is_empty() {
        return Err("ltl_storage_charge_actor_required");
    }

    let billing_readiness_id = input
        .billing_readiness_id
        .as_deref()
        .map(str::trim)
        .filter(|readiness_id| !readiness_id.is_empty())
        .map(str::to_string);
    let disputed = matches!(dispute_state, "customer_disputed" | "carrier_disputed");
    let blockers = if disputed {
        vec!["storage_charge_dispute_resolution_required".to_string()]
    } else {
        Vec::new()
    };
    let release_state = if disputed {
        "storage_disputed"
    } else if billing_readiness_id.is_some() {
        "storage_billing_ready"
    } else {
        "storage_pending_billing_link"
    };

    Ok(LtlStorageCharge {
        order_id: order_id.to_string(),
        storage_id: storage_id.to_string(),
        terminal: terminal.to_string(),
        storage_start: storage_start.to_string(),
        storage_end: storage_end.to_string(),
        charge_cents: input.charge_cents,
        approval_complete: approved_by.is_some(),
        approved_by,
        dispute_state: dispute_state.to_string(),
        evidence_count: evidence_document_ids.len(),
        evidence_document_ids,
        linked_to_billing_readiness: billing_readiness_id.is_some(),
        billing_readiness_id,
        release_state: release_state.to_string(),
        blockers,
        actor: actor.to_string(),
        route: ltl_order_storage_charges_route(order_id),
        audit_state: "audit_required".to_string(),
    })
}

fn ltl_storage_charge_audit_event(storage: &LtlStorageCharge, operation: &str) -> String {
    format!(
        "ltl_storage_charge_{}:{}:{}:{}:{}:{}:{}",
        operation.trim(),
        storage.storage_id,
        storage.order_id,
        storage.terminal,
        storage.charge_cents,
        storage.dispute_state,
        storage.actor
    )
}

fn ltl_trimmed_valid_dates(dates: &[String]) -> Result<Vec<String>, &'static str> {
    let mut valid_dates = Vec::new();
    for date in dates {
        let date = date.trim();
        if date.is_empty() {
            continue;
        }
        if ltl_parse_date_parts(date).is_none() {
            return Err("ltl_service_calendar_date_invalid");
        }
        valid_dates.push(date.to_string());
    }
    Ok(valid_dates)
}

fn ltl_appointment_history_entry(
    operation: &str,
    appointment: &LtlDeliveryAppointment,
    actor: &str,
    timestamp: &str,
) -> LtlAppointmentHistoryEntry {
    LtlAppointmentHistoryEntry {
        operation: operation.to_string(),
        appointment_date: appointment.appointment_date.clone(),
        appointment_window: appointment.appointment_window.clone(),
        contact: appointment.contact.clone(),
        confirmation_number: appointment.confirmation_number.clone(),
        missed_reason: appointment.missed_reason.clone(),
        actor: actor.trim().to_string(),
        timestamp: timestamp.trim().to_string(),
    }
}

fn ltl_schedule_delivery_appointment(
    order_id: &str,
    appointment_date: &str,
    appointment_window: &str,
    contact: &str,
    confirmation_number: Option<&str>,
    actor: &str,
    timestamp: &str,
) -> Result<LtlDeliveryAppointment, &'static str> {
    if order_id.trim().is_empty() {
        return Err("ltl_appointment_order_required");
    }
    if appointment_date.trim().is_empty() {
        return Err("ltl_appointment_date_required");
    }
    if !ltl_valid_pickup_window(appointment_window) {
        return Err("ltl_appointment_window_invalid");
    }
    if contact.trim().is_empty() {
        return Err("ltl_appointment_contact_required");
    }
    if actor.trim().is_empty() {
        return Err("ltl_appointment_actor_required");
    }

    let mut appointment = LtlDeliveryAppointment {
        appointment_id: format!("{}-delivery-appointment", order_id.trim()),
        order_id: order_id.trim().to_string(),
        appointment_date: appointment_date.trim().to_string(),
        appointment_window: appointment_window.trim().to_string(),
        contact: contact.trim().to_string(),
        status: "scheduled".to_string(),
        confirmation_number: confirmation_number
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string),
        missed_reason: None,
        actor: actor.trim().to_string(),
        updated_at: timestamp.trim().to_string(),
        history: Vec::new(),
    };
    let history = ltl_appointment_history_entry("scheduled", &appointment, actor, timestamp);
    appointment.history.push(history);
    Ok(appointment)
}

fn ltl_reschedule_delivery_appointment(
    appointment: &mut LtlDeliveryAppointment,
    appointment_date: &str,
    appointment_window: &str,
    contact: &str,
    actor: &str,
    timestamp: &str,
) -> Result<(), &'static str> {
    if appointment_date.trim().is_empty() {
        return Err("ltl_appointment_date_required");
    }
    if !ltl_valid_pickup_window(appointment_window) {
        return Err("ltl_appointment_window_invalid");
    }
    if contact.trim().is_empty() {
        return Err("ltl_appointment_contact_required");
    }

    appointment.appointment_date = appointment_date.trim().to_string();
    appointment.appointment_window = appointment_window.trim().to_string();
    appointment.contact = contact.trim().to_string();
    appointment.status = "rescheduled".to_string();
    appointment.actor = actor.trim().to_string();
    appointment.updated_at = timestamp.trim().to_string();
    appointment.missed_reason = None;
    let history = ltl_appointment_history_entry("rescheduled", appointment, actor, timestamp);
    appointment.history.push(history);
    Ok(())
}

fn ltl_confirm_delivery_appointment(
    appointment: &mut LtlDeliveryAppointment,
    confirmation_number: &str,
    actor: &str,
    timestamp: &str,
) -> Result<(), &'static str> {
    if confirmation_number.trim().is_empty() {
        return Err("ltl_appointment_confirmation_required");
    }
    if actor.trim().is_empty() {
        return Err("ltl_appointment_actor_required");
    }

    appointment.status = "confirmed".to_string();
    appointment.confirmation_number = Some(confirmation_number.trim().to_string());
    appointment.actor = actor.trim().to_string();
    appointment.updated_at = timestamp.trim().to_string();
    appointment.missed_reason = None;
    let history = ltl_appointment_history_entry("confirmed", appointment, actor, timestamp);
    appointment.history.push(history);
    Ok(())
}

fn ltl_cancel_delivery_appointment(
    appointment: &mut LtlDeliveryAppointment,
    missed_reason: &str,
    actor: &str,
    timestamp: &str,
) -> Result<(), &'static str> {
    if missed_reason.trim().is_empty() {
        return Err("ltl_appointment_missed_reason_required");
    }
    if actor.trim().is_empty() {
        return Err("ltl_appointment_actor_required");
    }

    appointment.status = "canceled".to_string();
    appointment.missed_reason = Some(missed_reason.trim().to_string());
    appointment.actor = actor.trim().to_string();
    appointment.updated_at = timestamp.trim().to_string();
    let history = ltl_appointment_history_entry("canceled", appointment, actor, timestamp);
    appointment.history.push(history);
    Ok(())
}

fn ltl_appointment_audit_event(appointment: &LtlDeliveryAppointment) -> String {
    format!(
        "ltl_appointment_{}:{}:{}:{}:{}:{}",
        appointment.status,
        appointment.appointment_id,
        appointment.order_id,
        appointment.appointment_date,
        appointment.appointment_window,
        appointment.actor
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

fn ltl_create_service_calendar(
    input: &LtlServiceCalendarInput,
) -> Result<LtlServiceCalendar, &'static str> {
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_service_calendar_order_required");
    }
    let carrier = input.carrier.trim();
    if carrier.is_empty() {
        return Err("ltl_service_calendar_carrier_required");
    }
    let timezone = input.timezone.trim();
    if timezone.is_empty() {
        return Err("ltl_service_calendar_timezone_required");
    }
    if !ltl_valid_clock_time(&input.pickup_cutoff_time) {
        return Err("ltl_service_calendar_cutoff_invalid");
    }
    if input
        .terminal_service_weekdays
        .iter()
        .any(|weekday| !(1..=7).contains(weekday))
    {
        return Err("ltl_service_calendar_weekday_invalid");
    }
    let actor = input.actor.trim();
    if actor.is_empty() {
        return Err("ltl_service_calendar_actor_required");
    }

    Ok(LtlServiceCalendar {
        calendar_id: format!("{order_id}-service-calendar"),
        order_id: order_id.to_string(),
        carrier: carrier.to_string(),
        timezone: timezone.to_string(),
        carrier_holidays: ltl_trimmed_valid_dates(&input.carrier_holidays)?,
        blackout_dates: ltl_trimmed_valid_dates(&input.blackout_dates)?,
        terminal_service_weekdays: input.terminal_service_weekdays.clone(),
        pickup_cutoff_time: input.pickup_cutoff_time.trim().to_string(),
        actor: actor.to_string(),
    })
}

fn ltl_valid_clock_time(value: &str) -> bool {
    let Some((hour, minute)) = value.trim().split_once(':') else {
        return false;
    };
    let Ok(hour) = hour.parse::<u32>() else {
        return false;
    };
    let Ok(minute) = minute.parse::<u32>() else {
        return false;
    };
    hour < 24 && minute < 60
}

fn ltl_service_calendar_closed_date(calendar: &LtlServiceCalendar, date: &str) -> bool {
    calendar
        .carrier_holidays
        .iter()
        .any(|holiday| holiday == date)
        || calendar
            .blackout_dates
            .iter()
            .any(|blackout| blackout == date)
        || ltl_weekday_iso(date)
            .map(|weekday| !calendar.terminal_service_weekdays.contains(&weekday))
            .unwrap_or(true)
}

fn ltl_calculate_eta_with_service_calendar(
    input: &LtlEtaInput,
    calendar: &LtlServiceCalendar,
) -> Result<LtlEtaResult, &'static str> {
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
        if input.holidays.iter().any(|holiday| holiday == &current)
            || ltl_service_calendar_closed_date(calendar, &current)
        {
            skipped_dates.push(current.clone());
        } else {
            counted_days += 1;
        }
    }

    Ok(LtlEtaResult {
        eta_date: current,
        source: input.source.trim().to_string(),
        confidence: "medium".to_string(),
        timezone: calendar.timezone.clone(),
        skipped_dates,
        carrier: calendar.carrier.clone(),
    })
}

fn ltl_service_calendar_rating_state(calendar: &LtlServiceCalendar, date: &str) -> &'static str {
    if ltl_service_calendar_closed_date(calendar, date) {
        "calendar_blocked"
    } else {
        "rate_available"
    }
}

fn ltl_validate_pickup_against_service_calendar(
    calendar: &LtlServiceCalendar,
    pickup_date: &str,
    pickup_window: &str,
) -> Result<(), &'static str> {
    if ltl_service_calendar_closed_date(calendar, pickup_date) {
        return Err("ltl_service_calendar_closed");
    }
    let Some((window_start, _window_end)) = pickup_window.split_once('-') else {
        return Err("ltl_pickup_window_invalid");
    };
    if !ltl_valid_clock_time(window_start) {
        return Err("ltl_pickup_window_invalid");
    }
    if ltl_clock_minutes(window_start) > ltl_clock_minutes(&calendar.pickup_cutoff_time) {
        return Err("ltl_service_calendar_pickup_cutoff_missed");
    }
    Ok(())
}

fn ltl_clock_minutes(value: &str) -> u32 {
    let (hour, minute) = value.trim().split_once(':').unwrap_or(("0", "0"));
    hour.parse::<u32>().unwrap_or(0) * 60 + minute.parse::<u32>().unwrap_or(0)
}

fn ltl_service_calendar_audit_event(
    calendar: &LtlServiceCalendar,
    operation: &str,
    actor: &str,
) -> String {
    format!(
        "ltl_service_calendar_{}:{}:{}:{}:{}:{}:{}:{}:{}",
        operation.trim(),
        calendar.calendar_id,
        calendar.order_id,
        calendar.carrier,
        calendar.timezone,
        calendar.carrier_holidays.len(),
        calendar.blackout_dates.len(),
        calendar.terminal_service_weekdays.len(),
        actor.trim()
    )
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

fn ltl_supported_terminal_roles() -> Vec<&'static str> {
    LTL_TERMINAL_ROLES.to_vec()
}

fn ltl_supported_terminal_event_types() -> Vec<&'static str> {
    LTL_TERMINAL_EVENT_TYPES.to_vec()
}

fn ltl_terminal_event_label(event_type: &str) -> Option<&'static str> {
    match event_type {
        "terminal_arrival" => Some("Terminal arrival"),
        "terminal_departure" => Some("Terminal departure"),
        "terminal_hold" => Some("Terminal hold"),
        "terminal_transfer" => Some("Terminal transfer"),
        "terminal_exception" => Some("Terminal exception"),
        _ => None,
    }
}

fn ltl_terminal_event_inspector_action(event_type: &str) -> &'static str {
    match event_type {
        "terminal_arrival" => "arrived",
        "terminal_departure" => "departed",
        "terminal_hold" => "hold",
        "terminal_transfer" => "transfer",
        "terminal_exception" => "exception",
        _ => "event",
    }
}

fn ltl_terminal_role_label(role: &str) -> &'static str {
    match role {
        "origin" => "Origin",
        "destination" => "Destination",
        "intermediate" => "Intermediate",
        _ => "Terminal",
    }
}

fn ltl_terminal_service_center_history(
    events: &[LtlTerminalEventInput],
) -> Result<Vec<LtlTerminalEvent>, &'static str> {
    let mut history = Vec::with_capacity(events.len());
    for event in events {
        let terminal_id = event.terminal_id.trim();
        let terminal_name = event.terminal_name.trim();
        let terminal_role = event.terminal_role.trim();
        let event_type = event.event_type.trim();
        let label = ltl_terminal_event_label(event_type).ok_or("ltl_terminal_event_invalid")?;
        if terminal_id.is_empty() {
            return Err("ltl_terminal_id_required");
        }
        if terminal_name.is_empty() {
            return Err("ltl_terminal_name_required");
        }
        if !LTL_TERMINAL_ROLES.contains(&terminal_role) {
            return Err("ltl_terminal_role_invalid");
        }
        if event.occurred_at.trim().is_empty() {
            return Err("ltl_terminal_occurred_at_required");
        }
        if event.source_id.trim().is_empty() {
            return Err("ltl_terminal_source_id_required");
        }
        history.push(LtlTerminalEvent {
            terminal_id: terminal_id.to_string(),
            terminal_name: terminal_name.to_string(),
            terminal_role: terminal_role.to_string(),
            event_type: event_type.to_string(),
            label: label.to_string(),
            occurred_at: event.occurred_at.trim().to_string(),
            source_id: event.source_id.trim().to_string(),
            source: event.source.trim().to_string(),
            notes: event.notes.trim().to_string(),
        });
    }
    history.sort_by(|left, right| {
        left.occurred_at
            .cmp(&right.occurred_at)
            .then_with(|| left.terminal_id.cmp(&right.terminal_id))
            .then_with(|| left.event_type.cmp(&right.event_type))
    });
    Ok(history)
}

fn ltl_terminal_inspector_rows(history: &[LtlTerminalEvent]) -> Vec<String> {
    history
        .iter()
        .map(|event| {
            format!(
                "{}: {} {} at {} via {}",
                ltl_terminal_role_label(&event.terminal_role),
                event.terminal_name,
                ltl_terminal_event_inspector_action(&event.event_type),
                event.occurred_at,
                event.source_id
            )
        })
        .collect()
}

fn ltl_terminal_history_audit_event(event: &LtlTerminalEvent, actor: &str) -> String {
    format!(
        "ltl_terminal_event:{}:{}:{}:{}:{}",
        event.terminal_id,
        event.terminal_role,
        event.event_type,
        event.source_id,
        actor.trim()
    )
}

fn ltl_create_terminal_hold(input: &LtlTerminalHoldInput) -> Result<LtlTerminalHold, &'static str> {
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_terminal_hold_order_required");
    }
    let terminal_id = input.terminal_id.trim();
    if terminal_id.is_empty() {
        return Err("ltl_terminal_hold_terminal_required");
    }
    let terminal_name = input.terminal_name.trim();
    if terminal_name.is_empty() {
        return Err("ltl_terminal_hold_terminal_name_required");
    }
    let hold_reason = input.hold_reason.trim();
    if hold_reason.is_empty() {
        return Err("ltl_terminal_hold_reason_required");
    }
    let authorized_party = input.authorized_party.trim();
    if authorized_party.is_empty() {
        return Err("ltl_terminal_hold_authorized_party_required");
    }
    let terminal_contact = input.terminal_contact.trim();
    if terminal_contact.is_empty() {
        return Err("ltl_terminal_hold_contact_required");
    }
    if input.held_at.trim().is_empty() {
        return Err("ltl_terminal_hold_time_required");
    }
    if input.actor.trim().is_empty() {
        return Err("ltl_terminal_hold_actor_required");
    }

    Ok(LtlTerminalHold {
        hold_id: format!("{}-terminal-hold-{}", order_id, terminal_id),
        order_id: order_id.to_string(),
        terminal_id: terminal_id.to_string(),
        terminal_name: terminal_name.to_string(),
        hold_reason: hold_reason.to_string(),
        authorized_party: authorized_party.to_string(),
        terminal_contact: terminal_contact.to_string(),
        will_call: input.will_call,
        release_authorized: input.will_call && !authorized_party.is_empty(),
        release_time: None,
        status: "held".to_string(),
        actor: input.actor.trim().to_string(),
        history: vec![format!("held:{}", input.held_at.trim())],
    })
}

fn ltl_release_terminal_hold(
    hold: &mut LtlTerminalHold,
    release_time: &str,
    actor: &str,
) -> Result<(), &'static str> {
    if !hold.release_authorized {
        return Err("ltl_terminal_hold_release_not_authorized");
    }
    if release_time.trim().is_empty() {
        return Err("ltl_terminal_hold_release_time_required");
    }
    if actor.trim().is_empty() {
        return Err("ltl_terminal_hold_actor_required");
    }

    hold.status = "released".to_string();
    hold.release_time = Some(release_time.trim().to_string());
    hold.actor = actor.trim().to_string();
    hold.history
        .push(format!("released:{}", release_time.trim()));
    Ok(())
}

fn ltl_terminal_hold_audit_event(hold: &LtlTerminalHold, operation: &str) -> String {
    format!(
        "ltl_terminal_hold_{}:{}:{}:{}:{}",
        operation.trim(),
        hold.hold_id,
        hold.terminal_id,
        if hold.will_call {
            "will_call"
        } else {
            "terminal_hold"
        },
        hold.actor
    )
}

fn ltl_supported_interline_handoff_states() -> Vec<&'static str> {
    LTL_INTERLINE_HANDOFF_STATES.to_vec()
}

fn ltl_interline_slug(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn ltl_create_interline_carrier(
    input: &LtlInterlineCarrierInput,
) -> Result<LtlInterlineCarrier, &'static str> {
    let order_id = input.order_id.trim();
    let carrier = input.interline_carrier.trim();
    let handoff_point = input.handoff_point.trim();
    let handoff_state = input.handoff_state.trim();
    if order_id.is_empty() {
        return Err("ltl_interline_order_required");
    }
    if carrier.is_empty() {
        return Err("ltl_interline_carrier_required");
    }
    if handoff_point.is_empty() {
        return Err("ltl_interline_handoff_point_required");
    }
    if !LTL_INTERLINE_HANDOFF_STATES.contains(&handoff_state) {
        return Err("ltl_interline_handoff_state_invalid");
    }
    if input.liability_cents < 0 {
        return Err("ltl_interline_liability_invalid");
    }
    if input
        .reference_mapping
        .iter()
        .any(|(key, value)| key.trim().is_empty() || value.trim().is_empty())
    {
        return Err("ltl_interline_reference_required");
    }
    if input
        .handoff_events
        .iter()
        .all(|event| event.trim().is_empty())
    {
        return Err("ltl_interline_handoff_event_required");
    }
    if input
        .documents
        .iter()
        .all(|document| document.trim().is_empty())
    {
        return Err("ltl_interline_document_required");
    }
    if input.actor.trim().is_empty() {
        return Err("ltl_interline_actor_required");
    }

    Ok(LtlInterlineCarrier {
        interline_id: format!("{order_id}-interline-{}", ltl_interline_slug(carrier)),
        order_id: order_id.to_string(),
        interline_carrier: carrier.to_string(),
        handoff_point: handoff_point.to_string(),
        handoff_state: handoff_state.to_string(),
        interline_pro: input
            .interline_pro
            .trim()
            .is_empty()
            .then(|| None)
            .unwrap_or_else(|| Some(input.interline_pro.trim().to_string())),
        reference_mapping: input
            .reference_mapping
            .iter()
            .map(|(key, value)| (key.trim().to_string(), value.trim().to_string()))
            .collect(),
        liability_cents: input.liability_cents,
        handoff_events: input
            .handoff_events
            .iter()
            .map(|event| event.trim().to_string())
            .filter(|event| !event.is_empty())
            .collect(),
        documents: input
            .documents
            .iter()
            .map(|document| document.trim().to_string())
            .filter(|document| !document.is_empty())
            .collect(),
        actor: input.actor.trim().to_string(),
        handoff_note: None,
        updated_by: None,
    })
}

fn ltl_interline_reference_value<'a>(
    interline: &'a LtlInterlineCarrier,
    key: &str,
) -> Option<&'a str> {
    interline
        .reference_mapping
        .iter()
        .find(|(candidate, _)| candidate == key.trim())
        .map(|(_, value)| value.as_str())
}

fn ltl_update_interline_handoff(
    interline: &LtlInterlineCarrier,
    handoff_state: &str,
    note: &str,
    actor: &str,
) -> Result<LtlInterlineCarrier, &'static str> {
    let handoff_state = handoff_state.trim();
    if !LTL_INTERLINE_HANDOFF_STATES.contains(&handoff_state) {
        return Err("ltl_interline_handoff_state_invalid");
    }
    if actor.trim().is_empty() {
        return Err("ltl_interline_actor_required");
    }
    let mut next = interline.clone();
    next.handoff_state = handoff_state.to_string();
    next.handoff_note = note
        .trim()
        .is_empty()
        .then(|| None)
        .unwrap_or_else(|| Some(note.trim().to_string()));
    next.updated_by = Some(actor.trim().to_string());
    Ok(next)
}

fn ltl_interline_audit_event(
    interline: &LtlInterlineCarrier,
    operation: &str,
    actor: &str,
) -> String {
    format!(
        "ltl_interline_{}:{}:{}:{}:{}:{}",
        operation.trim(),
        interline.interline_id,
        interline.interline_carrier,
        interline.handoff_point,
        interline.handoff_state,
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
        "terminal_hold" => Some("Terminal hold"),
        "will_call" => Some("Will-call"),
        _ => None,
    }
}

fn ltl_exception_workflow_allowed(permissions: &[&str]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.trim(),
            "ltl.orders.exceptions" | "ltl.orders.admin" | "search.admin"
        )
    })
}

fn ltl_exception_severity_valid(severity: &str) -> bool {
    matches!(severity.trim(), "low" | "medium" | "high" | "critical")
}

fn ltl_exception_csrf_valid(csrf_token: &str) -> bool {
    csrf_token.trim() == "ltl-orders.v1"
}

fn ltl_create_exception(
    input: &LtlExceptionInput,
    permissions: &[&str],
    prior_idempotency_keys: &[String],
) -> Result<LtlException, &'static str> {
    if !ltl_exception_workflow_allowed(permissions) {
        return Err("ltl_exception_not_permitted");
    }
    if !ltl_exception_csrf_valid(&input.csrf_token) {
        return Err("ltl_exception_csrf_required");
    }
    if input.idempotency_key.trim().is_empty() {
        return Err("ltl_exception_idempotency_required");
    }
    if prior_idempotency_keys
        .iter()
        .any(|key| key == input.idempotency_key.trim())
    {
        return Err("ltl_exception_idempotency_conflict");
    }
    if input.company_scope.trim().is_empty() {
        return Err("ltl_exception_company_scope_required");
    }
    if input.company_scope.trim() != "Saber Logistics" {
        return Err("ltl_exception_cross_company_forbidden");
    }
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_exception_order_required");
    }
    let exception_type = input.exception_type.trim();
    let label = ltl_exception_label(exception_type).ok_or("ltl_exception_type_invalid")?;
    if input.owner.trim().is_empty() {
        return Err("ltl_exception_owner_required");
    }
    if input.reason.trim().is_empty() {
        return Err("ltl_exception_reason_required");
    }
    if !ltl_exception_severity_valid(&input.severity) {
        return Err("ltl_exception_severity_invalid");
    }
    if input.next_action.trim().is_empty() {
        return Err("ltl_exception_next_action_required");
    }
    if input.due_at.trim().is_empty() {
        return Err("ltl_exception_due_at_required");
    }
    if input.created_at.trim().is_empty() {
        return Err("ltl_exception_created_at_required");
    }
    if input.actor.trim().is_empty() {
        return Err("ltl_exception_actor_required");
    }
    let document_ids = input
        .document_ids
        .iter()
        .map(|document_id| document_id.trim().to_string())
        .filter(|document_id| !document_id.is_empty())
        .collect::<Vec<_>>();

    Ok(LtlException {
        exception_id: format!("{}-{}", order_id.trim_matches('/'), exception_type),
        order_id: order_id.to_string(),
        company_scope: input.company_scope.trim().to_string(),
        exception_type: exception_type.to_string(),
        label: label.to_string(),
        owner: input.owner.trim().to_string(),
        reason: input.reason.trim().to_string(),
        severity: input.severity.trim().to_string(),
        carrier: input.carrier.trim().to_string(),
        source_event_id: input
            .source_event_id
            .as_deref()
            .map(str::trim)
            .filter(|source_event_id| !source_event_id.is_empty())
            .map(str::to_string),
        document_ids,
        next_action: input.next_action.trim().to_string(),
        due_at: input.due_at.trim().to_string(),
        state: "open".to_string(),
        created_at: input.created_at.trim().to_string(),
        actor: input.actor.trim().to_string(),
        route: ltl_order_exceptions_route(order_id),
        audit_state: "audit_required".to_string(),
        customer_visible_summary: format!(
            "{} exception is open. Next action: {}.",
            label,
            input.next_action.trim()
        ),
        internal_note_redacted: "[redacted]".to_string(),
        provider_payload_redacted: input
            .provider_payload_reference
            .as_deref()
            .map(str::trim)
            .filter(|reference| !reference.is_empty())
            .map(|_| "[redacted]".to_string())
            .unwrap_or_default(),
        escalated_to: None,
        escalated_reason: None,
        escalated_at: None,
        escalation_owner: None,
        resolution: None,
        resolved_by: None,
        resolved_at: None,
        audit_references: vec![format!(
            "created:{}:{}",
            input.actor.trim(),
            input.idempotency_key.trim()
        )],
    })
}

fn ltl_escalate_exception(
    exception: &LtlException,
    request: &LtlExceptionEscalationRequest,
    permissions: &[&str],
    prior_idempotency_keys: &[String],
) -> Result<LtlException, &'static str> {
    if !ltl_exception_workflow_allowed(permissions) {
        return Err("ltl_exception_not_permitted");
    }
    if !ltl_exception_csrf_valid(&request.csrf_token) {
        return Err("ltl_exception_csrf_required");
    }
    if request.idempotency_key.trim().is_empty() {
        return Err("ltl_exception_idempotency_required");
    }
    if prior_idempotency_keys
        .iter()
        .any(|key| key == request.idempotency_key.trim())
    {
        return Err("ltl_exception_idempotency_conflict");
    }
    if request.actor.trim().is_empty() {
        return Err("ltl_exception_actor_required");
    }
    if request.escalated_to.trim().is_empty() {
        return Err("ltl_exception_escalation_owner_required");
    }
    if request.reason.trim().is_empty() {
        return Err("ltl_exception_escalation_reason_required");
    }
    if request.escalated_at.trim().is_empty() {
        return Err("ltl_exception_escalated_at_required");
    }

    let mut next = exception.clone();
    next.state = "escalated".to_string();
    next.escalated_to = Some(request.escalated_to.trim().to_string());
    next.escalated_reason = Some(request.reason.trim().to_string());
    next.escalated_at = Some(request.escalated_at.trim().to_string());
    next.escalation_owner = Some(request.escalated_to.trim().to_string());
    next.next_action = format!("Escalated to {}", request.escalated_to.trim());
    next.actor = request.actor.trim().to_string();
    next.audit_references.push(format!(
        "escalated:{}:{}",
        request.actor.trim(),
        request.idempotency_key.trim()
    ));
    Ok(next)
}

fn ltl_resolve_exception(
    exception: &LtlException,
    request: &LtlExceptionResolutionRequest,
    permissions: &[&str],
    prior_idempotency_keys: &[String],
) -> Result<LtlException, &'static str> {
    if !ltl_exception_workflow_allowed(permissions) {
        return Err("ltl_exception_not_permitted");
    }
    if !ltl_exception_csrf_valid(&request.csrf_token) {
        return Err("ltl_exception_csrf_required");
    }
    if request.idempotency_key.trim().is_empty() {
        return Err("ltl_exception_idempotency_required");
    }
    if prior_idempotency_keys
        .iter()
        .any(|key| key == request.idempotency_key.trim())
    {
        return Err("ltl_exception_idempotency_conflict");
    }
    if request.resolution.trim().is_empty() {
        return Err("ltl_exception_resolution_required");
    }
    if request.resolved_by.trim().is_empty() {
        return Err("ltl_exception_resolved_by_required");
    }
    if request.resolved_at.trim().is_empty() {
        return Err("ltl_exception_resolved_at_required");
    }
    if request.actor.trim().is_empty() {
        return Err("ltl_exception_actor_required");
    }

    let mut next = exception.clone();
    next.state = "resolved".to_string();
    next.resolution = Some(request.resolution.trim().to_string());
    next.resolved_by = Some(request.resolved_by.trim().to_string());
    next.resolved_at = Some(request.resolved_at.trim().to_string());
    next.actor = request.actor.trim().to_string();
    let new_document_ids = request
        .document_ids
        .iter()
        .map(|document_id| document_id.trim().to_string())
        .filter(|document_id| !document_id.is_empty() && !next.document_ids.contains(document_id))
        .collect::<Vec<_>>();
    next.document_ids.extend(new_document_ids);
    next.audit_references.push(format!(
        "resolved:{}:{}",
        request.actor.trim(),
        request.idempotency_key.trim()
    ));
    Ok(next)
}

fn ltl_exception_customer_view(exception: &LtlException) -> LtlExceptionCustomerView {
    LtlExceptionCustomerView {
        exception_id: exception.exception_id.clone(),
        exception_type: exception.exception_type.clone(),
        label: exception.label.clone(),
        state: exception.state.clone(),
        severity: exception.severity.clone(),
        next_action: exception.next_action.clone(),
        due_at: exception.due_at.clone(),
        customer_visible_summary: exception.customer_visible_summary.clone(),
        hidden_fields: vec![
            "internal_note".to_string(),
            "provider_payload_reference".to_string(),
            "audit_references".to_string(),
            "carrier_private_data".to_string(),
        ],
    }
}

fn ltl_exception_audit_event(exception: &LtlException, operation: &str, actor: &str) -> String {
    format!(
        "ltl_exception_{}:{}:{}:{}:{}:{}:{}:{}",
        operation.trim(),
        exception.exception_id,
        exception.company_scope,
        exception.exception_type,
        exception.owner,
        exception.state,
        exception.document_ids.len(),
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
        && draft.billing_readiness.is_none()
        && draft.reweigh_reclass_changes.is_empty()
        && draft.claims.is_empty()
        && draft.margin_controls.is_none()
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

fn ltl_round_one(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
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
    Some(ltl_round_one(density))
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

fn ltl_calculate_dimensional_rating(
    input: &LtlDimensionalRatingInput,
) -> Result<LtlDimensionalRating, &'static str> {
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_dimensional_order_required");
    }
    if input.pieces <= 0 {
        return Err("ltl_dimensional_pieces_required");
    }
    if input.weight_lbs <= 0 {
        return Err("ltl_dimensional_weight_required");
    }
    if input.length_in <= 0 || input.width_in <= 0 || input.height_in <= 0 {
        return Err("ltl_dimensional_dimensions_required");
    }
    if input.dimensional_factor <= 0 {
        return Err("ltl_dimensional_factor_required");
    }

    let cube_inches = (input.pieces as f64)
        * (input.length_in as f64)
        * (input.width_in as f64)
        * (input.height_in as f64);
    let cube_cubic_feet = ltl_round_one(cube_inches / 1728.0);
    if cube_cubic_feet <= 0.0 {
        return Err("ltl_dimensional_dimensions_required");
    }

    let density_pcf = ltl_round_one((input.weight_lbs as f64) / cube_cubic_feet);
    let dimensional_weight_lbs = (cube_inches / (input.dimensional_factor as f64)).ceil() as i64;
    let billable_weight_lbs = input.weight_lbs.max(dimensional_weight_lbs);
    let suggested_class = ltl_density_suggested_class(density_pcf)
        .unwrap_or_default()
        .to_string();
    let entered_class = input.entered_class.trim().to_string();
    let class_mismatch = !entered_class.is_empty()
        && !suggested_class.is_empty()
        && entered_class != suggested_class;

    Ok(LtlDimensionalRating {
        order_id: order_id.to_string(),
        cube_cubic_feet,
        density_pcf,
        dimensional_factor: input.dimensional_factor,
        dimensional_weight_lbs,
        billable_weight_lbs,
        suggested_class,
        entered_class,
        class_mismatch,
        review_code: class_mismatch.then(|| "class_density_mismatch".to_string()),
    })
}

fn ltl_dimensional_rating_audit_event(rating: &LtlDimensionalRating, actor: &str) -> String {
    format!(
        "ltl_dimensional_rating:{}:{:.1}:{:.1}:{}:{}:{}",
        rating.order_id,
        rating.cube_cubic_feet,
        rating.density_pcf,
        rating.billable_weight_lbs,
        rating.suggested_class,
        actor.trim()
    )
}

fn ltl_calculate_linear_feet(
    input: &LtlLinearFeetInput,
) -> Result<LtlLinearFeetResult, &'static str> {
    let order_id = input.order_id.trim();
    if order_id.is_empty() {
        return Err("ltl_linear_feet_order_required");
    }
    if input.pieces <= 0 {
        return Err("ltl_linear_feet_pieces_required");
    }
    if input.length_in <= 0 || input.width_in <= 0 || input.height_in <= 0 {
        return Err("ltl_linear_feet_dimensions_required");
    }

    let trailer_width_in = 96;
    let lanes_across = (trailer_width_in / input.width_in).max(1);
    let effective_handling_units = if input.stackable {
        (input.pieces + 1) / 2
    } else {
        input.pieces
    };
    let rows = (effective_handling_units + lanes_across - 1) / lanes_across;
    let linear_feet = ltl_round_one((rows * input.length_in) as f64 / 12.0);
    let partial_truckload_required = linear_feet >= 20.0;
    let volume_quote_required = linear_feet >= 12.0;
    let review_code = if partial_truckload_required {
        Some("partial_truckload_review".to_string())
    } else if volume_quote_required {
        Some("volume_quote_review".to_string())
    } else {
        None
    };
    let rating_label = format!("Linear feet {:.1} ft", linear_feet);
    let inspector_row = if let Some(code) = review_code.as_deref() {
        format!(
            "Linear feet: {:.1} ft ({})",
            linear_feet,
            code.replace('_', " ")
        )
    } else {
        format!("Linear feet: {:.1} ft", linear_feet)
    };

    Ok(LtlLinearFeetResult {
        order_id: order_id.to_string(),
        linear_feet,
        trailer_width_in,
        lanes_across,
        effective_handling_units,
        stackable: input.stackable,
        volume_quote_required,
        partial_truckload_required,
        review_code,
        rating_label,
        inspector_row,
    })
}

fn ltl_linear_feet_audit_event(result: &LtlLinearFeetResult, actor: &str) -> String {
    format!(
        "ltl_linear_feet:{}:{:.1}:{}:{}:{}",
        result.order_id,
        result.linear_feet,
        result.effective_handling_units,
        result.review_code.as_deref().unwrap_or("none"),
        actor.trim()
    )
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

fn ltl_order_intake_evaluate_billing_readiness_signal(draft: RwSignal<LtlOrderIntakeDraft>) {
    draft.update(|draft| {
        let document_management = draft.document_management.clone().unwrap_or_default();
        let has_document = |document_type: &str| {
            document_management.documents.iter().any(|document| {
                document.document_type == document_type && document.release_state == "available"
            })
        };
        let order_id = if document_management.order_id.trim().is_empty() {
            "draft-ltl-order".to_string()
        } else {
            document_management.order_id.clone()
        };
        let input = LtlBillingReadinessInput {
            order_id,
            has_pod: has_document("pod"),
            has_carrier_invoice: has_document("invoice"),
            quoted_rate_cents: draft
                .rating_request
                .as_ref()
                .and_then(|rating| rating.rate_options.first())
                .map(|rate| rate.cost_cents + rate.fuel_cents + rate.accessorial_cents),
            accessorials_approved: draft.exceptions.iter().all(|exception| {
                !matches!(
                    exception.exception_type.as_str(),
                    "damage" | "shortage" | "refusal"
                ) || exception.state == "resolved"
            }),
            reweigh_resolved: draft.exceptions.iter().all(|exception| {
                exception.exception_type != "reweigh" || exception.state == "resolved"
            }),
            reclass_resolved: draft.exceptions.iter().all(|exception| {
                exception.exception_type != "reclass" || exception.state == "resolved"
            }),
            customer_billing_rules_passed: !draft.billing_terms.trim().is_empty(),
            missing_documents: document_management.missing_required_documents.clone(),
        };
        if let Ok(readiness) = ltl_evaluate_billing_readiness(&input) {
            draft.billing_readiness = Some(readiness);
        }
    });
}

fn ltl_order_intake_add_reweigh_reclass_signal(draft: RwSignal<LtlOrderIntakeDraft>) {
    draft.update(|draft| {
        let original_cost_cents = draft
            .rating_request
            .as_ref()
            .and_then(|rating| rating.rate_options.first())
            .map(|rate| rate.cost_cents + rate.fuel_cents + rate.accessorial_cents)
            .unwrap_or(0);
        let carrier = draft
            .carrier_selection
            .as_ref()
            .map(|selection| selection.carrier.clone())
            .filter(|carrier| !carrier.trim().is_empty())
            .unwrap_or_else(|| "Selected carrier".to_string());
        let evidence_documents: Vec<String> = draft
            .document_management
            .as_ref()
            .map(|management| {
                management
                    .documents
                    .iter()
                    .filter(|document| document.release_state == "available")
                    .map(|document| document.document_id.clone())
                    .collect()
            })
            .unwrap_or_default();
        let evidence_documents = if evidence_documents.is_empty() {
            vec!["scale-ticket-draft".to_string()]
        } else {
            evidence_documents
        };
        let original_weight_lbs = draft
            .weight
            .trim()
            .parse::<i32>()
            .ok()
            .filter(|weight| *weight > 0)
            .unwrap_or(1_000);
        let revised_weight_lbs = original_weight_lbs + 120;
        let original_class = draft.freight_class.trim();
        let request = LtlReweighReclassInput {
            order_id: "draft-ltl-order".to_string(),
            change_type: "reweigh".to_string(),
            carrier,
            original_weight_lbs,
            revised_weight_lbs,
            original_class: if original_class.is_empty() {
                "70".to_string()
            } else {
                original_class.to_string()
            },
            revised_class: if original_class.is_empty() {
                "70".to_string()
            } else {
                original_class.to_string()
            },
            original_cost_cents,
            revised_cost_cents: original_cost_cents + 12_500,
            revenue_cents: original_cost_cents + 30_000,
            evidence_documents,
            approval_state: "pending".to_string(),
            customer_dispute_state: "not_disputed".to_string(),
            actor: "operator@saber.example".to_string(),
        };
        if let Ok(change) = ltl_create_reweigh_reclass_change(&request) {
            draft
                .reweigh_reclass_changes
                .retain(|existing| existing.change_id != change.change_id);
            draft.reweigh_reclass_changes.push(change);
        }
    });
}

fn ltl_order_intake_start_claim_signal(draft: RwSignal<LtlOrderIntakeDraft>) {
    draft.update(|draft| {
        let source_type = draft
            .exceptions
            .iter()
            .find(|exception| ltl_valid_claim_source(&exception.exception_type))
            .map(|exception| exception.exception_type.clone())
            .unwrap_or_else(|| "damage".to_string());
        let carrier = draft
            .carrier_selection
            .as_ref()
            .map(|selection| selection.carrier.clone())
            .or_else(|| {
                draft
                    .exceptions
                    .iter()
                    .find(|exception| !exception.carrier.trim().is_empty())
                    .map(|exception| exception.carrier.clone())
            })
            .unwrap_or_else(|| "Selected carrier".to_string());
        let claim_documents: Vec<String> = draft
            .document_management
            .as_ref()
            .map(|management| {
                management
                    .documents
                    .iter()
                    .filter(|document| document.document_type == "claim_document")
                    .map(|document| document.document_id.clone())
                    .collect()
            })
            .unwrap_or_default();
        let photos: Vec<String> = draft
            .document_management
            .as_ref()
            .map(|management| {
                management
                    .documents
                    .iter()
                    .filter(|document| document.document_type == "photo")
                    .map(|document| document.document_id.clone())
                    .collect()
            })
            .unwrap_or_default();
        let claim_documents = if claim_documents.is_empty() && photos.is_empty() {
            vec!["claim-document-draft".to_string()]
        } else {
            claim_documents
        };
        let request = LtlClaimInput {
            order_id: "draft-ltl-order".to_string(),
            source_type,
            carrier,
            claim_documents,
            photos,
            deadline: "2026-08-15".to_string(),
            liability_cents: draft
                .rating_request
                .as_ref()
                .and_then(|rating| rating.rate_options.first())
                .map(|rate| rate.liability_limit_cents)
                .unwrap_or(100_000),
            status: "open".to_string(),
            actor: "claims@saber.example".to_string(),
        };
        if let Ok(claim) = ltl_create_claim(&request) {
            draft
                .claims
                .retain(|existing| existing.claim_id != claim.claim_id);
            draft.claims.push(claim);
        }
    });
}

fn ltl_order_intake_evaluate_margin_controls_signal(draft: RwSignal<LtlOrderIntakeDraft>) {
    draft.update(|draft| {
        let rate_total_cents = draft
            .rating_request
            .as_ref()
            .and_then(|rating| rating.rate_options.first())
            .map(|rate| rate.cost_cents + rate.fuel_cents + rate.accessorial_cents)
            .unwrap_or(0);
        let accessorial_cost_cents = (draft.accessorial_codes.len() as i64) * 2_500;
        let reweigh_adjustment_cents: i64 = draft
            .reweigh_reclass_changes
            .iter()
            .map(|change| -change.margin_impact_cents)
            .sum();
        let claim_reserve_cents: i64 = draft
            .claims
            .iter()
            .map(|claim| claim.liability_cents.min(25_000))
            .sum();
        let actual_cost_cents =
            rate_total_cents + accessorial_cost_cents + reweigh_adjustment_cents;
        let input = LtlMarginControlInput {
            order_id: "draft-ltl-order".to_string(),
            revenue_cents: rate_total_cents + 35_000,
            carrier_cost_cents: rate_total_cents,
            accessorial_cost_cents,
            adjustment_cents: claim_reserve_cents,
            actual_cost_cents,
            approval_state: "pending".to_string(),
            actor: "operator@saber.example".to_string(),
        };
        if let Ok(margin_controls) = ltl_evaluate_margin_controls(&input, &["ltl.margin.view"]) {
            draft.margin_controls = Some(margin_controls);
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
            order_id: "draft-ltl-order".to_string(),
            company_scope: "Saber Logistics".to_string(),
            exception_type: "carrier_delay".to_string(),
            owner: "operations@saber.example".to_string(),
            reason: "Carrier delay requires review".to_string(),
            severity: "medium".to_string(),
            carrier,
            source_event_id,
            document_ids: Vec::new(),
            next_action: "Call carrier for recovery plan".to_string(),
            due_at: "2026-07-07T20:00:00Z".to_string(),
            created_at: "2026-07-07T18:45:00Z".to_string(),
            actor: "operations@saber.example".to_string(),
            idempotency_key: "draft-exception-carrier-delay".to_string(),
            csrf_token: "ltl-orders.v1".to_string(),
            internal_note: "Draft exception created from intake workspace".to_string(),
            provider_payload_reference: None,
        };
        if let Ok(exception) = ltl_create_exception(&input, &["ltl.orders.exceptions"], &[]) {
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
    let current_filters: Memo<LtlOrderSearchFilters> = create_memo(move |_| {
        let query = query.get();
        LtlOrderSearchFilters {
            q: query.get("q").cloned(),
            order: query.get("order").cloned(),
            load: query.get("load").cloned(),
            customer: query.get("customer").cloned(),
            shipper: query.get("shipper").cloned(),
            consignee: query.get("consignee").cloned(),
            carrier: query.get("carrier").cloned(),
            pro: query.get("pro").cloned(),
            bol: query.get("bol").cloned(),
            po: query.get("po").cloned(),
            date: query.get("date").cloned(),
            status: query.get("status").cloned(),
            exception: query.get("exception").cloned(),
            billing_state: query.get("billing_state").cloned(),
            sort: query.get("sort").cloned(),
        }
    });
    let selected_order = create_rw_signal(None::<LtlOrderApiRow>);
    let operator_action_state = create_rw_signal("Select an order to run LTL actions.".to_string());
    let orders_resource = create_resource(
        move || current_filters.get(),
        |filters| async move { fetch_ltl_order_list(filters).await },
    );

    view! {
        <section class="feature-page ltl-orders-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>"LTL Orders"</h1>
                </div>
                <div class="ltl-orders-page-actions" aria-label="LTL page actions">
                    <a class="secondary-action" href="/ltl-orders">"Refresh"</a>
                    <a class="secondary-action" href=ltl_order_bulk_export_route()>"Export"</a>
                    <a class="primary-action" href=LTL_ORDER_INTAKE_BROWSER_ROUTE>"New Order"</a>
                </div>
            </header>

            <section class="feature-layout ltl-orders-layout">
                <section class="work-area ltl-orders-work-area">
                    <div class="ltl-orders-command-header">
                        <div>
                            <p class="eyebrow">"Queue"</p>
                            <h2>"Order Desk"</h2>
                            <p>"Manage LTL orders, pickups, exceptions, documents, and billing holds."</p>
                        </div>
                        <div class="ltl-orders-command-summary" aria-label="LTL order summary">
                            <span>"Orders"</span>
                            <strong>{move || orders_resource.get().and_then(Result::ok).map(|response| response.rows.len()).unwrap_or(0).to_string()}</strong>
                            <span>"Open exceptions"</span>
                            <strong>{move || {
                                orders_resource
                                    .get()
                                    .and_then(Result::ok)
                                    .map(|response| response.rows.into_iter().filter(|row| row.exception_state != "clear").count())
                                    .unwrap_or(0)
                                    .to_string()
                            }}</strong>
                        </div>
                    </div>

                    <nav class="ltl-primary-tabs" aria-label="LTL order queues">
                        {TABS.iter().enumerate().map(|(index, tab)| view! {
                            <button type="button" class:active=move || index == 0>{*tab}</button>
                        }).collect_view()}
                    </nav>

                    <nav class="ltl-saved-views" aria-label="LTL saved views">
                        {ltl_order_default_saved_views().into_iter().map(|saved_view| {
                            let href = ltl_order_saved_view_href(&saved_view);
                            view! {
                                <a class="ltl-view-chip" href=href>{saved_view.label}</a>
                            }
                        }).collect_view()}
                    </nav>

                    <div class="ltl-bulk-toolbar" aria-label="LTL bulk actions">
                        <span>"0 selected"</span>
                        <div>
                            <button type="button" data-bulk-action="assign_owner">"Assign Owner"</button>
                            <button type="button" data-bulk-action="request_tracking">"Request Tracking"</button>
                            <a href=ltl_order_bulk_export_route() data-bulk-action="export">"Export"</a>
                            <a href=ltl_order_bulk_print_route() data-bulk-action="print_labels_bol">"Print Labels/BOL"</a>
                            <button type="button" data-bulk-action="update_status">"Update Status"</button>
                            <button type="button" data-bulk-action="archive">"Archive"</button>
                        </div>
                    </div>

                    <div class="grid-header">
                        <div>
                            <h2>"LTL Orders"</h2>
                            <p class="ltl-orders-section-note">"Orders matching the current view and filters."</p>
                        </div>
                        <div class="grid-tools">
                            <button type="button">"Columns"</button>
                            <button type="button">"Export"</button>
                        </div>
                    </div>

                    <div class="ltl-orders-filter-bar" aria-label="LTL order filters">
                        <a href=move || ltl_order_browser_filter_href(&LtlOrderSearchFilters {
                            q: Some("".to_string()),
                            ..current_filters.get()
                        })>"Search"</a>
                        <a href=move || ltl_order_browser_filter_href(&LtlOrderSearchFilters {
                            status: Some("in_transit".to_string()),
                            ..current_filters.get()
                        })>"In Transit"</a>
                        <a href=move || ltl_order_browser_filter_href(&LtlOrderSearchFilters {
                            exception: Some("damage".to_string()),
                            ..current_filters.get()
                        })>"Damage"</a>
                        <a href=move || ltl_order_browser_filter_href(&LtlOrderSearchFilters {
                            billing_state: Some("billing_hold".to_string()),
                            ..current_filters.get()
                        })>"Billing Hold"</a>
                        <a href="/ltl-orders">"Clear"</a>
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
                                {move || match orders_resource.get() {
                                    None => view! {
                                        <tr>
                                            <td colspan=LTL_ORDER_COLUMNS.len().to_string() class="empty-row ltl-orders-empty-row">
                                                "Loading LTL orders"
                                            </td>
                                        </tr>
                                    }.into_view(),
                                    Some(Err(message)) => view! {
                                        <tr>
                                            <td colspan=LTL_ORDER_COLUMNS.len().to_string() class="empty-row ltl-orders-empty-row">
                                                {message}
                                            </td>
                                        </tr>
                                    }.into_view(),
                                    Some(Ok(response)) if response.rows.is_empty() => view! {
                                        <tr>
                                            <td colspan=LTL_ORDER_COLUMNS.len().to_string() class="empty-row ltl-orders-empty-row">
                                                "No LTL orders match this view."
                                            </td>
                                        </tr>
                                    }.into_view(),
                                    Some(Ok(response)) => response.rows.into_iter().map(|order| {
                                        let selected = selected_order;
                                        let order_for_click = order.clone();
                                        let active_order_id = order.id.clone();
                                        view! {
                                            <tr class:active=move || selected.get().as_ref().map(|row| row.id.as_str()) == Some(active_order_id.as_str())>
                                                <td><button type="button" class="link-button" on:click=move |_| selected.set(Some(order_for_click.clone()))>{order.order_number.clone()}</button></td>
                                                <td>{order.status.clone()}</td>
                                                <td>{order.customer_name.clone()}</td>
                                                <td>{order.shipper_name.clone()}</td>
                                                <td>{order.consignee_name.clone()}</td>
                                                <td>{order.pickup_at.clone().unwrap_or_else(|| "-".to_string())}</td>
                                                <td>{order.delivery_eta_at.clone().unwrap_or_else(|| "-".to_string())}</td>
                                                <td>{order.carrier_name.clone().unwrap_or_else(|| "-".to_string())}</td>
                                                <td>{order.pro_number.clone().unwrap_or_else(|| "-".to_string())}</td>
                                                <td>{order.billing_state.clone()}</td>
                                            </tr>
                                        }
                                    }).collect_view().into_view(),
                                }}
                            </tbody>
                        </table>
                    </div>
                </section>

                <aside class="inspector ltl-orders-inspector" aria-label="LTL order inspector">
                    {move || match selected_order.get() {
                        Some(order) => {
                            let actions = ltl_operator_action_workflow_requests(&order);
                            view! {
                                <div>
                                    <p class="eyebrow">"Inspector"</p>
                                    <h2>{order.order_number.clone()}</h2>
                                    <dl class="inspector-grid">
                                        <dt>"Customer"</dt><dd>{order.customer_name.clone()}</dd>
                                        <dt>"Lane"</dt><dd>{format!("{} to {}", order.origin_name, order.destination_name)}</dd>
                                        <dt>"Status"</dt><dd>{order.status.clone()}</dd>
                                        <dt>"Billing"</dt><dd>{order.billing_state.clone()}</dd>
                                        <dt>"Freight"</dt><dd>{order.freight_summary.clone().unwrap_or_else(|| format!("{} pieces, {} lbs", order.total_pieces, order.total_weight_lbs))}</dd>
                                        <dt>"Carrier"</dt><dd>{order.carrier_name.clone().unwrap_or_else(|| "Not selected".to_string())}</dd>
                                    </dl>
                                    <div class="ltl-inspector-sections" aria-label="LTL execution sections">
                                        {["Summary", "Freight", "Rates", "Carrier / Tender", "Pickup", "Tracking", "Documents", "Billing", "Exceptions", "Claims", "Audit"]
                                            .into_iter()
                                            .map(|section| view! { <span>{section}</span> })
                                            .collect_view()}
                                    </div>
                                    <div class="ltl-inspector-actions">
                                        {actions.into_iter().map(|action| {
                                            let state = operator_action_state;
                                            let action_for_click = action.clone();
                                            view! {
                                                <button
                                                    type="button"
                                                    data-ltl-action=action.action.clone()
                                                    data-ltl-route=action.route.clone()
                                                    on:click=move |_| {
                                                        let action = action_for_click.clone();
                                                        state.set(format!("Running {}...", action.label));
                                                        #[cfg(target_arch = "wasm32")]
                                                        spawn_local(async move {
                                                            match submit_ltl_operator_action(action).await {
                                                                Ok(message) => state.set(message),
                                                                Err(message) => state.set(message),
                                                            }
                                                        });
                                                        #[cfg(not(target_arch = "wasm32"))]
                                                        {
                                                            state.set(action.success_message.clone());
                                                        }
                                                    }
                                                >
                                                    {action.label.clone()}
                                                </button>
                                            }
                                        }).collect_view()}
                                    </div>
                                    <p class="ltl-orders-section-note">{move || operator_action_state.get()}</p>
                                </div>
                            }.into_view()
                        },
                        None => view! {
                            <div>
                                <p class="eyebrow">"Inspector"</p>
                                <h2>"No selection"</h2>
                                <p>"Select an LTL order to review shipment details, documents, tracking, claims, and billing readiness."</p>
                            </div>
                        }.into_view(),
                    }}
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
    let submit_state = create_rw_signal("Ready".to_string());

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
                        <p class="ltl-orders-route-note">"Create a tenant-scoped LTL order in Saber TMS."</p>
                    </div>
                    <div class="grid-tools">
                        <span class="ltl-intake-save-state">{move || save_state.get()}</span>
                        <span class="ltl-intake-save-state">{move || submit_state.get()}</span>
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
                        <button
                            type="button"
                            on:click=move |_| {
                                let current = draft.get_untracked();
                                let required = ltl_order_intake_required_errors(&current);
                                let freight = ltl_order_intake_freight_errors(&current);
                                validation_errors.set(required.clone());
                                freight_validation_errors.set(freight.clone());
                                if !required.is_empty() || !freight.is_empty() {
                                    submit_state.set("Complete required fields before creating.".to_string());
                                    return;
                                }
                                submit_state.set("Creating LTL order".to_string());
                                #[cfg(target_arch = "wasm32")]
                                {
                                    let submit_state = submit_state;
                                    spawn_local(async move {
                                        match submit_ltl_order_intake(current).await {
                                            Ok(response) => submit_state.set(format!("Created {}", response.order_number)),
                                            Err(message) => submit_state.set(message),
                                        }
                                    });
                                }
                                #[cfg(not(target_arch = "wasm32"))]
                                {
                                    submit_state.set("Browser session required.".to_string());
                                }
                            }
                        >
                            "Create Order"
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
                            <span>"Prepare manual quotes or rating evidence after the order is created."</span>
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
                                                    <button
                                                        type="button"
                                                        on:click=move |_| ltl_order_intake_evaluate_billing_readiness_signal(draft)
                                                    >
                                                        "Billing"
                                                    </button>
                                                </div>
                                            })
                                        }
                                    }}
                                    {move || {
                                        draft.get().billing_readiness.map(|readiness| view! {
                                            <div class="ltl-billing-readiness-summary" aria-label="Billing readiness">
                                                <span>{format!("Billing: {}", readiness.state)}</span>
                                                <span>{format!("Blockers: {}", readiness.blockers.len())}</span>
                                                <span>{format!("Handoff: {}", if readiness.can_handoff { "ready" } else { "blocked" })}</span>
                                                <button
                                                    type="button"
                                                    on:click=move |_| ltl_order_intake_add_reweigh_reclass_signal(draft)
                                                >
                                                    "Reweigh/Reclass"
                                                </button>
                                            </div>
                                        })
                                    }}
                                    {move || {
                                        let changes = draft.get().reweigh_reclass_changes;
                                        if changes.is_empty() {
                                            None
                                        } else {
                                            Some(view! {
                                                <div class="ltl-reweigh-reclass-summary" aria-label="Reweigh and reclass changes">
                                                    {changes.into_iter().map(|change| view! {
                                                        <span>{format!("{}: {} lbs {} -> {} ({})", change.change_type, change.revised_weight_lbs, change.original_class, change.revised_class, change.approval_state)}</span>
                                                    }).collect_view()}
                                                    <span>{format!("Evidence: {}", draft.get().reweigh_reclass_changes.iter().map(|change| change.evidence_documents.len()).sum::<usize>())}</span>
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
                                                    <button
                                                        type="button"
                                                        on:click=move |_| ltl_order_intake_start_claim_signal(draft)
                                                    >
                                                        "Claim"
                                                    </button>
                                                </div>
                                            })
                                        }
                                    }}
                                    {move || {
                                        let claims = draft.get().claims;
                                        if claims.is_empty() {
                                            None
                                        } else {
                                            Some(view! {
                                                <div class="ltl-claims-summary" aria-label="LTL claims">
                                                    {claims.into_iter().map(|claim| view! {
                                                        <span>{format!("{}: {} ({})", claim.source_type, claim.status, ltl_format_cents(claim.liability_cents))}</span>
                                                    }).collect_view()}
                                                    <span>{format!("Evidence: {}", draft.get().claims.iter().map(|claim| claim.evidence_count).sum::<usize>())}</span>
                                                    <button
                                                        type="button"
                                                        on:click=move |_| ltl_order_intake_evaluate_margin_controls_signal(draft)
                                                    >
                                                        "Margin"
                                                    </button>
                                                </div>
                                            })
                                        }
                                    }}
                                    {move || {
                                        draft.get().margin_controls.map(|margin| view! {
                                            <div class="ltl-margin-controls-summary" aria-label="LTL margin controls">
                                                <span>{format!("Margin: {}", margin.margin_state)}</span>
                                                <span>{format!("Expected: {}", ltl_margin_visible_value(&margin, margin.expected_margin_cents))}</span>
                                                <span>{format!("Actual: {}", ltl_margin_visible_value(&margin, margin.actual_margin_cents))}</span>
                                                <span>{format!("Approval: {}", margin.approval_state)}</span>
                                                <span>{format!("Release: {}", if margin.can_release { "ready" } else { "blocked" })}</span>
                                            </div>
                                        })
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
    fn ltl_orders_visual_shell_keeps_operator_view_clean() {
        let source = include_str!("ltl_orders.rs");
        let styles = include_str!("../../styles.css");

        assert!(!source.contains(&format!("{} route:", "Data")));
        assert!(!source.contains(&format!("{} route:", "Bulk")));
        assert!(source.contains("ltl-orders-command-header"));
        assert!(source.contains("ltl-view-chip"));
        assert!(source.contains("ltl-bulk-toolbar"));
        assert!(source.contains("Select an LTL order"));
        assert!(styles.contains(".ltl-orders-command-header"));
        assert!(styles.contains(".ltl-view-chip"));
        assert!(styles.contains(".ltl-bulk-toolbar"));
        assert!(styles.contains(".ltl-orders-inspector"));
    }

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
    fn ltl_order_search_filters_preserve_url_state_and_reject_invalid_filters() {
        assert_eq!(
            ltl_order_search_route(&LtlOrderSearchFilters {
                q: Some("po-991 bol-441".to_string()),
                status: Some("in_transit".to_string()),
                exception: Some("damage".to_string()),
                billing_state: Some("billing_hold".to_string()),
                date: Some("2026-06-01".to_string()),
                ..Default::default()
            }),
            "/api/ltl/orders?q=po-991%20bol-441&date=2026-06-01&status=in_transit&exception=damage&billing_state=billing_hold"
        );
        assert_eq!(
            ltl_order_browser_filter_href(
                &LtlOrderSearchFilters {
                    customer: Some("Acme Foods".to_string()),
                    carrier: Some("Carrier A".to_string()),
                    pro: Some("PRO123".to_string()),
                    bol: Some("BOL123".to_string()),
                    po: Some("PO123".to_string()),
                    sort: Some("pickup_desc".to_string()),
                    ..Default::default()
                }
            ),
            "/ltl-orders?customer=Acme%20Foods&carrier=Carrier%20A&pro=PRO123&bol=BOL123&po=PO123&sort=pickup_desc"
        );
        assert_eq!(
            ltl_supported_search_filter_keys(),
            vec![
                "q",
                "order",
                "load",
                "customer",
                "shipper",
                "consignee",
                "carrier",
                "pro",
                "bol",
                "po",
                "date",
                "status",
                "exception",
                "billing_state",
                "sort"
            ]
        );
        assert!(ltl_order_search_filters_valid(&LtlOrderSearchFilters {
            order: Some("ltl-101".to_string()),
            load: Some("load-101".to_string()),
            shipper: Some("Origin Warehouse".to_string()),
            consignee: Some("Destination Store".to_string()),
            status: Some("delivered".to_string()),
            billing_state: Some("billing_ready".to_string()),
            sort: Some("status_asc".to_string()),
            ..Default::default()
        }));
        assert_eq!(
            ltl_order_search_filter_errors(&LtlOrderSearchFilters {
                date: Some("06/01/2026".to_string()),
                status: Some("moving".to_string()),
                exception: Some("weather".to_string()),
                billing_state: Some("ready-ish".to_string()),
                sort: Some("hacker_desc".to_string()),
                ..Default::default()
            }),
            vec![
                "ltl_filter_date_invalid",
                "ltl_filter_status_invalid",
                "ltl_filter_exception_invalid",
                "ltl_filter_billing_state_invalid",
                "ltl_filter_sort_invalid"
            ]
        );
    }

    #[test]
    fn ltl_saved_views_map_to_filters_and_use_user_scoped_storage() {
        assert_eq!(ltl_order_saved_views_route(), "/api/ltl/orders/saved-views");
        assert_eq!(
            ltl_order_saved_view_route(":view_id"),
            "/api/ltl/orders/saved-views/:view_id"
        );
        assert_eq!(
            ltl_order_saved_view_storage_key(Some("Dispatcher@Saber.Example")),
            "sabertms.ltl-orders.saved-views.dispatcher@saber.example"
        );
        assert_eq!(
            ltl_order_saved_view_storage_key(None),
            "sabertms.ltl-orders.saved-views.workspace"
        );
        assert_eq!(
            ltl_order_default_saved_views()
                .iter()
                .map(|view| view.label)
                .collect::<Vec<_>>(),
            vec![
                "Open",
                "Needs Pickup",
                "In Transit",
                "Delivery Today",
                "Exceptions",
                "Missing POD",
                "Billing Hold",
                "Claims",
                "Completed"
            ]
        );

        let needs_pickup = ltl_order_saved_view("needs_pickup").expect("view exists");
        assert_eq!(needs_pickup.filters.status.as_deref(), Some("tendered"));
        assert_eq!(
            ltl_order_saved_view_href(&needs_pickup),
            "/ltl-orders?status=tendered&sort=pickup_asc"
        );

        let missing_pod = ltl_order_saved_view("missing_pod").expect("view exists");
        assert_eq!(
            missing_pod.filters.billing_state.as_deref(),
            Some("missing_document")
        );
        assert_eq!(missing_pod.filters.q.as_deref(), Some("pod"));

        let custom = LtlSavedView {
            view_id: "customer_acme".to_string(),
            label: "Acme Billing Holds",
            filters: LtlOrderSearchFilters {
                customer: Some("Acme Foods".to_string()),
                billing_state: Some("billing_hold".to_string()),
                sort: Some("customer_asc".to_string()),
                ..Default::default()
            },
            user_scoped: true,
            system: false,
        };
        assert_eq!(ltl_validate_saved_view(&custom), Ok(()));
        assert_eq!(
            ltl_order_saved_view_href(&custom),
            "/ltl-orders?customer=Acme%20Foods&billing_state=billing_hold&sort=customer_asc"
        );

        let invalid = LtlSavedView {
            filters: LtlOrderSearchFilters {
                status: Some("not_real".to_string()),
                ..Default::default()
            },
            ..custom
        };
        assert_eq!(
            ltl_validate_saved_view(&invalid).unwrap_err(),
            "ltl_saved_view_filter_invalid"
        );
    }

    #[test]
    fn ltl_bulk_actions_validate_each_order_and_report_partial_results() {
        assert_eq!(ltl_order_bulk_actions_route(), "/api/ltl/orders/bulk");
        assert_eq!(ltl_order_bulk_export_route(), "/api/ltl/orders/bulk/export");
        assert_eq!(ltl_order_bulk_print_route(), "/api/ltl/orders/bulk/print");
        assert_eq!(
            ltl_supported_bulk_actions(),
            vec![
                "assign_owner",
                "request_tracking",
                "export",
                "print_labels_bol",
                "update_status",
                "archive"
            ]
        );

        let request = LtlBulkActionRequest {
            action: "assign_owner".to_string(),
            order_ids: vec![
                "ltl-101".to_string(),
                " ".to_string(),
                "ltl-102".to_string(),
            ],
            owner: Some("dispatcher@saber.example".to_string()),
            status: None,
            actor: "lead@saber.example".to_string(),
        };
        let result = ltl_validate_bulk_action(&request, &["ltl.orders.edit"]).unwrap();
        assert_eq!(result.total, 3);
        assert_eq!(
            result.succeeded,
            vec!["ltl-101".to_string(), "ltl-102".to_string()]
        );
        assert_eq!(
            result.failed,
            vec![LtlBulkActionFailure {
                order_id: "".to_string(),
                error: "ltl_bulk_order_required".to_string(),
            }]
        );
        assert_eq!(result.state, "partial_success");
        assert_eq!(
            ltl_bulk_action_summary(&result, "lead@saber.example"),
            "ltl_bulk:assign_owner:2:1:lead@saber.example"
        );

        let mut status_request = request.clone();
        status_request.action = "update_status".to_string();
        status_request.status = Some("delivered".to_string());
        assert_eq!(
            ltl_validate_bulk_action(&status_request, &["ltl.orders.edit"])
                .unwrap()
                .state,
            "partial_success"
        );

        status_request.status = Some("moving".to_string());
        assert_eq!(
            ltl_validate_bulk_action(&status_request, &["ltl.orders.edit"]).unwrap_err(),
            "ltl_bulk_status_invalid"
        );

        let mut export_request = request.clone();
        export_request.action = "export".to_string();
        assert_eq!(
            ltl_validate_bulk_action(&export_request, &["ltl.orders.view"]).unwrap_err(),
            "ltl_permission_export_required"
        );
        assert_eq!(
            ltl_validate_bulk_action(&export_request, &["search.export"])
                .unwrap()
                .state,
            "partial_success"
        );

        let mut print_request = request.clone();
        print_request.action = "print_labels_bol".to_string();
        assert_eq!(
            ltl_validate_bulk_action(&print_request, &["search.documents"])
                .unwrap()
                .state,
            "partial_success"
        );

        let mut tracking_request = request.clone();
        tracking_request.action = "request_tracking".to_string();
        assert_eq!(
            ltl_validate_bulk_action(&tracking_request, &["ltl.orders.view"])
                .unwrap()
                .state,
            "partial_success"
        );

        let mut invalid = request.clone();
        invalid.action = "sync_warpspeed".to_string();
        assert_eq!(
            ltl_validate_bulk_action(&invalid, &["ltl.orders.admin"]).unwrap_err(),
            "ltl_bulk_action_invalid"
        );

        let mut missing_owner = request.clone();
        missing_owner.owner = Some(" ".to_string());
        assert_eq!(
            ltl_validate_bulk_action(&missing_owner, &["ltl.orders.edit"]).unwrap_err(),
            "ltl_bulk_owner_required"
        );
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
    fn ltl_dimensional_weight_calculator_returns_cube_factor_density_class_and_mismatch() {
        let input = LtlDimensionalRatingInput {
            order_id: "ltl-101".to_string(),
            pieces: 2,
            weight_lbs: 800,
            length_in: 48,
            width_in: 40,
            height_in: 48,
            entered_class: "85".to_string(),
            dimensional_factor: 194,
            actor: "pricing@saber.example".to_string(),
        };

        let rating = ltl_calculate_dimensional_rating(&input).expect("dimensional rating");

        assert_eq!(
            ltl_order_dimensional_rating_route(":order_id"),
            "/api/ltl/orders/:order_id/dimensional-rating"
        );
        assert_eq!(rating.order_id, "ltl-101");
        assert_eq!(rating.cube_cubic_feet, 106.7);
        assert_eq!(rating.density_pcf, 7.5);
        assert_eq!(rating.dimensional_factor, 194);
        assert_eq!(rating.dimensional_weight_lbs, 951);
        assert_eq!(rating.billable_weight_lbs, 951);
        assert_eq!(rating.suggested_class, "110");
        assert_eq!(rating.entered_class, "85");
        assert!(rating.class_mismatch);
        assert_eq!(
            rating.review_code.as_deref(),
            Some("class_density_mismatch")
        );
        assert_eq!(
            ltl_dimensional_rating_audit_event(&rating, &input.actor),
            "ltl_dimensional_rating:ltl-101:106.7:7.5:951:110:pricing@saber.example"
        );

        let invalid_factor = LtlDimensionalRatingInput {
            dimensional_factor: 0,
            ..input.clone()
        };
        assert_eq!(
            ltl_calculate_dimensional_rating(&invalid_factor),
            Err("ltl_dimensional_factor_required")
        );

        let invalid_weight = LtlDimensionalRatingInput {
            weight_lbs: 0,
            ..input.clone()
        };
        assert_eq!(
            ltl_calculate_dimensional_rating(&invalid_weight),
            Err("ltl_dimensional_weight_required")
        );

        let invalid_dimensions = LtlDimensionalRatingInput {
            length_in: 0,
            ..input
        };
        assert_eq!(
            ltl_calculate_dimensional_rating(&invalid_dimensions),
            Err("ltl_dimensional_dimensions_required")
        );
    }

    #[test]
    fn ltl_linear_feet_calculator_accounts_for_stackability_and_flags_volume_reviews() {
        let input = LtlLinearFeetInput {
            order_id: "ltl-101".to_string(),
            pieces: 6,
            length_in: 48,
            width_in: 40,
            height_in: 48,
            stackable: false,
            actor: "pricing@saber.example".to_string(),
        };

        let result = ltl_calculate_linear_feet(&input).expect("linear feet");

        assert_eq!(
            ltl_order_linear_feet_route(":order_id"),
            "/api/ltl/orders/:order_id/linear-feet"
        );
        assert_eq!(result.order_id, "ltl-101");
        assert_eq!(result.linear_feet, 12.0);
        assert_eq!(result.trailer_width_in, 96);
        assert_eq!(result.lanes_across, 2);
        assert_eq!(result.effective_handling_units, 6);
        assert!(result.volume_quote_required);
        assert!(!result.partial_truckload_required);
        assert_eq!(result.review_code.as_deref(), Some("volume_quote_review"));
        assert_eq!(result.rating_label, "Linear feet 12.0 ft");
        assert_eq!(
            result.inspector_row,
            "Linear feet: 12.0 ft (volume quote review)"
        );
        assert_eq!(
            ltl_linear_feet_audit_event(&result, &input.actor),
            "ltl_linear_feet:ltl-101:12.0:6:volume_quote_review:pricing@saber.example"
        );

        let stackable = LtlLinearFeetInput {
            stackable: true,
            ..input.clone()
        };
        let stackable_result =
            ltl_calculate_linear_feet(&stackable).expect("stackable linear feet");
        assert_eq!(stackable_result.effective_handling_units, 3);
        assert_eq!(stackable_result.linear_feet, 8.0);
        assert!(!stackable_result.volume_quote_required);
        assert_eq!(stackable_result.review_code, None);
        assert_eq!(stackable_result.inspector_row, "Linear feet: 8.0 ft");

        let partial = LtlLinearFeetInput {
            pieces: 12,
            ..input.clone()
        };
        let partial_result = ltl_calculate_linear_feet(&partial).expect("partial truckload");
        assert_eq!(partial_result.linear_feet, 24.0);
        assert!(partial_result.volume_quote_required);
        assert!(partial_result.partial_truckload_required);
        assert_eq!(
            partial_result.review_code.as_deref(),
            Some("partial_truckload_review")
        );

        let invalid_pieces = LtlLinearFeetInput {
            pieces: 0,
            ..input.clone()
        };
        assert_eq!(
            ltl_calculate_linear_feet(&invalid_pieces),
            Err("ltl_linear_feet_pieces_required")
        );

        let invalid_dimensions = LtlLinearFeetInput {
            width_in: 0,
            ..input
        };
        assert_eq!(
            ltl_calculate_linear_feet(&invalid_dimensions),
            Err("ltl_linear_feet_dimensions_required")
        );
    }

    #[test]
    fn ltl_volume_quote_workflow_escalates_large_ltl_captures_provider_expiration_approval_and_audit(
    ) {
        assert_eq!(
            ltl_order_volume_quotes_route(":order_id"),
            "/api/ltl/orders/:order_id/volume-quotes"
        );
        assert_eq!(
            ltl_order_volume_quote_response_route(":order_id", ":volume_quote_id"),
            "/api/ltl/orders/:order_id/volume-quotes/:volume_quote_id/response"
        );
        assert_eq!(
            ltl_order_volume_quote_decision_route(":order_id", ":volume_quote_id"),
            "/api/ltl/orders/:order_id/volume-quotes/:volume_quote_id/decision"
        );

        let request = LtlVolumeQuoteRequestInput {
            order_id: "ltl-101".to_string(),
            customer: "Acme Foods".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Chicago, IL".to_string(),
            linear_feet: 24.0,
            weight_lbs: 9_200,
            freight_class: "70".to_string(),
            requested_by: "pricing@saber.example".to_string(),
            reason: "partial truckload threshold".to_string(),
        };

        let workflow = ltl_create_volume_quote_request(&request).expect("volume quote request");
        assert_eq!(workflow.volume_quote_id, "ltl-101-volume-quote");
        assert_eq!(workflow.request_state, "requested");
        assert_eq!(workflow.provider_response_state, "pending");
        assert_eq!(workflow.approval_state, "pending");
        assert!(workflow.partial_truckload);
        assert_eq!(workflow.quoted_rate_cents, None);
        assert_eq!(
            ltl_volume_quote_audit_event(&workflow, "requested", &request.requested_by),
            "ltl_volume_quote_requested:ltl-101-volume-quote:24.0:pending:pricing@saber.example"
        );

        let response = LtlVolumeQuoteProviderResponseInput {
            provider: "Carrier Volume Desk".to_string(),
            quoted_rate_cents: 125_000,
            expires_at: "2026-06-15T18:00:00Z".to_string(),
            response_reference: "VOL-7788".to_string(),
            notes: "Linehaul approved as partial".to_string(),
        };
        let quoted =
            ltl_record_volume_quote_provider_response(&workflow, &response).expect("response");
        assert_eq!(quoted.provider_response_state, "quoted");
        assert_eq!(quoted.approval_state, "approval_required");
        assert_eq!(quoted.provider.as_deref(), Some("Carrier Volume Desk"));
        assert_eq!(quoted.quoted_rate_cents, Some(125_000));
        assert_eq!(quoted.expires_at.as_deref(), Some("2026-06-15T18:00:00Z"));
        assert_eq!(quoted.response_reference.as_deref(), Some("VOL-7788"));

        let approved =
            ltl_decide_volume_quote(&quoted, "approved", "ops@saber.example").expect("approved");
        assert_eq!(approved.approval_state, "approved");
        assert_eq!(approved.decision_by.as_deref(), Some("ops@saber.example"));
        assert_eq!(
            ltl_volume_quote_decision_audit_event(&approved),
            "ltl_volume_quote_decision:ltl-101-volume-quote:approved:ops@saber.example:125000:2026-06-15T18:00:00Z"
        );

        let too_small = LtlVolumeQuoteRequestInput {
            linear_feet: 8.0,
            ..request.clone()
        };
        assert_eq!(
            ltl_create_volume_quote_request(&too_small),
            Err("ltl_volume_quote_threshold_required")
        );

        let missing_expiration = LtlVolumeQuoteProviderResponseInput {
            expires_at: " ".to_string(),
            ..response
        };
        assert_eq!(
            ltl_record_volume_quote_provider_response(&workflow, &missing_expiration),
            Err("ltl_volume_quote_expiration_required")
        );
    }

    #[test]
    fn ltl_guaranteed_service_applies_cost_restrictions_and_service_failure_eligibility() {
        assert_eq!(
            ltl_order_guaranteed_service_route(":order_id"),
            "/api/ltl/orders/:order_id/guaranteed-service"
        );
        assert_eq!(
            ltl_order_guaranteed_service_failure_route(":order_id"),
            "/api/ltl/orders/:order_id/guaranteed-service/failure"
        );

        let input = LtlGuaranteedServiceInput {
            order_id: "ltl-101".to_string(),
            service_level: "guaranteed_am".to_string(),
            pickup_date: "2026-06-10".to_string(),
            requested_delivery_date: "2026-06-12".to_string(),
            delivery_window: "10:30".to_string(),
            base_rate_cents: 82_000,
            carrier_supports_guaranteed: true,
            lane_allows_guaranteed: true,
            delivered_at: Some("2026-06-12T11:45:00Z".to_string()),
            actor: "pricing@saber.example".to_string(),
        };

        let quote = ltl_apply_guaranteed_service(&input).expect("guaranteed service");
        assert_eq!(quote.order_id, "ltl-101");
        assert_eq!(quote.service_level, "guaranteed_am");
        assert_eq!(quote.guarantee_type, "am_delivery");
        assert!(quote.guaranteed);
        assert!(quote.am_delivery);
        assert!(quote.time_definite);
        assert_eq!(quote.guaranteed_cost_cents, 12_300);
        assert_eq!(quote.total_rate_cents, 94_300);
        assert_eq!(quote.restriction_codes, Vec::<String>::new());
        assert!(quote.service_failure_eligible);
        assert_eq!(quote.failure_rule, "missed_am_delivery_window");
        assert_eq!(quote.rating_label, "Guaranteed AM +$123.00");
        assert_eq!(
            ltl_guaranteed_service_audit_event(&quote, &input.actor),
            "ltl_guaranteed_service:ltl-101:guaranteed_am:94300:eligible:pricing@saber.example"
        );

        let unsupported = LtlGuaranteedServiceInput {
            carrier_supports_guaranteed: false,
            lane_allows_guaranteed: false,
            delivered_at: None,
            ..input.clone()
        };
        let restricted = ltl_apply_guaranteed_service(&unsupported).expect("restricted service");
        assert!(!restricted.guaranteed);
        assert_eq!(
            restricted.restriction_codes,
            vec![
                "carrier_guaranteed_unavailable".to_string(),
                "lane_guaranteed_restricted".to_string()
            ]
        );
        assert!(!restricted.service_failure_eligible);
        assert_eq!(restricted.total_rate_cents, 82_000);

        let invalid_service = LtlGuaranteedServiceInput {
            service_level: "weekend_magic".to_string(),
            ..input.clone()
        };
        assert_eq!(
            ltl_apply_guaranteed_service(&invalid_service),
            Err("ltl_guaranteed_service_level_invalid")
        );

        let missing_window = LtlGuaranteedServiceInput {
            delivery_window: " ".to_string(),
            ..input
        };
        assert_eq!(
            ltl_apply_guaranteed_service(&missing_window),
            Err("ltl_guaranteed_delivery_window_required")
        );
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
                ("storage", "Storage"),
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
    fn ltl_accessorial_evidence_workflow_requires_proof_links_documents_and_blocks_billing() {
        assert_eq!(
            ltl_order_accessorial_evidence_route(":order_id"),
            "/api/ltl/orders/:order_id/accessorial-evidence"
        );
        assert_eq!(
            ltl_accessorial_evidence_required_codes(),
            vec![
                "detention",
                "liftgate",
                "residential",
                "inside_delivery",
                "appointment",
                "storage",
                "sort_and_segregation"
            ]
        );

        let request = LtlAccessorialEvidenceRequest {
            order_id: "ltl-101".to_string(),
            accessorial_code: "detention".to_string(),
            document_ids: vec!["doc-detention-log".to_string()],
            photo_ids: vec!["photo-clock".to_string()],
            actor: "billing@saber.example".to_string(),
            occurred_at: "2026-06-01T12:00:00Z".to_string(),
        };
        let evidence =
            ltl_record_accessorial_evidence(&request).expect("detention evidence validates");
        assert_eq!(evidence.accessorial_code, "detention");
        assert_eq!(evidence.document_count, 1);
        assert_eq!(evidence.photo_count, 1);
        assert_eq!(evidence.review_state, "evidence_linked");
        assert_eq!(
            ltl_accessorial_evidence_audit_event(&evidence),
            "ltl_accessorial_evidence:ltl-101:detention:2:billing@saber.example"
        );

        let selected = vec![
            "detention".to_string(),
            "liftgate".to_string(),
            "hazardous".to_string(),
        ];
        let blocked = ltl_evaluate_accessorial_evidence_gate(
            "ltl-101",
            &selected,
            &[evidence.clone()],
            "billing@saber.example",
        )
        .expect("evidence gate validates");
        assert!(!blocked.can_approve_billing);
        assert_eq!(blocked.missing_evidence_codes, vec!["liftgate"]);
        assert_eq!(
            blocked.blockers,
            vec!["accessorial_evidence_missing:liftgate"]
        );

        let liftgate = ltl_record_accessorial_evidence(&LtlAccessorialEvidenceRequest {
            accessorial_code: "liftgate".to_string(),
            document_ids: vec!["doc-liftgate-receipt".to_string()],
            photo_ids: vec![],
            ..request
        })
        .expect("liftgate document evidence validates");
        let ready = ltl_evaluate_accessorial_evidence_gate(
            "ltl-101",
            &selected,
            &[evidence, liftgate],
            "billing@saber.example",
        )
        .expect("completed evidence gate validates");
        assert!(ready.can_approve_billing);
        assert!(ready.missing_evidence_codes.is_empty());

        let missing_evidence = LtlAccessorialEvidenceRequest {
            accessorial_code: "storage".to_string(),
            document_ids: vec![],
            photo_ids: vec![],
            actor: "billing@saber.example".to_string(),
            occurred_at: "2026-06-01T12:00:00Z".to_string(),
            order_id: "ltl-101".to_string(),
        };
        assert_eq!(
            ltl_record_accessorial_evidence(&missing_evidence),
            Err("ltl_accessorial_evidence_required")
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
    fn ltl_customer_quote_expiration_blocks_tender_billing_requires_approval_and_audits_refresh() {
        assert_eq!(
            ltl_order_customer_quote_expiration_route(":order_id"),
            "/api/ltl/orders/:order_id/customer-quote-expiration"
        );
        assert_eq!(
            ltl_order_customer_quote_refresh_route(":order_id"),
            "/api/ltl/orders/:order_id/customer-quote-expiration/refresh"
        );
        assert_eq!(
            ltl_order_customer_quote_approval_route(":order_id"),
            "/api/ltl/orders/:order_id/customer-quote-expiration/approval"
        );

        let active = LtlCustomerQuoteExpirationInput {
            order_id: "ltl-101".to_string(),
            quote_id: "customer-quote-77".to_string(),
            quote_valid_until: "2026-06-10T12:00:00Z".to_string(),
            current_time: "2026-06-01T12:00:00Z".to_string(),
            freight_changed: false,
            pickup_date_changed: false,
            accessorials_changed: false,
            carrier_changed: false,
            customer_approval_required: true,
            customer_approved: false,
            override_expired_quote: false,
            actor: "pricing@saber.example".to_string(),
        };
        let pending =
            ltl_evaluate_customer_quote_expiration(&active).expect("active quote validates");
        assert_eq!(pending.expiration_state, "active");
        assert_eq!(pending.customer_approval_state, "approval_required");
        assert!(pending.can_tender);
        assert!(!pending.can_approve_billing);
        assert_eq!(pending.blockers, vec!["customer_approval_required"]);

        let expired = LtlCustomerQuoteExpirationInput {
            current_time: "2026-06-11T12:00:00Z".to_string(),
            ..active.clone()
        };
        let expired_state =
            ltl_evaluate_customer_quote_expiration(&expired).expect("expired quote validates");
        assert_eq!(expired_state.expiration_state, "expired");
        assert!(expired_state.rerate_required);
        assert!(!expired_state.can_tender);
        assert!(!expired_state.can_approve_billing);
        assert_eq!(
            expired_state.blockers,
            vec!["customer_quote_expired", "customer_approval_required"]
        );

        let changed = LtlCustomerQuoteExpirationInput {
            freight_changed: true,
            customer_approved: true,
            ..active.clone()
        };
        let stale =
            ltl_evaluate_customer_quote_expiration(&changed).expect("changed quote validates");
        assert_eq!(stale.expiration_state, "stale");
        assert!(stale.rerate_required);
        assert_eq!(stale.blockers, vec!["customer_quote_rerate_required"]);

        let override_allowed = LtlCustomerQuoteExpirationInput {
            current_time: "2026-06-11T12:00:00Z".to_string(),
            customer_approved: true,
            override_expired_quote: true,
            ..active
        };
        let overridden = ltl_evaluate_customer_quote_expiration(&override_allowed)
            .expect("override quote validates");
        assert_eq!(overridden.expiration_state, "expired_override");
        assert!(overridden.can_tender);
        assert!(overridden.can_approve_billing);
        assert!(overridden.blockers.is_empty());

        let refreshed = ltl_refresh_customer_quote(
            &expired_state,
            "customer-quote-88",
            "2026-06-20T12:00:00Z",
            "pricing@saber.example",
        )
        .expect("quote refresh validates");
        assert_eq!(refreshed.quote_id, "customer-quote-88");
        assert_eq!(refreshed.expiration_state, "active");
        assert_eq!(
            ltl_customer_quote_expiration_audit_event(&refreshed, "refresh"),
            "ltl_customer_quote_refresh:ltl-101:customer-quote-88:active:pricing@saber.example"
        );

        let approved = ltl_record_customer_quote_approval(
            &refreshed,
            "approved",
            "customer@saber.example",
            "email",
            "Approved refreshed quote",
        )
        .expect("customer approval validates");
        assert_eq!(approved.customer_approval_state, "approved");
        assert!(approved.can_tender);
        assert!(approved.can_approve_billing);
        assert_eq!(
            ltl_customer_quote_expiration_audit_event(&approved, "approval"),
            "ltl_customer_quote_approval:ltl-101:customer-quote-88:active:customer@saber.example"
        );
    }

    #[test]
    fn ltl_quote_to_order_conversion_preserves_quote_approval_service_and_audits() {
        assert_eq!(
            ltl_order_quote_conversion_route(":quote_id"),
            "/api/ltl/orders/quotes/:quote_id/convert"
        );

        let conversion = LtlQuoteToOrderConversionInput {
            quote_id: "customer-quote-88".to_string(),
            quote_version: "v3".to_string(),
            customer: "Saber Customer".to_string(),
            shipper: "Dallas Dock".to_string(),
            consignee: "Austin Receiver".to_string(),
            pickup_date: "2026-06-15".to_string(),
            freight_summary: "4 pallets / 1800 lb / class 70".to_string(),
            selected_carrier: "Carrier A".to_string(),
            selected_service: "standard_ltl".to_string(),
            rate_id: "rate-200".to_string(),
            customer_approval_state: "approved".to_string(),
            approved_by: Some("customer@saber.example".to_string()),
            approved_at: Some("2026-06-01T14:00:00Z".to_string()),
            actor: "ops@saber.example".to_string(),
        };

        let order = ltl_convert_quote_to_order(&conversion).expect("quote conversion validates");
        assert_eq!(order.order_id, "ltl-from-customer-quote-88-v3");
        assert_eq!(order.quote_id, "customer-quote-88");
        assert_eq!(order.quote_version, "v3");
        assert_eq!(order.customer_approval_state, "approved");
        assert_eq!(order.approved_by.as_deref(), Some("customer@saber.example"));
        assert_eq!(order.selected_service, "standard_ltl");
        assert_eq!(order.selected_carrier, "Carrier A");
        assert_eq!(order.status, "draft");
        assert_eq!(order.audit_state, "audit_required");
        assert_eq!(
            order.route,
            "/api/ltl/orders/quotes/customer-quote-88/convert"
        );
        assert_eq!(
            ltl_quote_to_order_conversion_audit_event(&order),
            "ltl_quote_to_order_conversion:customer-quote-88:v3:ltl-from-customer-quote-88-v3:standard_ltl:approved:ops@saber.example"
        );

        let unapproved = LtlQuoteToOrderConversionInput {
            customer_approval_state: "approval_required".to_string(),
            approved_by: None,
            approved_at: None,
            ..conversion.clone()
        };
        assert_eq!(
            ltl_convert_quote_to_order(&unapproved),
            Err("ltl_quote_conversion_customer_approval_required")
        );

        let missing_service = LtlQuoteToOrderConversionInput {
            selected_service: " ".to_string(),
            ..conversion.clone()
        };
        assert_eq!(
            ltl_convert_quote_to_order(&missing_service),
            Err("ltl_quote_conversion_service_required")
        );

        let missing_freight = LtlQuoteToOrderConversionInput {
            freight_summary: " ".to_string(),
            ..conversion
        };
        assert_eq!(
            ltl_convert_quote_to_order(&missing_freight),
            Err("ltl_quote_conversion_freight_required")
        );
    }

    #[test]
    fn ltl_customer_approval_workflow_records_approver_blocks_release_and_audits() {
        assert_eq!(
            ltl_order_customer_approvals_route(":order_id"),
            "/api/ltl/orders/:order_id/customer-approvals"
        );
        assert_eq!(
            ltl_order_customer_approval_decision_route(":order_id", ":approval_id"),
            "/api/ltl/orders/:order_id/customer-approvals/:approval_id/decision"
        );

        let request = LtlCustomerApprovalRequest {
            order_id: "ltl-101".to_string(),
            approval_id: "approval-quote-77".to_string(),
            approval_type: "quote".to_string(),
            subject: "Customer quote 77".to_string(),
            required: true,
            approval_state: "pending".to_string(),
            approver: None,
            approved_at: None,
            approval_method: None,
            approval_note: None,
            actor: "ops@saber.example".to_string(),
        };
        let pending = ltl_record_customer_approval(&request).expect("pending approval validates");
        assert_eq!(pending.approval_type, "quote");
        assert_eq!(pending.release_state, "blocked");
        assert!(!pending.can_tender);
        assert!(!pending.can_approve_billing);
        assert_eq!(pending.blockers, vec!["customer_approval_required:quote"]);

        let service = LtlCustomerApprovalRequest {
            approval_id: "approval-service-11".to_string(),
            approval_type: "service_level".to_string(),
            subject: "Guaranteed AM".to_string(),
            ..request.clone()
        };
        let accessorial = LtlCustomerApprovalRequest {
            approval_id: "approval-accessorial-12".to_string(),
            approval_type: "accessorial".to_string(),
            subject: "Inside delivery".to_string(),
            ..request.clone()
        };
        let rebill = LtlCustomerApprovalRequest {
            approval_id: "approval-rebill-13".to_string(),
            approval_type: "rebill".to_string(),
            subject: "Customer rebill".to_string(),
            ..request.clone()
        };
        let gate = ltl_customer_approval_release_gate(&[
            pending.clone(),
            ltl_record_customer_approval(&service).expect("service approval validates"),
            ltl_record_customer_approval(&accessorial).expect("accessorial approval validates"),
            ltl_record_customer_approval(&rebill).expect("rebill approval validates"),
        ]);
        assert_eq!(
            gate.blockers,
            vec![
                "customer_approval_required:quote",
                "customer_approval_required:service_level",
                "customer_approval_required:accessorial",
                "customer_approval_required:rebill"
            ]
        );
        assert!(!gate.can_tender);
        assert!(!gate.can_approve_billing);

        let approved = ltl_decide_customer_approval(
            &pending,
            "approved",
            "customer@saber.example",
            "2026-06-01T14:00:00Z",
            "portal",
            "Approved quote and service",
        )
        .expect("approval decision validates");
        assert_eq!(approved.approval_state, "approved");
        assert_eq!(approved.release_state, "released");
        assert_eq!(approved.approver.as_deref(), Some("customer@saber.example"));
        assert_eq!(
            approved.approved_at.as_deref(),
            Some("2026-06-01T14:00:00Z")
        );
        assert_eq!(approved.approval_method.as_deref(), Some("portal"));
        assert_eq!(
            approved.approval_note.as_deref(),
            Some("Approved quote and service")
        );
        assert!(approved.can_tender);
        assert!(approved.can_approve_billing);
        assert!(approved.blockers.is_empty());
        assert_eq!(
            ltl_customer_approval_audit_event(&approved, "decision"),
            "ltl_customer_approval_decision:ltl-101:approval-quote-77:quote:approved:customer@saber.example"
        );

        let carrier = LtlCustomerApprovalRequest {
            approval_type: "carrier".to_string(),
            ..request.clone()
        };
        assert!(ltl_record_customer_approval(&carrier).is_ok());

        let invalid_type = LtlCustomerApprovalRequest {
            approval_type: "margin".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_record_customer_approval(&invalid_type),
            Err("ltl_customer_approval_type_invalid")
        );
        assert_eq!(
            ltl_decide_customer_approval(&pending, "approved", "", "", "portal", "Approved"),
            Err("ltl_customer_approval_approver_required")
        );
    }

    #[test]
    fn ltl_spot_and_manual_quote_workflow_captures_carrier_contact_amount_evidence_and_audit() {
        assert_eq!(
            ltl_order_manual_quotes_route(":order_id"),
            "/api/ltl/orders/:order_id/manual-quotes"
        );
        assert_eq!(
            ltl_order_manual_quote_selection_route(":order_id", ":manual_quote_id"),
            "/api/ltl/orders/:order_id/manual-quotes/:manual_quote_id/select"
        );

        let request = LtlManualQuoteRequest {
            order_id: "ltl-101".to_string(),
            manual_quote_id: "manual-quote-55".to_string(),
            quote_source: "spot_quote".to_string(),
            carrier: "Carrier A".to_string(),
            carrier_contact: "spotdesk@carrier.example".to_string(),
            quoted_amount_cents: 125_000,
            service_level: "standard_ltl".to_string(),
            expires_at: "2026-06-05T17:00:00Z".to_string(),
            evidence_document_ids: vec!["doc-rate-email-1".to_string()],
            evidence_note: "Carrier emailed spot quote".to_string(),
            permission_granted: true,
            actor: "pricing@saber.example".to_string(),
        };

        let quote = ltl_record_manual_quote(&request).expect("manual quote validates");
        assert_eq!(quote.quote_source, "spot_quote");
        assert_eq!(quote.carrier_contact, "spotdesk@carrier.example");
        assert_eq!(quote.quoted_amount_cents, 125_000);
        assert_eq!(quote.service_level, "standard_ltl");
        assert_eq!(quote.expires_at, "2026-06-05T17:00:00Z");
        assert_eq!(quote.evidence_count, 1);
        assert_eq!(quote.quote_state, "available");
        assert_eq!(quote.audit_state, "audit_required");
        assert_eq!(
            ltl_manual_quote_audit_event(&quote, "record"),
            "ltl_manual_quote_record:ltl-101:manual-quote-55:spot_quote:Carrier A:125000:pricing@saber.example"
        );

        let selected =
            ltl_select_manual_quote(&quote, "2026-06-01T12:00:00Z", "pricing@saber.example")
                .expect("manual quote selection validates");
        assert_eq!(selected.selection_state, "selected");
        assert_eq!(
            selected.route,
            "/api/ltl/orders/ltl-101/manual-quotes/manual-quote-55/select"
        );
        assert_eq!(
            ltl_manual_quote_audit_event(&selected, "select"),
            "ltl_manual_quote_select:ltl-101:manual-quote-55:spot_quote:Carrier A:125000:pricing@saber.example"
        );

        let manual = LtlManualQuoteRequest {
            quote_source: "manual_quote".to_string(),
            manual_quote_id: "manual-quote-56".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_record_manual_quote(&manual)
                .expect("manual quote source validates")
                .quote_source,
            "manual_quote"
        );

        let missing_permission = LtlManualQuoteRequest {
            permission_granted: false,
            ..request.clone()
        };
        assert_eq!(
            ltl_record_manual_quote(&missing_permission),
            Err("ltl_manual_quote_permission_required")
        );

        let missing_evidence = LtlManualQuoteRequest {
            evidence_document_ids: Vec::new(),
            evidence_note: " ".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_record_manual_quote(&missing_evidence),
            Err("ltl_manual_quote_evidence_required")
        );

        let expired = LtlManualQuoteRequest {
            expires_at: " ".to_string(),
            ..request
        };
        assert_eq!(
            ltl_record_manual_quote(&expired),
            Err("ltl_manual_quote_expiration_required")
        );
    }

    #[test]
    fn ltl_tariff_rules_engine_applies_deficit_minimum_fak_class_exception_and_customer_pricing() {
        assert_eq!(
            ltl_order_tariff_rules_route(":order_id"),
            "/api/ltl/orders/:order_id/tariff-rules"
        );
        assert_eq!(
            ltl_order_tariff_quote_route(":order_id"),
            "/api/ltl/orders/:order_id/tariff-rules/quote"
        );

        let input = LtlTariffQuoteInput {
            order_id: "ltl-101".to_string(),
            customer: "Acme Foods".to_string(),
            carrier: "Carrier A".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Chicago, IL".to_string(),
            freight_class: "70".to_string(),
            nmfc: "123456".to_string(),
            weight_lbs: 940,
            base_rate_cents_per_cwt: 2_100,
            fuel_cents: 4_500,
            accessorial_cents: 3_000,
            actor: "pricing@saber.example".to_string(),
        };
        let rules = vec![
            LtlTariffRule {
                rule_id: "tariff-2026".to_string(),
                rule_type: "tariff".to_string(),
                description: "Carrier A 2026 lane tariff".to_string(),
                value: 0,
                active: true,
            },
            LtlTariffRule {
                rule_id: "deficit-1000".to_string(),
                rule_type: "deficit".to_string(),
                description: "Deficit rate to 1000 lb break".to_string(),
                value: 1000,
                active: true,
            },
            LtlTariffRule {
                rule_id: "minimum-25000".to_string(),
                rule_type: "minimum_charge".to_string(),
                description: "Lane minimum charge".to_string(),
                value: 25_000,
                active: true,
            },
            LtlTariffRule {
                rule_id: "fak-70-55".to_string(),
                rule_type: "fak".to_string(),
                description: "Customer FAK class 70 rated as 55".to_string(),
                value: 55,
                active: true,
            },
            LtlTariffRule {
                rule_id: "class-exception-123456".to_string(),
                rule_type: "class_exception".to_string(),
                description: "NMFC 123456 class exception to 60".to_string(),
                value: 60,
                active: true,
            },
            LtlTariffRule {
                rule_id: "customer-acme-95".to_string(),
                rule_type: "customer_pricing".to_string(),
                description: "Acme customer pricing 95 percent".to_string(),
                value: 95,
                active: true,
            },
        ];

        let quote = ltl_apply_tariff_rules(&input, &rules).expect("tariff quote validates");
        assert_eq!(quote.order_id, "ltl-101");
        assert_eq!(quote.rated_weight_lbs, 1000);
        assert_eq!(quote.rated_class, "60");
        assert_eq!(quote.linehaul_cents, 23_750);
        assert_eq!(quote.total_cents, 31_250);
        assert_eq!(
            quote.applied_rule_ids,
            vec![
                "tariff-2026",
                "deficit-1000",
                "minimum-25000",
                "fak-70-55",
                "class-exception-123456",
                "customer-acme-95"
            ]
        );
        assert_eq!(
            quote.explanations,
            vec![
                "Applied tariff tariff-2026 for Carrier A",
                "Deficit rated from 940 lb to 1000 lb",
                "Minimum charge checked at $250.00",
                "FAK class 70 rated as 55",
                "Class exception for NMFC 123456 rated as 60",
                "Customer pricing applied at 95%"
            ]
        );
        assert_eq!(
            ltl_tariff_quote_audit_event(&quote, "pricing@saber.example"),
            "ltl_tariff_quote:ltl-101:Carrier A:31250:6:pricing@saber.example"
        );

        let invalid_rule = LtlTariffRule {
            rule_type: "spot_magic".to_string(),
            ..rules[0].clone()
        };
        assert_eq!(
            ltl_apply_tariff_rules(&input, &[invalid_rule]).unwrap_err(),
            "ltl_tariff_rule_type_invalid"
        );

        let invalid_weight = LtlTariffQuoteInput {
            weight_lbs: 0,
            ..input
        };
        assert_eq!(
            ltl_apply_tariff_rules(&invalid_weight, &rules).unwrap_err(),
            "ltl_tariff_weight_required"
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
    fn ltl_rate_expiration_rerating_marks_stale_rates_and_blocks_tender_until_refreshed() {
        assert_eq!(
            ltl_order_rate_expiration_route(":order_id"),
            "/api/ltl/orders/:order_id/rate-expiration"
        );
        assert_eq!(
            ltl_order_rate_rerate_route(":order_id"),
            "/api/ltl/orders/:order_id/rate-expiration/rerate"
        );

        let active = LtlRateExpirationInput {
            order_id: "ltl-101".to_string(),
            quote_id: "quote-100".to_string(),
            rate_id: "rate-200".to_string(),
            rate_expires_at: "2026-06-05T12:00:00Z".to_string(),
            current_time: "2026-06-01T12:00:00Z".to_string(),
            freight_changed: false,
            pickup_date_changed: false,
            accessorials_changed: false,
            carrier_changed: false,
            quote_expiration_changed: false,
            override_stale_or_expired_rate: false,
            actor: "pricing@saber.example".to_string(),
        };
        let active_state = ltl_evaluate_rate_expiration(&active).expect("active rate validates");
        assert_eq!(active_state.rate_state, "active");
        assert_eq!(active_state.rerate_state, "current");
        assert!(active_state.can_tender);
        assert!(active_state.blockers.is_empty());

        let stale = LtlRateExpirationInput {
            freight_changed: true,
            pickup_date_changed: true,
            ..active.clone()
        };
        let stale_state = ltl_evaluate_rate_expiration(&stale).expect("stale rate validates");
        assert_eq!(stale_state.rate_state, "stale");
        assert_eq!(stale_state.rerate_state, "rerate_required");
        assert_eq!(
            stale_state.change_reasons,
            vec!["freight_changed", "pickup_date_changed"]
        );
        assert_eq!(stale_state.blockers, vec!["rate_rerate_required"]);
        assert!(!stale_state.can_tender);
        assert_eq!(
            ltl_rate_expiration_audit_event(&stale_state, "evaluate"),
            "ltl_rate_expiration_evaluate:ltl-101:quote-100:rate-200:stale:pricing@saber.example"
        );

        let expired = LtlRateExpirationInput {
            current_time: "2026-06-06T12:00:00Z".to_string(),
            ..active.clone()
        };
        let expired_state = ltl_evaluate_rate_expiration(&expired).expect("expired rate validates");
        assert_eq!(expired_state.rate_state, "expired");
        assert_eq!(expired_state.blockers, vec!["rate_expired"]);
        assert!(!expired_state.can_tender);

        let overridden = LtlRateExpirationInput {
            current_time: "2026-06-06T12:00:00Z".to_string(),
            override_stale_or_expired_rate: true,
            ..active.clone()
        };
        let override_state =
            ltl_evaluate_rate_expiration(&overridden).expect("override rate validates");
        assert_eq!(override_state.rate_state, "expired_override");
        assert!(override_state.can_tender);
        assert!(override_state.blockers.is_empty());

        let refreshed = ltl_record_rate_rerate(
            &stale_state,
            "quote-101",
            "rate-201",
            "2026-06-08T12:00:00Z",
            "pricing@saber.example",
        )
        .expect("rerate validates");
        assert_eq!(refreshed.quote_id, "quote-101");
        assert_eq!(refreshed.rate_id, "rate-201");
        assert_eq!(refreshed.rate_state, "active");
        assert_eq!(refreshed.rerate_state, "refreshed");
        assert!(refreshed.can_tender);
        assert_eq!(
            ltl_rate_expiration_audit_event(&refreshed, "rerate"),
            "ltl_rate_expiration_rerate:ltl-101:quote-101:rate-201:active:pricing@saber.example"
        );

        let missing_rate = LtlRateExpirationInput {
            rate_id: " ".to_string(),
            ..active
        };
        assert_eq!(
            ltl_evaluate_rate_expiration(&missing_rate),
            Err("ltl_rate_expiration_rate_required")
        );
    }

    #[test]
    fn ltl_lane_service_reliability_analytics_surface_in_rate_comparison_with_source_metrics() {
        assert_eq!(
            ltl_order_lane_reliability_route(":order_id"),
            "/api/ltl/orders/:order_id/lane-reliability"
        );
        assert_eq!(
            ltl_order_lane_reliability_refresh_route(":order_id"),
            "/api/ltl/orders/:order_id/lane-reliability/refresh"
        );

        let metric = LtlLaneReliabilityMetricInput {
            carrier: "Carrier A".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Chicago, IL".to_string(),
            customer: "Acme Foods".to_string(),
            terminal: "Memphis Breakbulk".to_string(),
            exception_type: "damage".to_string(),
            total_shipments: 40,
            on_time_shipments: 34,
            exception_shipments: 3,
            damage_shipments: 1,
            shortage_shipments: 2,
            calculation_date: "2026-06-01".to_string(),
            source: "carrier_scorecard".to_string(),
        };
        let analytics = ltl_calculate_lane_reliability_metric(&metric).expect("metric validates");
        assert_eq!(
            analytics.metric_id,
            "Carrier A-Dallas, TX-Chicago, IL-reliability"
        );
        assert_eq!(analytics.lane, "Dallas, TX -> Chicago, IL");
        assert_eq!(analytics.customer, "Acme Foods");
        assert_eq!(analytics.terminal, "Memphis Breakbulk");
        assert_eq!(analytics.exception_type, "damage");
        assert_eq!(analytics.on_time_percent, 85);
        assert_eq!(analytics.exception_percent, 8);
        assert_eq!(analytics.service_score, 79);
        assert_eq!(analytics.calculation_date, "2026-06-01");
        assert_eq!(
            analytics.source_metrics,
            vec![
                "total_shipments=40",
                "on_time_shipments=34",
                "exception_shipments=3",
                "damage_shipments=1",
                "shortage_shipments=2",
                "source=carrier_scorecard"
            ]
        );

        let mut rows = vec![
            LtlRateComparisonRow {
                carrier: "Carrier A".to_string(),
                service_level: "Standard".to_string(),
                transit_days: 3,
                cost_cents: 100_000,
                fuel_cents: 12_000,
                accessorial_cents: 3_000,
                total_cents: 115_000,
                liability_limit_cents: 750_000,
                reliability_score: 0,
                quote_id: "quote-a".to_string(),
                rate_id: "rate-a".to_string(),
                expires_at: "2026-06-05T12:00:00Z".to_string(),
                selection_state: "selectable".to_string(),
            },
            LtlRateComparisonRow {
                carrier: "Carrier B".to_string(),
                service_level: "Economy".to_string(),
                transit_days: 4,
                cost_cents: 90_000,
                fuel_cents: 11_000,
                accessorial_cents: 2_000,
                total_cents: 103_000,
                liability_limit_cents: 500_000,
                reliability_score: 0,
                quote_id: "quote-b".to_string(),
                rate_id: "rate-b".to_string(),
                expires_at: "2026-06-05T12:00:00Z".to_string(),
                selection_state: "selectable".to_string(),
            },
        ];
        ltl_apply_lane_reliability_to_rate_rows(&mut rows, &[analytics.clone()]);
        assert_eq!(rows[0].reliability_score, 79);
        assert_eq!(rows[1].reliability_score, 0);
        assert_eq!(
            ltl_lane_reliability_audit_event(&analytics, "refresh", "ops@saber.example"),
            "ltl_lane_reliability_refresh:Carrier A-Dallas, TX-Chicago, IL-reliability:Carrier A:Dallas, TX -> Chicago, IL:79:2026-06-01:ops@saber.example"
        );

        let invalid = LtlLaneReliabilityMetricInput {
            total_shipments: 0,
            ..metric.clone()
        };
        assert_eq!(
            ltl_calculate_lane_reliability_metric(&invalid),
            Err("ltl_lane_reliability_shipments_required")
        );
        let impossible = LtlLaneReliabilityMetricInput {
            on_time_shipments: 41,
            ..metric
        };
        assert_eq!(
            ltl_calculate_lane_reliability_metric(&impossible),
            Err("ltl_lane_reliability_metric_invalid")
        );
    }

    #[test]
    fn ltl_kpis_track_operational_metrics_with_filters_source_and_calculation_date() {
        assert_eq!(ltl_order_kpis_route(), "/api/ltl/orders/kpis");
        assert_eq!(
            ltl_order_kpis_refresh_route(),
            "/api/ltl/orders/kpis/refresh"
        );

        let input = LtlKpiReportInput {
            customer: "Acme Foods".to_string(),
            carrier: "Carrier A".to_string(),
            lane: "Dallas, TX -> Chicago, IL".to_string(),
            terminal: "Memphis Breakbulk".to_string(),
            date_from: "2026-05-01".to_string(),
            date_to: "2026-05-31".to_string(),
            total_shipments: 50,
            on_time_pickups: 45,
            on_time_deliveries: 42,
            claims: 2,
            reweighs: 3,
            reclasses: 1,
            invoice_variances: 4,
            damaged_shipments: 2,
            carrier_scorecard: 88,
            calculation_date: "2026-06-01".to_string(),
            source: "ltl_operational_rollup".to_string(),
            actor: "analytics@saber.example".to_string(),
        };

        let report = ltl_calculate_kpi_report(&input).expect("KPI report validates");
        assert_eq!(report.filters.customer, "Acme Foods");
        assert_eq!(report.filters.carrier, "Carrier A");
        assert_eq!(report.filters.lane, "Dallas, TX -> Chicago, IL");
        assert_eq!(report.filters.terminal, "Memphis Breakbulk");
        assert_eq!(report.filters.date_from, "2026-05-01");
        assert_eq!(report.filters.date_to, "2026-05-31");
        assert_eq!(report.on_time_pickup_rate, 90);
        assert_eq!(report.on_time_delivery_rate, 84);
        assert_eq!(report.claims_ratio, 4);
        assert_eq!(report.reweigh_rate, 6);
        assert_eq!(report.reclass_rate, 2);
        assert_eq!(report.invoice_variance_rate, 8);
        assert_eq!(report.damage_rate, 4);
        assert_eq!(report.carrier_scorecard, 88);
        assert_eq!(report.calculation_date, "2026-06-01");
        assert_eq!(report.source, "ltl_operational_rollup");
        assert_eq!(
            report.source_metrics,
            vec![
                "total_shipments=50",
                "on_time_pickups=45",
                "on_time_deliveries=42",
                "claims=2",
                "reweighs=3",
                "reclasses=1",
                "invoice_variances=4",
                "damaged_shipments=2",
                "carrier_scorecard=88",
                "source=ltl_operational_rollup"
            ]
        );
        assert_eq!(
            ltl_kpi_report_audit_event(&report, "refresh"),
            "ltl_kpi_refresh:Acme Foods:Carrier A:Dallas, TX -> Chicago, IL:2026-05-01:2026-05-31:2026-06-01:analytics@saber.example"
        );

        let missing_filter = LtlKpiReportInput {
            customer: " ".to_string(),
            ..input.clone()
        };
        assert_eq!(
            ltl_calculate_kpi_report(&missing_filter),
            Err("ltl_kpi_filter_required")
        );

        let missing_date = LtlKpiReportInput {
            calculation_date: " ".to_string(),
            ..input.clone()
        };
        assert_eq!(
            ltl_calculate_kpi_report(&missing_date),
            Err("ltl_kpi_calculation_date_required")
        );

        let impossible_metric = LtlKpiReportInput {
            on_time_pickups: 51,
            ..input
        };
        assert_eq!(
            ltl_calculate_kpi_report(&impossible_metric),
            Err("ltl_kpi_metric_invalid")
        );
    }

    #[test]
    fn ltl_customer_sla_rules_classify_saved_views_alerts_and_billing_readiness() {
        assert_eq!(
            ltl_order_customer_sla_rules_route(":order_id"),
            "/api/ltl/orders/:order_id/sla-rules"
        );
        assert_eq!(
            ltl_order_customer_sla_classification_route(":order_id"),
            "/api/ltl/orders/:order_id/sla-rules/classify"
        );

        let rule = LtlCustomerSlaRuleInput {
            order_id: "ltl-401".to_string(),
            rule_id: "sla-acme-chicago".to_string(),
            customer: "Acme Foods".to_string(),
            lane: "Dallas, TX -> Chicago, IL".to_string(),
            service_level: "guaranteed_am".to_string(),
            accessorials: vec!["freeze_protection".to_string(), "appointment".to_string()],
            delivery_requirement: "deliver_by_10_30".to_string(),
            pickup_due_at: "2026-06-02T16:00:00Z".to_string(),
            delivery_due_at: "2026-06-04T10:30:00Z".to_string(),
            actual_pickup_at: Some("2026-06-02T15:15:00Z".to_string()),
            actual_delivery_at: Some("2026-06-04T10:45:00Z".to_string()),
            calculation_date: "2026-06-01".to_string(),
            source: "customer_contract".to_string(),
            actor: "ops@saber.example".to_string(),
        };

        let classification = ltl_classify_customer_sla_rule(&rule).expect("SLA rule classifies");
        assert_eq!(classification.rule_id, "sla-acme-chicago");
        assert_eq!(classification.customer, "Acme Foods");
        assert_eq!(classification.lane, "Dallas, TX -> Chicago, IL");
        assert_eq!(classification.service_level, "guaranteed_am");
        assert_eq!(classification.delivery_requirement, "deliver_by_10_30");
        assert_eq!(
            classification.matched_accessorials,
            vec!["appointment", "freeze_protection"]
        );
        assert_eq!(classification.pickup_sla_state, "met");
        assert_eq!(classification.delivery_sla_state, "missed");
        assert_eq!(classification.saved_view, "sla_missed");
        assert_eq!(classification.alert_state, "alert_required");
        assert_eq!(classification.billing_readiness_state, "billing_hold");
        assert_eq!(classification.blockers, vec!["sla_delivery_missed"]);
        assert_eq!(classification.calculation_date, "2026-06-01");
        assert_eq!(classification.source, "customer_contract");
        assert_eq!(
            ltl_customer_sla_audit_event(&classification, "classify"),
            "ltl_customer_sla_classify:sla-acme-chicago:ltl-401:Acme Foods:missed:billing_hold:ops@saber.example"
        );

        let on_time = LtlCustomerSlaRuleInput {
            actual_delivery_at: Some("2026-06-04T10:15:00Z".to_string()),
            ..rule.clone()
        };
        let on_time_classification =
            ltl_classify_customer_sla_rule(&on_time).expect("on-time SLA classifies");
        assert_eq!(on_time_classification.delivery_sla_state, "met");
        assert_eq!(on_time_classification.saved_view, "sla_on_track");
        assert_eq!(on_time_classification.alert_state, "clear");
        assert_eq!(
            on_time_classification.billing_readiness_state,
            "billing_ready"
        );

        let missing_customer = LtlCustomerSlaRuleInput {
            customer: " ".to_string(),
            ..rule.clone()
        };
        assert_eq!(
            ltl_classify_customer_sla_rule(&missing_customer),
            Err("ltl_customer_sla_customer_required")
        );

        let missing_accessorial = LtlCustomerSlaRuleInput {
            accessorials: Vec::new(),
            ..rule.clone()
        };
        assert_eq!(
            ltl_classify_customer_sla_rule(&missing_accessorial),
            Err("ltl_customer_sla_accessorial_required")
        );

        let missing_delivery_due = LtlCustomerSlaRuleInput {
            delivery_due_at: " ".to_string(),
            ..rule
        };
        assert_eq!(
            ltl_classify_customer_sla_rule(&missing_delivery_due),
            Err("ltl_customer_sla_delivery_due_required")
        );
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
    fn ltl_carrier_scorecard_scores_carriers_and_surfaces_in_selection() {
        assert_eq!(
            ltl_order_carrier_scorecards_route(":order_id"),
            "/api/ltl/orders/:order_id/carrier-scorecards"
        );
        assert_eq!(
            ltl_order_carrier_scorecard_refresh_route(":order_id", ":carrier_id"),
            "/api/ltl/orders/:order_id/carrier-scorecards/:carrier_id/refresh"
        );

        let input = LtlCarrierScorecardInput {
            order_id: "ltl-501".to_string(),
            carrier_id: "carrier-a".to_string(),
            carrier: "Carrier A".to_string(),
            price_score: 86,
            service_score: 92,
            claims_score: 95,
            invoice_accuracy_score: 88,
            exception_score: 90,
            tracking_quality_score: 84,
            responsiveness_score: 80,
            calculation_date: "2026-06-01".to_string(),
            source: "carrier_operational_scorecard".to_string(),
            actor: "analytics@saber.example".to_string(),
        };

        let scorecard = ltl_calculate_carrier_scorecard(&input).expect("scorecard validates");
        assert_eq!(scorecard.carrier_id, "carrier-a");
        assert_eq!(scorecard.carrier, "Carrier A");
        assert_eq!(scorecard.overall_score, 88);
        assert_eq!(scorecard.price_score, 86);
        assert_eq!(scorecard.service_score, 92);
        assert_eq!(scorecard.claims_score, 95);
        assert_eq!(scorecard.invoice_accuracy_score, 88);
        assert_eq!(scorecard.exception_score, 90);
        assert_eq!(scorecard.tracking_quality_score, 84);
        assert_eq!(scorecard.responsiveness_score, 80);
        assert_eq!(scorecard.calculation_date, "2026-06-01");
        assert_eq!(scorecard.source, "carrier_operational_scorecard");
        assert_eq!(
            scorecard.source_metrics,
            vec![
                "price_score=86",
                "service_score=92",
                "claims_score=95",
                "invoice_accuracy_score=88",
                "exception_score=90",
                "tracking_quality_score=84",
                "responsiveness_score=80",
                "source=carrier_operational_scorecard"
            ]
        );

        let mut rows = vec![
            LtlRateComparisonRow {
                carrier: "Carrier A".to_string(),
                service_level: "Priority".to_string(),
                transit_days: 2,
                cost_cents: 105000,
                fuel_cents: 14000,
                accessorial_cents: 7000,
                total_cents: 126000,
                liability_limit_cents: 750000,
                reliability_score: 0,
                quote_id: "quote-a".to_string(),
                rate_id: "rate-a".to_string(),
                expires_at: "2026-06-04T12:00:00Z".to_string(),
                selection_state: "selectable".to_string(),
            },
            LtlRateComparisonRow {
                carrier: "Carrier B".to_string(),
                service_level: "Economy".to_string(),
                transit_days: 4,
                cost_cents: 98000,
                fuel_cents: 16000,
                accessorial_cents: 9000,
                total_cents: 123000,
                liability_limit_cents: 500000,
                reliability_score: 0,
                quote_id: "quote-b".to_string(),
                rate_id: "rate-b".to_string(),
                expires_at: "2026-06-02T12:00:00Z".to_string(),
                selection_state: "selectable".to_string(),
            },
        ];
        ltl_apply_carrier_scorecards_to_rate_rows(&mut rows, &[scorecard.clone()]);
        assert_eq!(rows[0].reliability_score, 88);
        assert_eq!(rows[1].reliability_score, 0);
        assert_eq!(
            ltl_carrier_scorecard_audit_event(&scorecard, "refresh"),
            "ltl_carrier_scorecard_refresh:carrier-a:ltl-501:Carrier A:88:2026-06-01:analytics@saber.example"
        );

        let invalid_score = LtlCarrierScorecardInput {
            price_score: 101,
            ..input.clone()
        };
        assert_eq!(
            ltl_calculate_carrier_scorecard(&invalid_score),
            Err("ltl_carrier_scorecard_metric_invalid")
        );

        let missing_source = LtlCarrierScorecardInput {
            source: " ".to_string(),
            ..input
        };
        assert_eq!(
            ltl_calculate_carrier_scorecard(&missing_source),
            Err("ltl_carrier_scorecard_source_required")
        );
    }

    #[test]
    fn ltl_data_import_validates_sources_required_fields_and_routes_invalid_rows_to_review() {
        assert_eq!(ltl_order_imports_route(), "/api/ltl/orders/imports");
        assert_eq!(
            ltl_order_import_validation_route(),
            "/api/ltl/orders/imports/validate"
        );
        assert_eq!(
            ltl_order_import_review_route(":import_id"),
            "/api/ltl/orders/imports/:import_id/review"
        );

        let request = LtlImportRequestInput {
            import_id: "import-600".to_string(),
            source: "csv".to_string(),
            external_reference: "csv-batch-600".to_string(),
            customer: "Acme Foods".to_string(),
            shipper: "Dallas Warehouse".to_string(),
            consignee: "Chicago DC".to_string(),
            freight_summary: "4 pallets / 2200 lb / class 70".to_string(),
            accessorials: vec!["liftgate".to_string(), "appointment".to_string()],
            references: vec!["PO-600".to_string(), "BOL-600".to_string()],
            actor: "imports@saber.example".to_string(),
        };

        let import = ltl_validate_import_request(&request).expect("import validates");
        assert_eq!(import.import_id, "import-600");
        assert_eq!(import.source, "csv");
        assert_eq!(import.customer, "Acme Foods");
        assert_eq!(import.shipper, "Dallas Warehouse");
        assert_eq!(import.consignee, "Chicago DC");
        assert_eq!(import.freight_summary, "4 pallets / 2200 lb / class 70");
        assert_eq!(import.accessorial_count, 2);
        assert_eq!(import.reference_count, 2);
        assert_eq!(import.import_state, "ready_to_create");
        assert_eq!(import.review_state, "clear");
        assert!(import.validation_errors.is_empty());
        assert_eq!(
            ltl_import_audit_event(&import, "validate"),
            "ltl_import_validate:import-600:csv:ready_to_create:clear:imports@saber.example"
        );

        let api_request = LtlImportRequestInput {
            source: "api".to_string(),
            external_reference: "api-600".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_validate_import_request(&api_request)
                .expect("api import validates")
                .source,
            "api"
        );

        let portal_request = LtlImportRequestInput {
            source: "customer_portal".to_string(),
            external_reference: "portal-600".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_validate_import_request(&portal_request)
                .expect("portal import validates")
                .source,
            "customer_portal"
        );

        let invalid = LtlImportRequestInput {
            customer: " ".to_string(),
            shipper: " ".to_string(),
            consignee: " ".to_string(),
            freight_summary: " ".to_string(),
            accessorials: Vec::new(),
            references: Vec::new(),
            ..request.clone()
        };
        let review =
            ltl_validate_import_request(&invalid).expect("invalid import routes to review");
        assert_eq!(review.import_state, "needs_review");
        assert_eq!(review.review_state, "routed_to_review");
        assert_eq!(
            review.validation_errors,
            vec![
                "ltl_import_customer_required",
                "ltl_import_shipper_required",
                "ltl_import_consignee_required",
                "ltl_import_freight_required",
                "ltl_import_accessorial_required",
                "ltl_import_reference_required"
            ]
        );

        let invalid_source = LtlImportRequestInput {
            source: "spreadsheet".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_validate_import_request(&invalid_source),
            Err("ltl_import_source_invalid")
        );

        let missing_actor = LtlImportRequestInput {
            actor: " ".to_string(),
            ..request
        };
        assert_eq!(
            ltl_validate_import_request(&missing_actor),
            Err("ltl_import_actor_required")
        );
    }

    #[test]
    fn ltl_export_reporting_covers_all_domains_permissions_company_scope_and_audit() {
        assert_eq!(ltl_order_reports_route(), "/api/ltl/orders/reports");
        assert_eq!(
            ltl_order_report_export_route(":report_id"),
            "/api/ltl/orders/reports/:report_id/export"
        );

        let request = LtlExportReportRequest {
            report_id: "report-700".to_string(),
            company_scope: "Saber Logistics".to_string(),
            requested_domains: vec![
                "orders".to_string(),
                "rates".to_string(),
                "tracking".to_string(),
                "billing".to_string(),
                "exceptions".to_string(),
                "claims".to_string(),
                "kpis".to_string(),
            ],
            filters: LtlKpiFilters {
                customer: "Acme Foods".to_string(),
                carrier: "Carrier A".to_string(),
                lane: "Dallas, TX -> Chicago, IL".to_string(),
                terminal: "Memphis Breakbulk".to_string(),
                date_from: "2026-05-01".to_string(),
                date_to: "2026-05-31".to_string(),
            },
            format: "csv".to_string(),
            actor: "exports@saber.example".to_string(),
        };
        let permissions = ["ltl.orders.export"];

        let export =
            ltl_prepare_export_report(&request, &permissions).expect("export report validates");
        assert_eq!(export.report_id, "report-700");
        assert_eq!(export.company_scope, "Saber Logistics");
        assert_eq!(export.export_state, "ready");
        assert_eq!(export.format, "csv");
        assert_eq!(export.domain_count, 7);
        assert_eq!(
            export.exported_domains,
            vec![
                "orders",
                "rates",
                "tracking",
                "billing",
                "exceptions",
                "claims",
                "kpis"
            ]
        );
        assert_eq!(export.redaction, "financial_and_private_notes_redacted");
        assert_eq!(
            export.audit_metadata,
            vec![
                "company_scope=Saber Logistics",
                "domains=orders,rates,tracking,billing,exceptions,claims,kpis",
                "format=csv",
                "customer=Acme Foods",
                "carrier=Carrier A",
                "date_range=2026-05-01..2026-05-31"
            ]
        );
        assert_eq!(
            ltl_export_report_audit_event(&export, "export"),
            "ltl_report_export:report-700:Saber Logistics:7:csv:exports@saber.example"
        );

        assert_eq!(
            ltl_prepare_export_report(&request, &["search.export"])
                .expect("legacy export permission works")
                .export_state,
            "ready"
        );
        assert_eq!(
            ltl_prepare_export_report(&request, &["ltl.orders.admin"])
                .expect("admin export permission works")
                .export_state,
            "ready"
        );

        assert_eq!(
            ltl_prepare_export_report(&request, &["ltl.orders.view"]),
            Err("ltl_report_export_permission_required")
        );

        let missing_company = LtlExportReportRequest {
            company_scope: " ".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_prepare_export_report(&missing_company, &permissions),
            Err("ltl_report_export_company_scope_required")
        );

        let invalid_domain = LtlExportReportRequest {
            requested_domains: vec!["orders".to_string(), "payroll".to_string()],
            ..request.clone()
        };
        assert_eq!(
            ltl_prepare_export_report(&invalid_domain, &permissions),
            Err("ltl_report_export_domain_invalid")
        );

        let missing_actor = LtlExportReportRequest {
            actor: " ".to_string(),
            ..request
        };
        assert_eq!(
            ltl_prepare_export_report(&missing_actor, &permissions),
            Err("ltl_report_export_actor_required")
        );
    }

    #[test]
    fn ltl_export_and_print_workflows_cover_files_redaction_selection_and_large_results() {
        assert_eq!(ltl_order_export_route(), "/api/ltl/orders/export");
        assert_eq!(
            ltl_order_audit_export_route(":order_id"),
            "/api/ltl/orders/:order_id/audit/export"
        );
        assert_eq!(ltl_order_bulk_export_route(), "/api/ltl/orders/bulk/export");
        assert_eq!(ltl_order_bulk_print_route(), "/api/ltl/orders/bulk/print");

        let request = LtlExportPrintRequest {
            company_scope: "Saber Logistics".to_string(),
            actor: "exports@saber.example".to_string(),
            order_ids: vec![
                "LTL-100".to_string(),
                "LTL-101".to_string(),
                "LTL-100".to_string(),
            ],
            result_count: 25000,
            selected_only: true,
            include_internal_notes: true,
            include_margin: true,
            workflows: vec![
                "order_list".to_string(),
                "order_detail".to_string(),
                "bol".to_string(),
                "labels".to_string(),
                "billing_packet".to_string(),
                "audit_history".to_string(),
            ],
            formats: vec!["csv".to_string(), "xlsx".to_string(), "pdf".to_string()],
        };

        let package = ltl_prepare_export_print_package(&request, &["ltl.orders.export"])
            .expect("export package validates");
        assert_eq!(package.company_scope, "Saber Logistics");
        assert_eq!(package.export_state, "ready");
        assert_eq!(package.selection_state, "selected_rows");
        assert_eq!(package.row_scope, "large_result_streaming");
        assert_eq!(package.selected_order_ids, vec!["LTL-100", "LTL-101"]);
        assert_eq!(
            package.redaction,
            "internal_notes_margin_cost_private_contacts_audit_internals_provider_payloads_credentials_cross_company_redacted"
        );
        assert_eq!(
            package.files,
            vec![
                LtlExportPrintFile {
                    workflow: "order_list".to_string(),
                    route: "/api/ltl/orders/export".to_string(),
                    file_name: "ltl-orders.csv".to_string(),
                    content_type: "text/csv".to_string(),
                    header_contract: vec![
                        "Order",
                        "Status",
                        "Customer",
                        "Shipper",
                        "Consignee",
                        "Pickup",
                        "Delivery ETA",
                        "Carrier",
                        "PRO",
                    ],
                    print_ready: false,
                },
                LtlExportPrintFile {
                    workflow: "order_detail".to_string(),
                    route: "/api/ltl/orders/bulk/export".to_string(),
                    file_name: "ltl-selected-order-details.xlsx".to_string(),
                    content_type: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
                        .to_string(),
                    header_contract: vec![
                        "Order",
                        "Stops",
                        "Freight",
                        "Rates",
                        "Tracking",
                        "Documents",
                        "Exceptions",
                        "Audit",
                    ],
                    print_ready: false,
                },
                LtlExportPrintFile {
                    workflow: "bol".to_string(),
                    route: "/api/ltl/orders/bulk/print".to_string(),
                    file_name: "ltl-bol-packet.pdf".to_string(),
                    content_type: "application/pdf".to_string(),
                    header_contract: vec![
                        "BOL Number",
                        "Shipper",
                        "Consignee",
                        "Carrier",
                        "Freight",
                        "References",
                    ],
                    print_ready: true,
                },
                LtlExportPrintFile {
                    workflow: "labels".to_string(),
                    route: "/api/ltl/orders/bulk/print".to_string(),
                    file_name: "ltl-labels.pdf".to_string(),
                    content_type: "application/pdf".to_string(),
                    header_contract: vec!["PRO", "Piece", "Carrier", "Service", "Barcode"],
                    print_ready: true,
                },
                LtlExportPrintFile {
                    workflow: "billing_packet".to_string(),
                    route: "/api/ltl/orders/bulk/export".to_string(),
                    file_name: "ltl-billing-packet.pdf".to_string(),
                    content_type: "application/pdf".to_string(),
                    header_contract: vec![
                        "Order",
                        "Charges",
                        "Documents",
                        "Approvals",
                        "Audit References",
                    ],
                    print_ready: true,
                },
                LtlExportPrintFile {
                    workflow: "audit_history".to_string(),
                    route: "/api/ltl/orders/:order_id/audit/export".to_string(),
                    file_name: "ltl-audit-history.csv".to_string(),
                    content_type: "text/csv".to_string(),
                    header_contract: vec![
                        "Timestamp",
                        "Actor",
                        "Operation",
                        "Route",
                        "Correlation ID",
                    ],
                    print_ready: false,
                },
            ]
        );
        assert_eq!(
            ltl_export_print_audit_event(&package, "export_print"),
            "ltl_export_print:Saber Logistics:6:2:large_result_streaming:exports@saber.example"
        );

        let empty_package = ltl_prepare_export_print_package(
            &LtlExportPrintRequest {
                order_ids: vec![],
                result_count: 0,
                selected_only: false,
                ..request.clone()
            },
            &["search.export"],
        )
        .expect("empty export package validates");
        assert_eq!(empty_package.selection_state, "all_filtered_rows");
        assert_eq!(empty_package.row_scope, "empty_result");
        assert_eq!(empty_package.selected_order_ids, Vec::<String>::new());

        assert_eq!(
            ltl_prepare_export_print_package(&request, &["ltl.orders.view"]),
            Err("ltl_export_print_permission_required")
        );

        let invalid_format = LtlExportPrintRequest {
            formats: vec!["docx".to_string()],
            ..request.clone()
        };
        assert_eq!(
            ltl_prepare_export_print_package(&invalid_format, &["ltl.orders.export"]),
            Err("ltl_export_print_format_invalid")
        );

        let invalid_workflow = LtlExportPrintRequest {
            workflows: vec!["raw_provider_payload".to_string()],
            ..request
        };
        assert_eq!(
            ltl_prepare_export_print_package(&invalid_workflow, &["ltl.orders.export"]),
            Err("ltl_export_print_workflow_invalid")
        );
    }

    #[test]
    fn ltl_observability_tracks_failures_latency_logs_and_alert_thresholds() {
        assert_eq!(
            ltl_observability_route_coverage(),
            vec![
                "/api/ltl/orders/rates",
                "/api/ltl/orders/:order_id/tenders",
                "/api/ltl/orders/:order_id/pickup-schedule",
                "/api/ltl/orders/:order_id/tracking-events",
                "/api/ltl/orders/:order_id/carrier-invoice-audit",
                "/api/ltl/orders/:order_id/providers/api/:flow"
            ]
        );

        let signal = LtlObservabilitySignalInput {
            route: "/api/ltl/orders/rates".to_string(),
            operation: "rate_quote".to_string(),
            company_scope: "Saber Logistics".to_string(),
            actor: "ops@saber.example".to_string(),
            order_id: "ltl-700".to_string(),
            correlation_id: "corr-700".to_string(),
            result: "failure".to_string(),
            duration_ms: 4250,
            failure_kind: "rating_failure".to_string(),
        };
        let sample = ltl_prepare_observability_signal(&signal)
            .expect("rating failure observability sample validates");
        assert_eq!(sample.event_name, "ltl_orders.route");
        assert_eq!(sample.metric_name, "ltl_rating_failures_total");
        assert_eq!(sample.latency_metric_name, "ltl_provider_latency_ms");
        assert_eq!(sample.alert_anchor, "repeated-ltl-rating-failures");
        assert_eq!(sample.alert_threshold, "3 failures in 15 minutes");
        assert_eq!(
            sample.redaction,
            "provider_payloads_financials_private_notes_redacted"
        );
        assert_eq!(
            sample.log_fields,
            vec![
                "source=saber_tms",
                "scope=ltl_orders",
                "route=/api/ltl/orders/rates",
                "operation=rate_quote",
                "company=Saber Logistics",
                "actor=ops@saber.example",
                "order_id=ltl-700",
                "correlation_id=corr-700",
                "result=failure",
                "duration_ms=4250",
                "failure_kind=rating_failure"
            ]
        );

        assert_eq!(
            ltl_observability_metric_for("tender_failure"),
            Some("ltl_tender_failures_total")
        );
        assert_eq!(
            ltl_observability_metric_for("pickup_failure"),
            Some("ltl_pickup_failures_total")
        );
        assert_eq!(
            ltl_observability_metric_for("stale_tracking"),
            Some("ltl_stale_tracking_total")
        );
        assert_eq!(
            ltl_observability_metric_for("invoice_mismatch"),
            Some("ltl_invoice_mismatch_total")
        );
        assert_eq!(
            ltl_observability_metric_for("provider_latency"),
            Some("ltl_provider_latency_ms")
        );
        assert_eq!(ltl_observability_metric_for("customer_note"), None);

        let missing_company = LtlObservabilitySignalInput {
            company_scope: " ".to_string(),
            ..signal.clone()
        };
        assert_eq!(
            ltl_prepare_observability_signal(&missing_company),
            Err("ltl_observability_company_scope_required")
        );

        let invalid_failure = LtlObservabilitySignalInput {
            failure_kind: "private_note".to_string(),
            ..signal
        };
        assert_eq!(
            ltl_prepare_observability_signal(&invalid_failure),
            Err("ltl_observability_signal_invalid")
        );
    }

    #[test]
    fn ltl_customer_routing_constraints_block_incompatible_tenders_and_audit_overrides() {
        assert_eq!(
            ltl_order_routing_constraints_route(":order_id"),
            "/api/ltl/orders/:order_id/routing-constraints"
        );

        let constraints = LtlCustomerRoutingConstraints {
            customer: "Acme Foods".to_string(),
            required_carriers: vec!["Carrier A".to_string(), "Carrier C".to_string()],
            required_service_levels: vec!["Priority".to_string()],
            required_accounts: vec!["ACME-LTL-01".to_string()],
            required_label_formats: vec!["4x6".to_string()],
            required_documents: vec!["bol".to_string(), "pallet_label".to_string()],
            override_allowed: true,
        };
        let compliant_selection = LtlCustomerRoutingSelection {
            carrier: "Carrier A".to_string(),
            service_level: "Priority".to_string(),
            account: "ACME-LTL-01".to_string(),
            label_format: "4x6".to_string(),
            documents: vec!["bol".to_string(), "pallet_label".to_string()],
        };
        let compliant = ltl_evaluate_customer_routing_constraints(
            &constraints,
            &compliant_selection,
            false,
            "",
        );
        assert!(compliant.compatible);
        assert!(!compliant.override_required);
        assert_eq!(compliant.blocked_reasons, Vec::<String>::new());
        assert_eq!(
            ltl_customer_routing_constraint_audit_event(&compliant, "ops@saber.example"),
            "ltl_routing_constraints:Acme Foods:compliant::ops@saber.example"
        );

        let incompatible_selection = LtlCustomerRoutingSelection {
            carrier: "Carrier B".to_string(),
            service_level: "Economy".to_string(),
            account: "WRONG-ACCOUNT".to_string(),
            label_format: "8.5x11".to_string(),
            documents: vec!["bol".to_string()],
        };
        let blocked = ltl_evaluate_customer_routing_constraints(
            &constraints,
            &incompatible_selection,
            false,
            "",
        );
        assert!(!blocked.compatible);
        assert!(blocked.override_required);
        assert!(!blocked.override_permitted);
        assert_eq!(
            blocked.blocked_reasons,
            vec![
                "carrier_not_allowed",
                "service_level_not_allowed",
                "account_not_allowed",
                "label_format_not_allowed",
                "required_document_missing"
            ]
        );
        assert_eq!(blocked.required_documents, vec!["pallet_label"]);

        let overridden = ltl_evaluate_customer_routing_constraints(
            &constraints,
            &incompatible_selection,
            true,
            "Customer approved alternate carrier for rescue pickup",
        );
        assert!(overridden.compatible);
        assert!(overridden.override_required);
        assert!(overridden.override_permitted);
        assert_eq!(
            ltl_customer_routing_constraint_audit_event(&overridden, "manager@saber.example"),
            "ltl_routing_constraints:Acme Foods:override:carrier_not_allowed|service_level_not_allowed|account_not_allowed|label_format_not_allowed|required_document_missing:manager@saber.example"
        );

        let locked_constraints = LtlCustomerRoutingConstraints {
            override_allowed: false,
            ..constraints
        };
        let locked = ltl_evaluate_customer_routing_constraints(
            &locked_constraints,
            &incompatible_selection,
            true,
            "Manager request",
        );
        assert!(!locked.compatible);
        assert!(locked.override_required);
        assert!(!locked.override_permitted);
    }

    #[test]
    fn ltl_carrier_credentials_validate_accounts_scac_api_and_tender_capability() {
        assert_eq!(
            ltl_order_carrier_credentials_route(":order_id"),
            "/api/ltl/orders/:order_id/carrier-credentials"
        );
        assert_eq!(
            ltl_order_carrier_credentials_validation_route(":order_id"),
            "/api/ltl/orders/:order_id/carrier-credentials/validate"
        );

        let credentials = LtlCarrierCredentialInput {
            order_id: "ltl-101".to_string(),
            carrier: "Carrier A".to_string(),
            account_number: "ACME-LTL-01".to_string(),
            scac: "CARA".to_string(),
            api_credentials_present: true,
            billing_account: "ACME-100".to_string(),
            tender_capable: true,
            last_validated_at: "2026-06-01T12:00:00Z".to_string(),
            actor: "ops@saber.example".to_string(),
        };
        let health =
            ltl_validate_carrier_credentials(&credentials).expect("credentials should validate");
        assert_eq!(health.carrier, "Carrier A");
        assert_eq!(health.account_number, "ACME-LTL-01");
        assert_eq!(health.scac, "CARA");
        assert_eq!(health.billing_account, "ACME-100");
        assert_eq!(health.health_state, "valid");
        assert_eq!(health.last_validated_at, "2026-06-01T12:00:00Z");
        assert!(health.tender_allowed);
        assert_eq!(health.blockers, Vec::<String>::new());
        assert_eq!(
            ltl_carrier_credential_audit_event(&health, "validate", "ops@saber.example"),
            "ltl_carrier_credentials_validate:ltl-101:Carrier A:valid:0:2026-06-01T12:00:00Z:ops@saber.example"
        );

        let missing_account = LtlCarrierCredentialInput {
            account_number: " ".to_string(),
            ..credentials.clone()
        };
        assert_eq!(
            ltl_validate_carrier_credentials(&missing_account),
            Err("ltl_carrier_credentials_account_required")
        );

        let invalid = LtlCarrierCredentialInput {
            scac: " ".to_string(),
            api_credentials_present: false,
            billing_account: " ".to_string(),
            tender_capable: false,
            ..credentials
        };
        let blocked =
            ltl_validate_carrier_credentials(&invalid).expect("invalid health should be returned");
        assert_eq!(blocked.health_state, "invalid");
        assert!(!blocked.tender_allowed);
        assert_eq!(
            blocked.blockers,
            vec![
                "scac_missing",
                "api_credentials_missing",
                "billing_account_missing",
                "tender_capability_missing"
            ]
        );
        assert_eq!(
            ltl_carrier_credential_tender_gate(&blocked),
            Err("ltl_carrier_credentials_invalid")
        );
    }

    #[test]
    fn ltl_commodity_restrictions_block_incompatible_carrier_selection_with_plain_reasons() {
        let profile = LtlCommodityRestrictionProfile {
            commodity: "Lithium Batteries".to_string(),
            hazmat: true,
            food_grade: true,
            temperature_controlled: true,
            oversized: true,
            high_value: true,
            declared_value_cents: 2_500_000,
        };
        let capability = LtlCarrierCommodityCapability {
            carrier: "Carrier Restricted".to_string(),
            supports_hazmat: false,
            supports_food_grade: false,
            supports_temperature_control: false,
            supports_oversized: false,
            supports_high_value: false,
            prohibited_commodities: vec!["lithium batteries".to_string()],
        };

        let restriction = ltl_evaluate_commodity_restrictions(&profile, &capability)
            .expect("commodity restrictions evaluate");
        assert!(restriction.blocked);
        assert_eq!(
            restriction.restriction_codes,
            vec![
                "hazmat_not_supported",
                "food_grade_not_supported",
                "temperature_not_supported",
                "oversized_not_supported",
                "high_value_not_supported",
                "commodity_prohibited"
            ]
        );
        assert_eq!(
            restriction.plain_reason,
            "Carrier Restricted cannot be selected: hazmat not supported; food grade not supported; temperature control not supported; oversized freight not supported; high value freight not supported; Lithium Batteries is prohibited."
        );

        let rate = LtlRateComparisonRow {
            carrier: "Carrier Restricted".to_string(),
            service_level: "Standard".to_string(),
            transit_days: 3,
            cost_cents: 100_000,
            fuel_cents: 15_000,
            accessorial_cents: 5_000,
            total_cents: 120_000,
            liability_limit_cents: 1_000_000,
            reliability_score: 90,
            quote_id: "quote-restricted".to_string(),
            rate_id: "rate-restricted".to_string(),
            expires_at: "2026-06-05T12:00:00Z".to_string(),
            selection_state: "selectable".to_string(),
        };
        let restricted_rate =
            ltl_apply_commodity_restrictions_to_rate(&rate, &profile, &capability)
                .expect("rate restriction applies");
        assert_eq!(restricted_rate.selection_state, "restricted");
        assert!(!ltl_rate_selection_allowed(&restricted_rate));
        assert_eq!(
            ltl_rate_comparison_highlight(&restricted_rate),
            Some("restricted")
        );
        assert_eq!(
            ltl_select_carrier_from_rate(
                &[restricted_rate],
                "rate-restricted",
                "lowest_cost",
                "routing_guide",
                true,
                "Override unavailable",
            )
            .unwrap_err(),
            "carrier_selection_rate_invalid"
        );

        let approved = LtlCarrierCommodityCapability {
            carrier: "Carrier Approved".to_string(),
            supports_hazmat: true,
            supports_food_grade: true,
            supports_temperature_control: true,
            supports_oversized: true,
            supports_high_value: true,
            prohibited_commodities: vec!["explosives".to_string()],
        };
        let allowed = ltl_evaluate_commodity_restrictions(&profile, &approved)
            .expect("approved carrier evaluates");
        assert!(!allowed.blocked);
        assert_eq!(
            allowed.plain_reason,
            "Carrier Approved accepts Lithium Batteries."
        );
    }

    #[test]
    fn ltl_insurance_liability_limits_track_exposure_approval_and_decision_history() {
        assert_eq!(
            ltl_order_insurance_liability_route(":order_id"),
            "/api/ltl/orders/:order_id/insurance-liability"
        );
        assert_eq!(
            ltl_order_insurance_liability_approval_route(":order_id"),
            "/api/ltl/orders/:order_id/insurance-liability/approval"
        );

        let request = LtlInsuranceLiabilityInput {
            order_id: "ltl-101".to_string(),
            declared_value_cents: 1_500_000,
            carrier_liability_cents: 500_000,
            excess_insurance_cents: 250_000,
            high_value_threshold_cents: 1_000_000,
            approval_state: "pending".to_string(),
            approved_by: "".to_string(),
            decision_note: "Customer requested limited excess coverage".to_string(),
            actor: "risk@saber.example".to_string(),
        };
        let review = ltl_create_insurance_liability_review(&request)
            .expect("insurance liability review validates");
        assert_eq!(review.review_id, "ltl-101-insurance-liability");
        assert_eq!(review.declared_value_cents, 1_500_000);
        assert_eq!(review.carrier_liability_cents, 500_000);
        assert_eq!(review.excess_insurance_cents, 250_000);
        assert_eq!(review.claim_exposure_cents, 750_000);
        assert!(review.high_value);
        assert!(review.underinsured);
        assert!(review.approval_required);
        assert_eq!(review.release_state, "approval_required");
        assert_eq!(review.decision_history.len(), 1);
        assert_eq!(review.decision_history[0].decision, "pending");

        let approved = ltl_record_insurance_liability_decision(
            &review,
            "approved",
            "risk-manager@saber.example",
            "Approved limited exposure with customer consent",
        )
        .expect("insurance approval validates");
        assert_eq!(approved.approval_state, "approved");
        assert_eq!(
            approved.approved_by.as_deref(),
            Some("risk-manager@saber.example")
        );
        assert_eq!(approved.release_state, "insurance_clear");
        assert_eq!(approved.decision_history.len(), 2);
        assert_eq!(
            ltl_insurance_liability_audit_event(&approved, "approval", "risk-manager@saber.example"),
            "ltl_insurance_liability_approval:ltl-101-insurance-liability:ltl-101:1500000:750000:approved:risk-manager@saber.example"
        );

        let fully_covered = LtlInsuranceLiabilityInput {
            declared_value_cents: 400_000,
            carrier_liability_cents: 500_000,
            excess_insurance_cents: 0,
            high_value_threshold_cents: 1_000_000,
            approval_state: "approved".to_string(),
            approved_by: "risk@saber.example".to_string(),
            decision_note: "Carrier liability covers declared value".to_string(),
            ..request.clone()
        };
        let clear = ltl_create_insurance_liability_review(&fully_covered)
            .expect("covered shipment validates");
        assert_eq!(clear.claim_exposure_cents, 0);
        assert!(!clear.high_value);
        assert!(!clear.underinsured);
        assert!(!clear.approval_required);
        assert_eq!(clear.release_state, "insurance_clear");

        let missing_note = LtlInsuranceLiabilityInput {
            decision_note: " ".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_create_insurance_liability_review(&missing_note),
            Err("ltl_insurance_liability_decision_note_required")
        );

        let invalid_amount = LtlInsuranceLiabilityInput {
            declared_value_cents: -1,
            ..request.clone()
        };
        assert_eq!(
            ltl_create_insurance_liability_review(&invalid_amount),
            Err("ltl_insurance_liability_amount_invalid")
        );

        assert_eq!(
            ltl_record_insurance_liability_decision(&review, "approved", " ", "Approved"),
            Err("ltl_insurance_liability_approver_required")
        );
        assert_eq!(
            ltl_record_insurance_liability_decision(
                &review,
                "deferred",
                "risk@saber.example",
                "Review"
            ),
            Err("ltl_insurance_liability_approval_state_invalid")
        );
    }

    #[test]
    fn ltl_high_value_controls_gate_tender_with_approval_insurance_carrier_and_documents() {
        assert_eq!(
            ltl_order_high_value_controls_route(":order_id"),
            "/api/ltl/orders/:order_id/high-value-controls"
        );
        assert_eq!(
            ltl_order_high_value_controls_approval_route(":order_id"),
            "/api/ltl/orders/:order_id/high-value-controls/approval"
        );

        let insurance = ltl_create_insurance_liability_review(&LtlInsuranceLiabilityInput {
            order_id: "ltl-400".to_string(),
            declared_value_cents: 2_000_000,
            carrier_liability_cents: 1_000_000,
            excess_insurance_cents: 1_000_000,
            high_value_threshold_cents: 1_000_000,
            approval_state: "approved".to_string(),
            approved_by: "risk-manager@saber.example".to_string(),
            decision_note: "Approved high-value coverage and release".to_string(),
            actor: "risk@saber.example".to_string(),
        })
        .expect("insurance review validates");
        let request = LtlHighValueControlInput {
            order_id: "ltl-400".to_string(),
            declared_value_cents: 2_000_000,
            high_value_threshold_cents: 1_000_000,
            approval_state: "approved".to_string(),
            approved_by: "risk-manager@saber.example".to_string(),
            insurance_review: Some(insurance.clone()),
            carrier: "Secure Carrier".to_string(),
            carrier_supports_high_value: true,
            required_document_ids: vec![
                "doc-insurance-cert".to_string(),
                "doc-customer-approval".to_string(),
            ],
            actor: "ops@saber.example".to_string(),
        };

        let state =
            ltl_evaluate_high_value_controls(&request).expect("high-value controls validate");
        assert!(state.high_value);
        assert!(state.approval_complete);
        assert!(state.insurance_review_complete);
        assert!(state.carrier_eligible);
        assert!(state.documentation_complete);
        assert!(state.can_tender);
        assert_eq!(state.release_state, "high_value_clear");
        assert!(state.blockers.is_empty());
        assert_eq!(state.liability_exposure_cents, 0);
        assert_eq!(
            ltl_high_value_controls_audit_event(&state, "evaluate"),
            "ltl_high_value_evaluate:ltl-400:2000000:0:high_value_clear:ops@saber.example"
        );

        let pending_approval = LtlHighValueControlInput {
            approval_state: "pending".to_string(),
            approved_by: "".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_evaluate_high_value_controls(&pending_approval)
                .expect("missing approval returns blocked state")
                .blockers,
            vec!["high_value_approval_required"]
        );

        let missing_docs = LtlHighValueControlInput {
            required_document_ids: Vec::new(),
            ..request.clone()
        };
        assert_eq!(
            ltl_evaluate_high_value_controls(&missing_docs)
                .expect("missing docs returns blocked state")
                .blockers,
            vec!["high_value_documentation_required"]
        );

        let incompatible_carrier = LtlHighValueControlInput {
            carrier_supports_high_value: false,
            ..request.clone()
        };
        assert_eq!(
            ltl_evaluate_high_value_controls(&incompatible_carrier)
                .expect("carrier incompatibility returns blocked state")
                .blockers,
            vec!["high_value_carrier_ineligible"]
        );

        let invalid_value = LtlHighValueControlInput {
            declared_value_cents: -1,
            ..request
        };
        assert_eq!(
            ltl_evaluate_high_value_controls(&invalid_value),
            Err("ltl_high_value_amount_invalid")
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
    fn ltl_provider_depth_connects_rating_tender_tracking_health_retry_and_manual_fallback() {
        assert_eq!(
            ltl_order_provider_health_route(":order_id"),
            "/api/ltl/orders/:order_id/providers/health"
        );
        assert_eq!(
            ltl_order_provider_retry_queue_route(":order_id"),
            "/api/ltl/orders/:order_id/providers/retry-queue"
        );

        let credentials = LtlCarrierCredentialInput {
            order_id: "ltl-101".to_string(),
            carrier: "Carrier A".to_string(),
            account_number: "ACCT-100".to_string(),
            scac: "CARA".to_string(),
            api_credentials_present: true,
            billing_account: "BILL-100".to_string(),
            tender_capable: true,
            last_validated_at: "2026-06-01T12:00:00Z".to_string(),
            actor: "integrations@saber.example".to_string(),
        };
        let request = LtlProviderWorkflowRequest {
            order_id: "ltl-101".to_string(),
            company_scope: "Saber Logistics".to_string(),
            provider: "Carrier API".to_string(),
            carrier: "Carrier A".to_string(),
            rating_provider_state: "available".to_string(),
            tender_provider_state: "accepted".to_string(),
            tracking_provider_state: "available".to_string(),
            provider_health_state: "healthy".to_string(),
            credential_health: ltl_validate_carrier_credentials(&credentials)
                .expect("credentials validate"),
            provider_reference: "prov-req-101".to_string(),
            raw_payload_reference: "raw-json-secret".to_string(),
            actor: "integrations@saber.example".to_string(),
            idempotency_key: "provider-ltl-101-v1".to_string(),
            csrf_token: "ltl-orders.v1".to_string(),
        };

        let connected =
            ltl_connect_provider_workflow(&request, &["ltl.orders.integrations"], &[])
                .expect("provider workflow should connect");
        assert_eq!(connected.workflow_state, "provider_connected");
        assert_eq!(connected.rating_route, "/api/ltl/orders/rates");
        assert_eq!(connected.tender_route, "/api/ltl/orders/ltl-101/tenders");
        assert_eq!(
            connected.tracking_route,
            "/api/ltl/orders/ltl-101/tracking-events"
        );
        assert_eq!(
            connected.credential_route,
            "/api/ltl/orders/ltl-101/carrier-credentials/validate"
        );
        assert_eq!(
            connected.health_route,
            "/api/ltl/orders/ltl-101/providers/health"
        );
        assert_eq!(
            connected.retry_route,
            "/api/ltl/orders/ltl-101/providers/retry-queue"
        );
        assert_eq!(connected.manual_fallback_available, false);
        assert_eq!(connected.retry_required, false);
        assert_eq!(connected.provider_payload_redaction, "[redacted]");
        assert_eq!(
            connected.safe_operator_copy,
            "Provider connected. Rating, tendering, and tracking are available."
        );
        assert_eq!(
            connected.audit_references,
            vec!["provider_connected:integrations@saber.example:provider-ltl-101-v1"]
        );
        assert_eq!(
            ltl_provider_workflow_audit_event(&connected, "connect"),
            "ltl_provider_workflow_connect:ltl-101:Saber Logistics:Carrier API:provider_connected:0:integrations@saber.example"
        );

        let unavailable = ltl_connect_provider_workflow(
            &LtlProviderWorkflowRequest {
                provider_health_state: "degraded".to_string(),
                rating_provider_state: "unavailable".to_string(),
                tender_provider_state: "queued".to_string(),
                tracking_provider_state: "unavailable".to_string(),
                idempotency_key: "provider-ltl-101-degraded-v1".to_string(),
                ..request.clone()
            },
            &["ltl.orders.integrations"],
            &[],
        )
        .expect("degraded provider returns fallback workflow");
        assert_eq!(unavailable.workflow_state, "manual_fallback");
        assert!(unavailable.manual_fallback_available);
        assert!(unavailable.retry_required);
        assert_eq!(
            unavailable.blockers,
            vec![
                "provider_health_degraded",
                "rating_provider_unavailable",
                "tracking_provider_unavailable"
            ]
        );
        assert_eq!(
            unavailable.safe_operator_copy,
            "Provider is degraded. Use manual rating, tendering, and tracking fallback while retry stays queued."
        );

        let invalid_credentials = ltl_connect_provider_workflow(
            &LtlProviderWorkflowRequest {
                credential_health: ltl_validate_carrier_credentials(&LtlCarrierCredentialInput {
                    api_credentials_present: false,
                    ..credentials
                })
                .expect("invalid credential health is returned"),
                idempotency_key: "provider-ltl-101-invalid-credentials-v1".to_string(),
                ..request.clone()
            },
            &["ltl.orders.integrations"],
            &[],
        )
        .expect("credential failure should produce blocked workflow");
        assert_eq!(invalid_credentials.workflow_state, "credential_blocked");
        assert_eq!(
            invalid_credentials.blockers,
            vec!["api_credentials_missing"]
        );
        assert!(invalid_credentials.manual_fallback_available);

        assert_eq!(
            ltl_connect_provider_workflow(&request, &["ltl.orders.view"], &[]).unwrap_err(),
            "ltl_provider_workflow_not_permitted"
        );
        assert_eq!(
            ltl_connect_provider_workflow(
                &request,
                &["ltl.orders.integrations"],
                &["provider-ltl-101-v1".to_string()],
            )
            .unwrap_err(),
            "ltl_provider_workflow_idempotency_conflict"
        );
    }

    #[test]
    fn ltl_customer_visibility_contract_redacts_internal_fields_across_payloads_exports_notifications_and_documents(
    ) {
        assert_eq!(
            ltl_order_customer_visibility_route(":order_id"),
            "/api/ltl/orders/:order_id/customer-visibility"
        );

        let order = LtlOrderApiRow {
            id: "ltl-101".to_string(),
            order_number: "LTL-1001".to_string(),
            load_number: Some("LOAD-1001".to_string()),
            customer_name: "Acme Foods".to_string(),
            shipper_name: "Acme Dallas".to_string(),
            consignee_name: "Market Atlanta".to_string(),
            carrier_name: Some("Carrier One".to_string()),
            pro_number: Some("PRO-1001".to_string()),
            bol_number: Some("BOL-1001".to_string()),
            po_number: Some("PO-1001".to_string()),
            origin_name: "Acme Dallas Dock".to_string(),
            origin_city: Some("Dallas".to_string()),
            origin_state: Some("TX".to_string()),
            destination_name: "Market Atlanta DC".to_string(),
            destination_city: Some("Atlanta".to_string()),
            destination_state: Some("GA".to_string()),
            pickup_at: Some("2026-07-08T14:00:00Z".to_string()),
            delivery_eta_at: Some("2026-07-10T18:00:00Z".to_string()),
            status: "in_transit".to_string(),
            exception_state: "watch".to_string(),
            billing_state: "billing_hold".to_string(),
            total_pieces: 8,
            total_weight_lbs: "4200".to_string(),
            total_pallets: 4,
            freight_summary: Some("4 pallets, class 70".to_string()),
            updated_at: "2026-07-08T16:00:00Z".to_string(),
        };
        let tracking = vec![LtlTrackingEvent {
            status: "pickup".to_string(),
            label: "Picked up".to_string(),
            source: "provider_api".to_string(),
            occurred_at: "2026-07-08T14:05:00Z".to_string(),
            location: "Dallas, TX".to_string(),
            carrier: "Carrier One".to_string(),
            carrier_event_id: Some("carrier-event-1".to_string()),
            provider_event_id: Some("raw-provider-event-1".to_string()),
            note: "Driver arrived at terminal".to_string(),
        }];
        let documents = vec![
            LtlManagedDocument {
                document_id: "bol-101".to_string(),
                document_type: "bol".to_string(),
                label: "Bill of lading".to_string(),
                scan_state: "clean".to_string(),
                permission: "customer_visible".to_string(),
                source: "generated".to_string(),
                uploaded_by: "operator@saber.example".to_string(),
                uploaded_at: "2026-07-08T13:00:00Z".to_string(),
                release_state: "released".to_string(),
            },
            LtlManagedDocument {
                document_id: "audit-101".to_string(),
                document_type: "internal_audit".to_string(),
                label: "Internal audit".to_string(),
                scan_state: "clean".to_string(),
                permission: "internal_only".to_string(),
                source: "system".to_string(),
                uploaded_by: "auditor@saber.example".to_string(),
                uploaded_at: "2026-07-08T13:30:00Z".to_string(),
                release_state: "restricted".to_string(),
            },
        ];
        let appointment = LtlDeliveryAppointment {
            appointment_id: "appt-101".to_string(),
            order_id: "ltl-101".to_string(),
            appointment_date: "2026-07-10".to_string(),
            appointment_window: "08:00-12:00".to_string(),
            contact: "private dock contact".to_string(),
            status: "confirmed".to_string(),
            confirmation_number: Some("CONF-101".to_string()),
            missed_reason: None,
            actor: "operator@saber.example".to_string(),
            updated_at: "2026-07-08T15:00:00Z".to_string(),
            history: vec![],
        };
        let exception = LtlException {
            exception_id: "exception-101".to_string(),
            order_id: "ltl-101".to_string(),
            company_scope: "Saber Logistics".to_string(),
            exception_type: "carrier_delay".to_string(),
            label: "Carrier delay".to_string(),
            owner: "internal-owner@saber.example".to_string(),
            reason: "Carrier departed terminal late".to_string(),
            severity: "medium".to_string(),
            carrier: "Carrier One".to_string(),
            source_event_id: Some("raw-provider-event-1".to_string()),
            document_ids: vec!["audit-101".to_string()],
            next_action: "Confirm delivery ETA".to_string(),
            due_at: "2026-07-09T16:00:00Z".to_string(),
            state: "open".to_string(),
            created_at: "2026-07-08T15:30:00Z".to_string(),
            actor: "operator@saber.example".to_string(),
            route: "/api/ltl/orders/ltl-101/exceptions".to_string(),
            audit_state: "audit_required".to_string(),
            customer_visible_summary: "Carrier delay is open. Next action: Confirm delivery ETA.".to_string(),
            internal_note_redacted: "[redacted]".to_string(),
            provider_payload_redacted: "[redacted]".to_string(),
            escalated_to: None,
            escalated_reason: None,
            escalated_at: None,
            escalation_owner: None,
            resolution: None,
            resolved_by: None,
            resolved_at: None,
            audit_references: vec!["audit-secret".to_string()],
        };
        let billing = LtlBillingReadinessState {
            order_id: "ltl-101".to_string(),
            state: "billing_hold".to_string(),
            can_handoff: false,
            blockers: vec!["pod_missing".to_string(), "carrier_invoice_missing".to_string()],
        };
        let request = LtlCustomerVisibilityRequest {
            order_id: "ltl-101".to_string(),
            company_scope: "Saber Logistics".to_string(),
            customer: "Acme Foods".to_string(),
            actor: "customer-success@saber.example".to_string(),
            consumer: "customer_portal".to_string(),
            order,
            tracking_events: tracking,
            documents,
            appointments: vec![appointment],
            exceptions: vec![exception],
            billing_readiness: Some(billing),
            notification_body: "ETA changed. Internal margin note: do not show.".to_string(),
            export_format: "csv".to_string(),
        };

        let contract = ltl_customer_visibility_contract(&request, &["ltl.orders.customer_visibility"])
            .expect("visibility contract should validate");
        assert_eq!(contract.route, "/api/ltl/orders/ltl-101/customer-visibility");
        assert_eq!(
            contract.allowlisted_fields,
            vec![
                "order_number",
                "load_number",
                "customer_name",
                "shipper_name",
                "consignee_name",
                "carrier_name",
                "pro_number",
                "bol_number",
                "po_number",
                "origin_city_state",
                "destination_city_state",
                "pickup_at",
                "delivery_eta_at",
                "status",
                "exception_state",
                "freight_summary",
                "tracking_events",
                "customer_documents",
                "appointments",
                "customer_exception_summary",
                "billing_readiness_state"
            ]
            .into_iter()
            .map(str::to_string)
            .collect::<Vec<_>>()
        );
        assert_eq!(
            contract.denied_fields,
            vec![
                "internal_notes",
                "exact_cost",
                "margin",
                "private_contacts",
                "audit_internals",
                "override_details",
                "raw_provider_payloads",
                "restricted_carrier_details",
                "billing_blocker_codes",
                "document_scan_internals",
                "provider_event_ids",
                "appointment_contact_details"
            ]
            .into_iter()
            .map(str::to_string)
            .collect::<Vec<_>>()
        );
        assert_eq!(contract.customer_payload.get("order_number").unwrap(), "LTL-1001");
        assert_eq!(contract.customer_payload.get("origin").unwrap(), "Dallas, TX");
        assert_eq!(contract.customer_payload.get("destination").unwrap(), "Atlanta, GA");
        assert_eq!(contract.customer_payload.get("tracking_event_count").unwrap(), "1");
        assert_eq!(contract.customer_payload.get("document_count").unwrap(), "1");
        assert_eq!(
            contract.customer_payload.get("exception_summary").unwrap(),
            "Carrier delay is open. Next action: Confirm delivery ETA."
        );
        assert_eq!(contract.customer_payload.get("billing_readiness").unwrap(), "billing_hold");
        assert!(!contract.customer_payload.contains_key("margin"));
        assert!(!contract.customer_payload.contains_key("private_contacts"));
        assert!(!contract.customer_payload.contains_key("provider_event_id"));
        assert_eq!(
            contract.export_redacted_fields,
            vec![
                "internal_notes",
                "exact_cost",
                "margin",
                "private_contacts",
                "audit_internals",
                "override_details",
                "raw_provider_payloads",
                "restricted_carrier_details",
                "billing_blocker_codes",
                "document_scan_internals",
                "provider_event_ids",
                "appointment_contact_details"
            ]
            .into_iter()
            .map(str::to_string)
            .collect::<Vec<_>>()
        );
        assert_eq!(
            contract.notification_redaction,
            "customer-visible template content only; internal notes, margin, cost, provider payloads, contacts, and audit fields removed"
        );
        assert_eq!(contract.document_ids_visible, vec!["bol-101"]);
        assert_eq!(contract.audit_state, "audit_required");
        assert_eq!(
            ltl_customer_visibility_audit_event(&contract),
            "ltl_customer_visibility:ltl-101:Saber Logistics:Acme Foods:customer_portal:1:1:1:1"
        );

        assert_eq!(
            ltl_customer_visibility_contract(&request, &["ltl.orders.view"]).unwrap_err(),
            "ltl_customer_visibility_not_permitted"
        );
        assert_eq!(
            ltl_customer_visibility_contract(
                &LtlCustomerVisibilityRequest {
                    company_scope: "Other Company".to_string(),
                    ..request.clone()
                },
                &["ltl.orders.customer_visibility"],
            )
            .unwrap_err(),
            "ltl_customer_visibility_cross_company_forbidden"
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
    fn ltl_label_format_support_preserves_metadata_generated_links_and_regeneration() {
        assert_eq!(
            ltl_order_labels_route(":order_id"),
            "/api/ltl/orders/:order_id/labels"
        );
        assert_eq!(
            ltl_order_label_regeneration_route(":order_id", ":label_id"),
            "/api/ltl/orders/:order_id/labels/:label_id/regenerate"
        );
        assert_eq!(
            ltl_supported_label_formats()
                .iter()
                .map(|format| format.code.as_str())
                .collect::<Vec<_>>(),
            vec!["4x6", "8.5x11", "pallet", "carton", "carrier_specific"]
        );

        let request = LtlLabelFormatRequest {
            order_id: "ltl-100".to_string(),
            carrier: "Carrier A".to_string(),
            pro_number: "PRO-CONF-123".to_string(),
            format: "carrier_specific".to_string(),
            label_scope: "carton".to_string(),
            piece_id: Some("CTN-01".to_string()),
            carrier_template_id: Some("CARA-ZPL-4X6".to_string()),
            generated_document_link: "/api/ltl/orders/ltl-100/documents/label-1".to_string(),
            actor: "docs@saber.example".to_string(),
            generated_at: "2026-06-01T15:00:00Z".to_string(),
        };
        let label = ltl_generate_label_with_format(&request).expect("label format validates");
        assert_eq!(label.label_id, "ltl-100-label-carrier_specific-CTN-01-1");
        assert_eq!(label.format, "carrier_specific");
        assert_eq!(label.label_scope, "carton");
        assert_eq!(label.piece_id.as_deref(), Some("CTN-01"));
        assert_eq!(label.carrier_template_id.as_deref(), Some("CARA-ZPL-4X6"));
        assert_eq!(
            label.generated_document_link,
            "/api/ltl/orders/ltl-100/documents/label-1"
        );
        assert_eq!(
            label.metadata,
            vec!["carrier=Carrier A", "pro=PRO-CONF-123"]
        );
        assert_eq!(
            ltl_label_format_audit_event(&label, "generate", "docs@saber.example"),
            "ltl_label_generate:ltl-100:ltl-100-label-carrier_specific-CTN-01-1:carrier_specific:carton:docs@saber.example"
        );

        let regenerated =
            ltl_regenerate_label_format(&label, "docs@saber.example", "2026-06-01T16:00:00Z");
        assert_eq!(regenerated.generation_count, 2);
        assert_eq!(
            regenerated.regenerated_from.as_deref(),
            Some(label.label_id.as_str())
        );
        assert_eq!(
            regenerated.generated_document_link,
            "/api/ltl/orders/ltl-100/documents/label-1"
        );

        let invalid_format = LtlLabelFormatRequest {
            format: "thermal_magic".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_generate_label_with_format(&invalid_format),
            Err("ltl_label_format_invalid")
        );

        let missing_template = LtlLabelFormatRequest {
            carrier_template_id: None,
            ..request
        };
        assert_eq!(
            ltl_generate_label_with_format(&missing_template),
            Err("ltl_label_carrier_template_required")
        );
    }

    #[test]
    fn ltl_multi_piece_label_management_generates_regenerates_voids_reprints_and_audits() {
        assert_eq!(
            ltl_order_label_void_route(":order_id", ":label_id"),
            "/api/ltl/orders/:order_id/labels/:label_id/void"
        );
        assert_eq!(
            ltl_order_label_reprint_route(":order_id", ":label_id"),
            "/api/ltl/orders/:order_id/labels/:label_id/reprint"
        );

        let requests = vec![
            LtlLabelFormatRequest {
                order_id: "ltl-100".to_string(),
                carrier: "Carrier A".to_string(),
                pro_number: "PRO-CONF-123".to_string(),
                format: "4x6".to_string(),
                label_scope: "carton".to_string(),
                piece_id: Some("CTN-01".to_string()),
                carrier_template_id: None,
                generated_document_link: "/api/ltl/orders/ltl-100/documents/label-ctn-01"
                    .to_string(),
                actor: "docs@saber.example".to_string(),
                generated_at: "2026-06-01T15:00:00Z".to_string(),
            },
            LtlLabelFormatRequest {
                piece_id: Some("CTN-02".to_string()),
                generated_document_link: "/api/ltl/orders/ltl-100/documents/label-ctn-02"
                    .to_string(),
                ..Default::default()
            },
        ];
        let labels =
            ltl_generate_multi_piece_labels(&requests).expect("multi-piece labels validate");
        assert_eq!(labels.len(), 2);
        assert_eq!(
            labels
                .iter()
                .map(|label| (
                    label.label_id.as_str(),
                    label.piece_id.as_deref(),
                    label.format.as_str(),
                    label.label_state.as_str(),
                    label.actor.as_str(),
                    label.last_action_at.as_str(),
                ))
                .collect::<Vec<_>>(),
            vec![
                (
                    "ltl-100-label-4x6-CTN-01-1",
                    Some("CTN-01"),
                    "4x6",
                    "generated",
                    "docs@saber.example",
                    "2026-06-01T15:00:00Z",
                ),
                (
                    "ltl-100-label-4x6-CTN-02-1",
                    Some("CTN-02"),
                    "4x6",
                    "generated",
                    "docs@saber.example",
                    "2026-06-01T15:00:00Z",
                ),
            ]
        );

        let regenerated = ltl_label_lifecycle_action(
            &labels[0],
            "regenerate",
            "docs@saber.example",
            "2026-06-01T16:00:00Z",
        )
        .expect("label regenerate validates");
        assert_eq!(regenerated.label_state, "regenerated");
        assert_eq!(regenerated.generation_count, 2);
        assert_eq!(
            regenerated.regenerated_from.as_deref(),
            Some("ltl-100-label-4x6-CTN-01-1")
        );

        let reprinted = ltl_label_lifecycle_action(
            &regenerated,
            "reprint",
            "docs@saber.example",
            "2026-06-01T16:15:00Z",
        )
        .expect("label reprint validates");
        assert_eq!(reprinted.label_state, "reprinted");
        assert_eq!(reprinted.reprint_count, 1);
        assert_eq!(reprinted.generation_count, 2);
        assert_eq!(
            ltl_label_lifecycle_audit_event(&reprinted, "reprint"),
            "ltl_label_reprint:ltl-100:ltl-100-label-4x6-CTN-01-2:CTN-01:4x6:docs@saber.example:2026-06-01T16:15:00Z"
        );

        let voided = ltl_label_lifecycle_action(
            &reprinted,
            "void",
            "docs@saber.example",
            "2026-06-01T16:30:00Z",
        )
        .expect("label void validates");
        assert_eq!(voided.label_state, "voided");
        assert_eq!(voided.voided_by.as_deref(), Some("docs@saber.example"));
        assert_eq!(voided.voided_at.as_deref(), Some("2026-06-01T16:30:00Z"));
        assert!(!ltl_label_can_reprint(&voided));
        assert_eq!(
            ltl_label_lifecycle_action(
                &voided,
                "reprint",
                "docs@saber.example",
                "2026-06-01T16:45:00Z"
            ),
            Err("ltl_label_reprint_voided")
        );
    }

    #[test]
    fn ltl_pallet_carton_hierarchy_preserves_totals_labels_and_validates_freight_lines() {
        assert_eq!(
            ltl_order_freight_hierarchy_route(":order_id"),
            "/api/ltl/orders/:order_id/freight-hierarchy"
        );

        let freight_lines = vec![LtlFreightLineItem {
            pieces: "6".to_string(),
            package_type: "carton".to_string(),
            weight: "300".to_string(),
            length: "20".to_string(),
            width: "16".to_string(),
            height: "12".to_string(),
            nmfc: "123456".to_string(),
            freight_class: "70".to_string(),
            commodity: "Fixtures".to_string(),
            stackable: false,
            hazardous: false,
            temperature: false,
        }];
        let hierarchy = LtlFreightHierarchyInput {
            order_id: "ltl-100".to_string(),
            handling_units: vec![
                LtlFreightHierarchyUnit {
                    unit_id: "PAL-01".to_string(),
                    unit_type: "pallet".to_string(),
                    parent_id: None,
                    piece_count: 4,
                    weight_lbs: 200,
                    length_in: 48,
                    width_in: 40,
                    height_in: 54,
                    label_ids: vec!["label-pal-01".to_string()],
                },
                LtlFreightHierarchyUnit {
                    unit_id: "CTN-01".to_string(),
                    unit_type: "carton".to_string(),
                    parent_id: Some("PAL-01".to_string()),
                    piece_count: 2,
                    weight_lbs: 100,
                    length_in: 20,
                    width_in: 16,
                    height_in: 12,
                    label_ids: vec!["label-ctn-01".to_string()],
                },
                LtlFreightHierarchyUnit {
                    unit_id: "CTN-02".to_string(),
                    unit_type: "carton".to_string(),
                    parent_id: Some("PAL-01".to_string()),
                    piece_count: 2,
                    weight_lbs: 100,
                    length_in: 20,
                    width_in: 16,
                    height_in: 12,
                    label_ids: vec!["label-ctn-02".to_string()],
                },
                LtlFreightHierarchyUnit {
                    unit_id: "PCS-01".to_string(),
                    unit_type: "piece".to_string(),
                    parent_id: None,
                    piece_count: 2,
                    weight_lbs: 100,
                    length_in: 18,
                    width_in: 12,
                    height_in: 10,
                    label_ids: vec!["label-pcs-01".to_string()],
                },
            ],
            freight_lines: freight_lines.clone(),
            actor: "ops@saber.example".to_string(),
        };
        let state = ltl_validate_freight_hierarchy(&hierarchy).expect("hierarchy validates");
        assert_eq!(state.total_pieces, 6);
        assert_eq!(state.total_weight_lbs, 300);
        assert_eq!(state.freight_line_pieces, 6);
        assert_eq!(state.freight_line_weight_lbs, 300);
        assert_eq!(state.validation_state, "valid");
        assert!(state.blockers.is_empty());
        assert_eq!(
            state.label_ids,
            vec![
                "label-pal-01",
                "label-ctn-01",
                "label-ctn-02",
                "label-pcs-01"
            ]
        );
        assert_eq!(
            ltl_freight_hierarchy_audit_event(&state, "validate"),
            "ltl_freight_hierarchy_validate:ltl-100:4:6:300:valid:ops@saber.example"
        );

        let mismatched = LtlFreightHierarchyInput {
            freight_lines: vec![LtlFreightLineItem {
                pieces: "5".to_string(),
                ..freight_lines[0].clone()
            }],
            ..hierarchy.clone()
        };
        assert_eq!(
            ltl_validate_freight_hierarchy(&mismatched)
                .expect("mismatch returns blocked state")
                .blockers,
            vec!["freight_hierarchy_piece_total_mismatch"]
        );

        let invalid_parent = LtlFreightHierarchyInput {
            handling_units: vec![LtlFreightHierarchyUnit {
                parent_id: Some("MISSING-PALLET".to_string()),
                ..hierarchy.handling_units[1].clone()
            }],
            ..hierarchy
        };
        assert_eq!(
            ltl_validate_freight_hierarchy(&invalid_parent),
            Err("ltl_freight_hierarchy_parent_missing")
        );
    }

    #[test]
    fn ltl_hazmat_documentation_captures_required_fields_and_blocks_incompatible_carriers() {
        assert_eq!(
            ltl_order_hazmat_documents_route(":order_id"),
            "/api/ltl/orders/:order_id/hazmat-documents"
        );
        assert_eq!(
            ltl_order_hazmat_validation_route(":order_id"),
            "/api/ltl/orders/:order_id/hazmat-documents/validate"
        );

        let freight_lines = vec![LtlFreightLineItem {
            pieces: "2".to_string(),
            package_type: "drum".to_string(),
            weight: "450".to_string(),
            length: "24".to_string(),
            width: "24".to_string(),
            height: "36".to_string(),
            nmfc: "456789".to_string(),
            freight_class: "85".to_string(),
            commodity: "Flammable adhesive".to_string(),
            stackable: false,
            hazardous: true,
            temperature: false,
        }];
        let request = LtlHazmatDocumentationInput {
            order_id: "ltl-200".to_string(),
            un_number: "UN1133".to_string(),
            packing_group: "II".to_string(),
            hazard_class: "3".to_string(),
            emergency_contact: "CHEMTREC 800-424-9300".to_string(),
            sds_document_id: "doc-sds-1133".to_string(),
            hazmat_document_ids: vec!["doc-hazmat-declaration-1".to_string()],
            freight_lines: freight_lines.clone(),
            carrier: "Hazmat Carrier".to_string(),
            carrier_supports_hazmat: true,
            actor: "ops@saber.example".to_string(),
        };

        let state =
            ltl_validate_hazmat_documentation(&request).expect("hazmat documentation validates");
        assert!(state.hazmat_required);
        assert!(state.documentation_complete);
        assert!(state.carrier_compatible);
        assert_eq!(state.validation_state, "valid");
        assert!(state.blockers.is_empty());
        assert_eq!(state.required_documents, vec!["sds", "hazmat_declaration"]);
        assert_eq!(
            ltl_hazmat_documentation_audit_event(&state, "validate"),
            "ltl_hazmat_validate:ltl-200:UN1133:3:II:valid:ops@saber.example"
        );

        let missing_documents = LtlHazmatDocumentationInput {
            sds_document_id: " ".to_string(),
            hazmat_document_ids: Vec::new(),
            ..request.clone()
        };
        assert_eq!(
            ltl_validate_hazmat_documentation(&missing_documents)
                .expect("missing documents returns blocked state")
                .blockers,
            vec!["hazmat_sds_required", "hazmat_document_required"]
        );

        let incompatible_carrier = LtlHazmatDocumentationInput {
            carrier_supports_hazmat: false,
            ..request.clone()
        };
        assert_eq!(
            ltl_validate_hazmat_documentation(&incompatible_carrier)
                .expect("carrier incompatibility returns blocked state")
                .blockers,
            vec!["hazmat_carrier_incompatible"]
        );

        let missing_un = LtlHazmatDocumentationInput {
            un_number: " ".to_string(),
            ..request
        };
        assert_eq!(
            ltl_validate_hazmat_documentation(&missing_un),
            Err("ltl_hazmat_un_number_required")
        );
    }

    #[test]
    fn ltl_temperature_protection_applies_seasonal_rules_and_carrier_eligibility() {
        assert_eq!(
            ltl_order_temperature_protection_route(":order_id"),
            "/api/ltl/orders/:order_id/temperature-protection"
        );
        assert_eq!(
            ltl_order_temperature_protection_validation_route(":order_id"),
            "/api/ltl/orders/:order_id/temperature-protection/validate"
        );

        let request = LtlTemperatureProtectionInput {
            order_id: "ltl-300".to_string(),
            pickup_date: "2026-01-15".to_string(),
            delivery_date: "2026-01-17".to_string(),
            freeze_protection: true,
            protect_from_heat: false,
            reefer_required: false,
            controlled_temperature_required: true,
            min_temp_f: Some(35),
            max_temp_f: Some(45),
            seasonal_rule: "winter_freeze".to_string(),
            carrier: "Temp Safe Carrier".to_string(),
            carrier_supports_temperature_control: true,
            freight_lines: vec![LtlFreightLineItem {
                pieces: "3".to_string(),
                package_type: "pallet".to_string(),
                weight: "900".to_string(),
                length: "48".to_string(),
                width: "40".to_string(),
                height: "48".to_string(),
                nmfc: "234567".to_string(),
                freight_class: "70".to_string(),
                commodity: "Latex paint".to_string(),
                stackable: false,
                hazardous: false,
                temperature: true,
            }],
            actor: "ops@saber.example".to_string(),
        };

        let state = ltl_validate_temperature_protection(&request)
            .expect("temperature protection validates");
        assert!(state.temperature_required);
        assert_eq!(state.rating_state, "temperature_protected");
        assert!(state.carrier_eligible);
        assert_eq!(state.validation_state, "valid");
        assert!(state.blockers.is_empty());
        assert_eq!(state.applied_rules, vec!["winter_freeze"]);
        assert_eq!(
            ltl_temperature_protection_audit_event(&state, "validate"),
            "ltl_temperature_validate:ltl-300:winter_freeze:temperature_protected:valid:ops@saber.example"
        );

        let incompatible_carrier = LtlTemperatureProtectionInput {
            carrier_supports_temperature_control: false,
            ..request.clone()
        };
        assert_eq!(
            ltl_validate_temperature_protection(&incompatible_carrier)
                .expect("carrier incompatibility returns blocked state")
                .blockers,
            vec!["temperature_carrier_incompatible"]
        );

        let missing_range = LtlTemperatureProtectionInput {
            min_temp_f: None,
            max_temp_f: None,
            ..request.clone()
        };
        assert_eq!(
            ltl_validate_temperature_protection(&missing_range)
                .expect("missing range returns blocked state")
                .blockers,
            vec!["temperature_range_required"]
        );

        let invalid_rule = LtlTemperatureProtectionInput {
            seasonal_rule: "monsoon".to_string(),
            ..request
        };
        assert_eq!(
            ltl_validate_temperature_protection(&invalid_rule),
            Err("ltl_temperature_seasonal_rule_invalid")
        );
    }

    #[test]
    fn ltl_freeze_heat_embargo_blocks_incompatible_lanes_and_audits_overrides() {
        assert_eq!(
            ltl_order_temperature_embargoes_route(":order_id"),
            "/api/ltl/orders/:order_id/temperature-embargoes"
        );
        assert_eq!(
            ltl_order_temperature_embargo_override_route(":order_id", ":embargo_id"),
            "/api/ltl/orders/:order_id/temperature-embargoes/:embargo_id/override"
        );

        let request = LtlTemperatureEmbargoInput {
            order_id: "ltl-301".to_string(),
            embargo_id: "embargo-301".to_string(),
            embargo_type: "freeze".to_string(),
            embargo_source: "NOAA winter advisory".to_string(),
            effective_start: "2026-01-14".to_string(),
            effective_end: "2026-01-18".to_string(),
            affected_lanes: vec!["DFW-CHI".to_string(), "CHI-MSP".to_string()],
            shipment_lane: "DFW-CHI".to_string(),
            shipment_temperature_profile: "freeze_sensitive".to_string(),
            exception_path: "manager_weather_exception".to_string(),
            override_approved_by: None,
            override_reason: None,
            actor: "ops@saber.example".to_string(),
        };

        let embargo =
            ltl_evaluate_temperature_embargo(&request).expect("temperature embargo evaluates");
        assert_eq!(embargo.embargo_type, "freeze");
        assert_eq!(embargo.embargo_source, "NOAA winter advisory");
        assert_eq!(embargo.effective_start, "2026-01-14");
        assert_eq!(embargo.effective_end, "2026-01-18");
        assert_eq!(embargo.affected_lane_count, 2);
        assert_eq!(embargo.shipment_lane, "DFW-CHI");
        assert!(embargo.incompatible_shipment);
        assert_eq!(embargo.embargo_state, "blocked");
        assert_eq!(embargo.exception_path, "manager_weather_exception");
        assert_eq!(embargo.blockers, vec!["temperature_embargo_active"]);
        assert_eq!(
            ltl_temperature_embargo_audit_event(&embargo, "evaluate"),
            "ltl_temperature_embargo_evaluate:embargo-301:ltl-301:freeze:blocked:ops@saber.example"
        );

        let override_request = LtlTemperatureEmbargoInput {
            override_approved_by: Some("weather.manager@saber.example".to_string()),
            override_reason: Some("Use heated trailer and terminal bypass".to_string()),
            ..request.clone()
        };
        let overridden = ltl_evaluate_temperature_embargo(&override_request)
            .expect("approved override releases embargo");
        assert_eq!(overridden.embargo_state, "override_approved");
        assert!(overridden.override_audit_required);
        assert!(overridden.blockers.is_empty());

        let heat_lane_clear = LtlTemperatureEmbargoInput {
            embargo_type: "heat".to_string(),
            shipment_temperature_profile: "ambient".to_string(),
            shipment_lane: "ATL-MIA".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_evaluate_temperature_embargo(&heat_lane_clear)
                .expect("unaffected lane is clear")
                .embargo_state,
            "clear"
        );

        let missing_source = LtlTemperatureEmbargoInput {
            embargo_source: " ".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_evaluate_temperature_embargo(&missing_source),
            Err("ltl_temperature_embargo_source_required")
        );

        let missing_lane = LtlTemperatureEmbargoInput {
            affected_lanes: Vec::new(),
            ..request.clone()
        };
        assert_eq!(
            ltl_evaluate_temperature_embargo(&missing_lane),
            Err("ltl_temperature_embargo_lane_required")
        );

        let missing_override_reason = LtlTemperatureEmbargoInput {
            override_approved_by: Some("weather.manager@saber.example".to_string()),
            override_reason: None,
            ..request.clone()
        };
        assert_eq!(
            ltl_evaluate_temperature_embargo(&missing_override_reason),
            Err("ltl_temperature_embargo_override_reason_required")
        );

        let invalid_type = LtlTemperatureEmbargoInput {
            embargo_type: "fog".to_string(),
            ..request
        };
        assert_eq!(
            ltl_evaluate_temperature_embargo(&invalid_type),
            Err("ltl_temperature_embargo_type_invalid")
        );
    }

    #[test]
    fn ltl_edi_api_provider_integration_contracts_cover_transactions_and_api_flows() {
        assert_eq!(
            ltl_order_provider_edi_route(":order_id"),
            "/api/ltl/orders/:order_id/providers/edi"
        );
        assert_eq!(
            ltl_order_provider_edi_transaction_route(":order_id", "204"),
            "/api/ltl/orders/:order_id/providers/edi/204"
        );
        assert_eq!(
            ltl_order_provider_api_flow_route(":order_id", "rating"),
            "/api/ltl/orders/:order_id/providers/api/rating"
        );

        assert_eq!(
            ltl_supported_edi_transactions(),
            vec!["204", "990", "214", "210"]
        );
        assert_eq!(
            ltl_supported_provider_api_flows(),
            vec!["rating", "pickup", "tracking", "documents", "invoicing"]
        );

        let edi_contract = ltl_provider_integration_contract(
            "ltl-101",
            "edi",
            "214",
            "Carrier EDI",
            "shipment_status",
            "2026-06-01T12:00:00Z",
        )
        .expect("edi contract validates");
        assert_eq!(edi_contract.contract_id, "ltl-101-edi-214");
        assert_eq!(
            edi_contract.route,
            "/api/ltl/orders/ltl-101/providers/edi/214"
        );
        assert_eq!(edi_contract.contract_family, "edi");
        assert_eq!(edi_contract.operation, "214");
        assert_eq!(edi_contract.flow, "shipment_status");
        assert_eq!(edi_contract.audit_state, "audit_required");

        let api_contract = ltl_provider_integration_contract(
            "ltl-101",
            "api",
            "rating",
            "Carrier API",
            "rate_quote",
            "2026-06-01T12:05:00Z",
        )
        .expect("api contract validates");
        assert_eq!(api_contract.contract_id, "ltl-101-api-rating");
        assert_eq!(
            api_contract.route,
            "/api/ltl/orders/ltl-101/providers/api/rating"
        );
        assert_eq!(api_contract.provider, "Carrier API");
        assert_eq!(
            ltl_provider_integration_audit_event(&api_contract, "dispatch", "integrations@saber.example"),
            "ltl_provider_integration_dispatch:ltl-101-api-rating:api:rating:Carrier API:audit_required:integrations@saber.example"
        );

        assert_eq!(
            ltl_provider_integration_contract(
                "ltl-101",
                "edi",
                "997",
                "Carrier EDI",
                "ack",
                "2026-06-01T12:00:00Z",
            ),
            Err("ltl_provider_edi_transaction_invalid")
        );
        assert_eq!(
            ltl_provider_integration_contract(
                "ltl-101",
                "api",
                "capacity",
                "Carrier API",
                "capacity_check",
                "2026-06-01T12:00:00Z",
            ),
            Err("ltl_provider_api_flow_invalid")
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
    fn ltl_pickup_manifest_builds_multi_order_carrier_manifest_and_release_audit() {
        assert_eq!(
            ltl_order_pickup_manifests_route(":order_id"),
            "/api/ltl/orders/:order_id/pickup-manifests"
        );
        assert_eq!(
            ltl_order_pickup_manifest_release_route(":order_id", ":manifest_id"),
            "/api/ltl/orders/:order_id/pickup-manifests/:manifest_id/release"
        );

        let request = LtlPickupManifestInput {
            manifest_id: "manifest-2026-06-02-carrier-a".to_string(),
            carrier: "Carrier A".to_string(),
            pickup_date: "2026-06-02".to_string(),
            pickup_window: "13:00-17:00".to_string(),
            actor: "dock@saber.example".to_string(),
            generated_at: "2026-06-01T18:00:00Z".to_string(),
            orders: vec![
                LtlPickupManifestOrder {
                    order_id: "ltl-100".to_string(),
                    pro_number: "PRO-100".to_string(),
                    bol_number: "BOL-100".to_string(),
                    pieces: 4,
                    weight_lbs: 800,
                    shipper: "Acme DC".to_string(),
                    consignee: "Retail Store 10".to_string(),
                    pickup_instructions: "Dock 4".to_string(),
                },
                LtlPickupManifestOrder {
                    order_id: "ltl-101".to_string(),
                    pro_number: "PRO-101".to_string(),
                    bol_number: "BOL-101".to_string(),
                    pieces: 2,
                    weight_lbs: 300,
                    shipper: "Acme DC".to_string(),
                    consignee: "Retail Store 11".to_string(),
                    pickup_instructions: "Call 30 minutes ahead".to_string(),
                },
            ],
        };

        let manifest = ltl_build_pickup_manifest(&request).expect("pickup manifest validates");
        assert_eq!(manifest.order_count, 2);
        assert_eq!(manifest.total_pieces, 6);
        assert_eq!(manifest.total_weight_lbs, 1100);
        assert_eq!(manifest.release_state, "generated");
        assert_eq!(
            manifest
                .orders
                .iter()
                .map(|order| (
                    order.order_id.as_str(),
                    order.pro_number.as_str(),
                    order.bol_number.as_str(),
                    order.pieces,
                    order.weight_lbs,
                    order.pickup_instructions.as_str(),
                ))
                .collect::<Vec<_>>(),
            vec![
                ("ltl-100", "PRO-100", "BOL-100", 4, 800, "Dock 4"),
                (
                    "ltl-101",
                    "PRO-101",
                    "BOL-101",
                    2,
                    300,
                    "Call 30 minutes ahead"
                ),
            ]
        );
        assert_eq!(
            ltl_pickup_manifest_audit_event(&manifest, "generate"),
            "ltl_pickup_manifest_generate:manifest-2026-06-02-carrier-a:Carrier A:2:6:1100:dock@saber.example"
        );

        let released = ltl_release_pickup_manifest(&manifest, "dock-lead@saber.example")
            .expect("manifest release validates");
        assert_eq!(released.release_state, "released");
        assert_eq!(
            released.released_by.as_deref(),
            Some("dock-lead@saber.example")
        );
        assert_eq!(
            ltl_pickup_manifest_audit_event(&released, "release"),
            "ltl_pickup_manifest_release:manifest-2026-06-02-carrier-a:Carrier A:2:6:1100:dock-lead@saber.example"
        );

        let missing_bol = LtlPickupManifestInput {
            orders: vec![LtlPickupManifestOrder {
                bol_number: " ".to_string(),
                ..request.orders[0].clone()
            }],
            ..request.clone()
        };
        assert_eq!(
            ltl_build_pickup_manifest(&missing_bol),
            Err("ltl_pickup_manifest_bol_required")
        );

        let empty_orders = LtlPickupManifestInput {
            orders: Vec::new(),
            ..request
        };
        assert_eq!(
            ltl_build_pickup_manifest(&empty_orders),
            Err("ltl_pickup_manifest_order_required")
        );
    }

    #[test]
    fn ltl_driver_pickup_signoff_captures_signature_piece_count_and_discrepancies() {
        assert_eq!(
            ltl_order_pickup_signoffs_route(":order_id"),
            "/api/ltl/orders/:order_id/pickup-signoffs"
        );
        assert_eq!(
            ltl_order_pickup_signoff_discrepancy_route(":order_id", ":signoff_id"),
            "/api/ltl/orders/:order_id/pickup-signoffs/:signoff_id/discrepancy"
        );

        let request = LtlDriverPickupSignoffInput {
            order_id: "ltl-500".to_string(),
            signoff_id: "signoff-ltl-500".to_string(),
            manifest_id: "manifest-2026-06-02-carrier-a".to_string(),
            driver_name: "Dana Driver".to_string(),
            signature_document_id: "doc-driver-signature".to_string(),
            signature_image_id: "".to_string(),
            signed_at: "2026-06-02T17:05:00Z".to_string(),
            expected_piece_count: 6,
            picked_up_piece_count: 6,
            actor: "dock@saber.example".to_string(),
        };

        let signoff =
            ltl_record_driver_pickup_signoff(&request).expect("driver pickup signoff validates");
        assert_eq!(signoff.signoff_state, "signed");
        assert_eq!(signoff.release_state, "pickup_signed");
        assert!(!signoff.piece_count_discrepancy);
        assert!(signoff.blockers.is_empty());
        assert_eq!(signoff.driver_name, "Dana Driver");
        assert_eq!(
            signoff.signature_document_id.as_deref(),
            Some("doc-driver-signature")
        );
        assert_eq!(
            ltl_driver_pickup_signoff_audit_event(&signoff, "record"),
            "ltl_pickup_signoff_record:signoff-ltl-500:ltl-500:Dana Driver:6:6:pickup_signed:dock@saber.example"
        );

        let mismatch = LtlDriverPickupSignoffInput {
            picked_up_piece_count: 5,
            ..request.clone()
        };
        let discrepancy = ltl_record_driver_pickup_signoff(&mismatch)
            .expect("piece discrepancy returns flagged signoff");
        assert!(discrepancy.piece_count_discrepancy);
        assert_eq!(discrepancy.release_state, "discrepancy_flagged");
        assert_eq!(discrepancy.blockers, vec!["pickup_piece_count_discrepancy"]);

        let missing_signature = LtlDriverPickupSignoffInput {
            signature_document_id: " ".to_string(),
            signature_image_id: " ".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_record_driver_pickup_signoff(&missing_signature),
            Err("ltl_pickup_signoff_signature_required")
        );

        let missing_driver = LtlDriverPickupSignoffInput {
            driver_name: " ".to_string(),
            ..request
        };
        assert_eq!(
            ltl_record_driver_pickup_signoff(&missing_driver),
            Err("ltl_pickup_signoff_driver_required")
        );
    }

    #[test]
    fn ltl_dock_warehouse_workflow_tracks_states_locations_handlers_and_links() {
        assert_eq!(
            ltl_order_dock_events_route(":order_id"),
            "/api/ltl/orders/:order_id/dock-events"
        );
        assert_eq!(
            ltl_order_dock_event_exception_route(":order_id", ":event_id"),
            "/api/ltl/orders/:order_id/dock-events/:event_id/exception"
        );

        let ready = LtlDockWarehouseEventInput {
            order_id: "ltl-600".to_string(),
            event_id: "dock-event-1".to_string(),
            dock_state: "ready_for_pickup".to_string(),
            dock_location: "Dock 4 / Door 2".to_string(),
            handler: "warehouse@saber.example".to_string(),
            occurred_at: "2026-06-02T16:45:00Z".to_string(),
            exception_reason: None,
            pickup_signoff_id: Some("signoff-ltl-600".to_string()),
            document_ids: vec!["doc-bol-600".to_string(), "doc-photo-600".to_string()],
            actor: "warehouse@saber.example".to_string(),
        };

        let event = ltl_record_dock_warehouse_event(&ready).expect("dock event validates");
        assert_eq!(event.dock_state, "ready_for_pickup");
        assert_eq!(event.dock_location, "Dock 4 / Door 2");
        assert!(event.linked_to_pickup);
        assert_eq!(event.linked_document_count, 2);
        assert_eq!(event.release_state, "dock_ready");
        assert!(event.blockers.is_empty());
        assert_eq!(
            ltl_dock_warehouse_audit_event(&event, "record"),
            "ltl_dock_event_record:dock-event-1:ltl-600:ready_for_pickup:Dock 4 / Door 2:warehouse@saber.example"
        );

        let short_loaded = LtlDockWarehouseEventInput {
            event_id: "dock-event-2".to_string(),
            dock_state: "short_loaded".to_string(),
            exception_reason: Some("Missing two cartons at loadout".to_string()),
            ..ready.clone()
        };
        let short =
            ltl_record_dock_warehouse_event(&short_loaded).expect("short loaded event validates");
        assert_eq!(short.release_state, "dock_exception");
        assert_eq!(short.blockers, vec!["dock_exception_followup_required"]);
        assert_eq!(
            short.exception_reason.as_deref(),
            Some("Missing two cartons at loadout")
        );

        let refused = LtlDockWarehouseEventInput {
            dock_state: "refused_at_dock".to_string(),
            exception_reason: Some("Carrier refused damaged pallet".to_string()),
            ..ready.clone()
        };
        assert_eq!(
            ltl_record_dock_warehouse_event(&refused)
                .expect("refused event validates")
                .release_state,
            "dock_exception"
        );

        let missing_reason = LtlDockWarehouseEventInput {
            dock_state: "short_loaded".to_string(),
            exception_reason: Some(" ".to_string()),
            ..ready.clone()
        };
        assert_eq!(
            ltl_record_dock_warehouse_event(&missing_reason),
            Err("ltl_dock_exception_reason_required")
        );

        let invalid_state = LtlDockWarehouseEventInput {
            dock_state: "in_yard".to_string(),
            ..ready
        };
        assert_eq!(
            ltl_record_dock_warehouse_event(&invalid_state),
            Err("ltl_dock_state_invalid")
        );
    }

    #[test]
    fn ltl_crossdock_pool_distribution_preserves_scans_handoffs_documents_and_audit() {
        assert_eq!(
            ltl_order_crossdock_pool_route(":order_id"),
            "/api/ltl/orders/:order_id/crossdock-pool"
        );
        assert_eq!(
            ltl_order_crossdock_pool_handoff_route(":order_id", ":pool_event_id"),
            "/api/ltl/orders/:order_id/crossdock-pool/:pool_event_id/handoff"
        );

        let request = LtlCrossdockPoolDistributionInput {
            order_id: "ltl-700".to_string(),
            pool_event_id: "pool-event-1".to_string(),
            pool_state: "final_mile_handoff".to_string(),
            pool_point: "Dallas Pool DC".to_string(),
            crossdock_scan_id: "scan-dal-7788".to_string(),
            scan_event_ids: vec![
                "scan-inbound-door-3".to_string(),
                "scan-outbound-door-8".to_string(),
            ],
            scanned_at: "2026-06-03T09:15:00Z".to_string(),
            outbound_carrier: "Southwest LTL".to_string(),
            final_mile_provider: "Metro Final Mile".to_string(),
            final_mile_reference: "MFM-4481".to_string(),
            handoff_document_ids: vec![
                "doc-crossdock-photo".to_string(),
                "doc-handoff".to_string(),
            ],
            actor: "pool@saber.example".to_string(),
        };

        let distribution = ltl_record_crossdock_pool_distribution(&request)
            .expect("crossdock pool distribution validates");
        assert_eq!(distribution.pool_point, "Dallas Pool DC");
        assert_eq!(distribution.crossdock_scan_id, "scan-dal-7788");
        assert_eq!(distribution.scan_event_count, 2);
        assert_eq!(distribution.outbound_carrier, "Southwest LTL");
        assert!(distribution.linked_final_mile);
        assert_eq!(
            distribution.final_mile_provider,
            Some("Metro Final Mile".to_string())
        );
        assert_eq!(distribution.handoff_document_count, 2);
        assert_eq!(distribution.release_state, "pool_final_mile_handoff_ready");
        assert!(distribution.blockers.is_empty());
        assert_eq!(
            ltl_crossdock_pool_audit_event(&distribution, "record"),
            "ltl_crossdock_pool_record:pool-event-1:ltl-700:final_mile_handoff:Dallas Pool DC:Southwest LTL:pool@saber.example"
        );

        let outbound_loaded = LtlCrossdockPoolDistributionInput {
            pool_state: "outbound_loaded".to_string(),
            final_mile_provider: " ".to_string(),
            final_mile_reference: " ".to_string(),
            handoff_document_ids: Vec::new(),
            ..request.clone()
        };
        let loaded = ltl_record_crossdock_pool_distribution(&outbound_loaded)
            .expect("outbound loaded pool event validates without final-mile handoff");
        assert_eq!(loaded.release_state, "pool_outbound_loaded");
        assert!(!loaded.linked_final_mile);
        assert_eq!(loaded.handoff_document_count, 0);

        let missing_handoff_docs = LtlCrossdockPoolDistributionInput {
            handoff_document_ids: Vec::new(),
            ..request.clone()
        };
        assert_eq!(
            ltl_record_crossdock_pool_distribution(&missing_handoff_docs),
            Err("ltl_crossdock_handoff_document_required")
        );

        let missing_scan = LtlCrossdockPoolDistributionInput {
            crossdock_scan_id: " ".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_record_crossdock_pool_distribution(&missing_scan),
            Err("ltl_crossdock_scan_required")
        );

        let invalid_state = LtlCrossdockPoolDistributionInput {
            pool_state: "sorted".to_string(),
            ..request
        };
        assert_eq!(
            ltl_record_crossdock_pool_distribution(&invalid_state),
            Err("ltl_crossdock_state_invalid")
        );
    }

    #[test]
    fn ltl_final_mile_handoff_tracks_provider_reference_status_proof_and_inspector_tracking() {
        assert_eq!(
            ltl_order_final_mile_handoffs_route(":order_id"),
            "/api/ltl/orders/:order_id/final-mile-handoffs"
        );
        assert_eq!(
            ltl_order_final_mile_handoff_status_route(":order_id", ":handoff_id"),
            "/api/ltl/orders/:order_id/final-mile-handoffs/:handoff_id/status"
        );

        let request = LtlFinalMileHandoffInput {
            order_id: "ltl-800".to_string(),
            handoff_id: "fmh-800".to_string(),
            linehaul_carrier: "National LTL".to_string(),
            final_mile_provider: "Metro Final Mile".to_string(),
            provider_reference: "MFM-800-1".to_string(),
            handoff_status: "in_transit".to_string(),
            handoff_at: "2026-06-04T10:30:00Z".to_string(),
            proof_document_id: "doc-final-mile-proof".to_string(),
            tracking_event_ids: vec!["fm-pickup".to_string(), "fm-in-transit".to_string()],
            actor: "lastmile@saber.example".to_string(),
        };

        let handoff =
            ltl_record_final_mile_handoff(&request).expect("final-mile handoff validates");
        assert_eq!(handoff.final_mile_provider, "Metro Final Mile");
        assert_eq!(handoff.provider_reference, "MFM-800-1");
        assert_eq!(handoff.handoff_status, "in_transit");
        assert_eq!(
            handoff.proof_document_id.as_deref(),
            Some("doc-final-mile-proof")
        );
        assert_eq!(handoff.tracking_event_count, 2);
        assert!(handoff.show_in_inspector);
        assert_eq!(handoff.release_state, "final_mile_active");
        assert!(handoff.blockers.is_empty());
        assert_eq!(
            ltl_final_mile_handoff_audit_event(&handoff, "record"),
            "ltl_final_mile_record:fmh-800:ltl-800:Metro Final Mile:MFM-800-1:in_transit:lastmile@saber.example"
        );

        let delivered = LtlFinalMileHandoffInput {
            handoff_status: "delivered".to_string(),
            tracking_event_ids: vec!["fm-delivered".to_string()],
            ..request.clone()
        };
        assert_eq!(
            ltl_record_final_mile_handoff(&delivered)
                .expect("delivered final-mile handoff validates")
                .release_state,
            "final_mile_delivered"
        );

        let same_carrier = LtlFinalMileHandoffInput {
            final_mile_provider: "National LTL".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_record_final_mile_handoff(&same_carrier),
            Err("ltl_final_mile_provider_must_differ")
        );

        let missing_proof = LtlFinalMileHandoffInput {
            proof_document_id: " ".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_record_final_mile_handoff(&missing_proof),
            Err("ltl_final_mile_proof_required")
        );

        let invalid_status = LtlFinalMileHandoffInput {
            handoff_status: "floating".to_string(),
            ..request
        };
        assert_eq!(
            ltl_record_final_mile_handoff(&invalid_status),
            Err("ltl_final_mile_status_invalid")
        );
    }

    #[test]
    fn ltl_partial_delivery_tracks_remaining_pieces_reason_followup_osd_claims_and_notifications() {
        assert_eq!(
            ltl_order_partial_deliveries_route(":order_id"),
            "/api/ltl/orders/:order_id/partial-deliveries"
        );
        assert_eq!(
            ltl_order_partial_delivery_followup_route(":order_id", ":partial_id"),
            "/api/ltl/orders/:order_id/partial-deliveries/:partial_id/follow-up"
        );

        let request = LtlPartialDeliveryInput {
            order_id: "ltl-900".to_string(),
            partial_id: "partial-900".to_string(),
            delivered_pieces: 7,
            total_pieces: 10,
            reason: "Three cartons left at terminal".to_string(),
            followup_tracking_event_id: "tracking-followup-900".to_string(),
            osd_id: Some("osd-short-900".to_string()),
            claim_id: Some("claim-900".to_string()),
            notify_customer: true,
            customer_notification_id: Some("notice-900".to_string()),
            actor: "delivery@saber.example".to_string(),
        };

        let partial = ltl_record_partial_delivery(&request).expect("partial delivery validates");
        assert_eq!(partial.delivery_state, "partial_delivered");
        assert_eq!(partial.remaining_pieces, 3);
        assert_eq!(partial.reason, "Three cartons left at terminal");
        assert_eq!(
            partial.followup_tracking_event_id.as_deref(),
            Some("tracking-followup-900")
        );
        assert!(partial.linked_to_osd);
        assert!(partial.linked_to_claim);
        assert!(partial.customer_notification_required);
        assert_eq!(
            partial.customer_notification_id.as_deref(),
            Some("notice-900")
        );
        assert_eq!(partial.release_state, "partial_delivery_followup_required");
        assert_eq!(
            partial.blockers,
            vec!["partial_delivery_remaining_pieces_open"]
        );
        assert_eq!(
            ltl_partial_delivery_audit_event(&partial, "record"),
            "ltl_partial_delivery_record:partial-900:ltl-900:7:10:3:delivery@saber.example"
        );

        let no_notification = LtlPartialDeliveryInput {
            notify_customer: false,
            customer_notification_id: None,
            ..request.clone()
        };
        assert_eq!(
            ltl_record_partial_delivery(&no_notification)
                .expect("partial delivery without notification validates")
                .customer_notification_required,
            false
        );

        let missing_reason = LtlPartialDeliveryInput {
            reason: " ".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_record_partial_delivery(&missing_reason),
            Err("ltl_partial_delivery_reason_required")
        );

        let invalid_piece_count = LtlPartialDeliveryInput {
            delivered_pieces: 10,
            ..request.clone()
        };
        assert_eq!(
            ltl_record_partial_delivery(&invalid_piece_count),
            Err("ltl_partial_delivery_piece_count_invalid")
        );

        let missing_notification = LtlPartialDeliveryInput {
            customer_notification_id: None,
            ..request
        };
        assert_eq!(
            ltl_record_partial_delivery(&missing_notification),
            Err("ltl_partial_delivery_notification_required")
        );
    }

    #[test]
    fn ltl_refused_delivery_captures_reason_disposition_owner_next_action_and_paths() {
        assert_eq!(
            ltl_order_refused_deliveries_route(":order_id"),
            "/api/ltl/orders/:order_id/refused-deliveries"
        );
        assert_eq!(
            ltl_order_refused_delivery_disposition_route(":order_id", ":refusal_id"),
            "/api/ltl/orders/:order_id/refused-deliveries/:refusal_id/disposition"
        );

        let request = LtlRefusedDeliveryInput {
            order_id: "ltl-1000".to_string(),
            refusal_id: "refusal-1000".to_string(),
            refusal_reason: "Consignee refused damaged freight".to_string(),
            disposition: "claim".to_string(),
            return_required: false,
            redelivery_required: false,
            claim_id: Some("claim-refusal-1000".to_string()),
            owner: "claims@saber.example".to_string(),
            next_action: "Open carrier damage claim".to_string(),
            decided_at: "2026-06-05T14:20:00Z".to_string(),
            actor: "delivery@saber.example".to_string(),
        };

        let refusal = ltl_record_refused_delivery(&request).expect("refused delivery validates");
        assert_eq!(refusal.delivery_state, "refused_delivery");
        assert_eq!(refusal.refusal_reason, "Consignee refused damaged freight");
        assert_eq!(refusal.disposition, "claim");
        assert_eq!(refusal.claim_id.as_deref(), Some("claim-refusal-1000"));
        assert!(!refusal.return_required);
        assert!(!refusal.redelivery_required);
        assert_eq!(refusal.owner, "claims@saber.example");
        assert_eq!(refusal.next_action, "Open carrier damage claim");
        assert_eq!(refusal.release_state, "refusal_claim_pending");
        assert_eq!(refusal.blockers, vec!["refusal_claim_followup_required"]);
        assert_eq!(
            ltl_refused_delivery_audit_event(&refusal, "record"),
            "ltl_refused_delivery_record:refusal-1000:ltl-1000:claim:claims@saber.example:delivery@saber.example"
        );

        let redelivery = LtlRefusedDeliveryInput {
            disposition: "redelivery".to_string(),
            redelivery_required: true,
            claim_id: None,
            owner: "ops@saber.example".to_string(),
            next_action: "Schedule redelivery appointment".to_string(),
            ..request.clone()
        };
        let redelivery_refusal =
            ltl_record_refused_delivery(&redelivery).expect("redelivery refusal validates");
        assert!(redelivery_refusal.redelivery_required);
        assert_eq!(
            redelivery_refusal.release_state,
            "refusal_redelivery_pending"
        );

        let return_path = LtlRefusedDeliveryInput {
            disposition: "return_to_shipper".to_string(),
            return_required: true,
            claim_id: None,
            owner: "returns@saber.example".to_string(),
            next_action: "Arrange return authorization".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_record_refused_delivery(&return_path)
                .expect("return refusal validates")
                .release_state,
            "refusal_return_pending"
        );

        let missing_owner = LtlRefusedDeliveryInput {
            owner: " ".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_record_refused_delivery(&missing_owner),
            Err("ltl_refused_delivery_owner_required")
        );

        let missing_next_action = LtlRefusedDeliveryInput {
            next_action: " ".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_record_refused_delivery(&missing_next_action),
            Err("ltl_refused_delivery_next_action_required")
        );

        let invalid_disposition = LtlRefusedDeliveryInput {
            disposition: "ignore".to_string(),
            ..request
        };
        assert_eq!(
            ltl_record_refused_delivery(&invalid_disposition),
            Err("ltl_refused_delivery_disposition_invalid")
        );
    }

    #[test]
    fn ltl_redelivery_workflow_schedules_fees_approval_notification_attempts_and_outcome() {
        assert_eq!(
            ltl_order_redeliveries_route(":order_id"),
            "/api/ltl/orders/:order_id/redeliveries"
        );
        assert_eq!(
            ltl_order_redelivery_outcome_route(":order_id", ":redelivery_id"),
            "/api/ltl/orders/:order_id/redeliveries/:redelivery_id/outcome"
        );

        let request = LtlRedeliveryInput {
            order_id: "ltl-1100".to_string(),
            redelivery_id: "redelivery-1100".to_string(),
            appointment_date: "2026-06-08".to_string(),
            appointment_window: "09:00-12:00".to_string(),
            fee_cents: 12500,
            fee_approved_by: Some("customer-approver@saber.example".to_string()),
            customer_notification_id: "notice-redelivery-1100".to_string(),
            attempt_number: 1,
            outcome: "scheduled".to_string(),
            outcome_reason: "Customer accepted redelivery fee".to_string(),
            actor: "delivery@saber.example".to_string(),
        };

        let scheduled = ltl_schedule_redelivery(&request).expect("redelivery validates");
        assert_eq!(scheduled.appointment_date, "2026-06-08");
        assert_eq!(scheduled.appointment_window, "09:00-12:00");
        assert_eq!(scheduled.fee_cents, 12500);
        assert_eq!(
            scheduled.fee_approved_by.as_deref(),
            Some("customer-approver@saber.example")
        );
        assert!(scheduled.fee_approved);
        assert_eq!(scheduled.customer_notification_id, "notice-redelivery-1100");
        assert_eq!(scheduled.attempt_number, 1);
        assert_eq!(scheduled.outcome, "scheduled");
        assert_eq!(scheduled.release_state, "redelivery_scheduled");
        assert!(scheduled.blockers.is_empty());
        assert_eq!(
            ltl_redelivery_audit_event(&scheduled, "schedule"),
            "ltl_redelivery_schedule:redelivery-1100:ltl-1100:scheduled:1:12500:delivery@saber.example"
        );

        let delivered = LtlRedeliveryInput {
            outcome: "delivered".to_string(),
            outcome_reason: "Delivered on second attempt".to_string(),
            attempt_number: 2,
            ..request.clone()
        };
        assert_eq!(
            ltl_schedule_redelivery(&delivered)
                .expect("delivered redelivery validates")
                .release_state,
            "redelivery_completed"
        );

        let missing_approval = LtlRedeliveryInput {
            fee_approved_by: None,
            ..request.clone()
        };
        assert_eq!(
            ltl_schedule_redelivery(&missing_approval),
            Err("ltl_redelivery_fee_approval_required")
        );

        let invalid_attempt = LtlRedeliveryInput {
            attempt_number: 0,
            ..request.clone()
        };
        assert_eq!(
            ltl_schedule_redelivery(&invalid_attempt),
            Err("ltl_redelivery_attempt_invalid")
        );

        let invalid_outcome = LtlRedeliveryInput {
            outcome: "maybe".to_string(),
            ..request
        };
        assert_eq!(
            ltl_schedule_redelivery(&invalid_outcome),
            Err("ltl_redelivery_outcome_invalid")
        );
    }

    #[test]
    fn ltl_storage_charges_track_terminal_dates_approval_dispute_evidence_and_billing_readiness() {
        assert_eq!(
            ltl_order_storage_charges_route(":order_id"),
            "/api/ltl/orders/:order_id/storage-charges"
        );
        assert_eq!(
            ltl_order_storage_charge_dispute_route(":order_id", ":storage_id"),
            "/api/ltl/orders/:order_id/storage-charges/:storage_id/dispute"
        );

        let request = LtlStorageChargeInput {
            order_id: "ltl-1200".to_string(),
            storage_id: "storage-1200".to_string(),
            terminal: "Dallas Terminal".to_string(),
            storage_start: "2026-06-05".to_string(),
            storage_end: "2026-06-08".to_string(),
            charge_cents: 18500,
            approved_by: Some("billing@saber.example".to_string()),
            dispute_state: "not_disputed".to_string(),
            evidence_document_ids: vec![
                "doc-storage-invoice".to_string(),
                "doc-terminal-note".to_string(),
            ],
            billing_readiness_id: Some("billing-ready-1200".to_string()),
            actor: "billing@saber.example".to_string(),
        };

        let storage = ltl_record_storage_charge(&request).expect("storage charge validates");
        assert_eq!(storage.terminal, "Dallas Terminal");
        assert_eq!(storage.storage_start, "2026-06-05");
        assert_eq!(storage.storage_end, "2026-06-08");
        assert_eq!(storage.charge_cents, 18500);
        assert_eq!(
            storage.approved_by.as_deref(),
            Some("billing@saber.example")
        );
        assert!(storage.approval_complete);
        assert_eq!(storage.evidence_count, 2);
        assert!(storage.linked_to_billing_readiness);
        assert_eq!(storage.release_state, "storage_billing_ready");
        assert!(storage.blockers.is_empty());
        assert_eq!(
            ltl_storage_charge_audit_event(&storage, "record"),
            "ltl_storage_charge_record:storage-1200:ltl-1200:Dallas Terminal:18500:not_disputed:billing@saber.example"
        );

        let disputed = LtlStorageChargeInput {
            dispute_state: "customer_disputed".to_string(),
            approved_by: None,
            ..request.clone()
        };
        let disputed_storage =
            ltl_record_storage_charge(&disputed).expect("disputed storage charge validates");
        assert_eq!(disputed_storage.release_state, "storage_disputed");
        assert_eq!(
            disputed_storage.blockers,
            vec!["storage_charge_dispute_resolution_required"]
        );

        let missing_evidence = LtlStorageChargeInput {
            evidence_document_ids: Vec::new(),
            ..request.clone()
        };
        assert_eq!(
            ltl_record_storage_charge(&missing_evidence),
            Err("ltl_storage_charge_evidence_required")
        );

        let missing_approval = LtlStorageChargeInput {
            approved_by: None,
            ..request.clone()
        };
        assert_eq!(
            ltl_record_storage_charge(&missing_approval),
            Err("ltl_storage_charge_approval_required")
        );

        let invalid_dispute = LtlStorageChargeInput {
            dispute_state: "unknown".to_string(),
            ..request
        };
        assert_eq!(
            ltl_record_storage_charge(&invalid_dispute),
            Err("ltl_storage_charge_dispute_state_invalid")
        );
    }

    #[test]
    fn ltl_service_calendar_blocks_holidays_blackouts_nonservice_days_and_pickup_cutoffs() {
        assert_eq!(
            ltl_order_service_calendar_route(":order_id"),
            "/api/ltl/orders/:order_id/service-calendar"
        );
        assert_eq!(
            ltl_order_service_calendar_validation_route(":order_id"),
            "/api/ltl/orders/:order_id/service-calendar/validate"
        );

        let input = LtlServiceCalendarInput {
            order_id: "ltl-100".to_string(),
            carrier: "Carrier A".to_string(),
            timezone: "America/Chicago".to_string(),
            carrier_holidays: vec!["2026-07-03".to_string()],
            blackout_dates: vec!["2026-07-06".to_string()],
            terminal_service_weekdays: vec![1, 2, 3, 4, 5],
            pickup_cutoff_time: "15:00".to_string(),
            actor: "ops@saber.example".to_string(),
        };
        let calendar = ltl_create_service_calendar(&input).expect("service calendar validates");
        assert_eq!(calendar.calendar_id, "ltl-100-service-calendar");
        assert!(ltl_service_calendar_closed_date(&calendar, "2026-07-03"));
        assert!(ltl_service_calendar_closed_date(&calendar, "2026-07-04"));
        assert!(ltl_service_calendar_closed_date(&calendar, "2026-07-06"));
        assert!(!ltl_service_calendar_closed_date(&calendar, "2026-07-07"));

        let eta_input = LtlEtaInput {
            pickup_date: "2026-07-02".to_string(),
            service_days: 2,
            holidays: vec![],
            terminal_closed_weekdays: vec![],
            carrier: "Carrier A".to_string(),
            carrier_eta_date: None,
            timezone: "America/Chicago".to_string(),
            source: "service_calendar".to_string(),
        };
        let eta = ltl_calculate_eta_with_service_calendar(&eta_input, &calendar)
            .expect("service calendar eta calculates");
        assert_eq!(eta.eta_date, "2026-07-08");
        assert_eq!(
            eta.skipped_dates,
            vec!["2026-07-03", "2026-07-04", "2026-07-05", "2026-07-06"]
        );
        assert_eq!(eta.confidence, "medium");

        assert_eq!(
            ltl_service_calendar_rating_state(&calendar, "2026-07-06"),
            "calendar_blocked"
        );
        assert_eq!(
            ltl_service_calendar_rating_state(&calendar, "2026-07-07"),
            "rate_available"
        );
        assert_eq!(
            ltl_validate_pickup_against_service_calendar(&calendar, "2026-07-07", "16:00-17:00"),
            Err("ltl_service_calendar_pickup_cutoff_missed")
        );
        assert_eq!(
            ltl_validate_pickup_against_service_calendar(&calendar, "2026-07-07", "13:00-15:00"),
            Ok(())
        );
        assert_eq!(
            ltl_service_calendar_audit_event(&calendar, "create", "ops@saber.example"),
            "ltl_service_calendar_create:ltl-100-service-calendar:ltl-100:Carrier A:America/Chicago:1:1:5:ops@saber.example"
        );

        let invalid_cutoff = LtlServiceCalendarInput {
            pickup_cutoff_time: "25:00".to_string(),
            ..input.clone()
        };
        assert_eq!(
            ltl_create_service_calendar(&invalid_cutoff),
            Err("ltl_service_calendar_cutoff_invalid")
        );
        let invalid_weekday = LtlServiceCalendarInput {
            terminal_service_weekdays: vec![0, 8],
            ..input
        };
        assert_eq!(
            ltl_create_service_calendar(&invalid_weekday),
            Err("ltl_service_calendar_weekday_invalid")
        );
    }

    #[test]
    fn ltl_appointment_management_schedules_reschedules_confirms_cancels_and_audits() {
        assert_eq!(
            ltl_order_appointments_route(":order_id"),
            "/api/ltl/orders/:order_id/appointments"
        );
        assert_eq!(
            ltl_order_appointment_confirm_route(":order_id", ":appointment_id"),
            "/api/ltl/orders/:order_id/appointments/:appointment_id/confirm"
        );
        assert_eq!(
            ltl_order_appointment_cancel_route(":order_id", ":appointment_id"),
            "/api/ltl/orders/:order_id/appointments/:appointment_id/cancel"
        );

        assert_eq!(
            ltl_schedule_delivery_appointment(
                "ltl-100",
                "2026-06-04",
                "16:00-12:00",
                "Receiving Desk",
                Some("APT-1"),
                "operator@saber.example",
                "2026-06-01T12:00:00Z",
            )
            .unwrap_err(),
            "ltl_appointment_window_invalid"
        );

        let mut appointment = ltl_schedule_delivery_appointment(
            "ltl-100",
            "2026-06-04",
            "12:00-16:00",
            "Receiving Desk",
            Some("APT-1"),
            "operator@saber.example",
            "2026-06-01T12:00:00Z",
        )
        .expect("delivery appointment should schedule");

        assert_eq!(appointment.appointment_id, "ltl-100-delivery-appointment");
        assert_eq!(appointment.status, "scheduled");
        assert_eq!(appointment.confirmation_number.as_deref(), Some("APT-1"));
        assert_eq!(appointment.history.len(), 1);
        assert_eq!(
            ltl_appointment_audit_event(&appointment),
            "ltl_appointment_scheduled:ltl-100-delivery-appointment:ltl-100:2026-06-04:12:00-16:00:operator@saber.example"
        );

        ltl_reschedule_delivery_appointment(
            &mut appointment,
            "2026-06-05",
            "09:00-11:00",
            "Dock Appointment Desk",
            "operator2@saber.example",
            "2026-06-02T08:00:00Z",
        )
        .expect("appointment should reschedule");
        assert_eq!(appointment.status, "rescheduled");
        assert_eq!(appointment.appointment_date, "2026-06-05");
        assert_eq!(appointment.appointment_window, "09:00-11:00");
        assert_eq!(appointment.contact, "Dock Appointment Desk");
        assert_eq!(appointment.history.len(), 2);

        ltl_confirm_delivery_appointment(
            &mut appointment,
            "APT-2",
            "operator3@saber.example",
            "2026-06-02T09:00:00Z",
        )
        .expect("appointment should confirm");
        assert_eq!(appointment.status, "confirmed");
        assert_eq!(appointment.confirmation_number.as_deref(), Some("APT-2"));
        assert_eq!(appointment.history[2].operation, "confirmed");

        ltl_cancel_delivery_appointment(
            &mut appointment,
            "receiver_closed",
            "operator4@saber.example",
            "2026-06-04T18:00:00Z",
        )
        .expect("appointment should cancel");
        assert_eq!(appointment.status, "canceled");
        assert_eq!(
            appointment.missed_reason.as_deref(),
            Some("receiver_closed")
        );
        assert_eq!(appointment.history[3].operation, "canceled");

        let mut missing_reason = appointment.clone();
        missing_reason.status = "confirmed".to_string();
        assert_eq!(
            ltl_cancel_delivery_appointment(
                &mut missing_reason,
                " ",
                "operator4@saber.example",
                "2026-06-04T18:00:00Z",
            ),
            Err("ltl_appointment_missed_reason_required")
        );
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
    fn ltl_terminal_service_center_history_tracks_roles_events_sources_and_inspector_rows() {
        assert_eq!(
            ltl_order_terminal_history_route(":order_id"),
            "/api/ltl/orders/:order_id/terminal-history"
        );
        assert_eq!(
            ltl_supported_terminal_roles(),
            vec!["origin", "destination", "intermediate"]
        );
        assert_eq!(
            ltl_supported_terminal_event_types(),
            vec![
                "terminal_arrival",
                "terminal_departure",
                "terminal_hold",
                "terminal_transfer",
                "terminal_exception"
            ]
        );

        let events = vec![
            LtlTerminalEventInput {
                terminal_id: "svc-dal".to_string(),
                terminal_name: "Dallas Service Center".to_string(),
                terminal_role: "origin".to_string(),
                event_type: "terminal_departure".to_string(),
                occurred_at: "2026-07-02T18:30:00Z".to_string(),
                source_id: "edi214-dal-departure".to_string(),
                source: "edi_214".to_string(),
                notes: "Linehaul departed".to_string(),
            },
            LtlTerminalEventInput {
                terminal_id: "svc-mem".to_string(),
                terminal_name: "Memphis Breakbulk".to_string(),
                terminal_role: "intermediate".to_string(),
                event_type: "terminal_hold".to_string(),
                occurred_at: "2026-07-03T12:45:00Z".to_string(),
                source_id: "carrier-hold-22".to_string(),
                source: "carrier_api".to_string(),
                notes: "Weather hold".to_string(),
            },
            LtlTerminalEventInput {
                terminal_id: "svc-chi".to_string(),
                terminal_name: "Chicago Service Center".to_string(),
                terminal_role: "destination".to_string(),
                event_type: "terminal_arrival".to_string(),
                occurred_at: "2026-07-04T09:15:00Z".to_string(),
                source_id: "provider-arrival-77".to_string(),
                source: "carrier_api".to_string(),
                notes: "Arrived destination terminal".to_string(),
            },
            LtlTerminalEventInput {
                terminal_id: "svc-mem".to_string(),
                terminal_name: "Memphis Breakbulk".to_string(),
                terminal_role: "intermediate".to_string(),
                event_type: "terminal_transfer".to_string(),
                occurred_at: "2026-07-03T18:00:00Z".to_string(),
                source_id: "transfer-55".to_string(),
                source: "dock_scan".to_string(),
                notes: "Transferred to outbound trailer".to_string(),
            },
            LtlTerminalEventInput {
                terminal_id: "svc-mem".to_string(),
                terminal_name: "Memphis Breakbulk".to_string(),
                terminal_role: "intermediate".to_string(),
                event_type: "terminal_exception".to_string(),
                occurred_at: "2026-07-03T13:00:00Z".to_string(),
                source_id: "exception-99".to_string(),
                source: "operator".to_string(),
                notes: "Short pallet count under review".to_string(),
            },
        ];

        let history =
            ltl_terminal_service_center_history(&events).expect("terminal history should validate");
        assert_eq!(
            history
                .iter()
                .map(|event| event.event_type.as_str())
                .collect::<Vec<_>>(),
            vec![
                "terminal_departure",
                "terminal_hold",
                "terminal_exception",
                "terminal_transfer",
                "terminal_arrival"
            ]
        );
        assert_eq!(history[0].terminal_role, "origin");
        assert_eq!(history[1].terminal_role, "intermediate");
        assert_eq!(history[4].terminal_role, "destination");
        assert_eq!(history[1].source_id, "carrier-hold-22");
        assert_eq!(history[2].label, "Terminal exception");

        let inspector_rows = ltl_terminal_inspector_rows(&history);
        assert_eq!(
            inspector_rows,
            vec![
                "Origin: Dallas Service Center departed at 2026-07-02T18:30:00Z via edi214-dal-departure",
                "Intermediate: Memphis Breakbulk hold at 2026-07-03T12:45:00Z via carrier-hold-22",
                "Intermediate: Memphis Breakbulk exception at 2026-07-03T13:00:00Z via exception-99",
                "Intermediate: Memphis Breakbulk transfer at 2026-07-03T18:00:00Z via transfer-55",
                "Destination: Chicago Service Center arrived at 2026-07-04T09:15:00Z via provider-arrival-77"
            ]
        );
        assert_eq!(
            ltl_terminal_history_audit_event(&history[1], "operator@saber.example"),
            "ltl_terminal_event:svc-mem:intermediate:terminal_hold:carrier-hold-22:operator@saber.example"
        );

        let missing_source = LtlTerminalEventInput {
            source_id: " ".to_string(),
            ..events[0].clone()
        };
        assert_eq!(
            ltl_terminal_service_center_history(&[missing_source]).unwrap_err(),
            "ltl_terminal_source_id_required"
        );

        let invalid_role = LtlTerminalEventInput {
            terminal_role: "crossdock".to_string(),
            ..events[0].clone()
        };
        assert_eq!(
            ltl_terminal_service_center_history(&[invalid_role]).unwrap_err(),
            "ltl_terminal_role_invalid"
        );
    }

    #[test]
    fn ltl_terminal_hold_and_will_call_tracks_authorization_release_contact_and_audit() {
        assert_eq!(
            ltl_order_terminal_holds_route(":order_id"),
            "/api/ltl/orders/:order_id/terminal-holds"
        );
        assert_eq!(
            ltl_order_terminal_hold_release_route(":order_id", ":hold_id"),
            "/api/ltl/orders/:order_id/terminal-holds/:hold_id/release"
        );

        let input = LtlTerminalHoldInput {
            order_id: "ltl-101".to_string(),
            terminal_id: "svc-mem".to_string(),
            terminal_name: "Memphis Breakbulk".to_string(),
            hold_reason: "customer requested will-call".to_string(),
            authorized_party: "Jordan Receiver".to_string(),
            terminal_contact: "Memphis appointment desk 555-0100".to_string(),
            will_call: true,
            actor: "terminal@saber.example".to_string(),
            held_at: "2026-07-03T12:45:00Z".to_string(),
        };

        let mut hold = ltl_create_terminal_hold(&input).expect("terminal hold");
        assert_eq!(hold.hold_id, "ltl-101-terminal-hold-svc-mem");
        assert_eq!(hold.status, "held");
        assert_eq!(hold.hold_reason, "customer requested will-call");
        assert_eq!(hold.authorized_party, "Jordan Receiver");
        assert_eq!(hold.terminal_contact, "Memphis appointment desk 555-0100");
        assert!(hold.will_call);
        assert!(hold.release_authorized);
        assert_eq!(hold.release_time, None);
        assert_eq!(hold.history, vec!["held:2026-07-03T12:45:00Z"]);
        assert_eq!(
            ltl_terminal_hold_audit_event(&hold, "created"),
            "ltl_terminal_hold_created:ltl-101-terminal-hold-svc-mem:svc-mem:will_call:terminal@saber.example"
        );

        ltl_release_terminal_hold(&mut hold, "2026-07-04T09:30:00Z", "release@saber.example")
            .expect("terminal hold release");
        assert_eq!(hold.status, "released");
        assert_eq!(hold.release_time.as_deref(), Some("2026-07-04T09:30:00Z"));
        assert_eq!(hold.actor, "release@saber.example");
        assert_eq!(hold.history[1], "released:2026-07-04T09:30:00Z");
        assert_eq!(
            ltl_terminal_hold_audit_event(&hold, "released"),
            "ltl_terminal_hold_released:ltl-101-terminal-hold-svc-mem:svc-mem:will_call:release@saber.example"
        );

        let missing_authorized_party = LtlTerminalHoldInput {
            authorized_party: " ".to_string(),
            ..input.clone()
        };
        assert_eq!(
            ltl_create_terminal_hold(&missing_authorized_party),
            Err("ltl_terminal_hold_authorized_party_required")
        );

        let missing_contact = LtlTerminalHoldInput {
            terminal_contact: " ".to_string(),
            ..input
        };
        assert_eq!(
            ltl_create_terminal_hold(&missing_contact),
            Err("ltl_terminal_hold_contact_required")
        );
    }

    #[test]
    fn ltl_blind_shipment_controls_enforce_party_visibility_and_external_document_redaction() {
        assert_eq!(
            ltl_order_blind_shipment_route(":order_id"),
            "/api/ltl/orders/:order_id/blind-shipment"
        );
        assert_eq!(
            ltl_order_blind_shipment_documents_route(":order_id"),
            "/api/ltl/orders/:order_id/blind-shipment/documents"
        );

        let input = LtlBlindShipmentInput {
            order_id: "ltl-101".to_string(),
            blind_shipper: true,
            blind_consignee: true,
            actual_shipper: "Acme Secret Origin".to_string(),
            display_shipper: "Saber Fulfillment".to_string(),
            actual_consignee: "Sensitive Retail DC".to_string(),
            display_consignee: "Regional Receiving".to_string(),
            actor: "ops@saber.example".to_string(),
        };

        let controls = ltl_apply_blind_shipment_controls(&input).expect("blind controls");
        assert_eq!(controls.order_id, "ltl-101");
        assert_eq!(
            controls.visibility_rules,
            vec![
                "customer:actual_parties",
                "internal:actual_parties",
                "carrier:display_parties",
                "consignee:display_shipper"
            ]
        );
        assert_eq!(
            controls.restricted_document_fields,
            vec!["actual_shipper", "actual_consignee"]
        );
        assert_eq!(
            ltl_blind_party_for_viewer(&controls, "customer", "shipper"),
            Some("Acme Secret Origin")
        );
        assert_eq!(
            ltl_blind_party_for_viewer(&controls, "internal", "consignee"),
            Some("Sensitive Retail DC")
        );
        assert_eq!(
            ltl_blind_party_for_viewer(&controls, "carrier", "shipper"),
            Some("Saber Fulfillment")
        );
        assert_eq!(
            ltl_blind_party_for_viewer(&controls, "consignee", "shipper"),
            Some("Saber Fulfillment")
        );

        let document = ltl_blind_shipment_external_document(&controls, "bol");
        assert_eq!(document.document_type, "bol");
        assert_eq!(document.shipper, "Saber Fulfillment");
        assert_eq!(document.consignee, "Regional Receiving");
        assert_eq!(
            document.redacted_fields,
            vec!["actual_shipper", "actual_consignee"]
        );
        assert_eq!(
            ltl_blind_shipment_audit_event(&controls),
            "ltl_blind_shipment:ltl-101:shipper=true:consignee=true:ops@saber.example"
        );

        let missing_display_shipper = LtlBlindShipmentInput {
            display_shipper: " ".to_string(),
            ..input.clone()
        };
        assert_eq!(
            ltl_apply_blind_shipment_controls(&missing_display_shipper),
            Err("ltl_blind_display_shipper_required")
        );

        let missing_display_consignee = LtlBlindShipmentInput {
            display_consignee: " ".to_string(),
            ..input
        };
        assert_eq!(
            ltl_apply_blind_shipment_controls(&missing_display_consignee),
            Err("ltl_blind_display_consignee_required")
        );
    }

    #[test]
    fn ltl_interline_carrier_support_tracks_handoff_references_liability_documents_and_audit() {
        assert_eq!(
            ltl_order_interline_route(":order_id"),
            "/api/ltl/orders/:order_id/interline-carriers"
        );
        assert_eq!(
            ltl_order_interline_handoff_route(":order_id", ":interline_id"),
            "/api/ltl/orders/:order_id/interline-carriers/:interline_id/handoff"
        );
        assert_eq!(
            ltl_supported_interline_handoff_states(),
            vec!["planned", "tendered", "handed_off", "accepted", "exception"]
        );

        let request = LtlInterlineCarrierInput {
            order_id: "ltl-101".to_string(),
            interline_carrier: "Regional Carrier B".to_string(),
            handoff_point: "Memphis Breakbulk".to_string(),
            handoff_state: "handed_off".to_string(),
            interline_pro: "INT-PRO-7788".to_string(),
            reference_mapping: vec![
                ("primary_pro".to_string(), "PRO-1001".to_string()),
                ("interline_pro".to_string(), "INT-PRO-7788".to_string()),
                ("handoff_reference".to_string(), "MEM-DOCK-44".to_string()),
            ],
            liability_cents: 175_000,
            handoff_events: vec!["terminal_departure:svc-mem".to_string()],
            documents: vec![
                "interline-bol-1".to_string(),
                "handoff-receipt-1".to_string(),
            ],
            actor: "interline@saber.example".to_string(),
        };

        let interline =
            ltl_create_interline_carrier(&request).expect("interline carrier should validate");
        assert_eq!(
            interline.interline_id,
            "ltl-101-interline-regional-carrier-b"
        );
        assert_eq!(interline.interline_carrier, "Regional Carrier B");
        assert_eq!(interline.handoff_point, "Memphis Breakbulk");
        assert_eq!(interline.handoff_state, "handed_off");
        assert_eq!(interline.interline_pro.as_deref(), Some("INT-PRO-7788"));
        assert_eq!(interline.liability_cents, 175_000);
        assert_eq!(interline.handoff_events, vec!["terminal_departure:svc-mem"]);
        assert_eq!(
            interline.documents,
            vec!["interline-bol-1", "handoff-receipt-1"]
        );
        assert_eq!(
            ltl_interline_reference_value(&interline, "handoff_reference"),
            Some("MEM-DOCK-44")
        );

        let accepted = ltl_update_interline_handoff(
            &interline,
            "accepted",
            "carrier accepted interline freight",
            "carrier-rep@saber.example",
        )
        .expect("handoff update should validate");
        assert_eq!(accepted.handoff_state, "accepted");
        assert_eq!(
            accepted.handoff_note.as_deref(),
            Some("carrier accepted interline freight")
        );
        assert_eq!(
            accepted.updated_by.as_deref(),
            Some("carrier-rep@saber.example")
        );

        let missing_documents = LtlInterlineCarrierInput {
            documents: vec![],
            ..request.clone()
        };
        assert_eq!(
            ltl_create_interline_carrier(&missing_documents).unwrap_err(),
            "ltl_interline_document_required"
        );

        let negative_liability = LtlInterlineCarrierInput {
            liability_cents: -1,
            ..request
        };
        assert_eq!(
            ltl_create_interline_carrier(&negative_liability).unwrap_err(),
            "ltl_interline_liability_invalid"
        );

        assert_eq!(
            ltl_interline_audit_event(&accepted, "handoff", "carrier-rep@saber.example"),
            "ltl_interline_handoff:ltl-101-interline-regional-carrier-b:Regional Carrier B:Memphis Breakbulk:accepted:carrier-rep@saber.example"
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
                "carrier_delay",
                "terminal_hold",
                "will_call"
            ]
        );

        let draft = LtlExceptionInput {
            order_id: "ltl-101".to_string(),
            company_scope: "Saber Logistics".to_string(),
            exception_type: "damage".to_string(),
            owner: "claims@saber.example".to_string(),
            reason: "Pallet crushed at terminal".to_string(),
            severity: "high".to_string(),
            carrier: "Carrier A".to_string(),
            source_event_id: Some("provider-terminal-22".to_string()),
            document_ids: vec!["photo-damage-1".to_string(), "dr-101".to_string()],
            next_action: "Request carrier inspection".to_string(),
            due_at: "2026-07-08T16:00:00Z".to_string(),
            created_at: "2026-07-07T18:45:00Z".to_string(),
            actor: "operator@saber.example".to_string(),
            idempotency_key: "exception-ltl-101-damage-v1".to_string(),
            csrf_token: "ltl-orders.v1".to_string(),
            internal_note: "Carrier dock photo includes private claim strategy".to_string(),
            provider_payload_reference: Some("raw-provider-event-22".to_string()),
        };

        let exception = ltl_create_exception(&draft, &["ltl.orders.exceptions"], &[])
            .expect("exception should validate");
        assert_eq!(exception.exception_id, "ltl-101-damage");
        assert_eq!(exception.order_id, "ltl-101");
        assert_eq!(exception.company_scope, "Saber Logistics");
        assert_eq!(exception.label, "Damage");
        assert_eq!(exception.state, "open");
        assert_eq!(exception.owner, "claims@saber.example");
        assert_eq!(exception.document_ids, vec!["photo-damage-1", "dr-101"]);
        assert_eq!(exception.next_action, "Request carrier inspection");
        assert_eq!(exception.due_at, "2026-07-08T16:00:00Z");
        assert_eq!(exception.route, "/api/ltl/orders/ltl-101/exceptions");
        assert_eq!(exception.audit_state, "audit_required");
        assert_eq!(
            exception.customer_visible_summary,
            "Damage exception is open. Next action: Request carrier inspection."
        );
        assert_eq!(exception.internal_note_redacted, "[redacted]");
        assert_eq!(exception.provider_payload_redacted, "[redacted]");
        assert_eq!(
            exception.audit_references,
            vec!["created:operator@saber.example:exception-ltl-101-damage-v1"]
        );

        let escalation = ltl_escalate_exception(
            &exception,
            &LtlExceptionEscalationRequest {
                escalated_to: "supervisor@saber.example".to_string(),
                reason: "Carrier response overdue".to_string(),
                escalated_at: "2026-07-07T19:10:00Z".to_string(),
                actor: "operator@saber.example".to_string(),
                idempotency_key: "exception-ltl-101-damage-escalate-v1".to_string(),
                csrf_token: "ltl-orders.v1".to_string(),
            },
            &["ltl.orders.exceptions"],
            &[],
        )
        .expect("escalation should validate");
        assert_eq!(escalation.state, "escalated");
        assert_eq!(
            escalation.escalated_to.as_deref(),
            Some("supervisor@saber.example")
        );
        assert_eq!(
            escalation.escalation_owner.as_deref(),
            Some("supervisor@saber.example")
        );
        assert_eq!(escalation.next_action, "Escalated to supervisor@saber.example");
        assert_eq!(
            escalation.audit_references[1],
            "escalated:operator@saber.example:exception-ltl-101-damage-escalate-v1"
        );

        let resolved = ltl_resolve_exception(
            &escalation,
            &LtlExceptionResolutionRequest {
                resolution: "Replacement approved".to_string(),
                resolved_by: "operator@saber.example".to_string(),
                resolved_at: "2026-07-07T20:00:00Z".to_string(),
                actor: "operator@saber.example".to_string(),
                document_ids: vec!["resolution-photo".to_string()],
                idempotency_key: "exception-ltl-101-damage-resolve-v1".to_string(),
                csrf_token: "ltl-orders.v1".to_string(),
            },
            &["ltl.orders.exceptions"],
            &[],
        )
        .expect("resolution should validate");
        assert_eq!(resolved.state, "resolved");
        assert_eq!(resolved.resolution.as_deref(), Some("Replacement approved"));
        assert_eq!(resolved.document_ids, vec!["photo-damage-1", "dr-101", "resolution-photo"]);
        assert_eq!(
            resolved.audit_references[2],
            "resolved:operator@saber.example:exception-ltl-101-damage-resolve-v1"
        );
        assert_eq!(
            ltl_exception_customer_view(&resolved).hidden_fields,
            vec![
                "internal_note",
                "provider_payload_reference",
                "audit_references",
                "carrier_private_data"
            ]
        );

        let missing_owner = LtlExceptionInput {
            owner: "".to_string(),
            ..draft.clone()
        };
        assert_eq!(
            ltl_create_exception(&missing_owner, &["ltl.orders.exceptions"], &[]).unwrap_err(),
            "ltl_exception_owner_required"
        );

        let missing_reason = LtlExceptionInput {
            reason: " ".to_string(),
            ..draft.clone()
        };
        assert_eq!(
            ltl_create_exception(&missing_reason, &["ltl.orders.exceptions"], &[]).unwrap_err(),
            "ltl_exception_reason_required"
        );
        assert_eq!(
            ltl_create_exception(&draft, &["ltl.orders.view"], &[]).unwrap_err(),
            "ltl_exception_not_permitted"
        );
        assert_eq!(
            ltl_create_exception(
                &LtlExceptionInput {
                    company_scope: "Other Company".to_string(),
                    ..draft.clone()
                },
                &["ltl.orders.exceptions"],
                &[],
            )
            .unwrap_err(),
            "ltl_exception_cross_company_forbidden"
        );
        assert_eq!(
            ltl_create_exception(
                &draft,
                &["ltl.orders.exceptions"],
                &["exception-ltl-101-damage-v1".to_string()],
            )
            .unwrap_err(),
            "ltl_exception_idempotency_conflict"
        );

        assert_eq!(
            ltl_exception_audit_event(&exception, "created", "operator@saber.example"),
            "ltl_exception_created:ltl-101-damage:Saber Logistics:damage:claims@saber.example:open:2:operator@saber.example"
        );
        assert_eq!(
            ltl_exception_audit_event(&escalation, "escalated", "operator@saber.example"),
            "ltl_exception_escalated:ltl-101-damage:Saber Logistics:damage:claims@saber.example:escalated:2:operator@saber.example"
        );
        assert_eq!(
            ltl_exception_audit_event(&resolved, "resolved", "operator@saber.example"),
            "ltl_exception_resolved:ltl-101-damage:Saber Logistics:damage:claims@saber.example:resolved:3:operator@saber.example"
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

    #[test]
    fn ltl_billing_readiness_blocks_handoff_until_required_data_is_ready() {
        assert_eq!(
            ltl_order_billing_readiness_route(":order_id"),
            "/api/ltl/orders/:order_id/billing-readiness"
        );
        assert_eq!(
            ltl_order_billing_handoff_route(":order_id"),
            "/api/ltl/orders/:order_id/billing-handoff"
        );

        let ready = LtlBillingReadinessInput {
            order_id: "ltl-101".to_string(),
            has_pod: true,
            has_carrier_invoice: true,
            quoted_rate_cents: Some(125_000),
            accessorials_approved: true,
            reweigh_resolved: true,
            reclass_resolved: true,
            customer_billing_rules_passed: true,
            missing_documents: vec![],
        };
        let ready_state = ltl_evaluate_billing_readiness(&ready).expect("ready input validates");
        assert_eq!(ready_state.state, "billing_ready");
        assert_eq!(ready_state.can_handoff, true);
        assert_eq!(ready_state.blockers, Vec::<String>::new());
        assert_eq!(
            ltl_billing_handoff(&ready_state, "billing@saber.example").expect("handoff allowed"),
            "ltl_billing_handoff:ltl-101:billing_ready:billing@saber.example"
        );

        let blocked = LtlBillingReadinessInput {
            has_pod: false,
            has_carrier_invoice: false,
            quoted_rate_cents: None,
            accessorials_approved: false,
            reweigh_resolved: false,
            reclass_resolved: false,
            customer_billing_rules_passed: false,
            missing_documents: vec!["pod".to_string(), "carrier_invoice".to_string()],
            ..ready
        };
        let blocked_state =
            ltl_evaluate_billing_readiness(&blocked).expect("blocked input validates");
        assert_eq!(blocked_state.state, "billing_hold");
        assert_eq!(blocked_state.can_handoff, false);
        assert_eq!(
            blocked_state.blockers,
            vec![
                "pod_missing",
                "carrier_invoice_missing",
                "quoted_rate_missing",
                "accessorials_unapproved",
                "reweigh_unresolved",
                "reclass_unresolved",
                "customer_billing_rule_failed",
                "missing_document:pod",
                "missing_document:carrier_invoice"
            ]
        );
        assert_eq!(
            ltl_billing_handoff(&blocked_state, "billing@saber.example").unwrap_err(),
            "ltl_billing_handoff_blocked"
        );
        assert_eq!(
            ltl_billing_readiness_audit_event(&blocked_state, "operator@saber.example"),
            "ltl_billing_readiness:ltl-101:billing_hold:9:operator@saber.example"
        );
    }

    #[test]
    fn ltl_billing_handoff_packages_accounting_evidence_and_blocks_duplicates() {
        assert_eq!(
            ltl_order_billing_handoff_route(":order_id"),
            "/api/ltl/orders/:order_id/billing-handoff"
        );

        let readiness = LtlBillingReadinessState {
            order_id: "ltl-101".to_string(),
            state: "billing_ready".to_string(),
            can_handoff: true,
            blockers: vec![],
        };
        let request = LtlBillingHandoffRequest {
            order_id: "ltl-101".to_string(),
            company_scope: "Saber Logistics".to_string(),
            actor: "billing@saber.example".to_string(),
            idempotency_key: "handoff-ltl-101-v1".to_string(),
            csrf_token: "ltl-orders.v1".to_string(),
            approved_charge_ids: vec!["charge-linehaul".to_string(), "charge-fuel".to_string()],
            accessorial_ids: vec!["accessorial-liftgate".to_string()],
            carrier_selection_id: "carrier-selection-101".to_string(),
            document_ids: vec!["pod-101".to_string(), "invoice-101".to_string()],
            label_ids: vec!["label-1".to_string(), "label-2".to_string()],
            tracking_event_ids: vec!["pickup-evt".to_string(), "delivery-evt".to_string()],
            audit_reference_ids: vec!["audit-create".to_string(), "audit-billing".to_string()],
            accounting_target: "accounting_work_queue".to_string(),
            include_margin: true,
            private_note: "Customer disputed margin internally".to_string(),
        };
        let prior_keys = vec!["handoff-ltl-100-v1".to_string()];

        let package = ltl_create_billing_handoff_package(
            &request,
            &readiness,
            &["ltl.orders.billing"],
            &prior_keys,
        )
        .expect("billing handoff package validates");
        assert_eq!(package.handoff_id, "ltl-101-handoff-handoff-ltl-101-v1");
        assert_eq!(package.route, "/api/ltl/orders/ltl-101/billing-handoff");
        assert_eq!(package.handoff_status, "ready_for_accounting");
        assert_eq!(package.accounting_target, "accounting_work_queue");
        assert_eq!(
            package.evidence_package,
            vec![
                "charges=2",
                "accessorials=1",
                "carrier_selection=carrier-selection-101",
                "documents=2",
                "labels=2",
                "tracking_events=2",
                "audit_references=2"
            ]
        );
        assert_eq!(
            package.redaction,
            "margin_cost_private_notes_provider_payloads_credentials_customer_billing_rules_redacted"
        );
        assert_eq!(package.audit_state, "audit_required");
        assert_eq!(
            ltl_billing_handoff_audit_event(&package, "create"),
            "ltl_billing_handoff_create:ltl-101:Saber Logistics:ready_for_accounting:7:billing@saber.example"
        );

        assert_eq!(
            ltl_create_billing_handoff_package(
                &request,
                &readiness,
                &["ltl.orders.view"],
                &prior_keys,
            )
            .unwrap_err(),
            "ltl_billing_handoff_permission_required"
        );

        assert_eq!(
            ltl_create_billing_handoff_package(
                &LtlBillingHandoffRequest {
                    idempotency_key: "handoff-ltl-100-v1".to_string(),
                    ..request.clone()
                },
                &readiness,
                &["search.accounting"],
                &prior_keys,
            )
            .unwrap_err(),
            "ltl_billing_handoff_duplicate"
        );

        assert_eq!(
            ltl_create_billing_handoff_package(
                &LtlBillingHandoffRequest {
                    csrf_token: "wrong".to_string(),
                    ..request.clone()
                },
                &readiness,
                &["ltl.orders.billing"],
                &[],
            )
            .unwrap_err(),
            "ltl_billing_handoff_csrf_required"
        );

        assert_eq!(
            ltl_create_billing_handoff_package(
                &request,
                &LtlBillingReadinessState {
                    can_handoff: false,
                    blockers: vec!["pod_missing".to_string()],
                    ..readiness
                },
                &["ltl.orders.billing"],
                &[],
            )
            .unwrap_err(),
            "ltl_billing_handoff_blocked"
        );
    }

    #[test]
    fn ltl_third_party_billing_validates_terms_account_payer_and_audits_changes() {
        assert_eq!(
            ltl_order_third_party_billing_route(":order_id"),
            "/api/ltl/orders/:order_id/third-party-billing"
        );
        assert_eq!(
            ltl_order_third_party_billing_validation_route(":order_id"),
            "/api/ltl/orders/:order_id/third-party-billing/validate"
        );

        let prepaid = LtlThirdPartyBillingInput {
            order_id: "ltl-101".to_string(),
            billing_terms: "prepaid".to_string(),
            payer: "Acme Foods".to_string(),
            billing_account: "ACME-100".to_string(),
            third_party_payer: "".to_string(),
            actor: "billing@saber.example".to_string(),
        };
        let prepaid_state =
            ltl_apply_third_party_billing(&prepaid).expect("prepaid billing validates");
        assert_eq!(prepaid_state.billing_terms, "prepaid");
        assert_eq!(prepaid_state.payer, "Acme Foods");
        assert_eq!(prepaid_state.billing_account, "ACME-100");
        assert_eq!(prepaid_state.third_party_payer, None);
        assert_eq!(prepaid_state.third_party_required, false);
        assert_eq!(prepaid_state.validation_state, "valid");
        assert_eq!(
            ltl_validate_third_party_billing_account(&prepaid_state, &["ACME-100"]),
            Ok(())
        );

        let collect = LtlThirdPartyBillingInput {
            billing_terms: "collect".to_string(),
            payer: "Consignee AP".to_string(),
            billing_account: "COL-409".to_string(),
            ..prepaid.clone()
        };
        let collect_state =
            ltl_apply_third_party_billing(&collect).expect("collect billing validates");
        assert_eq!(collect_state.billing_terms, "collect");
        assert_eq!(collect_state.payer, "Consignee AP");
        assert_eq!(collect_state.billing_account, "COL-409");
        assert_eq!(collect_state.third_party_required, false);

        let third_party = LtlThirdPartyBillingInput {
            billing_terms: "third_party".to_string(),
            payer: "Broker Billing".to_string(),
            billing_account: "3P-7788".to_string(),
            third_party_payer: "Retailer AR".to_string(),
            ..prepaid.clone()
        };
        let third_party_state =
            ltl_apply_third_party_billing(&third_party).expect("third-party billing validates");
        assert_eq!(third_party_state.billing_terms, "third_party");
        assert_eq!(third_party_state.payer, "Broker Billing");
        assert_eq!(third_party_state.billing_account, "3P-7788");
        assert_eq!(
            third_party_state.third_party_payer.as_deref(),
            Some("Retailer AR")
        );
        assert_eq!(third_party_state.third_party_required, true);
        assert_eq!(
            ltl_validate_third_party_billing_account(&third_party_state, &["ACME-100"]),
            Err("ltl_billing_account_not_found")
        );
        assert_eq!(
            ltl_third_party_billing_audit_event(
                &prepaid_state,
                &third_party_state,
                "billing@saber.example"
            ),
            "ltl_third_party_billing_changed:ltl-101:prepaid->third_party:Acme Foods->Broker Billing:ACME-100->3P-7788:billing@saber.example"
        );

        let invalid_terms = LtlThirdPartyBillingInput {
            billing_terms: "bill_later".to_string(),
            ..prepaid.clone()
        };
        assert_eq!(
            ltl_apply_third_party_billing(&invalid_terms),
            Err("ltl_billing_terms_invalid")
        );

        let missing_account = LtlThirdPartyBillingInput {
            billing_account: " ".to_string(),
            ..prepaid.clone()
        };
        assert_eq!(
            ltl_apply_third_party_billing(&missing_account),
            Err("ltl_billing_account_required")
        );

        let missing_payer = LtlThirdPartyBillingInput {
            payer: " ".to_string(),
            ..prepaid.clone()
        };
        assert_eq!(
            ltl_apply_third_party_billing(&missing_payer),
            Err("ltl_billing_payer_required")
        );

        let missing_third_party_payer = LtlThirdPartyBillingInput {
            third_party_payer: " ".to_string(),
            ..third_party
        };
        assert_eq!(
            ltl_apply_third_party_billing(&missing_third_party_payer),
            Err("ltl_third_party_payer_required")
        );
    }

    #[test]
    fn ltl_carrier_invoice_audit_flags_overcharges_missing_docs_and_unmatched_invoices() {
        assert_eq!(
            ltl_order_carrier_invoice_audit_route(":order_id"),
            "/api/ltl/orders/:order_id/carrier-invoice-audit"
        );

        let clean = LtlCarrierInvoiceAuditInput {
            order_id: "ltl-101".to_string(),
            invoice_id: "inv-7001".to_string(),
            carrier: "Carrier A".to_string(),
            carrier_invoice_cents: 129_500,
            quoted_total_cents: 120_000,
            tariff_total_cents: 120_000,
            approved_accessorial_cents: 5_000,
            reweigh_adjustment_cents: 3_000,
            reclass_adjustment_cents: 1_500,
            document_ids: vec!["pod-1".to_string(), "invoice-pdf-1".to_string()],
            matched_invoice: true,
            actor: "audit@saber.example".to_string(),
        };
        let clean_audit = ltl_audit_carrier_invoice(&clean).expect("clean invoice audit validates");
        assert_eq!(clean_audit.expected_total_cents, 129_500);
        assert_eq!(clean_audit.overcharge_cents, 0);
        assert_eq!(clean_audit.flags, Vec::<String>::new());
        assert_eq!(clean_audit.result_state, "matched");
        assert_eq!(
            clean_audit.reason,
            "carrier_invoice_matches_quote_tariff_and_adjustments"
        );

        let overcharge = LtlCarrierInvoiceAuditInput {
            carrier_invoice_cents: 139_500,
            document_ids: vec![],
            matched_invoice: false,
            ..clean
        };
        let overcharge_audit =
            ltl_audit_carrier_invoice(&overcharge).expect("overcharge audit validates");
        assert_eq!(overcharge_audit.expected_total_cents, 129_500);
        assert_eq!(overcharge_audit.overcharge_cents, 10_000);
        assert_eq!(
            overcharge_audit.flags,
            vec![
                "overcharge:10000".to_string(),
                "missing_documents".to_string(),
                "unmatched_invoice".to_string()
            ]
        );
        assert_eq!(overcharge_audit.result_state, "review_required");
        assert_eq!(
            overcharge_audit.reason,
            "overcharge:10000,missing_documents,unmatched_invoice"
        );
        assert_eq!(
            ltl_carrier_invoice_audit_event(&overcharge_audit, "audit@saber.example"),
            "ltl_carrier_invoice_audit:ltl-101:inv-7001:review_required:3:10000:audit@saber.example"
        );

        let tariff_mismatch = LtlCarrierInvoiceAuditInput {
            tariff_total_cents: 112_000,
            carrier_invoice_cents: 129_500,
            ..overcharge.clone()
        };
        assert!(ltl_audit_carrier_invoice(&tariff_mismatch)
            .expect("tariff mismatch audit validates")
            .flags
            .contains(&"tariff_mismatch:8000".to_string()));

        let missing_invoice = LtlCarrierInvoiceAuditInput {
            invoice_id: " ".to_string(),
            ..overcharge
        };
        assert_eq!(
            ltl_audit_carrier_invoice(&missing_invoice),
            Err("ltl_carrier_invoice_id_required")
        );
    }

    #[test]
    fn ltl_overcharge_dispute_workflow_links_invoice_evidence_deadline_and_status() {
        assert_eq!(
            ltl_order_overcharge_disputes_route(":order_id"),
            "/api/ltl/orders/:order_id/overcharge-disputes"
        );
        assert_eq!(
            ltl_order_overcharge_dispute_route(":order_id", ":dispute_id"),
            "/api/ltl/orders/:order_id/overcharge-disputes/:dispute_id"
        );

        let request = LtlOverchargeDisputeInput {
            order_id: "ltl-101".to_string(),
            invoice_id: "inv-7001".to_string(),
            carrier: "Carrier A".to_string(),
            audit_result_id: "audit-7001".to_string(),
            dispute_amount_cents: 10_000,
            reason: "Carrier invoice exceeds quote and approved adjustments".to_string(),
            deadline: "2026-07-31".to_string(),
            status: "draft".to_string(),
            evidence_documents: vec!["invoice-pdf-1".to_string(), "rate-proof-1".to_string()],
            actor: "billing@saber.example".to_string(),
        };
        let dispute =
            ltl_create_overcharge_dispute(&request).expect("overcharge dispute validates");
        assert_eq!(dispute.dispute_id, "ltl-101-inv-7001-overcharge-dispute");
        assert_eq!(dispute.order_id, "ltl-101");
        assert_eq!(dispute.invoice_id, "inv-7001");
        assert_eq!(dispute.audit_result_id, "audit-7001");
        assert_eq!(dispute.dispute_amount_cents, 10_000);
        assert_eq!(dispute.evidence_count, 2);
        assert_eq!(dispute.status, "draft");
        assert_eq!(dispute.link_state, "linked_to_ltl_order_and_invoice");

        let submitted = ltl_update_overcharge_dispute_status(
            &dispute,
            "submitted",
            "Submitted to carrier AP",
            "manager@saber.example",
        )
        .expect("status update validates");
        assert_eq!(submitted.status, "submitted");
        assert_eq!(
            submitted.status_note.as_deref(),
            Some("Submitted to carrier AP")
        );
        assert_eq!(
            submitted.updated_by.as_deref(),
            Some("manager@saber.example")
        );
        assert_eq!(
            ltl_overcharge_dispute_audit_event(&submitted, "status", "manager@saber.example"),
            "ltl_overcharge_dispute_status:ltl-101-inv-7001-overcharge-dispute:ltl-101:inv-7001:submitted:10000:manager@saber.example"
        );

        let missing_evidence = LtlOverchargeDisputeInput {
            evidence_documents: vec![],
            ..request.clone()
        };
        assert_eq!(
            ltl_create_overcharge_dispute(&missing_evidence),
            Err("ltl_overcharge_dispute_evidence_required")
        );

        let missing_deadline = LtlOverchargeDisputeInput {
            deadline: " ".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_create_overcharge_dispute(&missing_deadline),
            Err("ltl_overcharge_dispute_deadline_required")
        );

        let invalid_amount = LtlOverchargeDisputeInput {
            dispute_amount_cents: 0,
            ..request.clone()
        };
        assert_eq!(
            ltl_create_overcharge_dispute(&invalid_amount),
            Err("ltl_overcharge_dispute_amount_required")
        );

        assert_eq!(
            ltl_update_overcharge_dispute_status(
                &dispute,
                "needs_magic",
                "bad status",
                "manager@saber.example",
            ),
            Err("ltl_overcharge_dispute_status_invalid")
        );
    }

    #[test]
    fn ltl_customer_rebill_workflow_requires_approval_explanation_and_audits_decisions() {
        assert_eq!(
            ltl_order_customer_rebills_route(":order_id"),
            "/api/ltl/orders/:order_id/customer-rebills"
        );
        assert_eq!(
            ltl_order_customer_rebill_approval_route(":order_id", ":rebill_id"),
            "/api/ltl/orders/:order_id/customer-rebills/:rebill_id/approval"
        );

        let request = LtlCustomerRebillInput {
            order_id: "ltl-101".to_string(),
            invoice_id: "inv-7001".to_string(),
            source_type: "reweigh".to_string(),
            carrier_cost_delta_cents: 8_500,
            customer_rebill_cents: 8_500,
            explanation: "Carrier reweigh increased billable weight after delivery".to_string(),
            approval_state: "pending".to_string(),
            approved_by: "".to_string(),
            evidence_documents: vec!["scale-ticket-1".to_string()],
            actor: "billing@saber.example".to_string(),
        };
        let rebill = ltl_create_customer_rebill(&request).expect("rebill validates");
        assert_eq!(rebill.rebill_id, "ltl-101-inv-7001-reweigh-rebill");
        assert_eq!(rebill.order_id, "ltl-101");
        assert_eq!(rebill.invoice_id, "inv-7001");
        assert_eq!(rebill.source_type, "reweigh");
        assert_eq!(rebill.carrier_cost_delta_cents, 8_500);
        assert_eq!(rebill.customer_rebill_cents, 8_500);
        assert_eq!(rebill.evidence_count, 1);
        assert_eq!(rebill.approval_state, "pending");
        assert_eq!(rebill.release_state, "approval_required");

        let approved = ltl_approve_customer_rebill(
            &rebill,
            "approved",
            "manager@saber.example",
            "Approved with scale ticket evidence",
        )
        .expect("approval validates");
        assert_eq!(approved.approval_state, "approved");
        assert_eq!(approved.release_state, "rebill_ready");
        assert_eq!(
            approved.approved_by.as_deref(),
            Some("manager@saber.example")
        );
        assert_eq!(
            approved.approval_note.as_deref(),
            Some("Approved with scale ticket evidence")
        );
        assert_eq!(
            ltl_customer_rebill_audit_event(&approved, "approval", "manager@saber.example"),
            "ltl_customer_rebill_approval:ltl-101-inv-7001-reweigh-rebill:ltl-101:inv-7001:approved:8500:manager@saber.example"
        );

        let reclass = LtlCustomerRebillInput {
            source_type: "reclass".to_string(),
            evidence_documents: vec!["inspection-cert-1".to_string()],
            ..request.clone()
        };
        assert_eq!(
            ltl_create_customer_rebill(&reclass)
                .expect("reclass rebill validates")
                .source_type,
            "reclass"
        );

        let accessorial = LtlCustomerRebillInput {
            source_type: "accessorial".to_string(),
            evidence_documents: vec!["lumper-receipt-1".to_string()],
            ..request.clone()
        };
        assert_eq!(
            ltl_create_customer_rebill(&accessorial)
                .expect("accessorial rebill validates")
                .source_type,
            "accessorial"
        );

        let missing_explanation = LtlCustomerRebillInput {
            explanation: " ".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_create_customer_rebill(&missing_explanation),
            Err("ltl_customer_rebill_explanation_required")
        );

        let missing_evidence = LtlCustomerRebillInput {
            evidence_documents: vec![],
            ..request.clone()
        };
        assert_eq!(
            ltl_create_customer_rebill(&missing_evidence),
            Err("ltl_customer_rebill_evidence_required")
        );

        let invalid_amount = LtlCustomerRebillInput {
            customer_rebill_cents: 0,
            ..request.clone()
        };
        assert_eq!(
            ltl_create_customer_rebill(&invalid_amount),
            Err("ltl_customer_rebill_amount_required")
        );

        assert_eq!(
            ltl_approve_customer_rebill(&rebill, "approved", " ", "Approved"),
            Err("ltl_customer_rebill_approver_required")
        );
    }

    #[test]
    fn ltl_osd_detail_model_tracks_damage_shortage_overage_refusal_loss_and_claim_links() {
        assert_eq!(
            ltl_order_osd_details_route(":order_id"),
            "/api/ltl/orders/:order_id/osd-details"
        );
        assert_eq!(
            ltl_order_osd_claim_link_route(":order_id", ":osd_id"),
            "/api/ltl/orders/:order_id/osd-details/:osd_id/claim-link"
        );
        assert_eq!(
            ltl_valid_osd_types(),
            vec![
                "overage",
                "shortage",
                "damage",
                "concealed_damage",
                "refused",
                "lost"
            ]
        );

        let request = LtlOsdDetailInput {
            order_id: "ltl-101".to_string(),
            osd_type: "damage".to_string(),
            carrier: "Carrier A".to_string(),
            pieces_affected: 2,
            description: "Two cartons crushed at delivery".to_string(),
            photos: vec!["photo-1".to_string(), "photo-2".to_string()],
            documents: vec!["delivery-receipt-1".to_string()],
            liability_notes: "Carrier liability review required".to_string(),
            claim_id: None,
            actor: "claims@saber.example".to_string(),
        };
        let detail = ltl_create_osd_detail(&request).expect("osd detail validates");
        assert_eq!(detail.osd_id, "ltl-101-damage-osd");
        assert_eq!(detail.order_id, "ltl-101");
        assert_eq!(detail.osd_type, "damage");
        assert_eq!(detail.pieces_affected, 2);
        assert_eq!(detail.photo_count, 2);
        assert_eq!(detail.document_count, 1);
        assert_eq!(detail.claim_link_state, "claim_link_available");
        assert_eq!(detail.claim_id, None);

        let linked = ltl_link_osd_detail_to_claim(
            &detail,
            "ltl-101-damage-claim",
            "claims-manager@saber.example",
        )
        .expect("claim link validates");
        assert_eq!(linked.claim_id.as_deref(), Some("ltl-101-damage-claim"));
        assert_eq!(linked.claim_link_state, "linked_to_claim");
        assert_eq!(
            ltl_osd_detail_audit_event(&linked, "claim_link", "claims-manager@saber.example"),
            "ltl_osd_detail_claim_link:ltl-101-damage-osd:ltl-101:damage:2:linked_to_claim:claims-manager@saber.example"
        );

        for osd_type in ["overage", "shortage", "concealed_damage", "refused", "lost"] {
            let typed = LtlOsdDetailInput {
                osd_type: osd_type.to_string(),
                claim_id: Some(format!("ltl-101-{osd_type}-claim")),
                ..request.clone()
            };
            assert_eq!(
                ltl_create_osd_detail(&typed)
                    .expect("typed osd detail validates")
                    .osd_type,
                osd_type
            );
        }

        let missing_description = LtlOsdDetailInput {
            description: " ".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_create_osd_detail(&missing_description),
            Err("ltl_osd_description_required")
        );

        let missing_evidence = LtlOsdDetailInput {
            photos: vec![],
            documents: vec![],
            ..request.clone()
        };
        assert_eq!(
            ltl_create_osd_detail(&missing_evidence),
            Err("ltl_osd_evidence_required")
        );

        let invalid_pieces = LtlOsdDetailInput {
            pieces_affected: 0,
            ..request.clone()
        };
        assert_eq!(
            ltl_create_osd_detail(&invalid_pieces),
            Err("ltl_osd_pieces_required")
        );

        let invalid_type = LtlOsdDetailInput {
            osd_type: "weather".to_string(),
            ..request
        };
        assert_eq!(
            ltl_create_osd_detail(&invalid_type),
            Err("ltl_osd_type_invalid")
        );
    }

    #[test]
    fn ltl_delivery_receipt_parsing_extracts_signer_condition_and_routes_unclear_receipts() {
        assert_eq!(
            ltl_order_delivery_receipts_route(":order_id"),
            "/api/ltl/orders/:order_id/delivery-receipts"
        );
        assert_eq!(
            ltl_order_delivery_receipt_review_route(":order_id", ":receipt_id"),
            "/api/ltl/orders/:order_id/delivery-receipts/:receipt_id/review"
        );
        assert_eq!(
            ltl_valid_delivery_receipt_states(),
            vec![
                "signed",
                "short",
                "damaged",
                "clear",
                "refused",
                "exception"
            ]
        );

        let request = LtlDeliveryReceiptInput {
            order_id: "ltl-101".to_string(),
            receipt_state: "damaged".to_string(),
            signer: "Jordan Receiver".to_string(),
            signature_time: "2026-05-29T14:45:00-05:00".to_string(),
            notation: "Two cartons crushed".to_string(),
            delivery_condition: "damage visible at delivery".to_string(),
            document_id: "pod-77".to_string(),
            actor: "claims@saber.example".to_string(),
        };
        let receipt = ltl_parse_delivery_receipt(&request).expect("delivery receipt parses");
        assert_eq!(receipt.receipt_id, "ltl-101-delivery-receipt-pod-77");
        assert_eq!(receipt.order_id, "ltl-101");
        assert_eq!(receipt.receipt_state, "damaged");
        assert_eq!(receipt.signer, "Jordan Receiver");
        assert_eq!(receipt.signature_time, "2026-05-29T14:45:00-05:00");
        assert_eq!(receipt.notation.as_deref(), Some("Two cartons crushed"));
        assert_eq!(receipt.delivery_condition, "damage visible at delivery");
        assert!(receipt.review_required);
        assert_eq!(receipt.review_reason.as_deref(), Some("damaged_delivery"));
        assert_eq!(
            ltl_delivery_receipt_audit_event(&receipt, "review", "claims@saber.example"),
            "ltl_delivery_receipt_review:ltl-101-delivery-receipt-pod-77:ltl-101:damaged:review_required:claims@saber.example"
        );

        let clear = LtlDeliveryReceiptInput {
            receipt_state: "clear".to_string(),
            notation: " ".to_string(),
            delivery_condition: "Clean POD".to_string(),
            ..request.clone()
        };
        let clear_receipt = ltl_parse_delivery_receipt(&clear).expect("clear receipt parses");
        assert!(!clear_receipt.review_required);
        assert_eq!(clear_receipt.review_reason, None);
        assert_eq!(clear_receipt.notation, None);

        for (receipt_state, review_reason) in [
            ("signed", None),
            ("short", Some("short_delivery")),
            ("refused", Some("refused_delivery")),
            ("exception", Some("delivery_exception")),
        ] {
            let typed = LtlDeliveryReceiptInput {
                receipt_state: receipt_state.to_string(),
                notation: "Receiver notation".to_string(),
                ..request.clone()
            };
            let parsed = ltl_parse_delivery_receipt(&typed).expect("typed receipt parses");
            assert_eq!(parsed.receipt_state, receipt_state);
            assert_eq!(parsed.review_reason.as_deref(), review_reason);
        }

        let unclear = LtlDeliveryReceiptInput {
            receipt_state: "short".to_string(),
            notation: " ".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_parse_delivery_receipt(&unclear)
                .expect("unclear exception receipt parses")
                .review_reason
                .as_deref(),
            Some("unclear_receipt")
        );

        let missing_signer = LtlDeliveryReceiptInput {
            signer: " ".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_parse_delivery_receipt(&missing_signer),
            Err("ltl_delivery_receipt_signer_required")
        );

        let missing_condition = LtlDeliveryReceiptInput {
            delivery_condition: " ".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_parse_delivery_receipt(&missing_condition),
            Err("ltl_delivery_receipt_condition_required")
        );

        let invalid_state = LtlDeliveryReceiptInput {
            receipt_state: "pending".to_string(),
            ..request
        };
        assert_eq!(
            ltl_parse_delivery_receipt(&invalid_state),
            Err("ltl_delivery_receipt_state_invalid")
        );
    }

    #[test]
    fn ltl_reweigh_reclass_workflow_requires_evidence_approval_and_audits_decisions() {
        assert_eq!(
            ltl_order_reweigh_reclass_route(":order_id"),
            "/api/ltl/orders/:order_id/reweigh-reclass"
        );
        assert_eq!(
            ltl_order_reweigh_reclass_decision_route(":order_id", ":change_id"),
            "/api/ltl/orders/:order_id/reweigh-reclass/:change_id/decision"
        );

        let request = LtlReweighReclassInput {
            order_id: "ltl-101".to_string(),
            change_type: "reweigh".to_string(),
            carrier: "Carrier A".to_string(),
            original_weight_lbs: 1_000,
            revised_weight_lbs: 1_240,
            original_class: "70".to_string(),
            revised_class: "70".to_string(),
            original_cost_cents: 125_000,
            revised_cost_cents: 142_500,
            revenue_cents: 165_000,
            evidence_documents: vec!["scale-ticket-1".to_string()],
            approval_state: "pending".to_string(),
            customer_dispute_state: "not_disputed".to_string(),
            actor: "operator@saber.example".to_string(),
        };

        let change = ltl_create_reweigh_reclass_change(&request).expect("change validates");
        assert_eq!(change.change_id, "ltl-101-reweigh");
        assert_eq!(change.margin_impact_cents, -17_500);
        assert_eq!(change.approval_state, "pending");
        assert_eq!(change.customer_dispute_state, "not_disputed");

        let approved = ltl_decide_reweigh_reclass_change(
            &change,
            "approved",
            "customer_disputed",
            "manager@saber.example",
        )
        .expect("decision validates");
        assert_eq!(approved.approval_state, "approved");
        assert_eq!(approved.customer_dispute_state, "customer_disputed");
        assert_eq!(
            approved.decided_by.as_deref(),
            Some("manager@saber.example")
        );

        let missing_evidence = LtlReweighReclassInput {
            evidence_documents: vec![],
            ..request.clone()
        };
        assert_eq!(
            ltl_create_reweigh_reclass_change(&missing_evidence).unwrap_err(),
            "ltl_reweigh_reclass_evidence_required"
        );

        let reclass = LtlReweighReclassInput {
            change_type: "reclass".to_string(),
            revised_class: "92.5".to_string(),
            evidence_documents: vec!["inspection-photo-1".to_string()],
            ..request
        };
        let reclass_change =
            ltl_create_reweigh_reclass_change(&reclass).expect("reclass validates");
        assert_eq!(reclass_change.change_type, "reclass");
        assert_eq!(
            reclass_change.evidence_documents,
            vec!["inspection-photo-1"]
        );

        assert_eq!(
            ltl_reweigh_reclass_audit_event(&approved, "decision"),
            "ltl_reweigh_reclass_decision:ltl-101-reweigh:reweigh:approved:customer_disputed:manager@saber.example"
        );
    }

    #[test]
    fn ltl_claims_workflow_starts_from_osd_sources_tracks_documents_and_audits_status() {
        assert_eq!(
            ltl_order_claims_route(":order_id"),
            "/api/ltl/orders/:order_id/claims"
        );
        assert_eq!(
            ltl_order_claim_route(":order_id", ":claim_id"),
            "/api/ltl/orders/:order_id/claims/:claim_id"
        );
        assert_eq!(
            ltl_order_claim_documents_route(":order_id", ":claim_id"),
            "/api/ltl/orders/:order_id/claims/:claim_id/documents"
        );
        assert_eq!(
            ltl_valid_claim_sources(),
            vec!["damage", "shortage", "loss", "refusal"]
        );

        let request = LtlClaimInput {
            order_id: "ltl-101".to_string(),
            source_type: "damage".to_string(),
            carrier: "Carrier A".to_string(),
            claim_documents: vec!["claim-doc-1".to_string()],
            photos: vec!["photo-1".to_string(), "photo-2".to_string()],
            deadline: "2026-08-15".to_string(),
            liability_cents: 225_000,
            status: "open".to_string(),
            actor: "claims@saber.example".to_string(),
        };

        let claim = ltl_create_claim(&request).expect("claim validates");
        assert_eq!(claim.claim_id, "ltl-101-damage-claim");
        assert_eq!(claim.order_id, "ltl-101");
        assert_eq!(claim.carrier, "Carrier A");
        assert_eq!(claim.evidence_count, 3);
        assert_eq!(claim.liability_cents, 225_000);
        assert_eq!(claim.status, "open");

        let updated = ltl_update_claim_status(
            &claim,
            "carrier_review",
            "carrier acknowledged OSD packet",
            "claims-manager@saber.example",
        )
        .expect("status validates");
        assert_eq!(updated.status, "carrier_review");
        assert_eq!(
            updated.status_note.as_deref(),
            Some("carrier acknowledged OSD packet")
        );
        assert_eq!(
            updated.updated_by.as_deref(),
            Some("claims-manager@saber.example")
        );

        let missing_documents = LtlClaimInput {
            claim_documents: vec![],
            photos: vec![],
            ..request.clone()
        };
        assert_eq!(
            ltl_create_claim(&missing_documents).unwrap_err(),
            "ltl_claim_document_required"
        );

        let invalid_source = LtlClaimInput {
            source_type: "delay".to_string(),
            ..request
        };
        assert_eq!(
            ltl_create_claim(&invalid_source).unwrap_err(),
            "ltl_claim_source_invalid"
        );

        assert_eq!(
            ltl_claim_audit_event(&updated, "status", "claims-manager@saber.example"),
            "ltl_claim_status:ltl-101-damage-claim:ltl-101:damage:carrier_review:claims-manager@saber.example"
        );
    }

    #[test]
    fn ltl_margin_controls_calculate_gate_and_require_low_margin_approval() {
        assert_eq!(
            ltl_order_margin_controls_route(":order_id"),
            "/api/ltl/orders/:order_id/margin-controls"
        );
        assert_eq!(
            ltl_order_margin_approval_route(":order_id"),
            "/api/ltl/orders/:order_id/margin-controls/approval"
        );

        let input = LtlMarginControlInput {
            order_id: "ltl-101".to_string(),
            revenue_cents: 165_000,
            carrier_cost_cents: 142_500,
            accessorial_cost_cents: 12_000,
            adjustment_cents: -6_000,
            actual_cost_cents: 160_000,
            approval_state: "pending".to_string(),
            actor: "operator@saber.example".to_string(),
        };

        let state = ltl_evaluate_margin_controls(&input, &["ltl.margin.view"])
            .expect("margin controls validate");
        assert_eq!(state.expected_margin_cents, 4_500);
        assert_eq!(state.actual_margin_cents, 5_000);
        assert_eq!(state.expected_margin_percent_bps, 272);
        assert_eq!(state.actual_margin_percent_bps, 303);
        assert_eq!(state.margin_state, "approval_required");
        assert!(!state.can_release);
        assert!(!state.sensitive_values_restricted);

        let restricted =
            ltl_evaluate_margin_controls(&input, &[]).expect("restricted margin controls validate");
        assert!(restricted.sensitive_values_restricted);
        assert_eq!(
            ltl_margin_visible_value(&restricted, restricted.revenue_cents),
            "Restricted"
        );

        let approved = ltl_approve_margin_controls(&state, "approved", "manager@saber.example")
            .expect("approval validates");
        assert_eq!(approved.approval_state, "approved");
        assert_eq!(
            approved.approved_by.as_deref(),
            Some("manager@saber.example")
        );
        assert!(approved.can_release);

        let negative = LtlMarginControlInput {
            revenue_cents: 140_000,
            actual_cost_cents: 160_000,
            ..input
        };
        let negative_state = ltl_evaluate_margin_controls(&negative, &["ltl.margin.view"])
            .expect("negative margin validates");
        assert_eq!(negative_state.margin_state, "negative_margin");
        assert!(!negative_state.can_release);

        assert_eq!(
            ltl_margin_controls_audit_event(&approved, "approval", "manager@saber.example"),
            "ltl_margin_approval:ltl-101:approved:4500:5000:manager@saber.example"
        );
    }

    #[test]
    fn ltl_order_lifecycle_state_machine_allows_expected_transitions_blocks_invalid_and_audits() {
        assert_eq!(
            ltl_order_lifecycle_transition_route(":order_id"),
            "/api/ltl/orders/:order_id/lifecycle-transitions"
        );
        assert_eq!(
            ltl_lifecycle_statuses(),
            vec![
                "draft",
                "rated",
                "tendered",
                "pickup_scheduled",
                "picked_up",
                "in_transit",
                "delivered",
                "billed",
                "closed",
                "canceled"
            ]
        );
        assert_eq!(
            ltl_lifecycle_next_statuses("draft"),
            vec!["rated", "canceled"]
        );
        assert_eq!(
            ltl_lifecycle_next_statuses("delivered"),
            vec!["billed", "canceled"]
        );
        assert_eq!(ltl_lifecycle_next_statuses("closed"), Vec::<&str>::new());

        let request = LtlLifecycleTransitionRequest {
            order_id: "ltl-101".to_string(),
            current_status: "draft".to_string(),
            next_status: "rated".to_string(),
            actor: "ops@saber.example".to_string(),
            reason: Some("rated from tariff quote".to_string()),
            occurred_at: "2026-06-01T12:00:00Z".to_string(),
            correlation_id: "corr-101".to_string(),
        };
        let transition =
            ltl_apply_lifecycle_transition(&request).expect("draft to rated validates");
        assert_eq!(transition.order_id, "ltl-101");
        assert_eq!(transition.previous_status, "draft");
        assert_eq!(transition.status, "rated");
        assert_eq!(
            transition.route,
            "/api/ltl/orders/ltl-101/lifecycle-transitions"
        );
        assert_eq!(transition.audit_state, "audit_required");
        assert_eq!(
            ltl_lifecycle_transition_audit_event(&transition),
            "ltl_lifecycle_transition:ltl-101:draft->rated:ops@saber.example:corr-101"
        );

        let invalid = LtlLifecycleTransitionRequest {
            current_status: "draft".to_string(),
            next_status: "in_transit".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_apply_lifecycle_transition(&invalid),
            Err("ltl_lifecycle_transition_invalid")
        );
        let missing_actor = LtlLifecycleTransitionRequest {
            actor: " ".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_apply_lifecycle_transition(&missing_actor),
            Err("ltl_lifecycle_actor_required")
        );
        let closed = LtlLifecycleTransitionRequest {
            current_status: "closed".to_string(),
            next_status: "canceled".to_string(),
            ..request
        };
        assert_eq!(
            ltl_apply_lifecycle_transition(&closed),
            Err("ltl_lifecycle_transition_invalid")
        );
    }

    #[test]
    fn ltl_cancellation_workflow_applies_stage_rules_requires_reason_and_audits_notifications() {
        assert_eq!(
            ltl_order_cancel_route(":order_id"),
            "/api/ltl/orders/:order_id/cancel"
        );
        assert_eq!(
            ltl_cancellation_stage("draft"),
            Some(LtlCancellationStage::BeforeTender)
        );
        assert_eq!(
            ltl_cancellation_stage("tendered"),
            Some(LtlCancellationStage::AfterTender)
        );
        assert_eq!(
            ltl_cancellation_stage("pickup_scheduled"),
            Some(LtlCancellationStage::AfterPickupRequest)
        );
        assert_eq!(
            ltl_cancellation_stage("picked_up"),
            Some(LtlCancellationStage::AfterPickup)
        );

        let draft_cancel = LtlCancellationRequest {
            order_id: "ltl-101".to_string(),
            current_status: "draft".to_string(),
            reason_code: "customer_request".to_string(),
            reason_note: "Customer asked to stop before tender".to_string(),
            actor: "ops@saber.example".to_string(),
            occurred_at: "2026-06-01T12:00:00Z".to_string(),
            correlation_id: "cancel-101".to_string(),
            carrier: None,
            tender_id: None,
            pickup_confirmation: None,
            return_required: false,
        };
        let canceled = ltl_cancel_order(&draft_cancel).expect("pre-tender cancellation validates");
        assert_eq!(canceled.status, "canceled");
        assert_eq!(canceled.stage, LtlCancellationStage::BeforeTender);
        assert_eq!(canceled.carrier_notification_state, "not_required");
        assert!(!canceled.return_required);
        assert_eq!(
            ltl_cancellation_audit_event(&canceled),
            "ltl_cancellation:ltl-101:before_tender:customer_request:not_required:ops@saber.example:cancel-101"
        );

        let tender_cancel = LtlCancellationRequest {
            current_status: "tendered".to_string(),
            carrier: Some("Carrier A".to_string()),
            tender_id: Some("tender-44".to_string()),
            ..draft_cancel.clone()
        };
        let tender_canceled =
            ltl_cancel_order(&tender_cancel).expect("after tender cancellation validates");
        assert_eq!(tender_canceled.stage, LtlCancellationStage::AfterTender);
        assert_eq!(tender_canceled.carrier_notification_state, "required");
        assert!(!tender_canceled.return_required);

        let pickup_request_cancel = LtlCancellationRequest {
            current_status: "pickup_scheduled".to_string(),
            pickup_confirmation: Some("PU-7788".to_string()),
            ..tender_cancel.clone()
        };
        let pickup_request_canceled = ltl_cancel_order(&pickup_request_cancel)
            .expect("after pickup request cancellation validates");
        assert_eq!(
            pickup_request_canceled.stage,
            LtlCancellationStage::AfterPickupRequest
        );
        assert_eq!(
            pickup_request_canceled.carrier_notification_state,
            "pickup_cancellation_required"
        );

        let after_pickup_cancel = LtlCancellationRequest {
            current_status: "picked_up".to_string(),
            return_required: true,
            ..pickup_request_cancel.clone()
        };
        let after_pickup =
            ltl_cancel_order(&after_pickup_cancel).expect("after pickup cancellation validates");
        assert_eq!(after_pickup.stage, LtlCancellationStage::AfterPickup);
        assert!(after_pickup.return_required);
        assert_eq!(
            after_pickup.carrier_notification_state,
            "return_or_terminal_disposition_required"
        );

        let missing_reason = LtlCancellationRequest {
            reason_code: " ".to_string(),
            ..draft_cancel.clone()
        };
        assert_eq!(
            ltl_cancel_order(&missing_reason),
            Err("ltl_cancellation_reason_required")
        );
        let missing_carrier = LtlCancellationRequest {
            current_status: "tendered".to_string(),
            carrier: None,
            tender_id: Some("tender-44".to_string()),
            ..draft_cancel
        };
        assert_eq!(
            ltl_cancel_order(&missing_carrier),
            Err("ltl_cancellation_carrier_required")
        );
    }

    #[test]
    fn ltl_permissions_gate_routes_actions_legacy_aliases_and_admin() {
        assert_eq!(ltl_order_list_route(), "/api/ltl/orders");
        assert_eq!(
            ltl_order_update_route(":order_id"),
            "/api/ltl/orders/:order_id"
        );
        assert_eq!(ltl_order_export_route(), "/api/ltl/orders/export");
        assert_eq!(
            ltl_order_cancel_route(":order_id"),
            "/api/ltl/orders/:order_id/cancel"
        );
        assert_eq!(
            ltl_order_delete_route(":order_id"),
            "/api/ltl/orders/:order_id/delete"
        );

        assert_eq!(ltl_permission_gates().len(), 11);
        assert_eq!(
            ltl_permission_route("manage_claims"),
            Some("POST /api/ltl/orders/:order_id/claims")
        );
        assert_eq!(
            ltl_permission_error("approve_billing"),
            "ltl_permission_billing_required"
        );

        let operator = [
            "ltl.orders.view",
            "ltl.orders.create",
            "ltl.orders.rate",
            "ltl.orders.tender",
            "ltl.orders.documents",
        ];
        assert!(ltl_action_allowed("view", &operator));
        assert!(ltl_action_allowed("create", &operator));
        assert!(ltl_action_allowed("rate", &operator));
        assert!(ltl_action_allowed("tender", &operator));
        assert!(ltl_action_allowed("generate_documents", &operator));
        assert!(!ltl_action_allowed("cancel", &operator));
        assert!(!ltl_action_allowed("approve_billing", &operator));
        assert_eq!(
            ltl_require_permission("cancel", &operator).unwrap_err(),
            "ltl_permission_cancel_required"
        );

        let accounting = ["search.accounting"];
        assert!(ltl_action_allowed("approve_billing", &accounting));
        assert!(ltl_action_allowed("manage_claims", &accounting));
        assert!(!ltl_action_allowed("export", &accounting));

        let export = ["search.export"];
        assert!(ltl_action_allowed("export", &export));

        let admin = ["search.admin"];
        assert!(ltl_permission_gates()
            .iter()
            .all(|gate| ltl_action_allowed(gate.action, &admin)));
        assert_eq!(
            ltl_visible_actions(&["ltl.orders.admin"]),
            ltl_permission_gates()
                .iter()
                .map(|gate| gate.action)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn ltl_inspector_panel_summarizes_selected_order_sections_and_gates_actions_without_placeholder(
    ) {
        let order = LtlInspectorPanelOrder {
            order_id: "ltl-101".to_string(),
            order_number: "LTL-101".to_string(),
            status: "in_transit".to_string(),
            customer: "Acme Foods".to_string(),
            carrier: "Carrier A".to_string(),
            service_level: "standard".to_string(),
            pro_number: "PRO-7788".to_string(),
            pieces: 12,
            weight_lbs: 6400,
            freight_class: "70".to_string(),
            rate_id: "rate-44".to_string(),
            rate_total_cents: 129_500,
            tracking_event_count: 5,
            last_tracking_event: "Departed origin terminal".to_string(),
            document_count: 4,
            missing_documents: vec!["POD".to_string()],
            billing_state: "billing_hold".to_string(),
            exception_count: 1,
            claim_count: 1,
            audit_route: "/api/ltl/orders/ltl-101/audit".to_string(),
        };
        let operator = [
            "ltl.orders.view",
            "ltl.orders.documents",
            "ltl.orders.billing",
            "ltl.orders.claims",
            "ltl.orders.export",
        ];

        let sections = ltl_inspector_panel_sections(Some(&order), &operator);
        assert_eq!(
            sections
                .iter()
                .map(|section| section.section_key.as_str())
                .collect::<Vec<_>>(),
            vec![
                "summary",
                "freight",
                "rates",
                "tracking",
                "documents",
                "billing",
                "exceptions",
                "claims",
                "audit"
            ]
        );
        assert!(sections
            .iter()
            .any(|section| section.rows.contains(&"LTL-101".to_string())));
        assert!(sections
            .iter()
            .any(|section| section.rows.contains(&"6400 lb".to_string())));
        assert!(sections
            .iter()
            .any(|section| section.rows.contains(&"$1295.00".to_string())));
        assert!(sections.iter().any(|section| {
            section
                .rows
                .contains(&"Departed origin terminal".to_string())
        }));
        assert!(sections
            .iter()
            .any(|section| section.rows.contains(&"Missing: POD".to_string())));
        assert!(sections.iter().any(|section| {
            section
                .rows
                .contains(&"/api/ltl/orders/ltl-101/audit".to_string())
        }));

        let actions = ltl_inspector_panel_actions(&operator);
        assert!(actions
            .iter()
            .filter(|action| action.action != "view")
            .all(|action| action.allowed));
        let readonly_actions = ltl_inspector_panel_actions(&["ltl.orders.view"]);
        assert!(readonly_actions
            .iter()
            .filter(|action| action.action != "view")
            .all(|action| !action.allowed));

        let empty_sections = ltl_inspector_panel_sections(None, &operator);
        assert!(empty_sections.is_empty());
        assert!(!ltl_inspector_panel_contains_placeholder(&empty_sections));
        assert!(!ltl_inspector_panel_contains_placeholder(&sections));
    }

    #[test]
    fn ltl_operator_action_workflows_post_to_real_execution_routes_with_csrf_and_idempotency() {
        let order = LtlOrderApiRow {
            id: "00000000-0000-0000-0000-000000000101".to_string(),
            order_number: "LTL-1001".to_string(),
            customer_name: "Acme Foods".to_string(),
            shipper_name: "Acme Dock".to_string(),
            consignee_name: "Market DC".to_string(),
            carrier_name: Some("Carrier One".to_string()),
            origin_name: "Dallas".to_string(),
            destination_name: "Atlanta".to_string(),
            status: "rated".to_string(),
            billing_state: "not_ready".to_string(),
            total_pieces: 4,
            total_weight_lbs: "1800".to_string(),
            freight_summary: Some("4 pallets, class 70".to_string()),
            ..LtlOrderApiRow::default()
        };

        let actions = ltl_operator_action_workflow_requests(&order);
        let action_names = actions
            .iter()
            .map(|action| action.action.as_str())
            .collect::<Vec<_>>();
        assert_eq!(
            action_names,
            vec![
                "manual_quote",
                "select_carrier",
                "create_tender",
                "schedule_appointment",
                "add_tracking_event",
                "generate_document",
                "generate_label",
                "review_billing_readiness",
                "review_audit"
            ]
        );

        for action in &actions {
            assert!(
                action
                    .route
                    .starts_with("/api/ltl/orders/00000000-0000-0000-0000-000000000101"),
                "operator action must target the selected order route: {}",
                action.route
            );
            assert_ne!(
                action.method, "GET",
                "{} must mutate through a real POST workflow or open a read review",
                action.action
            );
            assert_eq!(action.csrf_header.as_deref(), Some("x-sabertms-csrf"));
            assert_eq!(action.csrf_token.as_deref(), Some("ltl-orders.v1"));
            assert!(
                action
                    .idempotency_key
                    .as_deref()
                    .unwrap_or_default()
                    .starts_with("ltl-action:"),
                "{} missing stable idempotency key",
                action.action
            );
            assert!(
                !action.payload.is_null(),
                "{} must carry a concrete backend payload",
                action.action
            );
        }

        assert!(actions
            .iter()
            .any(|action| action.route.ends_with("/manual-quotes")));
        assert!(actions
            .iter()
            .any(|action| action.route.ends_with("/carrier-selection")));
        assert!(actions
            .iter()
            .any(|action| action.route.ends_with("/tenders")));
        assert!(actions
            .iter()
            .any(|action| action.route.ends_with("/appointments")));
        assert!(actions
            .iter()
            .any(|action| action.route.ends_with("/tracking-events")));
        assert!(actions
            .iter()
            .any(|action| action.route.ends_with("/documents/generate")));
        assert!(actions
            .iter()
            .any(|action| action.route.ends_with("/labels")));
        assert!(actions
            .iter()
            .any(|action| action.route.ends_with("/billing-readiness")));
        assert!(actions
            .iter()
            .any(|action| action.route.ends_with("/audit")));

        let readonly = ltl_operator_action_allowed("manual_quote", &["ltl.orders.view"]);
        assert!(!readonly);
        assert!(ltl_operator_action_allowed(
            "manual_quote",
            &["ltl.orders.rate"]
        ));
        assert!(ltl_operator_action_allowed(
            "select_carrier",
            &["ltl.orders.select_carrier"]
        ));
        assert!(ltl_operator_action_allowed(
            "create_tender",
            &["ltl.orders.tender"]
        ));
        assert!(ltl_operator_action_allowed(
            "schedule_appointment",
            &["ltl.orders.appointments"]
        ));
        assert!(ltl_operator_action_allowed(
            "add_tracking_event",
            &["ltl.orders.tracking"]
        ));
        assert!(ltl_operator_action_allowed(
            "generate_document",
            &["ltl.orders.documents"]
        ));
        assert!(ltl_operator_action_allowed(
            "review_billing_readiness",
            &["ltl.orders.billing"]
        ));
    }

    #[test]
    fn ltl_test_contract_inventory_covers_required_domains_without_placeholder_data() {
        let contracts = ltl_order_test_route_contracts();
        let domains = ltl_order_test_coverage_domains();
        assert_eq!(
            domains,
            vec![
                "frontend",
                "inspector_panel",
                "backend",
                "middleware",
                "permission",
                "validation",
                "lifecycle",
                "cancellation",
                "route_contract",
                "rating",
                "rate_expiration",
                "dimensional_rating",
                "linear_feet",
                "volume_quote",
                "guaranteed_service",
                "lane_reliability",
                "kpis",
                "customer_sla",
                "carrier_scorecard",
                "data_import",
                "export_reporting",
                "observability",
                "customer_routing_constraints",
                "carrier_credentials",
                "label_format",
                "freight_hierarchy",
                "hazmat_documentation",
                "temperature_protection",
                "temperature_embargo",
                "provider_integrations",
                "customer_quote_expiration",
                "quote_conversion",
                "customer_approval",
                "manual_quote",
                "appointment_management",
                "tendering",
                "exception",
                "billing",
                "audit",
                "freight_class",
                "nmfc",
                "accessorials",
                "pickup_scheduling",
                "pickup_manifest",
                "driver_pickup_signoff",
                "dock_warehouse",
                "crossdock_pool",
                "final_mile_handoff",
                "partial_delivery",
                "refused_delivery",
                "redelivery",
                "storage_charges",
                "service_calendar",
                "tracking",
                "terminal_hold",
                "blind_shipment",
                "third_party_billing",
                "carrier_invoice_audit",
                "overcharge_dispute",
                "customer_rebill",
                "insurance_liability",
                "high_value_controls",
                "delivery_receipt",
                "osd_detail",
                "reweigh",
                "reclass",
                "claims"
            ]
        );
        assert!(domains
            .iter()
            .all(|domain| contracts.iter().any(|contract| contract.domain == *domain)));

        let routes = contracts
            .iter()
            .map(|contract| contract.route)
            .collect::<Vec<_>>();
        for route in [
            "/ltl-orders",
            "/api/ltl/orders",
            "/api/ltl/orders/rates",
            "/api/ltl/orders/:order_id/rate-expiration",
            "/api/ltl/orders/:order_id/rate-expiration/rerate",
            "/api/ltl/orders/:order_id/dimensional-rating",
            "/api/ltl/orders/:order_id/linear-feet",
            "/api/ltl/orders/:order_id/volume-quotes",
            "/api/ltl/orders/:order_id/volume-quotes/:volume_quote_id/response",
            "/api/ltl/orders/:order_id/volume-quotes/:volume_quote_id/decision",
            "/api/ltl/orders/:order_id/guaranteed-service",
            "/api/ltl/orders/:order_id/guaranteed-service/failure",
            "/api/ltl/orders/:order_id/lane-reliability",
            "/api/ltl/orders/:order_id/lane-reliability/refresh",
            "/api/ltl/orders/kpis",
            "/api/ltl/orders/kpis/refresh",
            "/api/ltl/orders/:order_id/sla-rules",
            "/api/ltl/orders/:order_id/sla-rules/classify",
            "/api/ltl/orders/:order_id/carrier-scorecards",
            "/api/ltl/orders/:order_id/carrier-scorecards/:carrier_id/refresh",
            "/api/ltl/orders/imports",
            "/api/ltl/orders/imports/validate",
            "/api/ltl/orders/imports/:import_id/review",
            "/api/ltl/orders/reports",
            "/api/ltl/orders/reports/:report_id/export",
            "/api/ltl/orders/:order_id/routing-constraints",
            "/api/ltl/orders/:order_id/carrier-credentials",
            "/api/ltl/orders/:order_id/carrier-credentials/validate",
            "/api/ltl/orders/:order_id/labels",
            "/api/ltl/orders/:order_id/labels/:label_id/regenerate",
            "/api/ltl/orders/:order_id/labels/:label_id/void",
            "/api/ltl/orders/:order_id/labels/:label_id/reprint",
            "/api/ltl/orders/:order_id/freight-hierarchy",
            "/api/ltl/orders/:order_id/hazmat-documents",
            "/api/ltl/orders/:order_id/hazmat-documents/validate",
            "/api/ltl/orders/:order_id/temperature-embargoes",
            "/api/ltl/orders/:order_id/temperature-embargoes/:embargo_id/override",
            "/api/ltl/orders/:order_id/providers/edi",
            "/api/ltl/orders/:order_id/providers/edi/:transaction",
            "/api/ltl/orders/:order_id/providers/api/:flow",
            "/api/ltl/orders/:order_id/customer-quote-expiration",
            "/api/ltl/orders/:order_id/customer-quote-expiration/refresh",
            "/api/ltl/orders/:order_id/customer-quote-expiration/approval",
            "/api/ltl/orders/quotes/:quote_id/convert",
            "/api/ltl/orders/:order_id/customer-approvals",
            "/api/ltl/orders/:order_id/customer-approvals/:approval_id/decision",
            "/api/ltl/orders/:order_id/manual-quotes",
            "/api/ltl/orders/:order_id/manual-quotes/:manual_quote_id/select",
            "/api/ltl/orders/:order_id/lifecycle-transitions",
            "/api/ltl/orders/:order_id/cancel",
            "/api/ltl/orders/:order_id/appointments",
            "/api/ltl/orders/:order_id/appointments/:appointment_id",
            "/api/ltl/orders/:order_id/appointments/:appointment_id/confirm",
            "/api/ltl/orders/:order_id/appointments/:appointment_id/cancel",
            "/api/ltl/orders/:order_id/tenders",
            "/api/ltl/orders/:order_id/documents/generate",
            "/api/ltl/orders/:order_id/pickup-schedule",
            "/api/ltl/orders/:order_id/pickup-manifests",
            "/api/ltl/orders/:order_id/pickup-manifests/:manifest_id/release",
            "/api/ltl/orders/:order_id/pickup-signoffs",
            "/api/ltl/orders/:order_id/pickup-signoffs/:signoff_id/discrepancy",
            "/api/ltl/orders/:order_id/dock-events",
            "/api/ltl/orders/:order_id/dock-events/:event_id/exception",
            "/api/ltl/orders/:order_id/crossdock-pool",
            "/api/ltl/orders/:order_id/crossdock-pool/:pool_event_id/handoff",
            "/api/ltl/orders/:order_id/final-mile-handoffs",
            "/api/ltl/orders/:order_id/final-mile-handoffs/:handoff_id/status",
            "/api/ltl/orders/:order_id/partial-deliveries",
            "/api/ltl/orders/:order_id/partial-deliveries/:partial_id/follow-up",
            "/api/ltl/orders/:order_id/refused-deliveries",
            "/api/ltl/orders/:order_id/refused-deliveries/:refusal_id/disposition",
            "/api/ltl/orders/:order_id/redeliveries",
            "/api/ltl/orders/:order_id/redeliveries/:redelivery_id/outcome",
            "/api/ltl/orders/:order_id/storage-charges",
            "/api/ltl/orders/:order_id/storage-charges/:storage_id/dispute",
            "/api/ltl/orders/:order_id/service-calendar",
            "/api/ltl/orders/:order_id/service-calendar/validate",
            "/api/ltl/orders/:order_id/tracking-events",
            "/api/ltl/orders/:order_id/terminal-holds",
            "/api/ltl/orders/:order_id/terminal-holds/:hold_id/release",
            "/api/ltl/orders/:order_id/blind-shipment",
            "/api/ltl/orders/:order_id/blind-shipment/documents",
            "/api/ltl/orders/:order_id/third-party-billing",
            "/api/ltl/orders/:order_id/third-party-billing/validate",
            "/api/ltl/orders/:order_id/carrier-invoice-audit",
            "/api/ltl/orders/:order_id/overcharge-disputes",
            "/api/ltl/orders/:order_id/overcharge-disputes/:dispute_id",
            "/api/ltl/orders/:order_id/customer-rebills",
            "/api/ltl/orders/:order_id/customer-rebills/:rebill_id/approval",
            "/api/ltl/orders/:order_id/insurance-liability",
            "/api/ltl/orders/:order_id/insurance-liability/approval",
            "/api/ltl/orders/:order_id/high-value-controls",
            "/api/ltl/orders/:order_id/high-value-controls/approval",
            "/api/ltl/orders/:order_id/delivery-receipts",
            "/api/ltl/orders/:order_id/delivery-receipts/:receipt_id/review",
            "/api/ltl/orders/:order_id/osd-details",
            "/api/ltl/orders/:order_id/osd-details/:osd_id/claim-link",
            "/api/ltl/orders/:order_id/accessorial-evidence",
            "/api/ltl/orders/:order_id/exceptions",
            "/api/ltl/orders/:order_id/billing-readiness",
            "/api/ltl/orders/:order_id/claims",
            "/api/ltl/orders/bulk",
            "/api/ltl/orders/:order_id/audit",
        ] {
            assert!(
                routes.contains(&route),
                "missing route contract for {route}"
            );
        }

        for contract in &contracts {
            assert!(
                !contract.methods.is_empty(),
                "missing methods for {}",
                contract.route
            );
            assert!(
                !contract.permission.trim().is_empty(),
                "missing permission for {}",
                contract.route
            );
            assert!(
                !contract.request_fields.is_empty(),
                "missing request fields for {}",
                contract.route
            );
            assert!(
                !contract.response_fields.is_empty(),
                "missing response fields for {}",
                contract.route
            );
            assert!(
                !contract.stable_errors.is_empty(),
                "missing stable errors for {}",
                contract.route
            );
            assert!(
                contract.audit_required,
                "audit not required for {}",
                contract.route
            );
            for token in [
                contract.domain,
                contract.route,
                contract.permission,
                contract.request_fields,
                contract.response_fields,
                contract.stable_errors,
            ] {
                assert!(!token.contains("demo"), "demo data leaked into {token}");
                assert!(
                    !token.contains("placeholder"),
                    "placeholder data leaked into {token}"
                );
            }
        }
    }

    #[test]
    fn ltl_release_acceptance_checklist_blocks_release_until_required_evidence_is_verified() {
        assert_eq!(
            ltl_release_acceptance_checklist_doc_route(),
            "docs/ltl-release-acceptance-checklist.md"
        );

        let checklist = ltl_release_acceptance_checklist();
        let keys = checklist.iter().map(|item| item.key).collect::<Vec<_>>();
        assert_eq!(
            keys,
            vec![
                "route_docs",
                "tests",
                "permissions",
                "migrations",
                "rating",
                "tendering",
                "documents",
                "tracking",
                "billing",
                "claims",
                "audit",
                "smoke_checks",
                "production_signoff"
            ]
        );
        assert!(checklist.iter().all(|item| item.release_blocker));
        assert!(checklist
            .iter()
            .all(|item| item.route_scope == "ltl_orders"));
        assert!(checklist.iter().all(|item| !item
            .required_evidence
            .to_ascii_lowercase()
            .contains("placeholder")));
        assert!(checklist
            .iter()
            .any(|item| item.required_evidence.contains("apiroutes.md")));
        assert!(checklist
            .iter()
            .any(|item| item.required_evidence.contains("cargo test")));

        let verified = vec![
            "route_docs",
            "tests",
            "permissions",
            "migrations",
            "rating",
            "tendering",
            "documents",
            "tracking",
            "billing",
            "claims",
            "audit",
            "smoke_checks",
        ];
        assert_eq!(
            ltl_release_acceptance_missing_blockers(&checklist, &verified),
            vec!["production_signoff"]
        );
        assert!(ltl_release_acceptance_missing_blockers(
            &checklist,
            &keys.iter().copied().collect::<Vec<_>>()
        )
        .is_empty());
    }

    #[test]
    fn ltl_orders_v1_preservation_contract_is_documented_and_route_backed() {
        let route_docs = include_str!("../../../apiroutes.md");
        let release_checklist = include_str!("../../../docs/ltl-release-acceptance-checklist.md");

        assert!(route_docs.contains("LTL Orders v1 preservation contract"));
        assert!(route_docs.contains("/ltl-orders"));
        assert!(route_docs.contains("/ltl-orders/new"));
        assert!(route_docs.contains("GET /api/ltl/orders"));
        assert!(route_docs.contains("POST /api/ltl/orders"));
        assert!(route_docs.contains("PATCH /api/ltl/orders/:order_id"));
        assert!(route_docs.contains("POST /api/ltl/orders/:order_id/lifecycle-transitions"));
        assert!(route_docs.contains("planned POST /api/ltl/orders/rates"));
        assert!(route_docs.contains("POST /api/ltl/orders/:order_id/carrier-selection"));
        assert!(route_docs.contains("GET/POST /api/ltl/orders/:order_id/appointments"));
        assert!(route_docs.contains("POST /api/ltl/orders/:order_id/tenders"));
        assert!(route_docs.contains("GET /api/ltl/orders/:order_id/documents"));
        assert!(route_docs.contains("GET /api/ltl/orders/:order_id/tracking-events"));
        assert!(route_docs.contains("GET /api/ltl/orders/:order_id/billing-readiness"));
        assert!(
            route_docs.contains("planned GET/POST /api/ltl/orders/:order_id/carrier-invoice-audit")
        );
        assert!(route_docs.contains("planned POST /api/ltl/orders/:order_id/reweigh-reclass"));
        assert!(route_docs.contains("planned GET/POST /api/ltl/orders/:order_id/osd-details"));
        assert!(route_docs.contains("planned GET/POST /api/ltl/orders/:order_id/claims"));
        assert!(route_docs.contains("planned GET /api/ltl/orders/export"));
        assert!(route_docs.contains("GET /api/ltl/orders/:order_id/audit"));
        assert!(route_docs.contains("planned GET/PUT /api/ltl/orders/saved-views"));
        assert!(route_docs.contains("planned POST /api/ltl/orders/bulk"));

        for milestone in [
            "draft to rated to carrier selected to tendered to pickup scheduled to in transit to delivered to billing-ready",
            "BOL",
            "labels",
            "tracking events",
            "billing readiness",
            "audit visibility",
            "demo readiness",
        ] {
            assert!(
                route_docs.contains(milestone),
                "missing LTL v1 contract milestone {milestone}"
            );
        }

        assert!(release_checklist.contains("Release Rule"));
        assert!(release_checklist
            .contains("Any missing, stale, or failed item above blocks production release"));
    }

    #[test]
    fn ltl_audit_trail_covers_order_lifecycle_routes_and_redacts_sensitive_values() {
        assert_eq!(
            ltl_order_audit_route(":order_id"),
            "/api/ltl/orders/:order_id/audit"
        );
        assert_eq!(
            ltl_order_audit_export_route(":order_id"),
            "/api/ltl/orders/:order_id/audit/export"
        );
        assert_eq!(
            ltl_required_audit_operations(),
            vec![
                "create",
                "edit",
                "rate",
                "carrier_selection",
                "tender",
                "schedule_pickup",
                "tracking_update",
                "exception",
                "document",
                "billing",
                "claim",
                "cancel",
                "delete"
            ]
        );

        let request = LtlAuditTrailInput {
            order_id: "ltl-101".to_string(),
            route: "/api/ltl/orders/ltl-101/claims".to_string(),
            operation: "claim".to_string(),
            actor: "claims@saber.example".to_string(),
            timestamp: "2026-08-15T14:30:00Z".to_string(),
            correlation_id: "corr-123".to_string(),
            values: vec![
                (
                    "claim_strategy".to_string(),
                    "recover full invoice".to_string(),
                ),
                ("status".to_string(), "carrier_review".to_string()),
                ("api_token".to_string(), "secret-token".to_string()),
            ],
        };

        let event = ltl_create_audit_trail_event(&request).expect("audit event validates");
        assert_eq!(event.audit_id, "ltl-101-claim-corr-123");
        assert_eq!(event.actor, "claims@saber.example");
        assert_eq!(event.route, "/api/ltl/orders/ltl-101/claims");
        assert_eq!(event.operation, "claim");
        assert_eq!(event.timestamp, "2026-08-15T14:30:00Z");
        assert_eq!(event.correlation_id, "corr-123");
        assert_eq!(
            event.redacted_values,
            vec![
                ("claim_strategy".to_string(), "[redacted]".to_string()),
                ("status".to_string(), "carrier_review".to_string()),
                ("api_token".to_string(), "[redacted]".to_string())
            ]
        );

        let missing_correlation = LtlAuditTrailInput {
            correlation_id: "".to_string(),
            ..request.clone()
        };
        assert_eq!(
            ltl_create_audit_trail_event(&missing_correlation).unwrap_err(),
            "ltl_audit_correlation_required"
        );

        let invalid_operation = LtlAuditTrailInput {
            operation: "dispatch".to_string(),
            ..request
        };
        assert_eq!(
            ltl_create_audit_trail_event(&invalid_operation).unwrap_err(),
            "ltl_audit_operation_invalid"
        );

        assert_eq!(
            ltl_audit_trail_summary(&event),
            "ltl_audit:ltl-101:claim:/api/ltl/orders/ltl-101/claims:claims@saber.example:corr-123"
        );
    }
}
