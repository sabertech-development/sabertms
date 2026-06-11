use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, patch, post},
    Json, Router,
};
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::{FromRow, Postgres, Transaction};
use uuid::Uuid;

use crate::{
    api::{
        auth::{api_error, require_user, AuthUser},
        permissions::has_permission,
    },
    state::AppState,
};

const LTL_ORDERS_VIEW: &str = "ltl.orders.view";
const LTL_ORDERS_CREATE: &str = "ltl.orders.create";
const LTL_ORDERS_EDIT: &str = "ltl.orders.edit";
const LTL_ORDERS_REPLAY: &str = "ltl.orders.replay";
const LTL_ORDERS_RATE: &str = "ltl.orders.rate";
const LTL_ORDERS_SELECT_CARRIER: &str = "ltl.orders.select_carrier";
const LTL_ORDERS_TENDER: &str = "ltl.orders.tender";
const LTL_ORDERS_APPOINTMENTS: &str = "ltl.orders.appointments";
const LTL_ORDERS_DOCUMENTS: &str = "ltl.orders.documents";
const LTL_ORDERS_TRACKING: &str = "ltl.orders.tracking";
const LTL_ORDERS_BILLING: &str = "ltl.orders.billing";
const LTL_ORDERS_AUDIT: &str = "ltl.orders.audit";
const LTL_ORDERS_ADMIN: &str = "ltl.orders.admin";
const SEARCH_ADMIN: &str = "search.admin";
const LTL_CSRF_HEADER: &str = "x-sabertms-csrf";
const LTL_CSRF_TOKEN: &str = "ltl-orders.v1";
const LTL_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const LTL_IDEMPOTENCY_REPLAY_HEADER: &str = "x-sabertms-idempotency-replay";
const LTL_IDEMPOTENCY_TTL_HOURS: i32 = 24;

pub fn ltl_order_routes() -> Router<AppState> {
    Router::new()
        .route("/orders", get(list_ltl_orders).post(create_ltl_order))
        .route("/orders/:order_id", patch(update_ltl_order))
        .route("/orders/:order_id/replay-runs", post(create_ltl_replay_run))
        .route(
            "/orders/:order_id/lifecycle-transitions",
            post(create_ltl_lifecycle_transition),
        )
        .route(
            "/orders/:order_id/manual-quotes",
            get(list_ltl_manual_quotes).post(create_ltl_manual_quote),
        )
        .route(
            "/orders/:order_id/manual-quotes/:manual_quote_id/select",
            post(select_ltl_manual_quote),
        )
        .route(
            "/orders/:order_id/carrier-selection",
            post(select_ltl_order_carrier),
        )
        .route("/orders/:order_id/tenders", post(create_ltl_tender))
        .route(
            "/orders/:order_id/tenders/:tender_id/retry",
            post(retry_ltl_tender),
        )
        .route(
            "/orders/:order_id/appointments",
            get(list_ltl_appointments).post(create_ltl_appointment),
        )
        .route(
            "/orders/:order_id/appointments/:appointment_id",
            patch(update_ltl_appointment),
        )
        .route(
            "/orders/:order_id/appointments/:appointment_id/confirm",
            post(confirm_ltl_appointment),
        )
        .route(
            "/orders/:order_id/appointments/:appointment_id/cancel",
            post(cancel_ltl_appointment),
        )
        .route(
            "/orders/:order_id/documents",
            get(list_ltl_documents).post(link_ltl_document),
        )
        .route(
            "/orders/:order_id/documents/generate",
            post(generate_ltl_document),
        )
        .route(
            "/orders/:order_id/labels",
            get(list_ltl_labels).post(record_ltl_label),
        )
        .route(
            "/orders/:order_id/tracking-events",
            get(list_ltl_tracking_events).post(create_ltl_tracking_event),
        )
        .route(
            "/orders/:order_id/billing-readiness",
            get(get_ltl_billing_readiness),
        )
        .route("/orders/:order_id/audit", get(list_ltl_audit_events))
}

#[derive(Debug, Deserialize, Default)]
pub struct LtlOrderListQuery {
    pub q: Option<String>,
    pub order: Option<String>,
    pub load: Option<String>,
    pub customer: Option<String>,
    pub shipper: Option<String>,
    pub consignee: Option<String>,
    pub carrier: Option<String>,
    pub pro: Option<String>,
    pub bol: Option<String>,
    pub po: Option<String>,
    pub date: Option<NaiveDate>,
    pub status: Option<String>,
    pub exception: Option<String>,
    pub billing_state: Option<String>,
    pub sort: Option<String>,
    pub limit: Option<i64>,
    pub cursor: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct NormalizedLtlOrderListQuery {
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
    date: Option<NaiveDate>,
    status: Option<String>,
    exception: Option<String>,
    billing_state: Option<String>,
    sort: &'static str,
    order_by: &'static str,
    limit: i64,
    fetch_limit: i64,
    cursor: i64,
}

#[derive(Debug, Serialize)]
struct LtlOrderListResponse {
    rows: Vec<LtlOrderListRow>,
    limit: i64,
    next_cursor: Option<String>,
    sort: &'static str,
    filters: LtlOrderListAppliedFilters,
}

#[derive(Debug, Serialize)]
struct LtlOrderListAppliedFilters {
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
    date: Option<NaiveDate>,
    status: Option<String>,
    exception: Option<String>,
    billing_state: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
struct LtlOrderListRow {
    id: Uuid,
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
    pickup_at: Option<DateTime<Utc>>,
    delivery_eta_at: Option<DateTime<Utc>>,
    status: String,
    exception_state: String,
    billing_state: String,
    total_pieces: i32,
    total_weight_lbs: String,
    total_pallets: i32,
    freight_summary: Option<String>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlOrderCreateRequest {
    pub company_name: Option<String>,
    pub order_number: Option<String>,
    pub load_number: Option<String>,
    pub customer: LtlPartyInput,
    pub shipper: LtlPartyInput,
    pub consignee: LtlPartyInput,
    pub pickup_date: Option<NaiveDate>,
    pub delivery_date: Option<NaiveDate>,
    pub origin: LtlLocationInput,
    pub destination: LtlLocationInput,
    #[serde(default)]
    pub freight_lines: Vec<LtlFreightLineInput>,
    #[serde(default)]
    pub accessorials: Vec<LtlAccessorialInput>,
    #[serde(default)]
    pub references: Vec<LtlReferenceInput>,
    pub billing_terms: Option<String>,
    pub special_instructions: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlPartyInput {
    pub id: Option<Uuid>,
    pub name: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlLocationInput {
    pub name: String,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlFreightLineInput {
    pub pieces: i32,
    pub package_type: String,
    pub weight_lbs: f64,
    pub length_in: Option<f64>,
    pub width_in: Option<f64>,
    pub height_in: Option<f64>,
    pub nmfc: Option<String>,
    pub freight_class: String,
    pub commodity: String,
    #[serde(default)]
    pub stackable: bool,
    #[serde(default)]
    pub hazardous: bool,
    #[serde(default)]
    pub temperature_controlled: bool,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlAccessorialInput {
    pub code: String,
    pub label: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlReferenceInput {
    pub reference_type: String,
    pub value: String,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
struct NormalizedLtlOrderCreateRequest {
    company_name: String,
    order_number: Option<String>,
    load_number: Option<String>,
    customer: LtlPartyNormalized,
    shipper: LtlPartyNormalized,
    consignee: LtlPartyNormalized,
    pickup_at: DateTime<Utc>,
    delivery_eta_at: DateTime<Utc>,
    origin: LtlLocationNormalized,
    destination: LtlLocationNormalized,
    freight_lines: Vec<LtlFreightLineNormalized>,
    accessorials: Vec<LtlAccessorialNormalized>,
    references: Vec<LtlReferenceNormalized>,
    billing_terms: String,
    special_instructions: Option<String>,
    total_pieces: i32,
    total_weight_lbs: f64,
    total_pallets: i32,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
struct LtlPartyNormalized {
    id: Option<Uuid>,
    name: String,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
struct LtlLocationNormalized {
    name: String,
    city: Option<String>,
    state: Option<String>,
    postal_code: Option<String>,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
struct LtlFreightLineNormalized {
    pieces: i32,
    package_type: String,
    weight_lbs: f64,
    length_in: Option<f64>,
    width_in: Option<f64>,
    height_in: Option<f64>,
    nmfc: String,
    freight_class: String,
    commodity: String,
    stackable: bool,
    hazardous: bool,
    temperature_controlled: bool,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
struct LtlAccessorialNormalized {
    code: String,
    label: Option<String>,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
struct LtlReferenceNormalized {
    reference_type: String,
    value: String,
}

#[derive(Debug, Serialize, Clone)]
struct LtlOrderCreateResponse {
    id: Uuid,
    order_number: String,
    status: String,
    customer_name: String,
    shipper_name: String,
    consignee_name: String,
    pickup_at: DateTime<Utc>,
    delivery_eta_at: DateTime<Utc>,
    freight_line_count: usize,
    reference_count: usize,
    accessorial_count: usize,
    document_count: usize,
    audit_state: &'static str,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlOrderUpdateRequest {
    pub expected_updated_at: DateTime<Utc>,
    pub reason: String,
    #[serde(default)]
    pub load_number: Option<Option<String>>,
    pub customer: Option<LtlPartyInput>,
    pub shipper: Option<LtlPartyInput>,
    pub consignee: Option<LtlPartyInput>,
    pub pickup_date: Option<NaiveDate>,
    pub delivery_date: Option<NaiveDate>,
    pub origin: Option<LtlLocationInput>,
    pub destination: Option<LtlLocationInput>,
    #[serde(default)]
    pub freight_lines: Option<Vec<LtlFreightLineInput>>,
    #[serde(default)]
    pub accessorials: Option<Vec<LtlAccessorialInput>>,
    #[serde(default)]
    pub references: Option<Vec<LtlReferenceInput>>,
    pub billing_terms: Option<String>,
    #[serde(default)]
    pub special_instructions: Option<Option<String>>,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
struct NormalizedLtlOrderUpdateRequest {
    expected_updated_at: DateTime<Utc>,
    reason: String,
    load_number: Option<String>,
    clear_load_number: bool,
    customer: Option<LtlPartyNormalized>,
    shipper: Option<LtlPartyNormalized>,
    consignee: Option<LtlPartyNormalized>,
    pickup_at: Option<DateTime<Utc>>,
    delivery_eta_at: Option<DateTime<Utc>>,
    origin: Option<LtlLocationNormalized>,
    destination: Option<LtlLocationNormalized>,
    freight_lines: Option<Vec<LtlFreightLineNormalized>>,
    accessorials: Option<Vec<LtlAccessorialNormalized>>,
    references: Option<Vec<LtlReferenceNormalized>>,
    billing_terms: Option<String>,
    special_instructions: Option<String>,
    clear_special_instructions: bool,
    total_pieces: Option<i32>,
    total_weight_lbs: Option<f64>,
    total_pallets: Option<i32>,
    redacted_fields: Vec<String>,
}

#[derive(Debug, Serialize)]
struct LtlOrderUpdateResponse {
    order_id: Uuid,
    order_number: String,
    status: String,
    updated_at: DateTime<Utc>,
    changed_fields: Vec<String>,
    audit_state: &'static str,
    route: &'static str,
}

#[derive(Debug, Clone, FromRow, Serialize)]
struct LtlOrderEditSnapshot {
    id: Uuid,
    company_name: String,
    order_number: String,
    load_number: Option<String>,
    customer_id: Option<Uuid>,
    customer_name: String,
    shipper_id: Option<Uuid>,
    shipper_name: String,
    consignee_id: Option<Uuid>,
    consignee_name: String,
    origin_name: String,
    origin_city: Option<String>,
    origin_state: Option<String>,
    origin_postal_code: Option<String>,
    destination_name: String,
    destination_city: Option<String>,
    destination_state: Option<String>,
    destination_postal_code: Option<String>,
    pickup_at: Option<DateTime<Utc>>,
    delivery_eta_at: Option<DateTime<Utc>>,
    status: String,
    billing_state: String,
    total_pieces: i32,
    total_weight_lbs: String,
    total_pallets: i32,
    freight_summary: Option<String>,
    special_instructions: Option<String>,
    updated_at: DateTime<Utc>,
    tender_state: Option<String>,
    rate_state: Option<String>,
    claim_state: Option<String>,
    locked_document_count: i64,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlReplayRequest {
    pub company_name: Option<String>,
    pub operation: String,
    pub provider_reference: Option<String>,
    pub failed_correlation_id: Option<String>,
    pub reason: String,
    pub requester: Option<String>,
    pub approval_id: Option<String>,
    #[serde(default)]
    pub dry_run: bool,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
struct NormalizedLtlReplayRequest {
    company_name: String,
    operation: String,
    provider_reference: Option<String>,
    failed_correlation_id: Option<String>,
    reason: String,
    requester: Option<String>,
    approval_id: Option<String>,
    dry_run: bool,
    replay_targets: Vec<String>,
}

#[derive(Debug, Serialize)]
struct LtlReplayResponse {
    replay_run_id: Uuid,
    order_id: Uuid,
    operation: String,
    result_state: &'static str,
    duplicate_key: String,
    replay_correlation_id: String,
    dry_run: bool,
    duplicate_prevented: bool,
    partial_failure_recovery: bool,
    processed_count: i32,
    applied_count: i32,
    skipped_count: i32,
    failed_count: i32,
    audit_state: &'static str,
    route: &'static str,
}

#[derive(Debug, FromRow)]
struct LtlReplayOrderSnapshot {
    id: Uuid,
    order_number: String,
}

#[derive(Debug)]
enum LtlIdempotencyClaim {
    Reserved(LtlIdempotencyReservation),
    Replay(Response),
}

#[derive(Debug)]
struct LtlIdempotencyReservation {
    id: Uuid,
}

#[derive(Debug, FromRow)]
struct LtlIdempotencyStoredResponse {
    request_hash: String,
    response_body: Option<Value>,
    http_status: Option<i32>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlLifecycleTransitionRequest {
    pub expected_updated_at: DateTime<Utc>,
    pub next_status: String,
    pub reason_code: Option<String>,
    pub reason_note: Option<String>,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlOrderExecutionSnapshot {
    id: Uuid,
    company_name: String,
    order_number: String,
    status: String,
    billing_state: String,
    updated_at: DateTime<Utc>,
    rate_state: Option<String>,
    selected_quote_id: Option<Uuid>,
    selected_carrier: Option<String>,
    tender_state: Option<String>,
    confirmed_pickup_count: i64,
    delivered_event_count: i64,
    pod_document_count: i64,
    carrier_invoice_count: i64,
    required_document_missing_count: i64,
    unresolved_exception_count: i64,
    open_claim_blocker_count: i64,
    unapproved_accessorial_count: i64,
}

#[derive(Debug, Serialize)]
struct LtlLifecycleTransitionResponse {
    order_id: Uuid,
    order_number: String,
    previous_status: String,
    status: String,
    billing_state: String,
    updated_at: DateTime<Utc>,
    audit_state: &'static str,
    route: &'static str,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlManualQuoteRequest {
    pub carrier_id: Option<Uuid>,
    pub carrier_name: String,
    pub service_level: String,
    pub linehaul_cents: i64,
    pub fuel_cents: i64,
    pub accessorial_cents: i64,
    pub customer_revenue_cents: i64,
    pub expires_at: Option<DateTime<Utc>>,
    pub transit_days: Option<i32>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlManualQuoteRow {
    id: Uuid,
    carrier_id: Option<Uuid>,
    carrier_name: String,
    service_level: String,
    linehaul_cents: i64,
    fuel_cents: i64,
    accessorial_cents: i64,
    total_cost_cents: i64,
    customer_revenue_cents: i64,
    margin_cents: i64,
    expires_at: Option<DateTime<Utc>>,
    transit_days: Option<i32>,
    notes: Option<String>,
    quote_state: String,
    selected_at: Option<DateTime<Utc>>,
    created_by: Option<String>,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlManualQuotesResponse {
    rows: Vec<LtlManualQuoteOutput>,
    route: &'static str,
}

#[derive(Debug, Serialize)]
struct LtlManualQuoteOutput {
    id: Uuid,
    carrier_id: Option<Uuid>,
    carrier_name: String,
    service_level: String,
    linehaul_cents: Option<i64>,
    fuel_cents: Option<i64>,
    accessorial_cents: Option<i64>,
    total_cost_cents: Option<i64>,
    customer_revenue_cents: Option<i64>,
    margin_cents: Option<i64>,
    expires_at: Option<DateTime<Utc>>,
    transit_days: Option<i32>,
    notes: Option<String>,
    quote_state: String,
    selected_at: Option<DateTime<Utc>>,
    created_by: Option<String>,
    created_at: DateTime<Utc>,
    redacted_fields: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
struct LtlManualQuoteMutationResponse {
    manual_quote_id: Uuid,
    order_id: Uuid,
    quote_state: String,
    rate_state: String,
    audit_state: &'static str,
    route: &'static str,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlCarrierSelectionRequest {
    pub carrier_id: Option<Uuid>,
    pub carrier_name: Option<String>,
    #[serde(default)]
    pub manual_override: bool,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
struct LtlCarrierSelectionResponse {
    order_id: Uuid,
    carrier_id: Option<Uuid>,
    carrier_name: String,
    status_available: &'static str,
    tender_state: String,
    audit_state: &'static str,
    route: &'static str,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlTenderRequest {
    pub provider: Option<String>,
    pub tender_state: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlTenderRow {
    id: Uuid,
    tender_state: String,
    provider_handoff_state: String,
    carrier_id: Option<Uuid>,
    carrier_name: Option<String>,
    selected_quote_id: Option<Uuid>,
    retry_parent_tender_id: Option<Uuid>,
    attempt_number: i32,
    reason: Option<String>,
    created_by: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlTenderMutationResponse {
    tender_id: Uuid,
    order_id: Uuid,
    tender_state: String,
    provider_handoff_state: String,
    attempt_number: i32,
    audit_state: &'static str,
    route: &'static str,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlAppointmentRequest {
    pub appointment_type: Option<String>,
    pub appointment_at: Option<DateTime<Utc>>,
    pub appointment_window_start: Option<DateTime<Utc>>,
    pub appointment_window_end: Option<DateTime<Utc>>,
    pub contact_name: Option<String>,
    pub contact_phone: Option<String>,
    pub confirmation_number: Option<String>,
    pub timezone: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlAppointmentRow {
    id: Uuid,
    appointment_type: String,
    appointment_at: Option<DateTime<Utc>>,
    appointment_window_start: Option<DateTime<Utc>>,
    appointment_window_end: Option<DateTime<Utc>>,
    contact_name: Option<String>,
    contact_phone: Option<String>,
    confirmation_number: Option<String>,
    status: String,
    created_by: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlAppointmentsResponse {
    rows: Vec<LtlAppointmentRow>,
    route: &'static str,
}

#[derive(Debug, Serialize)]
struct LtlAppointmentMutationResponse {
    appointment_id: Uuid,
    order_id: Uuid,
    status: String,
    audit_state: &'static str,
    route: &'static str,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlDocumentRequest {
    pub document_id: Option<Uuid>,
    pub document_type: String,
    pub file_name: Option<String>,
    pub document_state: Option<String>,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlDocumentRow {
    id: Uuid,
    document_id: Option<Uuid>,
    document_type: String,
    document_state: String,
    file_name: Option<String>,
    generated: bool,
    generated_by: Option<String>,
    generated_at: Option<DateTime<Utc>>,
    version: i32,
    export_state: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlDocumentsResponse {
    rows: Vec<LtlDocumentRow>,
    route: &'static str,
}

#[derive(Debug, Serialize)]
struct LtlDocumentMutationResponse {
    document_link_id: Uuid,
    order_id: Uuid,
    document_type: String,
    document_state: String,
    generation_state: String,
    audit_state: &'static str,
    route: &'static str,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlTrackingEventRequest {
    pub event_type: String,
    pub source: Option<String>,
    pub event_at: Option<DateTime<Utc>>,
    pub notes: Option<String>,
    pub location_name: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub correlation_id: Option<String>,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlTrackingEventRow {
    id: Uuid,
    event_type: String,
    source: String,
    event_at: DateTime<Utc>,
    notes: Option<String>,
    location_name: Option<String>,
    city: Option<String>,
    state: Option<String>,
    correlation_id: Option<String>,
    actor_email: Option<String>,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlTrackingEventsResponse {
    rows: Vec<LtlTrackingEventRow>,
    route: &'static str,
}

#[derive(Debug, Serialize)]
struct LtlTrackingEventMutationResponse {
    tracking_event_id: Uuid,
    order_id: Uuid,
    event_type: String,
    tracking_status: String,
    audit_state: &'static str,
    route: &'static str,
}

#[derive(Debug, Serialize)]
struct LtlBillingReadinessResponse {
    order_id: Uuid,
    billing_state: String,
    blockers: Vec<String>,
    sensitive_financials_redacted: bool,
    route: &'static str,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlAuditEventRow {
    id: Uuid,
    route: String,
    operation: String,
    actor_email: Option<String>,
    correlation_id: Option<String>,
    idempotency_key: Option<String>,
    before_snapshot: Option<Value>,
    after_snapshot: Option<Value>,
    changed_fields: Value,
    redacted_fields: Value,
    metadata: Value,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlAuditEventsResponse {
    rows: Vec<LtlAuditEventRow>,
    route: &'static str,
}

async fn list_ltl_orders(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<LtlOrderListQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !can_view_ltl_orders(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let normalized = normalize_ltl_order_list_query(query);
    let mut rows = match fetch_ltl_order_rows(db, &company_name, &normalized).await {
        Ok(rows) => rows,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_orders_query_failed"),
    };

    let next_cursor = if rows.len() as i64 > normalized.limit {
        rows.truncate(normalized.limit as usize);
        Some((normalized.cursor + normalized.limit).to_string())
    } else {
        None
    };

    Json(LtlOrderListResponse {
        rows,
        limit: normalized.limit,
        next_cursor,
        sort: normalized.sort,
        filters: normalized.applied_filters(),
    })
    .into_response()
}

async fn create_ltl_order(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<LtlOrderCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !can_create_ltl_orders(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    if let Err(response) = ltl_require_csrf(&headers) {
        return response;
    }

    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let normalized = match normalize_ltl_create_order_request(request, &company_name) {
        Ok(normalized) => normalized,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let idempotency =
        match ltl_idempotency_claim(db, &user, &headers, "POST /api/ltl/orders", &normalized).await
        {
            Ok(LtlIdempotencyClaim::Reserved(idempotency)) => idempotency,
            Ok(LtlIdempotencyClaim::Replay(response)) => return response,
            Err(response) => return response,
        };

    let response_body = match insert_ltl_order_transaction(db, &user, &headers, &normalized).await {
        Ok(response) => response,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_create_failed"),
    };

    if ltl_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_idempotency_store_failed",
        );
    }

    (StatusCode::CREATED, Json(response_body)).into_response()
}

async fn update_ltl_order(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlOrderUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !can_edit_ltl_orders(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    if let Err(response) = ltl_require_csrf(&headers) {
        return response;
    }

    let company_name = match normalized_company_name(&user) {
        Some(company_name) => company_name,
        None => return api_error(StatusCode::FORBIDDEN, "missing_company_scope"),
    };

    let normalized = match normalize_ltl_update_order_request(request) {
        Ok(request) => request,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    let db = match state.db.as_ref() {
        Some(db) => db,
        None => return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured"),
    };

    let idempotency_payload = json!({
        "order_id": order_id,
        "expected_updated_at": normalized.expected_updated_at,
        "request": normalized,
    });

    let idempotency = match ltl_idempotency_claim(
        db,
        &user,
        &headers,
        "PATCH /api/ltl/orders/:order_id",
        &idempotency_payload,
    )
    .await
    {
        Ok(LtlIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(LtlIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };

    let response_body = match update_ltl_order_transaction(
        db,
        &user,
        &headers,
        order_id,
        &company_name,
        &normalized,
    )
    .await
    {
        Ok(response) => response,
        Err(error) => return error,
    };

    if ltl_store_idempotency_json(db, &idempotency, StatusCode::OK, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_idempotency_store_failed",
        );
    }

    (StatusCode::OK, Json(response_body)).into_response()
}

async fn create_ltl_replay_run(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlReplayRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !can_replay_ltl_orders(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    if let Err(response) = ltl_require_csrf(&headers) {
        return response;
    }

    let company_name = match normalized_company_name(&user) {
        Some(company_name) => company_name,
        None => return api_error(StatusCode::FORBIDDEN, "missing_company_scope"),
    };

    let normalized = match normalize_ltl_replay_request(request, &company_name) {
        Ok(request) => request,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    let db = match state.db.as_ref() {
        Some(db) => db,
        None => return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured"),
    };

    let idempotency_payload = json!({
        "order_id": order_id,
        "request": normalized,
    });

    let idempotency = match ltl_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/ltl/orders/:order_id/replay-runs",
        &idempotency_payload,
    )
    .await
    {
        Ok(LtlIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(LtlIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };

    let response_body =
        match create_ltl_replay_run_transaction(db, &user, &headers, order_id, &normalized).await {
            Ok(response) => response,
            Err(error) => return error,
        };

    if ltl_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_idempotency_store_failed",
        );
    }

    (StatusCode::CREATED, Json(response_body)).into_response()
}

async fn create_ltl_lifecycle_transition(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlLifecycleTransitionRequest>,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_edit_ltl_orders).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = ltl_require_csrf(&headers) {
        return response;
    }
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let normalized = match normalize_ltl_lifecycle_transition(request) {
        Ok(request) => request,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let payload = json!({"order_id": order_id, "request": normalized});
    let idempotency = match ltl_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/ltl/orders/:order_id/lifecycle-transitions",
        &payload,
    )
    .await
    {
        Ok(LtlIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(LtlIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };

    let response_body =
        match ltl_transition_transaction(db, &user, &headers, order_id, &company_name, &normalized)
            .await
        {
            Ok(response) => response,
            Err(response) => return response,
        };
    if ltl_store_idempotency_json(db, &idempotency, StatusCode::OK, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_idempotency_store_failed",
        );
    }
    Json(response_body).into_response()
}

async fn list_ltl_manual_quotes(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_view_ltl_orders).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
        return response;
    }
    let rows = match sqlx::query_as::<_, LtlManualQuoteRow>(
        r#"
        select id, carrier_id, carrier_name, service_level, linehaul_cents, fuel_cents,
            accessorial_cents, total_cost_cents, customer_revenue_cents, margin_cents,
            expires_at, transit_days, notes, quote_state, selected_at, created_by, created_at
        from ltl_order_manual_quotes
        where company_name = $1 and order_id = $2
        order by created_at desc, id
        "#,
    )
    .bind(&company_name)
    .bind(order_id)
    .fetch_all(db)
    .await
    {
        Ok(rows) => rows,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_manual_quote_query_failed",
            )
        }
    };
    let can_view_financials = can_view_ltl_financials(&user);
    Json(LtlManualQuotesResponse {
        rows: rows
            .into_iter()
            .map(|row| ltl_manual_quote_output(row, can_view_financials))
            .collect(),
        route: "GET /api/ltl/orders/:order_id/manual-quotes",
    })
    .into_response()
}

async fn create_ltl_manual_quote(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlManualQuoteRequest>,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/manual-quotes",
        request,
        can_rate_ltl_orders,
        |db, user, headers, order_id, company_name, request| async move {
            create_ltl_manual_quote_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                &request,
            )
            .await
        },
        StatusCode::CREATED,
    )
    .await
}

async fn select_ltl_manual_quote(
    State(state): State<AppState>,
    Path((order_id, manual_quote_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
) -> Response {
    let request = json!({"manual_quote_id": manual_quote_id});
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/manual-quotes/:manual_quote_id/select",
        request,
        can_rate_ltl_orders,
        |db, user, headers, order_id, company_name, request| async move {
            let manual_quote_id = request
                .get("manual_quote_id")
                .and_then(Value::as_str)
                .and_then(|value| Uuid::parse_str(value).ok())
                .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "ltl_manual_quote_required"))?;
            select_ltl_manual_quote_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                manual_quote_id,
            )
            .await
        },
        StatusCode::OK,
    )
    .await
}

async fn select_ltl_order_carrier(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlCarrierSelectionRequest>,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/carrier-selection",
        request,
        can_select_ltl_carrier,
        |db, user, headers, order_id, company_name, request| async move {
            select_ltl_carrier_transaction(db, user, headers, order_id, &company_name, &request)
                .await
        },
        StatusCode::OK,
    )
    .await
}

async fn create_ltl_tender(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlTenderRequest>,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/tenders",
        request,
        can_tender_ltl_orders,
        |db, user, headers, order_id, company_name, request| async move {
            create_ltl_tender_transaction(db, user, headers, order_id, &company_name, &request)
                .await
        },
        StatusCode::CREATED,
    )
    .await
}

async fn retry_ltl_tender(
    State(state): State<AppState>,
    Path((order_id, tender_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(request): Json<LtlTenderRequest>,
) -> Response {
    let payload = json!({"tender_id": tender_id, "request": request});
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/tenders/:tender_id/retry",
        payload,
        can_tender_ltl_orders,
        |db, user, headers, order_id, company_name, payload| async move {
            let tender_id = payload
                .get("tender_id")
                .and_then(Value::as_str)
                .and_then(|value| Uuid::parse_str(value).ok())
                .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "ltl_tender_required"))?;
            let request: LtlTenderRequest =
                serde_json::from_value(payload.get("request").cloned().unwrap_or(Value::Null))
                    .map_err(|_| api_error(StatusCode::BAD_REQUEST, "ltl_tender_invalid"))?;
            retry_ltl_tender_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                tender_id,
                &request,
            )
            .await
        },
        StatusCode::CREATED,
    )
    .await
}

async fn list_ltl_appointments(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_view_ltl_orders).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
        return response;
    }
    let rows = match fetch_ltl_appointments(db, &company_name, order_id).await {
        Ok(rows) => rows,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_appointment_query_failed",
            )
        }
    };
    Json(LtlAppointmentsResponse {
        rows,
        route: "GET /api/ltl/orders/:order_id/appointments",
    })
    .into_response()
}

async fn create_ltl_appointment(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlAppointmentRequest>,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/appointments",
        request,
        can_manage_ltl_appointments,
        |db, user, headers, order_id, company_name, request| async move {
            upsert_ltl_appointment_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                None,
                &request,
                "scheduled",
            )
            .await
        },
        StatusCode::CREATED,
    )
    .await
}

async fn update_ltl_appointment(
    State(state): State<AppState>,
    Path((order_id, appointment_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(request): Json<LtlAppointmentRequest>,
) -> Response {
    let payload = json!({"appointment_id": appointment_id, "request": request});
    ltl_mutation(
        state,
        headers,
        order_id,
        "PATCH /api/ltl/orders/:order_id/appointments/:appointment_id",
        payload,
        can_manage_ltl_appointments,
        |db, user, headers, order_id, company_name, payload| async move {
            let appointment_id =
                value_uuid(&payload, "appointment_id", "ltl_appointment_required")?;
            let request: LtlAppointmentRequest = serde_json::from_value(payload["request"].clone())
                .map_err(|_| api_error(StatusCode::BAD_REQUEST, "ltl_appointment_invalid"))?;
            upsert_ltl_appointment_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                Some(appointment_id),
                &request,
                "scheduled",
            )
            .await
        },
        StatusCode::OK,
    )
    .await
}

async fn confirm_ltl_appointment(
    State(state): State<AppState>,
    Path((order_id, appointment_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
) -> Response {
    ltl_appointment_state_action(
        state,
        headers,
        order_id,
        appointment_id,
        "confirmed",
        "POST /api/ltl/orders/:order_id/appointments/:appointment_id/confirm",
    )
    .await
}

async fn cancel_ltl_appointment(
    State(state): State<AppState>,
    Path((order_id, appointment_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
) -> Response {
    ltl_appointment_state_action(
        state,
        headers,
        order_id,
        appointment_id,
        "canceled",
        "POST /api/ltl/orders/:order_id/appointments/:appointment_id/cancel",
    )
    .await
}

async fn list_ltl_documents(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_document_list_response(
        state,
        headers,
        order_id,
        "GET /api/ltl/orders/:order_id/documents",
    )
    .await
}

async fn link_ltl_document(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlDocumentRequest>,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/documents",
        request,
        can_manage_ltl_documents,
        |db, user, headers, order_id, company_name, request| async move {
            link_or_generate_ltl_document_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                &request,
                false,
            )
            .await
        },
        StatusCode::CREATED,
    )
    .await
}

async fn generate_ltl_document(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlDocumentRequest>,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/documents/generate",
        request,
        can_manage_ltl_documents,
        |db, user, headers, order_id, company_name, request| async move {
            link_or_generate_ltl_document_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                &request,
                true,
            )
            .await
        },
        StatusCode::CREATED,
    )
    .await
}

async fn list_ltl_labels(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_document_list_response(
        state,
        headers,
        order_id,
        "GET /api/ltl/orders/:order_id/labels",
    )
    .await
}

async fn record_ltl_label(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(mut request): Json<LtlDocumentRequest>,
) -> Response {
    request.document_type = "shipping_label".to_string();
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/labels",
        request,
        can_manage_ltl_documents,
        |db, user, headers, order_id, company_name, request| async move {
            link_or_generate_ltl_document_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                &request,
                true,
            )
            .await
        },
        StatusCode::CREATED,
    )
    .await
}

async fn list_ltl_tracking_events(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_view_ltl_orders).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
        return response;
    }
    let rows = match fetch_ltl_tracking_events(db, &company_name, order_id).await {
        Ok(rows) => rows,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_tracking_event_query_failed",
            )
        }
    };
    Json(LtlTrackingEventsResponse {
        rows,
        route: "GET /api/ltl/orders/:order_id/tracking-events",
    })
    .into_response()
}

async fn create_ltl_tracking_event(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlTrackingEventRequest>,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/tracking-events",
        request,
        can_manage_ltl_tracking,
        |db, user, headers, order_id, company_name, request| async move {
            create_ltl_tracking_event_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                &request,
            )
            .await
        },
        StatusCode::CREATED,
    )
    .await
}

async fn get_ltl_billing_readiness(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_view_ltl_billing).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let snapshot = match select_ltl_execution_snapshot(db, &company_name, order_id).await {
        Ok(Some(snapshot)) => snapshot,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_billing_readiness_failed",
            )
        }
    };
    let blockers = ltl_billing_readiness_blockers(&snapshot);
    Json(LtlBillingReadinessResponse {
        order_id,
        billing_state: if blockers.is_empty() {
            "billing_ready".to_string()
        } else {
            "billing_hold".to_string()
        },
        blockers,
        sensitive_financials_redacted: !can_view_ltl_financials(&user),
        route: "GET /api/ltl/orders/:order_id/billing-readiness",
    })
    .into_response()
}

async fn list_ltl_audit_events(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_view_ltl_audit).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
        return response;
    }
    let rows = match sqlx::query_as::<_, LtlAuditEventRow>(
        r#"
        select id, route, operation, actor_email, correlation_id, idempotency_key,
            before_snapshot, after_snapshot, changed_fields, redacted_fields, metadata, created_at
        from ltl_order_audit_events
        where company_name = $1 and order_id = $2
        order by created_at desc, id desc
        limit 250
        "#,
    )
    .bind(&company_name)
    .bind(order_id)
    .fetch_all(db)
    .await
    {
        Ok(rows) => rows,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_audit_query_failed"),
    };
    Json(LtlAuditEventsResponse {
        rows: rows.into_iter().map(redact_ltl_audit_event).collect(),
        route: "GET /api/ltl/orders/:order_id/audit",
    })
    .into_response()
}

async fn update_ltl_order_transaction(
    db: &sqlx::PgPool,
    user: &AuthUser,
    headers: &HeaderMap,
    order_id: Uuid,
    company_name: &str,
    request: &NormalizedLtlOrderUpdateRequest,
) -> Result<LtlOrderUpdateResponse, Response> {
    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_update_failed"))?;

    let before = select_ltl_order_edit_snapshot(&mut transaction, company_name, order_id)
        .await?
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;

    if before.updated_at != request.expected_updated_at {
        return Err(api_error(StatusCode::CONFLICT, "ltl_update_stale"));
    }

    if let Some(code) = ltl_update_status_blocker(
        &before.status,
        before.tender_state.as_deref().unwrap_or("not_tendered"),
        &before.billing_state,
        before.claim_state.as_deref().unwrap_or("none"),
        before.locked_document_count > 0,
        before.rate_state.as_deref().unwrap_or("not_requested"),
    ) {
        return Err(api_error(StatusCode::CONFLICT, code));
    }

    let changed_fields = ltl_update_changed_fields(&before, request);
    if changed_fields.is_empty() {
        return Err(api_error(StatusCode::BAD_REQUEST, "ltl_update_no_changes"));
    }

    let now = Utc::now();
    let updated = update_ltl_order_core(&mut transaction, user, order_id, &before, request, now)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_update_failed"))?;

    if let Some(freight_lines) = request.freight_lines.as_ref() {
        delete_ltl_freight_lines(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_update_failed"))?;
        insert_ltl_update_freight_lines(&mut transaction, company_name, order_id, freight_lines)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_update_failed"))?;
    }

    if let Some(references) = request.references.as_ref() {
        delete_ltl_references(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_update_failed"))?;
        insert_ltl_update_references(&mut transaction, company_name, order_id, references)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_update_failed"))?;
    }

    if let Some(accessorials) = request.accessorials.as_ref() {
        delete_ltl_accessorials(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_update_failed"))?;
        insert_ltl_update_accessorials(&mut transaction, company_name, order_id, accessorials)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_update_failed"))?;
    }

    insert_ltl_update_audit(
        &mut transaction,
        user,
        headers,
        &before,
        &updated,
        &changed_fields,
        request,
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_update_audit_failed"))?;

    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_update_failed"))?;

    Ok(LtlOrderUpdateResponse {
        order_id,
        order_number: updated.order_number,
        status: updated.status,
        updated_at: updated.updated_at,
        changed_fields,
        audit_state: "recorded",
        route: "PATCH /api/ltl/orders/:order_id",
    })
}

async fn require_ltl_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: fn(&AuthUser) -> bool,
) -> Result<AuthUser, Response> {
    let user = require_user(state, headers).await?;
    if !permission(&user) {
        return Err(api_error(StatusCode::FORBIDDEN, "forbidden"));
    }
    if normalized_company_name(&user).is_none() {
        return Err(api_error(StatusCode::FORBIDDEN, "missing_company_scope"));
    }
    Ok(user)
}

async fn ltl_mutation<T, R, F, Fut>(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    route: &'static str,
    request: T,
    permission: fn(&AuthUser) -> bool,
    operation: F,
    success_status: StatusCode,
) -> Response
where
    T: Serialize + Clone + Send + 'static,
    R: Serialize,
    F: FnOnce(sqlx::PgPool, AuthUser, HeaderMap, Uuid, String, T) -> Fut,
    Fut: std::future::Future<Output = Result<R, Response>>,
{
    let user = match require_ltl_user(&state, &headers, permission).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = ltl_require_csrf(&headers) {
        return response;
    }
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let payload = json!({"order_id": order_id, "request": request.clone()});
    let idempotency = match ltl_idempotency_claim(db, &user, &headers, route, &payload).await {
        Ok(LtlIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(LtlIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };
    let response_body = match operation(
        db.clone(),
        user.clone(),
        headers.clone(),
        order_id,
        company_name,
        request,
    )
    .await
    {
        Ok(response) => response,
        Err(response) => return response,
    };
    if ltl_store_idempotency_json(db, &idempotency, success_status, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_idempotency_store_failed",
        );
    }
    (success_status, Json(response_body)).into_response()
}

async fn ensure_ltl_order_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    order_id: Uuid,
) -> Result<(), Response> {
    let exists: Option<(Uuid,)> =
        sqlx::query_as("select id from ltl_orders where company_name = $1 and id = $2")
            .bind(company_name)
            .bind(order_id)
            .fetch_optional(db)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?;
    exists
        .map(|_| ())
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))
}

async fn select_ltl_execution_snapshot(
    db: &sqlx::PgPool,
    company_name: &str,
    order_id: Uuid,
) -> Result<Option<LtlOrderExecutionSnapshot>, sqlx::Error> {
    sqlx::query_as::<_, LtlOrderExecutionSnapshot>(
        r#"
        select o.id, o.company_name, o.order_number, o.status, o.billing_state, o.updated_at,
            rs.rate_state,
            (select id from ltl_order_manual_quotes mq
             where mq.company_name = o.company_name and mq.order_id = o.id and mq.quote_state = 'selected'
             order by mq.selected_at desc nulls last, mq.created_at desc limit 1) as selected_quote_id,
            rs.selected_carrier,
            ts.tender_state,
            (select count(*) from ltl_order_appointments ap
             where ap.company_name = o.company_name and ap.order_id = o.id
               and ap.appointment_type = 'pickup' and ap.status = 'confirmed') as confirmed_pickup_count,
            (select count(*) from ltl_order_tracking_events te
             where te.company_name = o.company_name and te.order_id = o.id
               and te.event_type = 'delivered') as delivered_event_count,
            (select count(*) from ltl_order_document_links dl
             where dl.company_name = o.company_name and dl.order_id = o.id
               and dl.document_type in ('pod', 'delivery_receipt')
               and dl.document_state in ('generated', 'linked', 'uploaded', 'approved')) as pod_document_count,
            (select count(*) from ltl_order_document_links dl
             where dl.company_name = o.company_name and dl.order_id = o.id
               and dl.document_type = 'carrier_invoice'
               and dl.document_state in ('generated', 'linked', 'uploaded', 'approved')) as carrier_invoice_count,
            (select count(*) from ltl_order_document_links dl
             where dl.company_name = o.company_name and dl.order_id = o.id
               and dl.document_state = 'required') as required_document_missing_count,
            case when o.exception_state in ('blocked', 'exception') then 1 else 0 end as unresolved_exception_count,
            case when coalesce(cs.claim_state, 'none') not in ('none', 'closed') then 1 else 0 end as open_claim_blocker_count,
            (select count(*) from ltl_order_accessorials ac
             where ac.company_name = o.company_name and ac.order_id = o.id
               and ac.approval_state in ('pending', 'rejected')) as unapproved_accessorial_count
        from ltl_orders o
        left join ltl_order_rating_state rs on rs.company_name = o.company_name and rs.order_id = o.id
        left join ltl_order_tender_state ts on ts.company_name = o.company_name and ts.order_id = o.id
        left join ltl_order_claims_state cs on cs.company_name = o.company_name and cs.order_id = o.id
        where o.company_name = $1 and o.id = $2
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_optional(db)
    .await
}

async fn select_ltl_execution_snapshot_for_update(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
) -> Result<Option<LtlOrderExecutionSnapshot>, sqlx::Error> {
    sqlx::query_as::<_, LtlOrderExecutionSnapshot>(
        r#"
        select o.id, o.company_name, o.order_number, o.status, o.billing_state, o.updated_at,
            rs.rate_state,
            (select id from ltl_order_manual_quotes mq
             where mq.company_name = o.company_name and mq.order_id = o.id and mq.quote_state = 'selected'
             order by mq.selected_at desc nulls last, mq.created_at desc limit 1) as selected_quote_id,
            rs.selected_carrier,
            ts.tender_state,
            (select count(*) from ltl_order_appointments ap
             where ap.company_name = o.company_name and ap.order_id = o.id
               and ap.appointment_type = 'pickup' and ap.status = 'confirmed') as confirmed_pickup_count,
            (select count(*) from ltl_order_tracking_events te
             where te.company_name = o.company_name and te.order_id = o.id
               and te.event_type = 'delivered') as delivered_event_count,
            (select count(*) from ltl_order_document_links dl
             where dl.company_name = o.company_name and dl.order_id = o.id
               and dl.document_type in ('pod', 'delivery_receipt')
               and dl.document_state in ('generated', 'linked', 'uploaded', 'approved')) as pod_document_count,
            (select count(*) from ltl_order_document_links dl
             where dl.company_name = o.company_name and dl.order_id = o.id
               and dl.document_type = 'carrier_invoice'
               and dl.document_state in ('generated', 'linked', 'uploaded', 'approved')) as carrier_invoice_count,
            (select count(*) from ltl_order_document_links dl
             where dl.company_name = o.company_name and dl.order_id = o.id
               and dl.document_state = 'required') as required_document_missing_count,
            case when o.exception_state in ('blocked', 'exception') then 1 else 0 end as unresolved_exception_count,
            case when coalesce(cs.claim_state, 'none') not in ('none', 'closed') then 1 else 0 end as open_claim_blocker_count,
            (select count(*) from ltl_order_accessorials ac
             where ac.company_name = o.company_name and ac.order_id = o.id
               and ac.approval_state in ('pending', 'rejected')) as unapproved_accessorial_count
        from ltl_orders o
        left join ltl_order_rating_state rs on rs.company_name = o.company_name and rs.order_id = o.id
        left join ltl_order_tender_state ts on ts.company_name = o.company_name and ts.order_id = o.id
        left join ltl_order_claims_state cs on cs.company_name = o.company_name and cs.order_id = o.id
        where o.company_name = $1 and o.id = $2
        for update of o
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_optional(&mut **transaction)
    .await
}

async fn ltl_transition_transaction(
    db: &sqlx::PgPool,
    user: &AuthUser,
    headers: &HeaderMap,
    order_id: Uuid,
    company_name: &str,
    request: &LtlLifecycleTransitionRequest,
) -> Result<LtlLifecycleTransitionResponse, Response> {
    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_transition_failed"))?;
    let before = select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    if before.updated_at != request.expected_updated_at {
        return Err(api_error(StatusCode::CONFLICT, "ltl_transition_stale"));
    }
    if matches!(before.status.as_str(), "closed" | "canceled") {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_transition_terminal_state",
        ));
    }
    if !ltl_transition_allowed(&before.status, &request.next_status) {
        return Err(api_error(StatusCode::BAD_REQUEST, "ltl_transition_invalid"));
    }
    if let Some(code) = ltl_transition_prerequisite_missing(&before, &request.next_status) {
        return Err(api_error(StatusCode::CONFLICT, code));
    }
    let now = Utc::now();
    let billing_state = match request.next_status.as_str() {
        "billing_ready" => "ready",
        "billing_hold" => "blocked",
        "closed" => "closed",
        _ => before.billing_state.as_str(),
    };
    sqlx::query(
        r#"
        update ltl_orders
        set status = $1, billing_state = $2, updated_at = $3, updated_by_user_id = $4, updated_by = $5
        where company_name = $6 and id = $7
        "#,
    )
    .bind(&request.next_status)
    .bind(billing_state)
    .bind(now)
    .bind(user.id)
    .bind(&user.email)
    .bind(company_name)
    .bind(order_id)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_transition_failed"))?;
    sqlx::query(
        r#"
        insert into ltl_order_lifecycle_state (
            id, company_name, order_id, current_status, previous_status, reason_code, reason_note,
            actor_user_id, actor_email, correlation_id, idempotency_key
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(order_id)
    .bind(&request.next_status)
    .bind(&before.status)
    .bind(&request.reason_code)
    .bind(&request.reason_note)
    .bind(user.id)
    .bind(&user.email)
    .bind(ltl_correlation_id(headers))
    .bind(ltl_idempotency_key(headers).ok())
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_transition_failed"))?;
    insert_ltl_audit_event(
        &mut transaction,
        user,
        headers,
        company_name,
        order_id,
        "POST /api/ltl/orders/:order_id/lifecycle-transitions",
        "lifecycle_transition_created",
        json!({"status": before.status, "billing_state": before.billing_state}),
        json!({"status": request.next_status, "billing_state": billing_state}),
        json!(["status", "billing_state"]),
        json!(["private_notes", "raw_provider_payload", "restricted_margin"]),
        json!({"reason_code": request.reason_code, "operator_safe": true}),
    )
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_transition_audit_failed",
        )
    })?;
    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_transition_failed"))?;
    Ok(LtlLifecycleTransitionResponse {
        order_id,
        order_number: before.order_number,
        previous_status: before.status,
        status: request.next_status.clone(),
        billing_state: billing_state.to_string(),
        updated_at: now,
        audit_state: "recorded",
        route: "POST /api/ltl/orders/:order_id/lifecycle-transitions",
    })
}

async fn create_ltl_manual_quote_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    request: &LtlManualQuoteRequest,
) -> Result<LtlManualQuoteMutationResponse, Response> {
    let carrier_name = clean_required(&request.carrier_name, "ltl_manual_quote_carrier_required")?;
    let service_level =
        clean_required(&request.service_level, "ltl_manual_quote_service_required")?;
    if request.linehaul_cents < 0
        || request.fuel_cents < 0
        || request.accessorial_cents < 0
        || request.customer_revenue_cents < 0
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_manual_quote_amount_invalid",
        ));
    }
    let total_cost_cents = request.linehaul_cents + request.fuel_cents + request.accessorial_cents;
    let margin_cents = request.customer_revenue_cents - total_cost_cents;
    let mut transaction = db.begin().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_manual_quote_create_failed",
        )
    })?;
    let snapshot =
        select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
            .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    if matches!(snapshot.status.as_str(), "closed" | "canceled") {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_transition_terminal_state",
        ));
    }
    let quote_id = Uuid::new_v4();
    sqlx::query(
        r#"
        insert into ltl_order_manual_quotes (
            id, company_name, order_id, carrier_id, carrier_name, service_level,
            linehaul_cents, fuel_cents, accessorial_cents, total_cost_cents,
            customer_revenue_cents, margin_cents, expires_at, transit_days, notes,
            quote_state, created_by_user_id, created_by
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, 'created', $16, $17)
        "#,
    )
    .bind(quote_id)
    .bind(company_name)
    .bind(order_id)
    .bind(request.carrier_id)
    .bind(&carrier_name)
    .bind(&service_level)
    .bind(request.linehaul_cents)
    .bind(request.fuel_cents)
    .bind(request.accessorial_cents)
    .bind(total_cost_cents)
    .bind(request.customer_revenue_cents)
    .bind(margin_cents)
    .bind(request.expires_at)
    .bind(request.transit_days)
    .bind(clean_optional(&request.notes))
    .bind(user.id)
    .bind(&user.email)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_manual_quote_create_failed"))?;
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        "POST /api/ltl/orders/:order_id/manual-quotes",
        "manual_quote_created",
        Value::Null,
        json!({"manual_quote_id": quote_id, "carrier_name": carrier_name, "service_level": service_level}),
        json!(["manual_quote"]),
        json!(["linehaul_cents", "fuel_cents", "accessorial_cents", "total_cost_cents", "margin_cents", "private_pricing_strategy"]),
        json!({"pricing_redacted": true, "source": "manual"}),
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_manual_quote_audit_failed"))?;
    transaction.commit().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_manual_quote_create_failed",
        )
    })?;
    Ok(LtlManualQuoteMutationResponse {
        manual_quote_id: quote_id,
        order_id,
        quote_state: "created".to_string(),
        rate_state: snapshot
            .rate_state
            .unwrap_or_else(|| "not_requested".to_string()),
        audit_state: "recorded",
        route: "POST /api/ltl/orders/:order_id/manual-quotes",
    })
}

async fn select_ltl_manual_quote_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    manual_quote_id: Uuid,
) -> Result<LtlManualQuoteMutationResponse, Response> {
    let mut transaction = db.begin().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_manual_quote_select_failed",
        )
    })?;
    let snapshot =
        select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
            .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    if matches!(snapshot.status.as_str(), "closed" | "canceled") {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_transition_terminal_state",
        ));
    }
    let quote: Option<LtlManualQuoteRow> = sqlx::query_as(
        r#"
        select id, carrier_id, carrier_name, service_level, linehaul_cents, fuel_cents,
            accessorial_cents, total_cost_cents, customer_revenue_cents, margin_cents,
            expires_at, transit_days, notes, quote_state, selected_at, created_by, created_at
        from ltl_order_manual_quotes
        where company_name = $1 and order_id = $2 and id = $3
        for update
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(manual_quote_id)
    .fetch_optional(&mut *transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_manual_quote_select_failed",
        )
    })?;
    let quote = quote.ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    if quote.quote_state == "expired" || quote.quote_state == "voided" {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_manual_quote_not_selectable",
        ));
    }
    sqlx::query(
        "update ltl_order_manual_quotes set quote_state = 'created', selected_at = null where company_name = $1 and order_id = $2",
    )
    .bind(company_name)
    .bind(order_id)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_manual_quote_select_failed"))?;
    sqlx::query(
        "update ltl_order_manual_quotes set quote_state = 'selected', selected_at = now(), updated_at = now() where company_name = $1 and order_id = $2 and id = $3",
    )
    .bind(company_name)
    .bind(order_id)
    .bind(manual_quote_id)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_manual_quote_select_failed"))?;
    sqlx::query(
        r#"
        update ltl_order_rating_state
        set quote_id = $3, rate_id = $3, rate_state = 'rated',
            selected_carrier = $4, selected_service_level = $5,
            customer_total_cents = $6, carrier_cost_cents = $7,
            fuel_surcharge_cents = $8, accessorial_total_cents = $9,
            expires_at = $10, blockers = '[]'::jsonb, updated_at = now()
        where company_name = $1 and order_id = $2
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(manual_quote_id.to_string())
    .bind(&quote.carrier_name)
    .bind(&quote.service_level)
    .bind(quote.customer_revenue_cents)
    .bind(quote.total_cost_cents)
    .bind(quote.fuel_cents)
    .bind(quote.accessorial_cents)
    .bind(quote.expires_at)
    .execute(&mut *transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_manual_quote_select_failed",
        )
    })?;
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        "POST /api/ltl/orders/:order_id/manual-quotes/:manual_quote_id/select",
        "manual_quote_selected",
        json!({"rate_state": snapshot.rate_state}),
        json!({"manual_quote_id": manual_quote_id, "rate_state": "rated", "carrier_name": quote.carrier_name}),
        json!(["rating_state", "selected_quote"]),
        json!(["carrier_cost_cents", "margin_cents", "private_pricing_strategy"]),
        json!({"pricing_redacted": true}),
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_manual_quote_audit_failed"))?;
    transaction.commit().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_manual_quote_select_failed",
        )
    })?;
    Ok(LtlManualQuoteMutationResponse {
        manual_quote_id,
        order_id,
        quote_state: "selected".to_string(),
        rate_state: "rated".to_string(),
        audit_state: "recorded",
        route: "POST /api/ltl/orders/:order_id/manual-quotes/:manual_quote_id/select",
    })
}

async fn select_ltl_carrier_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    request: &LtlCarrierSelectionRequest,
) -> Result<LtlCarrierSelectionResponse, Response> {
    let mut transaction = db.begin().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_carrier_selection_failed",
        )
    })?;
    let snapshot =
        select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
            .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    if snapshot.selected_quote_id.is_none() && !request.manual_override {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_selected_quote_required",
        ));
    }
    if request.manual_override && !can_admin_ltl_orders(&user) {
        return Err(api_error(StatusCode::FORBIDDEN, "forbidden"));
    }
    let carrier_name = request
        .carrier_name
        .as_ref()
        .and_then(|value| clean_opt(value))
        .or(snapshot.selected_carrier.clone())
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "ltl_carrier_required"))?;
    if carrier_name.to_ascii_lowercase().contains("do not use")
        || carrier_name.to_ascii_lowercase().contains("blocked")
    {
        return Err(api_error(StatusCode::CONFLICT, "ltl_carrier_not_eligible"));
    }
    sqlx::query(
        r#"
        update ltl_orders
        set carrier_id = $1, carrier_name = $2, updated_at = now(), updated_by_user_id = $3, updated_by = $4
        where company_name = $5 and id = $6
        "#,
    )
    .bind(request.carrier_id)
    .bind(&carrier_name)
    .bind(user.id)
    .bind(&user.email)
    .bind(company_name)
    .bind(order_id)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_carrier_selection_failed"))?;
    sqlx::query(
        r#"
        update ltl_order_tender_state
        set carrier_id = $3, carrier_name = $4, blockers = '[]'::jsonb, updated_at = now()
        where company_name = $1 and order_id = $2
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(request.carrier_id)
    .bind(&carrier_name)
    .execute(&mut *transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_carrier_selection_failed",
        )
    })?;
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        "POST /api/ltl/orders/:order_id/carrier-selection",
        "carrier_selected",
        json!({"carrier": snapshot.selected_carrier}),
        json!({"carrier": carrier_name, "manual_override": request.manual_override}),
        json!(["carrier_selection"]),
        json!(["private_pricing_strategy", "restricted_margin"]),
        json!({"reason": request.reason, "manual_override": request.manual_override}),
    )
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_carrier_selection_audit_failed",
        )
    })?;
    transaction.commit().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_carrier_selection_failed",
        )
    })?;
    Ok(LtlCarrierSelectionResponse {
        order_id,
        carrier_id: request.carrier_id,
        carrier_name,
        status_available: "carrier_selected",
        tender_state: snapshot
            .tender_state
            .unwrap_or_else(|| "not_tendered".to_string()),
        audit_state: "recorded",
        route: "POST /api/ltl/orders/:order_id/carrier-selection",
    })
}

async fn create_ltl_tender_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    request: &LtlTenderRequest,
) -> Result<LtlTenderMutationResponse, Response> {
    create_or_retry_ltl_tender(db, user, headers, order_id, company_name, None, request).await
}

async fn retry_ltl_tender_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    tender_id: Uuid,
    request: &LtlTenderRequest,
) -> Result<LtlTenderMutationResponse, Response> {
    create_or_retry_ltl_tender(
        db,
        user,
        headers,
        order_id,
        company_name,
        Some(tender_id),
        request,
    )
    .await
}

async fn create_or_retry_ltl_tender(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    retry_parent: Option<Uuid>,
    request: &LtlTenderRequest,
) -> Result<LtlTenderMutationResponse, Response> {
    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_tender_failed"))?;
    let snapshot =
        select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
            .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    if snapshot.selected_quote_id.is_none()
        || snapshot
            .selected_carrier
            .as_deref()
            .unwrap_or("")
            .trim()
            .is_empty()
    {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_tender_prerequisite_missing",
        ));
    }
    let (retry_parent, attempt_number, operation, state) = if let Some(parent_id) = retry_parent {
        let parent =
            select_ltl_tender_for_update(&mut transaction, company_name, order_id, parent_id)
                .await
                .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_tender_failed"))?
                .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
        (
            Some(parent.id),
            parent.attempt_number + 1,
            "tender_retried",
            "retried".to_string(),
        )
    } else {
        (
            None,
            1,
            "tender_created",
            request
                .tender_state
                .clone()
                .unwrap_or_else(|| "pending".to_string()),
        )
    };
    if !ltl_tender_state_allowed(&state) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_tender_state_invalid",
        ));
    }
    let tender_id = Uuid::new_v4();
    sqlx::query(
        r#"
        insert into ltl_order_tenders (
            id, company_name, order_id, tender_state, provider_handoff_state,
            carrier_name, selected_quote_id, retry_parent_tender_id, attempt_number,
            reason, created_by_user_id, created_by
        )
        values ($1, $2, $3, $4, 'local_recorded', $5, $6, $7, $8, $9, $10, $11)
        "#,
    )
    .bind(tender_id)
    .bind(company_name)
    .bind(order_id)
    .bind(&state)
    .bind(snapshot.selected_carrier.clone())
    .bind(snapshot.selected_quote_id)
    .bind(retry_parent)
    .bind(attempt_number)
    .bind(clean_optional(&request.reason))
    .bind(user.id)
    .bind(&user.email)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_tender_failed"))?;
    sqlx::query(
        r#"
        update ltl_order_tender_state
        set tender_id = $3, tender_state = $4, provider = $5,
            provider_response_state = 'local_recorded', sent_at = case when $4 in ('sent', 'accepted') then now() else sent_at end,
            retry_parent_tender_id = $6, blockers = '[]'::jsonb, updated_at = now()
        where company_name = $1 and order_id = $2
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(tender_id.to_string())
    .bind(&state)
    .bind(clean_optional(&request.provider).unwrap_or_else(|| "local_recorded".to_string()))
    .bind(retry_parent.map(|id| id.to_string()))
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_tender_failed"))?;
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        if retry_parent.is_some() {
            "POST /api/ltl/orders/:order_id/tenders/:tender_id/retry"
        } else {
            "POST /api/ltl/orders/:order_id/tenders"
        },
        operation,
        json!({"tender_state": snapshot.tender_state}),
        json!({"tender_id": tender_id, "tender_state": state, "provider_handoff_state": "local_recorded"}),
        json!(["tender_state"]),
        json!(["raw_provider_payload", "credentials", "tokens"]),
        json!({"provider_integration": "not_mutated", "handoff": "local_recorded"}),
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_tender_audit_failed"))?;
    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_tender_failed"))?;
    Ok(LtlTenderMutationResponse {
        tender_id,
        order_id,
        tender_state: state,
        provider_handoff_state: "local_recorded".to_string(),
        attempt_number,
        audit_state: "recorded",
        route: if retry_parent.is_some() {
            "POST /api/ltl/orders/:order_id/tenders/:tender_id/retry"
        } else {
            "POST /api/ltl/orders/:order_id/tenders"
        },
    })
}

async fn select_ltl_tender_for_update(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    tender_id: Uuid,
) -> Result<Option<LtlTenderRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlTenderRow>(
        r#"
        select id, tender_state, provider_handoff_state, carrier_id, carrier_name,
            selected_quote_id, retry_parent_tender_id, attempt_number, reason,
            created_by, created_at, updated_at
        from ltl_order_tenders
        where company_name = $1 and order_id = $2 and id = $3
        for update
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(tender_id)
    .fetch_optional(&mut **transaction)
    .await
}

async fn fetch_ltl_appointments(
    db: &sqlx::PgPool,
    company_name: &str,
    order_id: Uuid,
) -> Result<Vec<LtlAppointmentRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlAppointmentRow>(
        r#"
        select id, appointment_type, appointment_at, appointment_window_start,
            appointment_window_end, contact_name, contact_phone, confirmation_number,
            status, created_by, created_at, updated_at
        from ltl_order_appointments
        where company_name = $1 and order_id = $2
        order by appointment_at asc nulls last, created_at desc
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_all(db)
    .await
}

async fn upsert_ltl_appointment_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    appointment_id: Option<Uuid>,
    request: &LtlAppointmentRequest,
    status: &str,
) -> Result<LtlAppointmentMutationResponse, Response> {
    let appointment_type =
        clean_optional(&request.appointment_type).unwrap_or_else(|| "pickup".to_string());
    if !matches!(
        appointment_type.as_str(),
        "pickup" | "delivery" | "terminal" | "redelivery" | "will_call"
    ) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_appointment_type_invalid",
        ));
    }
    if let (Some(start), Some(end)) = (
        request.appointment_window_start,
        request.appointment_window_end,
    ) {
        if end < start {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "ltl_appointment_window_invalid",
            ));
        }
    }
    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_appointment_failed"))?;
    select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    let appointment_id = if let Some(appointment_id) = appointment_id {
        let updated = sqlx::query(
            r#"
            update ltl_order_appointments
            set appointment_type = $4, appointment_at = $5, appointment_window_start = $6,
                appointment_window_end = $7, contact_name = $8, contact_phone = $9,
                confirmation_number = $10, status = $11, updated_at = now()
            where company_name = $1 and order_id = $2 and id = $3
            "#,
        )
        .bind(company_name)
        .bind(order_id)
        .bind(appointment_id)
        .bind(&appointment_type)
        .bind(request.appointment_at)
        .bind(request.appointment_window_start)
        .bind(request.appointment_window_end)
        .bind(clean_optional(&request.contact_name))
        .bind(clean_optional(&request.contact_phone))
        .bind(clean_optional(&request.confirmation_number))
        .bind(status)
        .execute(&mut *transaction)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_appointment_failed"))?;
        if updated.rows_affected() == 0 {
            return Err(api_error(StatusCode::NOT_FOUND, "not_found"));
        }
        appointment_id
    } else {
        let appointment_id = Uuid::new_v4();
        sqlx::query(
            r#"
            insert into ltl_order_appointments (
                id, company_name, order_id, appointment_type, appointment_at,
                appointment_window_start, appointment_window_end, contact_name, contact_phone,
                confirmation_number, status, created_by
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
            "#,
        )
        .bind(appointment_id)
        .bind(company_name)
        .bind(order_id)
        .bind(&appointment_type)
        .bind(request.appointment_at)
        .bind(request.appointment_window_start)
        .bind(request.appointment_window_end)
        .bind(clean_optional(&request.contact_name))
        .bind(clean_optional(&request.contact_phone))
        .bind(clean_optional(&request.confirmation_number))
        .bind(status)
        .bind(&user.email)
        .execute(&mut *transaction)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_appointment_failed"))?;
        appointment_id
    };
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        if status == "confirmed" {
            "POST /api/ltl/orders/:order_id/appointments/:appointment_id/confirm"
        } else if appointment_id.is_nil() {
            "PATCH /api/ltl/orders/:order_id/appointments/:appointment_id"
        } else {
            "POST /api/ltl/orders/:order_id/appointments"
        },
        "appointment_saved",
        Value::Null,
        json!({"appointment_id": appointment_id, "appointment_type": appointment_type, "status": status}),
        json!(["appointment"]),
        json!(["contact_private_notes"]),
        json!({"timezone": request.timezone, "notes_present": request.notes.as_ref().is_some_and(|v| !v.trim().is_empty())}),
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_appointment_audit_failed"))?;
    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_appointment_failed"))?;
    Ok(LtlAppointmentMutationResponse {
        appointment_id,
        order_id,
        status: status.to_string(),
        audit_state: "recorded",
        route: "POST /api/ltl/orders/:order_id/appointments",
    })
}

async fn ltl_appointment_state_action(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    appointment_id: Uuid,
    status: &'static str,
    route: &'static str,
) -> Response {
    let payload = json!({"appointment_id": appointment_id, "status": status});
    ltl_mutation(
        state,
        headers,
        order_id,
        route,
        payload,
        can_manage_ltl_appointments,
        move |db, user, headers, order_id, company_name, payload| async move {
            let appointment_id =
                value_uuid(&payload, "appointment_id", "ltl_appointment_required")?;
            update_ltl_appointment_status_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                appointment_id,
                status,
            )
            .await
        },
        StatusCode::OK,
    )
    .await
}

async fn update_ltl_appointment_status_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    appointment_id: Uuid,
    status: &str,
) -> Result<LtlAppointmentMutationResponse, Response> {
    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_appointment_failed"))?;
    select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    let updated = sqlx::query(
        "update ltl_order_appointments set status = $4, updated_at = now() where company_name = $1 and order_id = $2 and id = $3",
    )
    .bind(company_name)
    .bind(order_id)
    .bind(appointment_id)
    .bind(status)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_appointment_failed"))?;
    if updated.rows_affected() == 0 {
        return Err(api_error(StatusCode::NOT_FOUND, "not_found"));
    }
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        if status == "confirmed" {
            "POST /api/ltl/orders/:order_id/appointments/:appointment_id/confirm"
        } else {
            "POST /api/ltl/orders/:order_id/appointments/:appointment_id/cancel"
        },
        "appointment_status_changed",
        Value::Null,
        json!({"appointment_id": appointment_id, "status": status}),
        json!(["appointment_status"]),
        json!(["contact_private_notes"]),
        json!({}),
    )
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_appointment_audit_failed",
        )
    })?;
    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_appointment_failed"))?;
    Ok(LtlAppointmentMutationResponse {
        appointment_id,
        order_id,
        status: status.to_string(),
        audit_state: "recorded",
        route: if status == "confirmed" {
            "POST /api/ltl/orders/:order_id/appointments/:appointment_id/confirm"
        } else {
            "POST /api/ltl/orders/:order_id/appointments/:appointment_id/cancel"
        },
    })
}

async fn ltl_document_list_response(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    route: &'static str,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_view_ltl_orders).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
        return response;
    }
    let rows =
        match fetch_ltl_documents(db, &company_name, order_id, route.contains("labels")).await {
            Ok(rows) => rows,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ltl_document_query_failed",
                )
            }
        };
    Json(LtlDocumentsResponse { rows, route }).into_response()
}

async fn fetch_ltl_documents(
    db: &sqlx::PgPool,
    company_name: &str,
    order_id: Uuid,
    labels_only: bool,
) -> Result<Vec<LtlDocumentRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlDocumentRow>(
        r#"
        select id, document_id, document_type, document_state, file_name, generated,
            generated_by, generated_at, version, export_state, created_at, updated_at
        from ltl_order_document_links
        where company_name = $1 and order_id = $2
          and ($3::boolean = false or document_type = 'shipping_label')
        order by document_type asc, created_at desc
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(labels_only)
    .fetch_all(db)
    .await
}

async fn link_or_generate_ltl_document_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    request: &LtlDocumentRequest,
    generate: bool,
) -> Result<LtlDocumentMutationResponse, Response> {
    let document_type = normalize_ltl_document_type(&request.document_type)?;
    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_document_failed"))?;
    select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    let state = if generate {
        "generated"
    } else {
        request.document_state.as_deref().unwrap_or("linked")
    };
    if !matches!(
        state,
        "generated" | "linked" | "uploaded" | "review_required" | "approved" | "required"
    ) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_document_state_invalid",
        ));
    }
    let link_id = Uuid::new_v4();
    sqlx::query(
        r#"
        insert into ltl_order_document_links (
            id, company_name, order_id, document_id, document_type, document_state, file_name,
            generated, generated_by, generated_at, export_state
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, case when $8 then now() else null end, 'not_exported')
        "#,
    )
    .bind(link_id)
    .bind(company_name)
    .bind(order_id)
    .bind(request.document_id)
    .bind(&document_type)
    .bind(state)
    .bind(clean_optional(&request.file_name))
    .bind(generate)
    .bind(if generate { Some(user.email.clone()) } else { None })
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_document_failed"))?;
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        if generate {
            "POST /api/ltl/orders/:order_id/documents/generate"
        } else {
            "POST /api/ltl/orders/:order_id/documents"
        },
        if generate { "document_generation_recorded" } else { "document_linked" },
        Value::Null,
        json!({"document_link_id": link_id, "document_type": document_type, "document_state": state, "generation_state": if generate { "metadata_recorded" } else { "linked" }}),
        json!(["document"]),
        json!(["document_contents", "unsafe_scan_payload"]),
        json!({"document_system": "ltl_order_document_links", "pdf_render_state": if generate { "metadata_recorded" } else { "not_requested" }}),
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_document_audit_failed"))?;
    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_document_failed"))?;
    Ok(LtlDocumentMutationResponse {
        document_link_id: link_id,
        order_id,
        document_type,
        document_state: state.to_string(),
        generation_state: if generate {
            "metadata_recorded"
        } else {
            "linked"
        }
        .to_string(),
        audit_state: "recorded",
        route: if generate {
            "POST /api/ltl/orders/:order_id/documents/generate"
        } else {
            "POST /api/ltl/orders/:order_id/documents"
        },
    })
}

async fn fetch_ltl_tracking_events(
    db: &sqlx::PgPool,
    company_name: &str,
    order_id: Uuid,
) -> Result<Vec<LtlTrackingEventRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlTrackingEventRow>(
        r#"
        select id, event_type, source, event_at, notes, location_name, city, state,
            correlation_id, actor_email, created_at
        from ltl_order_tracking_events
        where company_name = $1 and order_id = $2
        order by event_at desc, created_at desc
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_all(db)
    .await
}

async fn create_ltl_tracking_event_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    request: &LtlTrackingEventRequest,
) -> Result<LtlTrackingEventMutationResponse, Response> {
    let event_type = clean_required(&request.event_type, "ltl_tracking_event_type_required")?;
    if !ltl_tracking_event_type_allowed(&event_type) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_tracking_event_type_invalid",
        ));
    }
    let event_at = request.event_at.unwrap_or_else(Utc::now);
    let mut transaction = db.begin().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_tracking_event_failed",
        )
    })?;
    select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    let event_id = Uuid::new_v4();
    let source = clean_optional(&request.source).unwrap_or_else(|| "operator".to_string());
    let correlation_id =
        clean_optional(&request.correlation_id).unwrap_or_else(|| ltl_correlation_id(&headers));
    sqlx::query(
        r#"
        insert into ltl_order_tracking_events (
            id, company_name, order_id, event_type, source, event_at, notes,
            location_name, city, state, correlation_id, actor_user_id, actor_email
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
        "#,
    )
    .bind(event_id)
    .bind(company_name)
    .bind(order_id)
    .bind(&event_type)
    .bind(&source)
    .bind(event_at)
    .bind(clean_optional(&request.notes))
    .bind(clean_optional(&request.location_name))
    .bind(clean_optional(&request.city))
    .bind(clean_optional(&request.state))
    .bind(&correlation_id)
    .bind(user.id)
    .bind(&user.email)
    .execute(&mut *transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_tracking_event_failed",
        )
    })?;
    let tracking_status = ltl_tracking_status_for_event(&event_type);
    sqlx::query(
        r#"
        update ltl_order_tracking_state
        set tracking_status = $3, last_event_status = $4, last_event_at = $5,
            last_location = $6, event_count = event_count + 1, updated_at = now()
        where company_name = $1 and order_id = $2
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(tracking_status)
    .bind(&event_type)
    .bind(event_at)
    .bind(clean_optional(&request.location_name))
    .execute(&mut *transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_tracking_event_failed",
        )
    })?;
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        "POST /api/ltl/orders/:order_id/tracking-events",
        "tracking_event_created",
        Value::Null,
        json!({"tracking_event_id": event_id, "event_type": event_type, "tracking_status": tracking_status}),
        json!(["tracking_event", "tracking_state"]),
        json!(["precise_coordinates", "raw_provider_payload", "private_notes"]),
        json!({"source": source, "correlation_id": correlation_id}),
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_tracking_event_audit_failed"))?;
    transaction.commit().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_tracking_event_failed",
        )
    })?;
    Ok(LtlTrackingEventMutationResponse {
        tracking_event_id: event_id,
        order_id,
        event_type,
        tracking_status: tracking_status.to_string(),
        audit_state: "recorded",
        route: "POST /api/ltl/orders/:order_id/tracking-events",
    })
}

async fn insert_ltl_audit_event(
    transaction: &mut Transaction<'_, Postgres>,
    user: &AuthUser,
    headers: &HeaderMap,
    company_name: &str,
    order_id: Uuid,
    route: &'static str,
    operation: &'static str,
    before_snapshot: Value,
    after_snapshot: Value,
    changed_fields: Value,
    redacted_fields: Value,
    metadata: Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into ltl_order_audit_events (
            id, company_name, order_id, route, operation, actor_user_id, actor_email,
            correlation_id, idempotency_key, before_snapshot, after_snapshot,
            changed_fields, redacted_fields, metadata
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(order_id)
    .bind(route)
    .bind(operation)
    .bind(user.id)
    .bind(&user.email)
    .bind(ltl_correlation_id(headers))
    .bind(ltl_idempotency_key(headers).ok())
    .bind(before_snapshot)
    .bind(after_snapshot)
    .bind(changed_fields)
    .bind(redacted_fields)
    .bind(metadata)
    .execute(&mut **transaction)
    .await?;
    Ok(())
}

async fn create_ltl_replay_run_transaction(
    db: &sqlx::PgPool,
    user: &AuthUser,
    headers: &HeaderMap,
    order_id: Uuid,
    request: &NormalizedLtlReplayRequest,
) -> Result<LtlReplayResponse, Response> {
    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_replay_failed"))?;

    let order = select_ltl_replay_order(&mut transaction, &request.company_name, order_id)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_replay_order_lookup_failed",
            )
        })?
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;

    let duplicate_key = ltl_replay_duplicate_key(order.id, request);
    let replay_run_id = Uuid::new_v4();
    let replay_correlation_id = ltl_replay_correlation_id(headers, replay_run_id);
    let result_state = ltl_replay_result_state(request);
    let partial_failure_recovery = !request.dry_run
        && matches!(
            request.operation.as_str(),
            "provider_callback" | "tracking_update" | "audit_write"
        );

    let inserted = sqlx::query(
        r#"
        insert into ltl_order_replay_log (
            id, company_name, order_id, operation, provider_reference,
            failed_correlation_id, replay_correlation_id, duplicate_key,
            result_state, dry_run, partial_failure_recovery, reason,
            requester, approval_id, processed_count, applied_count,
            skipped_count, failed_count, metadata
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14,
                $15, $16, $17, $18, $19)
        on conflict (company_name, order_id, duplicate_key)
        do nothing
        "#,
    )
    .bind(replay_run_id)
    .bind(&request.company_name)
    .bind(order.id)
    .bind(&request.operation)
    .bind(&request.provider_reference)
    .bind(&request.failed_correlation_id)
    .bind(&replay_correlation_id)
    .bind(&duplicate_key)
    .bind(result_state)
    .bind(request.dry_run)
    .bind(partial_failure_recovery)
    .bind(&request.reason)
    .bind(&request.requester)
    .bind(&request.approval_id)
    .bind(1_i32)
    .bind(if request.dry_run { 0_i32 } else { 1_i32 })
    .bind(0_i32)
    .bind(0_i32)
    .bind(json!({
        "order_number": order.order_number,
        "replay_targets": request.replay_targets,
        "duplicate_prevented": true,
        "partial_failure_recovery": partial_failure_recovery,
        "manual_recovery_step": "Review replay log, provider reference, failed correlation id, and audit evidence before external retries.",
        "automated_replay_constraint": "Never replay without idempotency, provider reference checks, company scope, and duplicate key protection.",
    }))
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_replay_failed"))?;

    if inserted.rows_affected() == 0 {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_replay_duplicate_prevented",
        ));
    }

    insert_ltl_replay_audit(
        &mut transaction,
        user,
        headers,
        order.id,
        replay_run_id,
        &duplicate_key,
        &replay_correlation_id,
        result_state,
        partial_failure_recovery,
        request,
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_replay_audit_failed"))?;

    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_replay_failed"))?;

    Ok(LtlReplayResponse {
        replay_run_id,
        order_id: order.id,
        operation: request.operation.clone(),
        result_state,
        duplicate_key,
        replay_correlation_id,
        dry_run: request.dry_run,
        duplicate_prevented: true,
        partial_failure_recovery,
        processed_count: 1,
        applied_count: if request.dry_run { 0 } else { 1 },
        skipped_count: 0,
        failed_count: 0,
        audit_state: "recorded",
        route: "POST /api/ltl/orders/:order_id/replay-runs",
    })
}

async fn select_ltl_replay_order(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
) -> Result<Option<LtlReplayOrderSnapshot>, sqlx::Error> {
    sqlx::query_as::<_, LtlReplayOrderSnapshot>(
        r#"
        select id, order_number
        from ltl_orders
        where company_name = $1 and id = $2
        for update
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_optional(&mut **transaction)
    .await
}

async fn select_ltl_order_edit_snapshot(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
) -> Result<Option<LtlOrderEditSnapshot>, Response> {
    sqlx::query_as::<_, LtlOrderEditSnapshot>(
        r#"
        select id, company_name, order_number, load_number,
            customer_id, customer_name, shipper_id, shipper_name,
            consignee_id, consignee_name,
            origin_name, origin_city, origin_state, origin_postal_code,
            destination_name, destination_city, destination_state, destination_postal_code,
            pickup_at, delivery_eta_at, status, billing_state,
            total_pieces, total_weight_lbs::text as total_weight_lbs, total_pallets,
            freight_summary, special_instructions, updated_at,
            (
                select tender_state from ltl_order_tender_state
                where company_name = $1 and order_id = $2
                order by updated_at desc limit 1
            ) as tender_state,
            (
                select rate_state from ltl_order_rating_state
                where company_name = $1 and order_id = $2
                order by updated_at desc limit 1
            ) as rate_state,
            (
                select claim_state from ltl_order_claims_state
                where company_name = $1 and order_id = $2
                order by updated_at desc limit 1
            ) as claim_state,
            (
                select count(*) from ltl_order_document_links
                where company_name = $1 and order_id = $2
                  and document_state in ('generated', 'linked', 'uploaded', 'review_required', 'approved')
            ) as locked_document_count
        from ltl_orders
        where company_name = $1 and id = $2
        for update
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_optional(&mut **transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))
}

async fn update_ltl_order_core(
    transaction: &mut Transaction<'_, Postgres>,
    user: &AuthUser,
    order_id: Uuid,
    before: &LtlOrderEditSnapshot,
    request: &NormalizedLtlOrderUpdateRequest,
    updated_at: DateTime<Utc>,
) -> Result<LtlOrderEditSnapshot, sqlx::Error> {
    let load_number = if request.clear_load_number {
        None
    } else {
        request
            .load_number
            .clone()
            .or_else(|| before.load_number.clone())
    };
    let customer = request
        .customer
        .clone()
        .unwrap_or_else(|| LtlPartyNormalized {
            id: before.customer_id,
            name: before.customer_name.clone(),
        });
    let shipper = request
        .shipper
        .clone()
        .unwrap_or_else(|| LtlPartyNormalized {
            id: before.shipper_id,
            name: before.shipper_name.clone(),
        });
    let consignee = request
        .consignee
        .clone()
        .unwrap_or_else(|| LtlPartyNormalized {
            id: before.consignee_id,
            name: before.consignee_name.clone(),
        });
    let origin = request
        .origin
        .clone()
        .unwrap_or_else(|| LtlLocationNormalized {
            name: before.origin_name.clone(),
            city: before.origin_city.clone(),
            state: before.origin_state.clone(),
            postal_code: before.origin_postal_code.clone(),
        });
    let destination = request
        .destination
        .clone()
        .unwrap_or_else(|| LtlLocationNormalized {
            name: before.destination_name.clone(),
            city: before.destination_city.clone(),
            state: before.destination_state.clone(),
            postal_code: before.destination_postal_code.clone(),
        });
    let pickup_at = request.pickup_at.or(before.pickup_at);
    let delivery_eta_at = request.delivery_eta_at.or(before.delivery_eta_at);
    let total_pieces = request.total_pieces.unwrap_or(before.total_pieces);
    let total_weight_lbs = request
        .total_weight_lbs
        .unwrap_or_else(|| before.total_weight_lbs.parse::<f64>().unwrap_or_default());
    let total_pallets = request.total_pallets.unwrap_or(before.total_pallets);
    let freight_summary = request
        .freight_lines
        .as_ref()
        .map(|_| {
            format!("{total_pieces} pieces, {total_weight_lbs:.2} lbs, {total_pallets} pallets")
        })
        .or_else(|| before.freight_summary.clone());
    let special_instructions = if request.clear_special_instructions {
        None
    } else {
        request
            .special_instructions
            .clone()
            .or_else(|| before.special_instructions.clone())
    };

    sqlx::query_as::<_, LtlOrderEditSnapshot>(
        r#"
        update ltl_orders
        set load_number = $1,
            customer_id = $2,
            customer_name = $3,
            shipper_id = $4,
            shipper_name = $5,
            consignee_id = $6,
            consignee_name = $7,
            origin_name = $8,
            origin_city = $9,
            origin_state = $10,
            origin_postal_code = $11,
            destination_name = $12,
            destination_city = $13,
            destination_state = $14,
            destination_postal_code = $15,
            pickup_at = $16,
            delivery_eta_at = $17,
            total_pieces = $18,
            total_weight_lbs = $19,
            total_pallets = $20,
            freight_summary = $21,
            special_instructions = $22,
            updated_by_user_id = $23,
            updated_at = $24,
            updated_by = $25
        where company_name = $26 and id = $27
        returning id, company_name, order_number, load_number,
            customer_id, customer_name, shipper_id, shipper_name,
            consignee_id, consignee_name,
            origin_name, origin_city, origin_state, origin_postal_code,
            destination_name, destination_city, destination_state, destination_postal_code,
            pickup_at, delivery_eta_at, status, billing_state,
            total_pieces, total_weight_lbs::text as total_weight_lbs, total_pallets,
            freight_summary, special_instructions, updated_at,
            null::text as tender_state,
            null::text as rate_state,
            null::text as claim_state,
            0::bigint as locked_document_count
        "#,
    )
    .bind(load_number)
    .bind(customer.id)
    .bind(customer.name)
    .bind(shipper.id)
    .bind(shipper.name)
    .bind(consignee.id)
    .bind(consignee.name)
    .bind(origin.name)
    .bind(origin.city)
    .bind(origin.state)
    .bind(origin.postal_code)
    .bind(destination.name)
    .bind(destination.city)
    .bind(destination.state)
    .bind(destination.postal_code)
    .bind(pickup_at)
    .bind(delivery_eta_at)
    .bind(total_pieces)
    .bind(total_weight_lbs)
    .bind(total_pallets)
    .bind(freight_summary)
    .bind(special_instructions)
    .bind(user.id)
    .bind(updated_at)
    .bind(user.email.clone())
    .bind(&before.company_name)
    .bind(order_id)
    .fetch_one(&mut **transaction)
    .await
}

async fn delete_ltl_freight_lines(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query("delete from ltl_order_freight_lines where company_name = $1 and order_id = $2")
        .bind(company_name)
        .bind(order_id)
        .execute(&mut **transaction)
        .await?;
    Ok(())
}

async fn delete_ltl_references(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query("delete from ltl_order_references where company_name = $1 and order_id = $2")
        .bind(company_name)
        .bind(order_id)
        .execute(&mut **transaction)
        .await?;
    Ok(())
}

async fn delete_ltl_accessorials(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query("delete from ltl_order_accessorials where company_name = $1 and order_id = $2")
        .bind(company_name)
        .bind(order_id)
        .execute(&mut **transaction)
        .await?;
    Ok(())
}

async fn insert_ltl_update_freight_lines(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    freight_lines: &[LtlFreightLineNormalized],
) -> Result<(), sqlx::Error> {
    for (index, line) in freight_lines.iter().enumerate() {
        sqlx::query(
            r#"
            insert into ltl_order_freight_lines (
                id, company_name, order_id, line_number, pieces, package_type, weight_lbs,
                length_in, width_in, height_in, nmfc, freight_class, commodity,
                stackable, hazardous, temperature_controlled
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(order_id)
        .bind((index + 1) as i32)
        .bind(line.pieces)
        .bind(&line.package_type)
        .bind(line.weight_lbs)
        .bind(line.length_in)
        .bind(line.width_in)
        .bind(line.height_in)
        .bind(&line.nmfc)
        .bind(&line.freight_class)
        .bind(&line.commodity)
        .bind(line.stackable)
        .bind(line.hazardous)
        .bind(line.temperature_controlled)
        .execute(&mut **transaction)
        .await?;
    }
    Ok(())
}

async fn insert_ltl_update_references(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    references: &[LtlReferenceNormalized],
) -> Result<(), sqlx::Error> {
    for reference in references {
        sqlx::query(
            r#"
            insert into ltl_order_references (id, company_name, order_id, reference_type, value)
            values ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(order_id)
        .bind(&reference.reference_type)
        .bind(&reference.value)
        .execute(&mut **transaction)
        .await?;
    }
    Ok(())
}

async fn insert_ltl_update_accessorials(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    accessorials: &[LtlAccessorialNormalized],
) -> Result<(), sqlx::Error> {
    for accessorial in accessorials {
        sqlx::query(
            r#"
            insert into ltl_order_accessorials (id, company_name, order_id, code, label)
            values ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(order_id)
        .bind(&accessorial.code)
        .bind(&accessorial.label)
        .execute(&mut **transaction)
        .await?;
    }
    Ok(())
}

async fn insert_ltl_update_audit(
    transaction: &mut Transaction<'_, Postgres>,
    user: &AuthUser,
    headers: &HeaderMap,
    before: &LtlOrderEditSnapshot,
    after: &LtlOrderEditSnapshot,
    changed_fields: &[String],
    request: &NormalizedLtlOrderUpdateRequest,
) -> Result<(), sqlx::Error> {
    let idempotency_key = ltl_idempotency_key(headers).ok();
    let correlation_id = headers
        .get("x-correlation-id")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    let old_value = json!({
        "load_number": before.load_number,
        "customer_name": before.customer_name,
        "shipper_name": before.shipper_name,
        "consignee_name": before.consignee_name,
        "pickup_at": before.pickup_at,
        "delivery_eta_at": before.delivery_eta_at,
        "origin_name": before.origin_name,
        "destination_name": before.destination_name,
        "total_pieces": before.total_pieces,
        "total_weight_lbs": before.total_weight_lbs,
        "total_pallets": before.total_pallets,
    });
    let new_value = json!({
        "load_number": after.load_number,
        "customer_name": after.customer_name,
        "shipper_name": after.shipper_name,
        "consignee_name": after.consignee_name,
        "pickup_at": after.pickup_at,
        "delivery_eta_at": after.delivery_eta_at,
        "origin_name": after.origin_name,
        "destination_name": after.destination_name,
        "total_pieces": after.total_pieces,
        "total_weight_lbs": after.total_weight_lbs,
        "total_pallets": after.total_pallets,
    });

    sqlx::query(
        r#"
        insert into ltl_order_audit_events (
            id, company_name, order_id, route, operation, actor_user_id, actor_email,
            correlation_id, idempotency_key, before_snapshot, after_snapshot,
            changed_fields, redacted_fields, metadata
        )
        values ($1, $2, $3, 'PATCH /api/ltl/orders/:order_id', 'updated', $4, $5,
            $6, $7, $8, $9, $10, $11, $12)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&before.company_name)
    .bind(before.id)
    .bind(user.id)
    .bind(user.email.clone())
    .bind(correlation_id)
    .bind(idempotency_key)
    .bind(json!({"old_value": old_value}))
    .bind(json!({"new_value": new_value}))
    .bind(json!(changed_fields))
    .bind(json!(request.redacted_fields))
    .bind(json!({
        "reason": request.reason,
        "redacted_fields": request.redacted_fields,
        "old_value": "stored_in_before_snapshot",
        "new_value": "stored_in_after_snapshot"
    }))
    .execute(&mut **transaction)
    .await?;

    Ok(())
}

async fn insert_ltl_replay_audit(
    transaction: &mut Transaction<'_, Postgres>,
    user: &AuthUser,
    headers: &HeaderMap,
    order_id: Uuid,
    replay_run_id: Uuid,
    duplicate_key: &str,
    replay_correlation_id: &str,
    result_state: &str,
    partial_failure_recovery: bool,
    request: &NormalizedLtlReplayRequest,
) -> Result<(), sqlx::Error> {
    let idempotency_key = ltl_idempotency_key(headers).ok();
    let request_correlation_id = headers
        .get("x-correlation-id")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| replay_correlation_id.to_string());

    sqlx::query(
        r#"
        insert into ltl_order_audit_events (
            id, company_name, order_id, route, operation, actor_user_id, actor_email,
            correlation_id, idempotency_key, before_snapshot, after_snapshot,
            changed_fields, redacted_fields, metadata
        )
        values ($1, $2, $3, 'POST /api/ltl/orders/:order_id/replay-runs', 'replay_run_created',
            $4, $5, $6, $7, $8, $9, $10, $11, $12)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&request.company_name)
    .bind(order_id)
    .bind(user.id)
    .bind(user.email.clone())
    .bind(request_correlation_id)
    .bind(idempotency_key)
    .bind(json!({
        "failed_correlation_id": request.failed_correlation_id,
        "provider_reference": request.provider_reference,
    }))
    .bind(json!({
        "replay_run_id": replay_run_id,
        "replay_correlation_id": replay_correlation_id,
        "result_state": result_state,
        "duplicate_key": duplicate_key,
    }))
    .bind(json!(["ltl_replay_run"]))
    .bind(json!([
        "provider_payload",
        "document_contents",
        "customer_notification_body",
        "billing_payload"
    ]))
    .bind(json!({
        "reason": request.reason,
        "operation": request.operation,
        "dry_run": request.dry_run,
        "requester": request.requester,
        "approval_id_present": request.approval_id.is_some(),
        "duplicate_prevented": true,
        "partial_failure_recovery": partial_failure_recovery,
        "replay_targets": request.replay_targets,
        "manual_recovery_steps": [
            "Confirm tenant scope and order id before replay.",
            "Compare provider reference, failed correlation id, and replay correlation id.",
            "Review replay log and audit event before any external retry.",
            "Stop if duplicate key already exists or idempotency key conflicts."
        ],
        "automated_replay_constraints": [
            "Require idempotency key.",
            "Require provider reference or failed correlation id.",
            "Keep replay company-scoped.",
            "Never replay provider payloads, documents, billing handoffs, or notifications twice."
        ]
    }))
    .execute(&mut **transaction)
    .await?;

    Ok(())
}

async fn insert_ltl_order_transaction(
    db: &sqlx::PgPool,
    user: &AuthUser,
    headers: &HeaderMap,
    request: &NormalizedLtlOrderCreateRequest,
) -> Result<LtlOrderCreateResponse, sqlx::Error> {
    let mut transaction = db.begin().await?;
    let order_id = Uuid::new_v4();
    let order_number = request
        .order_number
        .clone()
        .unwrap_or_else(|| format!("LTL-{}", order_id.simple()));
    let freight_summary = ltl_freight_summary(request);
    let idempotency_key = ltl_idempotency_key(headers).ok();
    let correlation_id = headers
        .get("x-correlation-id")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("ltl-create")
        .to_string();

    sqlx::query(
        r#"
        insert into ltl_orders (
            id, company_name, order_number, load_number,
            customer_id, customer_name, shipper_id, shipper_name, consignee_id, consignee_name,
            origin_name, origin_city, origin_state, origin_postal_code,
            destination_name, destination_city, destination_state, destination_postal_code,
            pickup_at, delivery_eta_at, status, exception_state, billing_state,
            total_pieces, total_weight_lbs, total_pallets, freight_summary, special_instructions,
            created_by_user_id, created_by, updated_by_user_id, updated_by
        )
        values (
            $1, $2, $3, $4,
            $5, $6, $7, $8, $9, $10,
            $11, $12, $13, $14,
            $15, $16, $17, $18,
            $19, $20, 'draft', 'clear', 'not_ready',
            $21, $22, $23, $24, $25,
            $26, $27, $26, $27
        )
        "#,
    )
    .bind(order_id)
    .bind(&request.company_name)
    .bind(&order_number)
    .bind(&request.load_number)
    .bind(request.customer.id)
    .bind(&request.customer.name)
    .bind(request.shipper.id)
    .bind(&request.shipper.name)
    .bind(request.consignee.id)
    .bind(&request.consignee.name)
    .bind(&request.origin.name)
    .bind(&request.origin.city)
    .bind(&request.origin.state)
    .bind(&request.origin.postal_code)
    .bind(&request.destination.name)
    .bind(&request.destination.city)
    .bind(&request.destination.state)
    .bind(&request.destination.postal_code)
    .bind(request.pickup_at)
    .bind(request.delivery_eta_at)
    .bind(request.total_pieces)
    .bind(request.total_weight_lbs)
    .bind(request.total_pallets)
    .bind(&freight_summary)
    .bind(&request.special_instructions)
    .bind(user.id)
    .bind(&user.email)
    .execute(&mut *transaction)
    .await?;

    insert_ltl_freight_lines(&mut transaction, order_id, request).await?;
    insert_ltl_references(&mut transaction, order_id, request).await?;
    insert_ltl_accessorials(&mut transaction, order_id, request).await?;
    insert_ltl_seed_states(
        &mut transaction,
        order_id,
        request,
        &order_number,
        user,
        idempotency_key.as_deref(),
        &correlation_id,
    )
    .await?;

    transaction.commit().await?;

    Ok(LtlOrderCreateResponse {
        id: order_id,
        order_number,
        status: "draft".to_string(),
        customer_name: request.customer.name.clone(),
        shipper_name: request.shipper.name.clone(),
        consignee_name: request.consignee.name.clone(),
        pickup_at: request.pickup_at,
        delivery_eta_at: request.delivery_eta_at,
        freight_line_count: request.freight_lines.len(),
        reference_count: request.references.len(),
        accessorial_count: request.accessorials.len(),
        document_count: ltl_default_document_types().len(),
        audit_state: "created",
    })
}

async fn insert_ltl_freight_lines(
    transaction: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
    request: &NormalizedLtlOrderCreateRequest,
) -> Result<(), sqlx::Error> {
    for (index, line) in request.freight_lines.iter().enumerate() {
        sqlx::query(
            r#"
            insert into ltl_order_freight_lines (
                id, company_name, order_id, line_number, pieces, package_type, weight_lbs,
                length_in, width_in, height_in, nmfc, freight_class, commodity,
                stackable, hazardous, temperature_controlled
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(&request.company_name)
        .bind(order_id)
        .bind((index + 1) as i32)
        .bind(line.pieces)
        .bind(&line.package_type)
        .bind(line.weight_lbs)
        .bind(line.length_in)
        .bind(line.width_in)
        .bind(line.height_in)
        .bind(&line.nmfc)
        .bind(&line.freight_class)
        .bind(&line.commodity)
        .bind(line.stackable)
        .bind(line.hazardous)
        .bind(line.temperature_controlled)
        .execute(&mut **transaction)
        .await?;
    }
    Ok(())
}

async fn insert_ltl_references(
    transaction: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
    request: &NormalizedLtlOrderCreateRequest,
) -> Result<(), sqlx::Error> {
    for reference in &request.references {
        sqlx::query(
            r#"
            insert into ltl_order_references (
                id, company_name, order_id, reference_type, reference_value, source
            )
            values ($1, $2, $3, $4, $5, 'operator')
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(&request.company_name)
        .bind(order_id)
        .bind(&reference.reference_type)
        .bind(&reference.value)
        .execute(&mut **transaction)
        .await?;
    }
    Ok(())
}

async fn insert_ltl_accessorials(
    transaction: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
    request: &NormalizedLtlOrderCreateRequest,
) -> Result<(), sqlx::Error> {
    for accessorial in &request.accessorials {
        sqlx::query(
            r#"
            insert into ltl_order_accessorials (
                id, company_name, order_id, accessorial_code, accessorial_label
            )
            values ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(&request.company_name)
        .bind(order_id)
        .bind(&accessorial.code)
        .bind(&accessorial.label)
        .execute(&mut **transaction)
        .await?;
    }
    Ok(())
}

async fn insert_ltl_seed_states(
    transaction: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
    request: &NormalizedLtlOrderCreateRequest,
    order_number: &str,
    user: &AuthUser,
    idempotency_key: Option<&str>,
    correlation_id: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into ltl_order_lifecycle_state (
            id, company_name, order_id, current_status, previous_status, reason_code,
            actor_user_id, actor_email, correlation_id, idempotency_key
        )
        values ($1, $2, $3, 'draft', null, 'created', $4, $5, $6, $7)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&request.company_name)
    .bind(order_id)
    .bind(user.id)
    .bind(&user.email)
    .bind(correlation_id)
    .bind(idempotency_key)
    .execute(&mut **transaction)
    .await?;

    sqlx::query(
        r#"
        insert into ltl_order_rating_state (id, company_name, order_id, rate_state, blockers)
        values ($1, $2, $3, 'not_requested', '[]'::jsonb)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&request.company_name)
    .bind(order_id)
    .execute(&mut **transaction)
    .await?;

    sqlx::query(
        r#"
        insert into ltl_order_tender_state (id, company_name, order_id, tender_state, blockers)
        values ($1, $2, $3, 'not_tendered', '[]'::jsonb)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&request.company_name)
    .bind(order_id)
    .execute(&mut **transaction)
    .await?;

    sqlx::query(
        r#"
        insert into ltl_order_tracking_state (id, company_name, order_id, tracking_status)
        values ($1, $2, $3, 'not_started')
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&request.company_name)
    .bind(order_id)
    .execute(&mut **transaction)
    .await?;

    sqlx::query(
        r#"
        insert into ltl_order_billing_state (id, company_name, order_id, billing_state, readiness_blockers)
        values ($1, $2, $3, 'not_ready', '[]'::jsonb)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&request.company_name)
    .bind(order_id)
    .execute(&mut **transaction)
    .await?;

    for document_type in ltl_default_document_types() {
        sqlx::query(
            r#"
            insert into ltl_order_document_links (
                id, company_name, order_id, document_type, document_state, generated, export_state
            )
            values ($1, $2, $3, $4, 'required', false, 'not_exported')
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(&request.company_name)
        .bind(order_id)
        .bind(document_type)
        .execute(&mut **transaction)
        .await?;
    }

    let audit_metadata = json!({
        "order_number": order_number,
        "freight_line_count": request.freight_lines.len(),
        "reference_count": request.references.len(),
        "accessorial_count": request.accessorials.len(),
        "document_count": ltl_default_document_types().len(),
        "billing_terms": request.billing_terms,
        "redacted_fields": ["special_instructions"]
    });

    sqlx::query(
        r#"
        insert into ltl_order_audit_events (
            id, company_name, order_id, route, operation, actor_user_id, actor_email,
            correlation_id, idempotency_key, after_snapshot, changed_fields, redacted_fields, metadata
        )
        values (
            $1, $2, $3, 'POST /api/ltl/orders', 'created', $4, $5,
            $6, $7, $8, $9, $10, $11
        )
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&request.company_name)
    .bind(order_id)
    .bind(user.id)
    .bind(&user.email)
    .bind(correlation_id)
    .bind(idempotency_key)
    .bind(json!({
        "id": order_id,
        "order_number": order_number,
        "status": "draft",
        "customer": request.customer.name,
        "shipper": request.shipper.name,
        "consignee": request.consignee.name
    }))
    .bind(json!(["order", "freight_lines", "references", "accessorials", "documents"]))
    .bind(json!(["special_instructions"]))
    .bind(audit_metadata)
    .execute(&mut **transaction)
    .await?;

    Ok(())
}

async fn fetch_ltl_order_rows(
    db: &sqlx::PgPool,
    company_name: &str,
    query: &NormalizedLtlOrderListQuery,
) -> Result<Vec<LtlOrderListRow>, sqlx::Error> {
    let sql = format!(
        r#"
        select
            id,
            order_number,
            load_number,
            customer_name,
            shipper_name,
            consignee_name,
            carrier_name,
            pro_number,
            bol_number,
            po_number,
            origin_name,
            origin_city,
            origin_state,
            destination_name,
            destination_city,
            destination_state,
            pickup_at,
            delivery_eta_at,
            status,
            exception_state,
            billing_state,
            total_pieces,
            total_weight_lbs::text as total_weight_lbs,
            total_pallets,
            freight_summary,
            updated_at
        from ltl_orders
        where company_name = $1
          and ($2::text is null or (
              order_number ilike '%' || $2 || '%'
              or coalesce(load_number, '') ilike '%' || $2 || '%'
              or customer_name ilike '%' || $2 || '%'
              or shipper_name ilike '%' || $2 || '%'
              or consignee_name ilike '%' || $2 || '%'
              or coalesce(carrier_name, '') ilike '%' || $2 || '%'
              or coalesce(pro_number, '') ilike '%' || $2 || '%'
              or coalesce(bol_number, '') ilike '%' || $2 || '%'
              or coalesce(po_number, '') ilike '%' || $2 || '%'
          ))
          and ($3::text is null or order_number ilike '%' || $3 || '%')
          and ($4::text is null or coalesce(load_number, '') ilike '%' || $4 || '%')
          and ($5::text is null or customer_name ilike '%' || $5 || '%')
          and ($6::text is null or shipper_name ilike '%' || $6 || '%')
          and ($7::text is null or consignee_name ilike '%' || $7 || '%')
          and ($8::text is null or coalesce(carrier_name, '') ilike '%' || $8 || '%')
          and ($9::text is null or coalesce(pro_number, '') ilike '%' || $9 || '%')
          and ($10::text is null or coalesce(bol_number, '') ilike '%' || $10 || '%')
          and ($11::text is null or coalesce(po_number, '') ilike '%' || $11 || '%')
          and ($12::date is null or pickup_at::date = $12 or delivery_eta_at::date = $12)
          and ($13::text is null or status = $13)
          and ($14::text is null or exception_state = $14)
          and ($15::text is null or billing_state = $15)
        order by {order_by}, id asc
        limit $16
        offset $17
        "#,
        order_by = query.order_by
    );

    sqlx::query_as::<_, LtlOrderListRow>(&sql)
        .bind(company_name)
        .bind(query.q.as_deref())
        .bind(query.order.as_deref())
        .bind(query.load.as_deref())
        .bind(query.customer.as_deref())
        .bind(query.shipper.as_deref())
        .bind(query.consignee.as_deref())
        .bind(query.carrier.as_deref())
        .bind(query.pro.as_deref())
        .bind(query.bol.as_deref())
        .bind(query.po.as_deref())
        .bind(query.date)
        .bind(query.status.as_deref())
        .bind(query.exception.as_deref())
        .bind(query.billing_state.as_deref())
        .bind(query.fetch_limit)
        .bind(query.cursor)
        .fetch_all(db)
        .await
}

fn normalize_ltl_order_list_query(query: LtlOrderListQuery) -> NormalizedLtlOrderListQuery {
    let (sort, order_by) = ltl_order_sort_sql(query.sort.as_deref());
    let limit = query.limit.unwrap_or(50).clamp(1, 100);
    let cursor = query.cursor.unwrap_or(0).clamp(0, 10_000);

    NormalizedLtlOrderListQuery {
        q: clean_ltl_filter(query.q),
        order: clean_ltl_filter(query.order),
        load: clean_ltl_filter(query.load),
        customer: clean_ltl_filter(query.customer),
        shipper: clean_ltl_filter(query.shipper),
        consignee: clean_ltl_filter(query.consignee),
        carrier: clean_ltl_filter(query.carrier),
        pro: clean_ltl_filter(query.pro),
        bol: clean_ltl_filter(query.bol),
        po: clean_ltl_filter(query.po),
        date: query.date,
        status: clean_ltl_filter(query.status).map(|value| value.to_ascii_lowercase()),
        exception: clean_ltl_filter(query.exception).map(|value| value.to_ascii_lowercase()),
        billing_state: clean_ltl_filter(query.billing_state)
            .map(|value| value.to_ascii_lowercase()),
        sort,
        order_by,
        limit,
        fetch_limit: limit + 1,
        cursor,
    }
}

fn clean_ltl_filter(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(120).collect())
}

fn normalize_ltl_create_order_request(
    request: LtlOrderCreateRequest,
    session_company: &str,
) -> Result<NormalizedLtlOrderCreateRequest, &'static str> {
    let company_name = session_company.trim();
    if company_name.is_empty() {
        return Err("missing_company_scope");
    }
    if let Some(request_company) = request
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        if !request_company.eq_ignore_ascii_case(company_name) {
            return Err("ltl_cross_company_forbidden");
        }
    }

    let customer = normalize_ltl_party(request.customer, "ltl_customer_required")?;
    let shipper = normalize_ltl_party(request.shipper, "ltl_shipper_required")?;
    let consignee = normalize_ltl_party(request.consignee, "ltl_consignee_required")?;
    let pickup_date = request.pickup_date.ok_or("ltl_pickup_date_required")?;
    let delivery_date = request.delivery_date.ok_or("ltl_delivery_date_required")?;
    if delivery_date < pickup_date {
        return Err("ltl_delivery_date_invalid");
    }

    let origin = normalize_ltl_location(request.origin, "ltl_origin_required")?;
    let destination = normalize_ltl_location(request.destination, "ltl_destination_required")?;
    let freight_lines = normalize_ltl_freight_lines(request.freight_lines)?;
    let references = normalize_ltl_references(request.references)?;
    let accessorials = normalize_ltl_accessorials(request.accessorials)?;
    let billing_terms = normalize_billing_terms(request.billing_terms)?;
    let total_pieces = freight_lines.iter().map(|line| line.pieces).sum();
    let total_weight_lbs = freight_lines.iter().map(|line| line.weight_lbs).sum();
    let total_pallets = freight_lines
        .iter()
        .filter(|line| line.package_type == "pallet")
        .map(|line| line.pieces)
        .sum();

    Ok(NormalizedLtlOrderCreateRequest {
        company_name: company_name.to_string(),
        order_number: clean_ltl_filter(request.order_number),
        load_number: clean_ltl_filter(request.load_number),
        customer,
        shipper,
        consignee,
        pickup_at: date_to_utc_start(pickup_date),
        delivery_eta_at: date_to_utc_start(delivery_date),
        origin,
        destination,
        freight_lines,
        accessorials,
        references,
        billing_terms,
        special_instructions: clean_ltl_filter(request.special_instructions),
        total_pieces,
        total_weight_lbs,
        total_pallets,
    })
}

fn normalize_ltl_update_order_request(
    request: LtlOrderUpdateRequest,
) -> Result<NormalizedLtlOrderUpdateRequest, &'static str> {
    let Some(reason) = clean_ltl_filter(Some(request.reason)) else {
        return Err("ltl_update_reason_required");
    };
    if reason.len() > 500 {
        return Err("ltl_update_reason_too_long");
    }

    let (load_number, clear_load_number) = match request.load_number {
        Some(Some(value)) => (clean_ltl_filter(Some(value)), false),
        Some(None) => (None, true),
        None => (None, false),
    };
    let customer = request
        .customer
        .map(|party| normalize_ltl_party(party, "ltl_customer_required"))
        .transpose()?;
    let shipper = request
        .shipper
        .map(|party| normalize_ltl_party(party, "ltl_shipper_required"))
        .transpose()?;
    let consignee = request
        .consignee
        .map(|party| normalize_ltl_party(party, "ltl_consignee_required"))
        .transpose()?;
    let pickup_at = request.pickup_date.map(date_to_utc_start);
    let delivery_eta_at = request.delivery_date.map(date_to_utc_start);
    if let (Some(pickup), Some(delivery)) = (pickup_at, delivery_eta_at) {
        if delivery < pickup {
            return Err("ltl_delivery_date_invalid");
        }
    }
    let origin = request
        .origin
        .map(|location| normalize_ltl_location(location, "ltl_origin_required"))
        .transpose()?;
    let destination = request
        .destination
        .map(|location| normalize_ltl_location(location, "ltl_destination_required"))
        .transpose()?;
    let freight_lines = request
        .freight_lines
        .map(normalize_ltl_freight_lines)
        .transpose()?;
    let total_pieces = freight_lines
        .as_ref()
        .map(|lines| lines.iter().map(|line| line.pieces).sum::<i32>());
    let total_weight_lbs = freight_lines
        .as_ref()
        .map(|lines| lines.iter().map(|line| line.weight_lbs).sum::<f64>());
    let total_pallets = freight_lines.as_ref().map(|lines| {
        lines
            .iter()
            .filter(|line| line.package_type == "pallet")
            .map(|line| line.pieces)
            .sum::<i32>()
    });
    let references = request
        .references
        .map(normalize_ltl_references)
        .transpose()?;
    let accessorials = request
        .accessorials
        .map(normalize_ltl_accessorials)
        .transpose()?;
    let billing_terms = match request.billing_terms {
        Some(value) => Some(normalize_billing_terms(Some(value))?),
        None => None,
    };
    let (special_instructions, clear_special_instructions) = match request.special_instructions {
        Some(Some(value)) => (clean_ltl_filter(Some(value)), false),
        Some(None) => (None, true),
        None => (None, false),
    };

    let mut redacted_fields = Vec::new();
    if special_instructions.is_some() || clear_special_instructions {
        redacted_fields.push("special_instructions".to_string());
    }

    let normalized = NormalizedLtlOrderUpdateRequest {
        expected_updated_at: request.expected_updated_at,
        reason,
        load_number,
        clear_load_number,
        customer,
        shipper,
        consignee,
        pickup_at,
        delivery_eta_at,
        origin,
        destination,
        freight_lines,
        accessorials,
        references,
        billing_terms,
        special_instructions,
        clear_special_instructions,
        total_pieces,
        total_weight_lbs,
        total_pallets,
        redacted_fields,
    };

    if !normalized.has_changes() {
        return Err("ltl_update_no_changes");
    }

    Ok(normalized)
}

fn normalize_ltl_replay_request(
    request: LtlReplayRequest,
    session_company: &str,
) -> Result<NormalizedLtlReplayRequest, &'static str> {
    let company_name = session_company.trim();
    if company_name.is_empty() {
        return Err("missing_company_scope");
    }
    if let Some(request_company) = request
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        if !request_company.eq_ignore_ascii_case(company_name) {
            return Err("ltl_replay_cross_company_forbidden");
        }
    }

    let Some(operation) = clean_ltl_filter(Some(request.operation)).map(|value| {
        value
            .to_ascii_lowercase()
            .replace([' ', '-'], "_")
            .chars()
            .take(64)
            .collect::<String>()
    }) else {
        return Err("ltl_replay_operation_required");
    };
    if !ltl_replay_operation_allowed(&operation) {
        return Err("ltl_replay_operation_invalid");
    }

    let provider_reference = clean_ltl_filter(request.provider_reference);
    let failed_correlation_id = clean_ltl_filter(request.failed_correlation_id);
    if provider_reference.is_none() && failed_correlation_id.is_none() {
        return Err("ltl_replay_reference_required");
    }

    let Some(reason) = clean_ltl_filter(Some(request.reason)) else {
        return Err("ltl_replay_reason_required");
    };
    if reason.len() > 500 {
        return Err("ltl_replay_reason_too_long");
    }

    let mut replay_targets = Vec::new();
    if provider_reference.is_some() {
        replay_targets.push("provider_reference".to_string());
    }
    if failed_correlation_id.is_some() {
        replay_targets.push("failed_correlation_id".to_string());
    }

    Ok(NormalizedLtlReplayRequest {
        company_name: company_name.to_string(),
        operation,
        provider_reference,
        failed_correlation_id,
        reason,
        requester: clean_ltl_filter(request.requester),
        approval_id: clean_ltl_filter(request.approval_id),
        dry_run: request.dry_run,
        replay_targets,
    })
}

fn ltl_replay_operation_allowed(operation: &str) -> bool {
    matches!(
        operation,
        "tender"
            | "provider_callback"
            | "tracking_update"
            | "document_generation"
            | "billing_handoff"
            | "edi_acknowledgement"
            | "export"
            | "notification"
            | "audit_write"
    )
}

fn ltl_replay_duplicate_key(order_id: Uuid, request: &NormalizedLtlReplayRequest) -> String {
    if let Some(provider_reference) = request.provider_reference.as_deref() {
        format!("{}:{}", request.operation, provider_reference)
    } else if let Some(failed_correlation_id) = request.failed_correlation_id.as_deref() {
        format!("{}:{}", request.operation, failed_correlation_id)
    } else {
        format!("{}:{}", request.operation, order_id)
    }
}

fn ltl_replay_result_state(request: &NormalizedLtlReplayRequest) -> &'static str {
    if request.dry_run {
        "dry_run"
    } else {
        "queued"
    }
}

fn ltl_replay_correlation_id(headers: &HeaderMap, replay_run_id: Uuid) -> String {
    headers
        .get("x-correlation-id")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| format!("ltl-replay:{value}"))
        .unwrap_or_else(|| format!("ltl-replay:{replay_run_id}"))
}

fn normalize_ltl_party(
    party: LtlPartyInput,
    missing_code: &'static str,
) -> Result<LtlPartyNormalized, &'static str> {
    let Some(name) = clean_ltl_filter(Some(party.name)) else {
        return Err(missing_code);
    };

    Ok(LtlPartyNormalized { id: party.id, name })
}

fn normalize_ltl_location(
    location: LtlLocationInput,
    missing_code: &'static str,
) -> Result<LtlLocationNormalized, &'static str> {
    let Some(name) = clean_ltl_filter(Some(location.name)) else {
        return Err(missing_code);
    };

    Ok(LtlLocationNormalized {
        name,
        city: clean_ltl_filter(location.city),
        state: clean_ltl_filter(location.state).map(|value| value.to_ascii_uppercase()),
        postal_code: clean_ltl_filter(location.postal_code),
    })
}

fn normalize_ltl_freight_lines(
    lines: Vec<LtlFreightLineInput>,
) -> Result<Vec<LtlFreightLineNormalized>, &'static str> {
    if lines.is_empty() {
        return Err("ltl_freight_line_required");
    }

    lines
        .into_iter()
        .map(|line| {
            if line.pieces <= 0 {
                return Err("ltl_freight_line_pieces_required");
            }
            let package_type = normalize_package_type(line.package_type)?;
            if !line.weight_lbs.is_finite() || line.weight_lbs <= 0.0 || line.weight_lbs > 200_000.0
            {
                return Err("ltl_invalid_weight");
            }
            validate_ltl_dimensions(line.length_in, line.width_in, line.height_in)?;
            let Some(nmfc) = clean_ltl_filter(line.nmfc) else {
                return Err("ltl_freight_line_nmfc_required");
            };
            if !nmfc
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
            {
                return Err("ltl_invalid_nmfc");
            }
            let freight_class = normalize_freight_class(line.freight_class)?;
            let Some(commodity) = clean_ltl_filter(Some(line.commodity)) else {
                return Err("ltl_freight_line_commodity_required");
            };
            validate_density_class(
                &freight_class,
                line.weight_lbs,
                line.length_in,
                line.width_in,
                line.height_in,
            )?;

            Ok(LtlFreightLineNormalized {
                pieces: line.pieces,
                package_type,
                weight_lbs: line.weight_lbs,
                length_in: line.length_in,
                width_in: line.width_in,
                height_in: line.height_in,
                nmfc,
                freight_class,
                commodity,
                stackable: line.stackable,
                hazardous: line.hazardous,
                temperature_controlled: line.temperature_controlled,
            })
        })
        .collect()
}

fn normalize_ltl_references(
    references: Vec<LtlReferenceInput>,
) -> Result<Vec<LtlReferenceNormalized>, &'static str> {
    if references.is_empty() {
        return Err("ltl_reference_required");
    }

    references
        .into_iter()
        .map(|reference| {
            let Some(reference_type) = clean_ltl_filter(Some(reference.reference_type)) else {
                return Err("ltl_invalid_reference");
            };
            let Some(value) = clean_ltl_filter(Some(reference.value)) else {
                return Err("ltl_invalid_reference");
            };
            Ok(LtlReferenceNormalized {
                reference_type: reference_type.to_ascii_uppercase(),
                value,
            })
        })
        .collect()
}

fn normalize_ltl_accessorials(
    accessorials: Vec<LtlAccessorialInput>,
) -> Result<Vec<LtlAccessorialNormalized>, &'static str> {
    accessorials
        .into_iter()
        .map(|accessorial| {
            let Some(code) = clean_ltl_filter(Some(accessorial.code)) else {
                return Err("ltl_invalid_accessorial");
            };
            let normalized = code.to_ascii_uppercase();
            if !matches!(
                normalized.as_str(),
                "LFT" | "APPT" | "INSIDE" | "RES" | "HAZ" | "TEMP" | "LTD" | "SORT" | "NOTIFY"
            ) {
                return Err("ltl_invalid_accessorial");
            }
            Ok(LtlAccessorialNormalized {
                code: normalized,
                label: clean_ltl_filter(accessorial.label),
            })
        })
        .collect()
}

fn normalize_billing_terms(value: Option<String>) -> Result<String, &'static str> {
    let Some(value) = clean_ltl_filter(value).map(|value| value.to_ascii_lowercase()) else {
        return Err("ltl_billing_terms_required");
    };
    match value.as_str() {
        "prepaid" | "collect" | "third_party" => Ok(value),
        _ => Err("ltl_billing_terms_required"),
    }
}

fn normalize_package_type(value: String) -> Result<String, &'static str> {
    let Some(value) = clean_ltl_filter(Some(value)).map(|value| value.to_ascii_lowercase()) else {
        return Err("ltl_freight_line_package_type_required");
    };
    match value.as_str() {
        "pallet" | "carton" | "crate" | "drum" | "bundle" | "roll" | "piece" => Ok(value),
        _ => Err("ltl_invalid_package_type"),
    }
}

fn normalize_freight_class(value: String) -> Result<String, &'static str> {
    let Some(value) = clean_ltl_filter(Some(value)) else {
        return Err("ltl_freight_line_class_required");
    };
    let allowed = [
        "50", "55", "60", "65", "70", "77.5", "85", "92.5", "100", "110", "125", "150", "175",
        "200", "250", "300", "400", "500",
    ];
    allowed
        .contains(&value.as_str())
        .then_some(value)
        .ok_or("ltl_invalid_freight_class")
}

fn validate_ltl_dimensions(
    length_in: Option<f64>,
    width_in: Option<f64>,
    height_in: Option<f64>,
) -> Result<(), &'static str> {
    for dimension in [length_in, width_in, height_in].into_iter().flatten() {
        if !dimension.is_finite() || dimension <= 0.0 || dimension > 636.0 {
            return Err("ltl_invalid_dimensions");
        }
    }
    Ok(())
}

fn validate_density_class(
    freight_class: &str,
    weight_lbs: f64,
    length_in: Option<f64>,
    width_in: Option<f64>,
    height_in: Option<f64>,
) -> Result<(), &'static str> {
    let (Some(length), Some(width), Some(height)) = (length_in, width_in, height_in) else {
        return Ok(());
    };
    let cubic_feet = (length * width * height) / 1728.0;
    if cubic_feet <= 0.0 {
        return Err("ltl_invalid_dimensions");
    }
    let density = weight_lbs / cubic_feet;
    let class_value = freight_class.parse::<f64>().unwrap_or(500.0);
    if density < 2.0 && class_value < 250.0 {
        return Err("ltl_class_density_mismatch");
    }
    Ok(())
}

fn date_to_utc_start(date: NaiveDate) -> DateTime<Utc> {
    Utc.from_utc_datetime(&date.and_hms_opt(0, 0, 0).expect("valid date start"))
}

fn ltl_freight_summary(request: &NormalizedLtlOrderCreateRequest) -> String {
    format!(
        "{} pieces, {:.2} lbs, {} pallets",
        request.total_pieces, request.total_weight_lbs, request.total_pallets
    )
}

fn ltl_default_document_types() -> &'static [&'static str] {
    &["BOL", "Rate confirmation", "Invoice"]
}

impl NormalizedLtlOrderUpdateRequest {
    fn has_changes(&self) -> bool {
        self.load_number.is_some()
            || self.clear_load_number
            || self.customer.is_some()
            || self.shipper.is_some()
            || self.consignee.is_some()
            || self.pickup_at.is_some()
            || self.delivery_eta_at.is_some()
            || self.origin.is_some()
            || self.destination.is_some()
            || self.freight_lines.is_some()
            || self.accessorials.is_some()
            || self.references.is_some()
            || self.billing_terms.is_some()
            || self.special_instructions.is_some()
            || self.clear_special_instructions
    }
}

fn ltl_update_changed_fields(
    before: &LtlOrderEditSnapshot,
    request: &NormalizedLtlOrderUpdateRequest,
) -> Vec<String> {
    let mut fields = Vec::new();
    if request.clear_load_number
        || request
            .load_number
            .as_ref()
            .is_some_and(|value| before.load_number.as_deref() != Some(value.as_str()))
    {
        fields.push("load_number".to_string());
    }
    if request
        .customer
        .as_ref()
        .is_some_and(|party| before.customer_name != party.name)
    {
        fields.push("customer".to_string());
    }
    if request
        .shipper
        .as_ref()
        .is_some_and(|party| before.shipper_name != party.name)
    {
        fields.push("shipper".to_string());
    }
    if request
        .consignee
        .as_ref()
        .is_some_and(|party| before.consignee_name != party.name)
    {
        fields.push("consignee".to_string());
    }
    if request
        .pickup_at
        .is_some_and(|pickup| before.pickup_at != Some(pickup))
    {
        fields.push("pickup_at".to_string());
    }
    if request
        .delivery_eta_at
        .is_some_and(|delivery| before.delivery_eta_at != Some(delivery))
    {
        fields.push("delivery_eta_at".to_string());
    }
    if request
        .origin
        .as_ref()
        .is_some_and(|origin| before.origin_name != origin.name)
    {
        fields.push("origin".to_string());
    }
    if request
        .destination
        .as_ref()
        .is_some_and(|destination| before.destination_name != destination.name)
    {
        fields.push("destination".to_string());
    }
    if request.freight_lines.is_some() {
        fields.push("freight_lines".to_string());
    }
    if request.references.is_some() {
        fields.push("references".to_string());
    }
    if request.accessorials.is_some() {
        fields.push("accessorials".to_string());
    }
    if request.billing_terms.is_some() {
        fields.push("billing_terms".to_string());
    }
    if request.special_instructions.is_some() || request.clear_special_instructions {
        fields.push("special_instructions".to_string());
    }
    fields
}

fn ltl_update_status_blocker(
    status: &str,
    tender_state: &str,
    billing_state: &str,
    claim_state: &str,
    has_locked_documents: bool,
    rate_state: &str,
) -> Option<&'static str> {
    if matches!(status, "closed" | "canceled") {
        return Some("ltl_update_terminal_state");
    }
    if matches!(tender_state, "queued" | "sent" | "accepted") {
        return Some("ltl_update_active_tender");
    }
    if matches!(billing_state, "handed_off" | "invoiced" | "closed") {
        return Some("ltl_update_billing_handoff");
    }
    if !matches!(claim_state, "none" | "closed" | "") {
        return Some("ltl_update_claim_open");
    }
    if has_locked_documents {
        return Some("ltl_update_documents_locked");
    }
    if rate_state == "expired" {
        return Some("ltl_update_expired_rate");
    }
    None
}

fn ltl_order_sort_sql(sort: Option<&str>) -> (&'static str, &'static str) {
    match sort.map(str::trim).unwrap_or_default() {
        "order_asc" => ("order_asc", "lower(order_number) asc"),
        "order_desc" => ("order_desc", "lower(order_number) desc"),
        "load_asc" => ("load_asc", "lower(load_number) asc nulls last"),
        "load_desc" => ("load_desc", "lower(load_number) desc nulls last"),
        "customer_asc" => ("customer_asc", "lower(customer_name) asc"),
        "customer_desc" => ("customer_desc", "lower(customer_name) desc"),
        "shipper_asc" => ("shipper_asc", "lower(shipper_name) asc"),
        "shipper_desc" => ("shipper_desc", "lower(shipper_name) desc"),
        "consignee_asc" => ("consignee_asc", "lower(consignee_name) asc"),
        "consignee_desc" => ("consignee_desc", "lower(consignee_name) desc"),
        "carrier_asc" => ("carrier_asc", "lower(carrier_name) asc nulls last"),
        "carrier_desc" => ("carrier_desc", "lower(carrier_name) desc nulls last"),
        "pickup_asc" => ("pickup_asc", "pickup_at asc nulls last"),
        "pickup_desc" => ("pickup_desc", "pickup_at desc nulls last"),
        "delivery_eta_asc" => ("delivery_eta_asc", "delivery_eta_at asc nulls last"),
        "delivery_eta_desc" => ("delivery_eta_desc", "delivery_eta_at desc nulls last"),
        "status_asc" => ("status_asc", "status asc, pickup_at asc nulls last"),
        "status_desc" => ("status_desc", "status desc, pickup_at desc nulls last"),
        "exception_asc" => ("exception_asc", "exception_state asc, updated_at desc"),
        "exception_desc" => ("exception_desc", "exception_state desc, updated_at desc"),
        "billing_asc" => ("billing_asc", "billing_state asc, updated_at desc"),
        "billing_desc" => ("billing_desc", "billing_state desc, updated_at desc"),
        _ => ("updated_desc", "updated_at desc"),
    }
}

fn normalize_ltl_lifecycle_transition(
    mut request: LtlLifecycleTransitionRequest,
) -> Result<LtlLifecycleTransitionRequest, &'static str> {
    request.next_status = request.next_status.trim().to_ascii_lowercase();
    if request.next_status.is_empty() {
        return Err("ltl_transition_invalid");
    }
    request.reason_code = clean_optional(&request.reason_code);
    request.reason_note = clean_optional(&request.reason_note);
    Ok(request)
}

fn ltl_transition_allowed(current: &str, next: &str) -> bool {
    matches!(
        (current, next),
        ("draft", "rated")
            | ("rated", "carrier_selected")
            | ("carrier_selected", "tendered")
            | ("tendered", "pickup_scheduled")
            | ("pickup_scheduled", "picked_up")
            | ("picked_up", "in_transit")
            | ("in_transit", "delivered")
            | ("delivered", "billing_ready")
            | ("delivered", "billing_hold")
            | ("billing_hold", "billing_ready")
            | ("billing_ready", "closed")
            | ("draft", "canceled")
            | ("rated", "canceled")
            | ("carrier_selected", "canceled")
            | ("tendered", "canceled")
            | ("pickup_scheduled", "canceled")
    )
}

fn ltl_transition_prerequisite_missing(
    snapshot: &LtlOrderExecutionSnapshot,
    next: &str,
) -> Option<&'static str> {
    match next {
        "rated"
            if !matches!(
                snapshot.rate_state.as_deref(),
                Some("rated" | "manual_override")
            ) =>
        {
            Some("ltl_transition_prerequisite_missing")
        }
        "carrier_selected"
            if snapshot
                .selected_carrier
                .as_deref()
                .unwrap_or("")
                .trim()
                .is_empty() =>
        {
            Some("ltl_transition_prerequisite_missing")
        }
        "tendered"
            if !matches!(
                snapshot.tender_state.as_deref(),
                Some("pending" | "queued" | "sent" | "accepted" | "retried")
            ) =>
        {
            Some("ltl_transition_prerequisite_missing")
        }
        "pickup_scheduled" if snapshot.confirmed_pickup_count == 0 => {
            Some("ltl_transition_prerequisite_missing")
        }
        "delivered" if snapshot.delivered_event_count == 0 => {
            Some("ltl_transition_prerequisite_missing")
        }
        "billing_ready" if !ltl_billing_readiness_blockers(snapshot).is_empty() => {
            Some("ltl_transition_prerequisite_missing")
        }
        "canceled"
            if matches!(snapshot.tender_state.as_deref(), Some("sent" | "accepted"))
                || snapshot.pod_document_count > 0
                || snapshot.delivered_event_count > 0 =>
        {
            Some("ltl_transition_prerequisite_missing")
        }
        _ => None,
    }
}

fn ltl_billing_readiness_blockers(snapshot: &LtlOrderExecutionSnapshot) -> Vec<String> {
    let mut blockers = Vec::new();
    if snapshot.pod_document_count == 0 {
        blockers.push("missing POD".to_string());
    }
    if snapshot.carrier_invoice_count == 0 {
        blockers.push("missing carrier invoice".to_string());
    }
    if !matches!(
        snapshot.rate_state.as_deref(),
        Some("rated" | "manual_override")
    ) {
        blockers.push("missing selected quote or rate".to_string());
    }
    if snapshot.unapproved_accessorial_count > 0 {
        blockers.push("unapproved accessorial".to_string());
    }
    if snapshot.unresolved_exception_count > 0 {
        blockers.push("unresolved exception".to_string());
    }
    if snapshot.open_claim_blocker_count > 0 {
        blockers.push("open claim blocker".to_string());
    }
    if snapshot.required_document_missing_count > 0 {
        blockers.push("missing required document".to_string());
    }
    blockers
}

fn ltl_manual_quote_output(
    row: LtlManualQuoteRow,
    can_view_financials: bool,
) -> LtlManualQuoteOutput {
    LtlManualQuoteOutput {
        id: row.id,
        carrier_id: row.carrier_id,
        carrier_name: row.carrier_name,
        service_level: row.service_level,
        linehaul_cents: can_view_financials.then_some(row.linehaul_cents),
        fuel_cents: can_view_financials.then_some(row.fuel_cents),
        accessorial_cents: can_view_financials.then_some(row.accessorial_cents),
        total_cost_cents: can_view_financials.then_some(row.total_cost_cents),
        customer_revenue_cents: can_view_financials.then_some(row.customer_revenue_cents),
        margin_cents: can_view_financials.then_some(row.margin_cents),
        expires_at: row.expires_at,
        transit_days: row.transit_days,
        notes: row.notes,
        quote_state: row.quote_state,
        selected_at: row.selected_at,
        created_by: row.created_by,
        created_at: row.created_at,
        redacted_fields: if can_view_financials {
            Vec::new()
        } else {
            vec![
                "linehaul_cents",
                "fuel_cents",
                "accessorial_cents",
                "total_cost_cents",
                "customer_revenue_cents",
                "margin_cents",
            ]
        },
    }
}

fn redact_ltl_audit_event(mut row: LtlAuditEventRow) -> LtlAuditEventRow {
    row.before_snapshot = row.before_snapshot.map(redact_ltl_value);
    row.after_snapshot = row.after_snapshot.map(redact_ltl_value);
    row.metadata = redact_ltl_value(row.metadata);
    row
}

fn redact_ltl_value(value: Value) -> Value {
    match value {
        Value::Object(mut map) => {
            for key in [
                "raw_provider_payload",
                "private_pricing_strategy",
                "credentials",
                "tokens",
                "secrets",
                "restricted_margin",
                "private_notes",
                "sql_error",
                "stack_trace",
                "database_url",
            ] {
                if map.contains_key(key) {
                    map.insert(key.to_string(), Value::String("redacted".to_string()));
                }
            }
            Value::Object(
                map.into_iter()
                    .map(|(key, value)| (key, redact_ltl_value(value)))
                    .collect(),
            )
        }
        Value::Array(values) => Value::Array(values.into_iter().map(redact_ltl_value).collect()),
        other => other,
    }
}

fn ltl_tender_state_allowed(state: &str) -> bool {
    matches!(
        state,
        "pending"
            | "sent"
            | "accepted"
            | "rejected"
            | "failed"
            | "retried"
            | "canceled"
            | "expired"
    )
}

fn normalize_ltl_document_type(value: &str) -> Result<String, Response> {
    let value = clean_required(value, "ltl_document_type_required")?.to_ascii_lowercase();
    let normalized = match value.as_str() {
        "bol" | "bill_of_lading" => "bol",
        "label" | "labels" | "shipping_label" => "shipping_label",
        "pod" | "delivery_receipt" => "pod",
        "carrier_invoice" | "invoice" => "carrier_invoice",
        "accessorial_evidence" | "accessorial" => "accessorial_evidence",
        _ => {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "ltl_document_type_invalid",
            ))
        }
    };
    Ok(normalized.to_string())
}

fn ltl_tracking_event_type_allowed(event_type: &str) -> bool {
    matches!(
        event_type,
        "pickup_scheduled"
            | "picked_up"
            | "terminal_arrival"
            | "terminal_departure"
            | "in_transit"
            | "out_for_delivery"
            | "delivery_attempted"
            | "delivered"
            | "exception"
            | "pod_received"
    )
}

fn ltl_tracking_status_for_event(event_type: &str) -> &'static str {
    match event_type {
        "pickup_scheduled" | "picked_up" => "pickup",
        "terminal_arrival" | "terminal_departure" => "terminal",
        "out_for_delivery" => "out_for_delivery",
        "delivered" | "pod_received" => "delivered",
        "exception" | "delivery_attempted" => "exception",
        _ => "in_transit",
    }
}

fn ltl_correlation_id(headers: &HeaderMap) -> String {
    headers
        .get("x-correlation-id")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| Uuid::new_v4().to_string())
}

fn clean_required(value: &str, code: &'static str) -> Result<String, Response> {
    clean_opt(value).ok_or_else(|| api_error(StatusCode::BAD_REQUEST, code))
}

fn clean_optional(value: &Option<String>) -> Option<String> {
    value.as_deref().and_then(clean_opt)
}

fn clean_opt(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_string())
}

fn value_uuid(value: &Value, key: &str, code: &'static str) -> Result<Uuid, Response> {
    value
        .get(key)
        .and_then(Value::as_str)
        .and_then(|value| Uuid::parse_str(value).ok())
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, code))
}

fn can_view_ltl_orders(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_VIEW)
        || has_permission(user, LTL_ORDERS_ADMIN)
        || has_permission(user, SEARCH_ADMIN)
}

fn can_create_ltl_orders(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_CREATE)
        || has_permission(user, LTL_ORDERS_ADMIN)
        || has_permission(user, SEARCH_ADMIN)
}

fn can_edit_ltl_orders(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_EDIT)
        || has_permission(user, LTL_ORDERS_ADMIN)
        || has_permission(user, SEARCH_ADMIN)
}

fn can_replay_ltl_orders(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_REPLAY)
        || has_permission(user, LTL_ORDERS_ADMIN)
        || has_permission(user, SEARCH_ADMIN)
}

fn can_admin_ltl_orders(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_ADMIN) || has_permission(user, SEARCH_ADMIN)
}

fn can_rate_ltl_orders(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_RATE)
        || has_permission(user, LTL_ORDERS_EDIT)
        || can_admin_ltl_orders(user)
}

fn can_select_ltl_carrier(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_SELECT_CARRIER)
        || has_permission(user, LTL_ORDERS_EDIT)
        || can_admin_ltl_orders(user)
}

fn can_tender_ltl_orders(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_TENDER)
        || has_permission(user, LTL_ORDERS_EDIT)
        || can_admin_ltl_orders(user)
}

fn can_manage_ltl_appointments(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_APPOINTMENTS)
        || has_permission(user, LTL_ORDERS_EDIT)
        || can_admin_ltl_orders(user)
}

fn can_manage_ltl_documents(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_DOCUMENTS)
        || has_permission(user, LTL_ORDERS_EDIT)
        || can_admin_ltl_orders(user)
}

fn can_manage_ltl_tracking(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_TRACKING)
        || has_permission(user, LTL_ORDERS_EDIT)
        || can_admin_ltl_orders(user)
}

fn can_view_ltl_billing(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_BILLING)
        || has_permission(user, LTL_ORDERS_VIEW)
        || can_admin_ltl_orders(user)
}

fn can_view_ltl_financials(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_BILLING) || can_admin_ltl_orders(user)
}

fn can_view_ltl_audit(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_AUDIT) || can_admin_ltl_orders(user)
}

fn normalized_company_name(user: &AuthUser) -> Option<String> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|company| !company.is_empty())
        .map(str::to_string)
}

fn ltl_require_csrf(headers: &HeaderMap) -> Result<(), Response> {
    headers
        .get(LTL_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| *value == LTL_CSRF_TOKEN)
        .map(|_| ())
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "ltl_csrf_required"))
}

fn ltl_idempotency_key(headers: &HeaderMap) -> Result<String, Response> {
    let key = headers
        .get(LTL_IDEMPOTENCY_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "ltl_idempotency_required"))?;

    let valid = (8..=128).contains(&key.len())
        && key
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':'));
    if !valid {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_idempotency_required",
        ));
    }

    Ok(key.to_string())
}

fn ltl_request_hash<T: Serialize>(route: &str, payload: &T) -> String {
    let mut hasher = Sha256::new();
    hasher.update(route.as_bytes());
    hasher.update(b"\n");
    let payload = serde_json::to_vec(payload).unwrap_or_default();
    hasher.update(payload);
    hex::encode(hasher.finalize())
}

async fn ltl_idempotency_claim<T: Serialize>(
    db: &sqlx::PgPool,
    user: &AuthUser,
    headers: &HeaderMap,
    route: &'static str,
    payload: &T,
) -> Result<LtlIdempotencyClaim, Response> {
    let key = ltl_idempotency_key(headers)?;
    let request_hash = ltl_request_hash(route, payload);

    if let Some(existing) = sqlx::query_as::<_, LtlIdempotencyStoredResponse>(
        r#"
        select request_hash, response_body, http_status
        from dashboard_idempotency_keys
        where user_id = $1
          and route = $2
          and idempotency_key = $3
          and expires_at > now()
        "#,
    )
    .bind(user.id)
    .bind(route)
    .bind(&key)
    .fetch_optional(db)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_idempotency_failed"))?
    {
        if existing.request_hash != request_hash {
            return Err(api_error(StatusCode::CONFLICT, "ltl_idempotency_conflict"));
        }
        if let Some(response) = ltl_idempotency_replay_response(existing) {
            return Ok(LtlIdempotencyClaim::Replay(response));
        }
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_idempotency_in_progress",
        ));
    }

    let Some(company_name) = normalized_company_name(user) else {
        return Err(api_error(StatusCode::FORBIDDEN, "missing_company_scope"));
    };
    let id = Uuid::new_v4();
    let inserted = sqlx::query(
        r#"
        insert into dashboard_idempotency_keys (
            id, user_id, company_name, route, idempotency_key, request_hash, expires_at
        )
        values ($1, $2, $3, $4, $5, $6, now() + ($7::int * interval '1 hour'))
        on conflict (user_id, route, idempotency_key) do update
        set id = excluded.id,
            company_name = excluded.company_name,
            request_hash = excluded.request_hash,
            response_body = null,
            response_text = null,
            response_filename = null,
            response_content_type = null,
            http_status = null,
            completed_at = null,
            expires_at = excluded.expires_at,
            created_at = now()
        where dashboard_idempotency_keys.expires_at <= now()
        "#,
    )
    .bind(id)
    .bind(user.id)
    .bind(company_name)
    .bind(route)
    .bind(&key)
    .bind(request_hash)
    .bind(LTL_IDEMPOTENCY_TTL_HOURS)
    .execute(db)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_idempotency_failed"))?;

    if inserted.rows_affected() == 0 {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_idempotency_in_progress",
        ));
    }

    Ok(LtlIdempotencyClaim::Reserved(LtlIdempotencyReservation {
        id,
    }))
}

fn ltl_idempotency_replay_response(existing: LtlIdempotencyStoredResponse) -> Option<Response> {
    let status = existing
        .http_status
        .and_then(|status| u16::try_from(status).ok())
        .and_then(|status| StatusCode::from_u16(status).ok())
        .unwrap_or(StatusCode::OK);
    let body = existing.response_body?;
    let mut response = (status, Json(body)).into_response();
    response.headers_mut().insert(
        LTL_IDEMPOTENCY_REPLAY_HEADER,
        HeaderValue::from_static("true"),
    );
    Some(response)
}

async fn ltl_store_idempotency_json<T: Serialize>(
    db: &sqlx::PgPool,
    reservation: &LtlIdempotencyReservation,
    status: StatusCode,
    body: &T,
) -> Result<(), sqlx::Error> {
    let body = serde_json::to_value(body).unwrap_or(Value::Null);
    sqlx::query(
        r#"
        update dashboard_idempotency_keys
        set response_body = $2,
            response_text = null,
            response_filename = null,
            response_content_type = 'application/json',
            http_status = $3,
            completed_at = now()
        where dashboard_idempotency_keys.id = $1
        "#,
    )
    .bind(reservation.id)
    .bind(body)
    .bind(i32::from(status.as_u16()))
    .execute(db)
    .await?;
    Ok(())
}

impl NormalizedLtlOrderListQuery {
    fn applied_filters(&self) -> LtlOrderListAppliedFilters {
        LtlOrderListAppliedFilters {
            q: self.q.clone(),
            order: self.order.clone(),
            load: self.load.clone(),
            customer: self.customer.clone(),
            shipper: self.shipper.clone(),
            consignee: self.consignee.clone(),
            carrier: self.carrier.clone(),
            pro: self.pro.clone(),
            bol: self.bol.clone(),
            po: self.po.clone(),
            date: self.date,
            status: self.status.clone(),
            exception: self.exception.clone(),
            billing_state: self.billing_state.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(permissions: &[&str]) -> AuthUser {
        AuthUser {
            id: Uuid::nil(),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: permissions.iter().map(|value| value.to_string()).collect(),
        }
    }

    #[test]
    fn ltl_order_list_normalizes_filters_sort_and_pagination() {
        let normalized = normalize_ltl_order_list_query(LtlOrderListQuery {
            q: Some("  pro-123  ".to_string()),
            order: Some("LTL-1".to_string()),
            load: Some("LD-1".to_string()),
            customer: Some("Customer".to_string()),
            shipper: Some("Shipper".to_string()),
            consignee: Some("Consignee".to_string()),
            carrier: Some("Carrier".to_string()),
            pro: Some("PRO".to_string()),
            bol: Some("BOL".to_string()),
            po: Some("PO".to_string()),
            date: NaiveDate::from_ymd_opt(2026, 6, 7),
            status: Some(" IN_TRANSIT ".to_string()),
            exception: Some(" BLOCKED ".to_string()),
            billing_state: Some(" READY ".to_string()),
            sort: Some("delivery_eta_asc".to_string()),
            limit: Some(500),
            cursor: Some(-25),
        });

        assert_eq!(normalized.q.as_deref(), Some("pro-123"));
        assert_eq!(normalized.status.as_deref(), Some("in_transit"));
        assert_eq!(normalized.exception.as_deref(), Some("blocked"));
        assert_eq!(normalized.billing_state.as_deref(), Some("ready"));
        assert_eq!(normalized.sort, "delivery_eta_asc");
        assert_eq!(normalized.order_by, "delivery_eta_at asc nulls last");
        assert_eq!(normalized.limit, 100);
        assert_eq!(normalized.fetch_limit, 101);
        assert_eq!(normalized.cursor, 0);
    }

    #[test]
    fn ltl_order_list_sort_tokens_are_whitelisted_and_stable() {
        assert_eq!(
            ltl_order_sort_sql(Some("bad desc; drop table ltl_orders")),
            ("updated_desc", "updated_at desc")
        );
        assert_eq!(
            ltl_order_sort_sql(Some("status_desc")),
            ("status_desc", "status desc, pickup_at desc nulls last")
        );
        assert_eq!(
            ltl_order_sort_sql(Some("billing_asc")),
            ("billing_asc", "billing_state asc, updated_at desc")
        );
    }

    #[test]
    fn ltl_order_list_permission_requires_view_or_admin_and_company_scope() {
        assert!(can_view_ltl_orders(&user(&["ltl.orders.view"])));
        assert!(can_view_ltl_orders(&user(&["ltl.orders.admin"])));
        assert!(can_view_ltl_orders(&user(&["search.admin"])));
        assert!(!can_view_ltl_orders(&user(&["search.read"])));

        let mut scoped = user(&["ltl.orders.view"]);
        scoped.company_name = Some(" Saber ".to_string());
        assert_eq!(normalized_company_name(&scoped).as_deref(), Some("Saber"));
        scoped.company_name = Some(" ".to_string());
        assert_eq!(normalized_company_name(&scoped), None);
    }

    #[test]
    fn ltl_order_list_sql_is_company_scoped_filtered_paginated_and_not_synthetic() {
        let source = include_str!("ltl_orders.rs");

        for required in [
            "where company_name = $1",
            "order_number ilike '%' || $3 || '%'",
            "coalesce(load_number, '') ilike '%' || $4 || '%'",
            "customer_name ilike '%' || $5 || '%'",
            "shipper_name ilike '%' || $6 || '%'",
            "consignee_name ilike '%' || $7 || '%'",
            "coalesce(carrier_name, '') ilike '%' || $8 || '%'",
            "coalesce(pro_number, '') ilike '%' || $9 || '%'",
            "coalesce(bol_number, '') ilike '%' || $10 || '%'",
            "coalesce(po_number, '') ilike '%' || $11 || '%'",
            "pickup_at::date = $12 or delivery_eta_at::date = $12",
            "status = $13",
            "exception_state = $14",
            "billing_state = $15",
            "limit $16",
            "offset $17",
            "Vec<LtlOrderListRow>",
        ] {
            assert!(source.contains(required), "missing LTL list SQL {required}");
        }

        let implementation = source
            .split("#[cfg(test)]")
            .next()
            .expect("implementation section exists")
            .to_ascii_lowercase();
        for forbidden in ["demo", "placeholder", "sample"] {
            assert!(
                !implementation.contains(forbidden),
                "LTL list API must not synthesize {forbidden} rows"
            );
        }
    }

    fn valid_create_request() -> LtlOrderCreateRequest {
        LtlOrderCreateRequest {
            company_name: None,
            order_number: Some(" LTL-1001 ".to_string()),
            load_number: Some(" LOAD-1001 ".to_string()),
            customer: LtlPartyInput {
                id: None,
                name: "Atlas Foods".to_string(),
            },
            shipper: LtlPartyInput {
                id: None,
                name: "Dallas Cold Storage".to_string(),
            },
            consignee: LtlPartyInput {
                id: None,
                name: "Atlanta Grocery DC".to_string(),
            },
            pickup_date: NaiveDate::from_ymd_opt(2026, 6, 8),
            delivery_date: NaiveDate::from_ymd_opt(2026, 6, 10),
            origin: LtlLocationInput {
                name: "Dallas Cold Storage".to_string(),
                city: Some("Dallas".to_string()),
                state: Some("TX".to_string()),
                postal_code: Some("75201".to_string()),
            },
            destination: LtlLocationInput {
                name: "Atlanta Grocery DC".to_string(),
                city: Some("Atlanta".to_string()),
                state: Some("GA".to_string()),
                postal_code: Some("30301".to_string()),
            },
            freight_lines: vec![LtlFreightLineInput {
                pieces: 4,
                package_type: "pallet".to_string(),
                weight_lbs: 2400.0,
                length_in: Some(48.0),
                width_in: Some(40.0),
                height_in: Some(54.0),
                nmfc: Some("123456".to_string()),
                freight_class: "70".to_string(),
                commodity: "Frozen food".to_string(),
                stackable: false,
                hazardous: false,
                temperature_controlled: true,
            }],
            accessorials: vec![LtlAccessorialInput {
                code: "LFT".to_string(),
                label: Some("Liftgate".to_string()),
            }],
            references: vec![LtlReferenceInput {
                reference_type: "PO".to_string(),
                value: "PO-77".to_string(),
            }],
            billing_terms: Some("prepaid".to_string()),
            special_instructions: Some("Call before pickup".to_string()),
        }
    }

    #[test]
    fn ltl_order_create_normalizes_and_validates_required_payload() {
        let request = valid_create_request();
        let normalized =
            normalize_ltl_create_order_request(request, "Saber Logistics").expect("valid create");

        assert_eq!(normalized.company_name, "Saber Logistics");
        assert_eq!(normalized.order_number.as_deref(), Some("LTL-1001"));
        assert_eq!(normalized.customer.name, "Atlas Foods");
        assert_eq!(normalized.total_pieces, 4);
        assert_eq!(normalized.total_pallets, 4);
        assert_eq!(normalized.total_weight_lbs, 2400.0);
        assert_eq!(normalized.billing_terms, "prepaid");
        assert_eq!(normalized.references[0].reference_type, "PO");

        let mut missing_customer = valid_create_request();
        missing_customer.customer.name = " ".to_string();
        assert_eq!(
            normalize_ltl_create_order_request(missing_customer, "Saber").unwrap_err(),
            "ltl_customer_required"
        );

        let mut missing_reference = valid_create_request();
        missing_reference.references.clear();
        assert_eq!(
            normalize_ltl_create_order_request(missing_reference, "Saber").unwrap_err(),
            "ltl_reference_required"
        );

        let mut invalid_class = valid_create_request();
        invalid_class.freight_lines[0].freight_class = "999".to_string();
        assert_eq!(
            normalize_ltl_create_order_request(invalid_class, "Saber").unwrap_err(),
            "ltl_invalid_freight_class"
        );
    }

    #[test]
    fn ltl_order_create_requires_permission_csrf_idempotency_and_company_scope() {
        assert!(can_create_ltl_orders(&user(&["ltl.orders.create"])));
        assert!(can_create_ltl_orders(&user(&["ltl.orders.admin"])));
        assert!(can_create_ltl_orders(&user(&["search.admin"])));
        assert!(!can_create_ltl_orders(&user(&["ltl.orders.view"])));

        let mut headers = HeaderMap::new();
        assert!(ltl_require_csrf(&headers).is_err());
        headers.insert(LTL_CSRF_HEADER, "ltl-orders.v1".parse().unwrap());
        assert!(ltl_require_csrf(&headers).is_ok());
        assert!(ltl_idempotency_key(&headers).is_err());
        headers.insert(LTL_IDEMPOTENCY_HEADER, "ltl-create-1001".parse().unwrap());
        assert_eq!(
            ltl_idempotency_key(&headers).unwrap().as_str(),
            "ltl-create-1001"
        );

        let mut cross_company = valid_create_request();
        cross_company.company_name = Some("Other Company".to_string());
        assert_eq!(
            normalize_ltl_create_order_request(cross_company, "Saber").unwrap_err(),
            "ltl_cross_company_forbidden"
        );
    }

    #[test]
    fn ltl_order_create_sql_persists_order_children_idempotency_and_audit() {
        let source = include_str!("ltl_orders.rs");

        for required in [
            ".route(\"/orders\", get(list_ltl_orders).post(create_ltl_order))",
            "ltl_idempotency_claim(db, &user, &headers, \"POST /api/ltl/orders\", &normalized)",
            "insert into ltl_orders",
            "insert into ltl_order_freight_lines",
            "insert into ltl_order_references",
            "insert into ltl_order_accessorials",
            "insert into ltl_order_lifecycle_state",
            "insert into ltl_order_rating_state",
            "insert into ltl_order_tender_state",
            "insert into ltl_order_document_links",
            "insert into ltl_order_tracking_state",
            "insert into ltl_order_billing_state",
            "insert into ltl_order_audit_events",
            "ltl_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &response_body)",
            "\"created\"",
            "\"document_count\"",
            "\"freight_line_count\"",
            "\"redacted_fields\"",
        ] {
            assert!(
                source.contains(required),
                "missing LTL create implementation fragment {required}"
            );
        }

        let csrf_index = source
            .find("ltl_require_csrf(&headers)")
            .expect("CSRF guard");
        let idempotency_index = source
            .find("ltl_idempotency_claim(")
            .expect("idempotency guard");
        let insert_index = source.find("insert into ltl_orders").expect("order insert");
        assert!(
            csrf_index < idempotency_index && idempotency_index < insert_index,
            "CSRF and idempotency must happen before LTL create side effects"
        );
    }

    fn valid_update_request() -> LtlOrderUpdateRequest {
        LtlOrderUpdateRequest {
            expected_updated_at: Utc.with_ymd_and_hms(2026, 6, 7, 12, 0, 0).unwrap(),
            reason: "Customer corrected delivery appointment".to_string(),
            load_number: Some(Some(" LOAD-2002 ".to_string())),
            customer: Some(LtlPartyInput {
                id: None,
                name: "Atlas Foods East".to_string(),
            }),
            shipper: Some(LtlPartyInput {
                id: None,
                name: "Dallas Cold Storage".to_string(),
            }),
            consignee: Some(LtlPartyInput {
                id: None,
                name: "Atlanta Grocery DC".to_string(),
            }),
            pickup_date: Some(NaiveDate::from_ymd_opt(2026, 6, 9).unwrap()),
            delivery_date: Some(NaiveDate::from_ymd_opt(2026, 6, 11).unwrap()),
            origin: Some(LtlLocationInput {
                name: "Dallas Cold Storage".to_string(),
                city: Some("Dallas".to_string()),
                state: Some("TX".to_string()),
                postal_code: Some("75201".to_string()),
            }),
            destination: Some(LtlLocationInput {
                name: "Atlanta Grocery DC".to_string(),
                city: Some("Atlanta".to_string()),
                state: Some("GA".to_string()),
                postal_code: Some("30301".to_string()),
            }),
            freight_lines: Some(vec![LtlFreightLineInput {
                pieces: 5,
                package_type: "pallet".to_string(),
                weight_lbs: 3000.0,
                length_in: Some(48.0),
                width_in: Some(40.0),
                height_in: Some(54.0),
                nmfc: Some("123456".to_string()),
                freight_class: "70".to_string(),
                commodity: "Frozen food".to_string(),
                stackable: false,
                hazardous: false,
                temperature_controlled: true,
            }]),
            accessorials: Some(vec![LtlAccessorialInput {
                code: "APPT".to_string(),
                label: Some("Appointment".to_string()),
            }]),
            references: Some(vec![LtlReferenceInput {
                reference_type: "PO".to_string(),
                value: "PO-88".to_string(),
            }]),
            billing_terms: Some("prepaid".to_string()),
            special_instructions: Some(Some(
                "Do not expose this appointment contact in audit".to_string(),
            )),
        }
    }

    fn valid_replay_request(operation: &str, provider_reference: &str) -> LtlReplayRequest {
        LtlReplayRequest {
            company_name: None,
            operation: operation.to_string(),
            provider_reference: Some(provider_reference.to_string()),
            failed_correlation_id: Some("failed-corr-1001".to_string()),
            reason: "Provider outage recovery".to_string(),
            requester: Some("Ops lead".to_string()),
            approval_id: Some("APPROVAL-1".to_string()),
            dry_run: false,
        }
    }

    #[test]
    fn ltl_order_update_normalizes_allowed_fields_and_detects_changes() {
        let request = valid_update_request();
        let normalized = normalize_ltl_update_order_request(request).expect("valid update");

        assert_eq!(normalized.load_number.as_deref(), Some("LOAD-2002"));
        assert_eq!(
            normalized.customer.as_ref().unwrap().name,
            "Atlas Foods East"
        );
        assert_eq!(normalized.total_pieces, Some(5));
        assert_eq!(normalized.total_weight_lbs, Some(3000.0));
        assert_eq!(normalized.billing_terms.as_deref(), Some("prepaid"));
        assert_eq!(
            normalized.redacted_fields,
            vec!["special_instructions".to_string()]
        );
        assert!(normalized.has_changes());

        let mut missing_reason = valid_update_request();
        missing_reason.reason = " ".to_string();
        assert_eq!(
            normalize_ltl_update_order_request(missing_reason).unwrap_err(),
            "ltl_update_reason_required"
        );

        let mut invalid_update = valid_update_request();
        invalid_update.delivery_date = Some(NaiveDate::from_ymd_opt(2026, 6, 1).unwrap());
        assert_eq!(
            normalize_ltl_update_order_request(invalid_update).unwrap_err(),
            "ltl_delivery_date_invalid"
        );
    }

    #[test]
    fn ltl_order_update_requires_permission_csrf_idempotency_and_blocks_unsafe_states() {
        assert!(can_edit_ltl_orders(&user(&["ltl.orders.edit"])));
        assert!(can_edit_ltl_orders(&user(&["ltl.orders.admin"])));
        assert!(can_edit_ltl_orders(&user(&["search.admin"])));
        assert!(!can_edit_ltl_orders(&user(&["ltl.orders.create"])));

        for status in ["closed", "canceled"] {
            assert_eq!(
                ltl_update_status_blocker(
                    status,
                    "not_tendered",
                    "not_ready",
                    "none",
                    false,
                    "rated"
                ),
                Some("ltl_update_terminal_state")
            );
        }
        assert_eq!(
            ltl_update_status_blocker("draft", "accepted", "not_ready", "none", false, "rated"),
            Some("ltl_update_active_tender")
        );
        assert_eq!(
            ltl_update_status_blocker(
                "draft",
                "not_tendered",
                "handed_off",
                "none",
                false,
                "rated"
            ),
            Some("ltl_update_billing_handoff")
        );
        assert_eq!(
            ltl_update_status_blocker(
                "draft",
                "not_tendered",
                "not_ready",
                "submitted",
                false,
                "rated"
            ),
            Some("ltl_update_claim_open")
        );
        assert_eq!(
            ltl_update_status_blocker("draft", "not_tendered", "not_ready", "none", true, "rated"),
            Some("ltl_update_documents_locked")
        );
        assert_eq!(
            ltl_update_status_blocker(
                "draft",
                "not_tendered",
                "not_ready",
                "none",
                false,
                "expired"
            ),
            Some("ltl_update_expired_rate")
        );
    }

    #[test]
    fn ltl_order_update_sql_guards_stale_writes_blockers_children_and_audit_redaction() {
        let source = include_str!("ltl_orders.rs");

        for required in [
            ".route(\"/orders/:order_id\", patch(update_ltl_order))",
            "PATCH /api/ltl/orders/:order_id",
            "ltl_require_csrf(&headers)",
            "ltl_idempotency_claim(",
            "\"PATCH /api/ltl/orders/:order_id\"",
            "&idempotency_payload",
            "select id, company_name, status, billing_state, updated_at",
            "ltl_order_tender_state",
            "ltl_order_rating_state",
            "ltl_order_document_links",
            "ltl_order_claims_state",
            "updated_at = $24",
            "delete from ltl_order_freight_lines",
            "insert into ltl_order_freight_lines",
            "delete from ltl_order_references",
            "insert into ltl_order_references",
            "delete from ltl_order_accessorials",
            "insert into ltl_order_accessorials",
            "insert into ltl_order_audit_events",
            "\"old_value\"",
            "\"new_value\"",
            "\"reason\"",
            "\"redacted_fields\"",
            "ltl_store_idempotency_json(db, &idempotency, StatusCode::OK, &response_body)",
        ] {
            assert!(
                source.contains(required),
                "missing LTL update implementation fragment {required}"
            );
        }

        let stale_guard = source
            .find("ltl_update_stale")
            .expect("stale update guard exists");
        let audit_index = source
            .find("insert into ltl_order_audit_events")
            .expect("audit insert exists");
        assert!(
            stale_guard < audit_index,
            "stale writes must stop before audit side effects"
        );
    }

    #[test]
    fn ltl_replay_request_normalizes_operations_and_blocks_unsafe_inputs() {
        let request = valid_replay_request("tender", "PROVIDER-123");
        let normalized =
            normalize_ltl_replay_request(request, "Saber Logistics").expect("valid replay");

        assert_eq!(normalized.company_name, "Saber Logistics");
        assert_eq!(normalized.operation, "tender");
        assert_eq!(
            normalized.provider_reference.as_deref(),
            Some("PROVIDER-123")
        );
        assert_eq!(normalized.reason, "Provider outage recovery");
        assert!(!normalized.dry_run);
        assert_eq!(
            normalized.replay_targets,
            vec![
                "provider_reference".to_string(),
                "failed_correlation_id".to_string()
            ]
        );

        for operation in [
            "provider_callback",
            "tracking_update",
            "document_generation",
            "billing_handoff",
            "edi_acknowledgement",
            "export",
            "notification",
            "audit_write",
        ] {
            assert_eq!(
                normalize_ltl_replay_request(valid_replay_request(operation, "REF-1"), "Saber")
                    .expect("operation supported")
                    .operation,
                operation
            );
        }

        let mut cross_company = valid_replay_request("tender", "PROVIDER-123");
        cross_company.company_name = Some("Other Company".to_string());
        assert_eq!(
            normalize_ltl_replay_request(cross_company, "Saber").unwrap_err(),
            "ltl_replay_cross_company_forbidden"
        );

        let mut missing_reference = valid_replay_request("tender", " ");
        missing_reference.failed_correlation_id = None;
        assert_eq!(
            normalize_ltl_replay_request(missing_reference, "Saber").unwrap_err(),
            "ltl_replay_reference_required"
        );

        let mut invalid_operation = valid_replay_request("rate_replay", "PROVIDER-123");
        invalid_operation.reason = "Unsupported replay".to_string();
        assert_eq!(
            normalize_ltl_replay_request(invalid_operation, "Saber").unwrap_err(),
            "ltl_replay_operation_invalid"
        );
    }

    #[test]
    fn ltl_replay_requires_permission_csrf_idempotency_and_duplicate_keys() {
        assert!(can_replay_ltl_orders(&user(&["ltl.orders.replay"])));
        assert!(can_replay_ltl_orders(&user(&["ltl.orders.admin"])));
        assert!(can_replay_ltl_orders(&user(&["search.admin"])));
        assert!(!can_replay_ltl_orders(&user(&["ltl.orders.view"])));

        let mut headers = HeaderMap::new();
        assert!(ltl_require_csrf(&headers).is_err());
        headers.insert(LTL_CSRF_HEADER, "ltl-orders.v1".parse().unwrap());
        assert!(ltl_require_csrf(&headers).is_ok());
        assert!(ltl_idempotency_key(&headers).is_err());
        headers.insert(LTL_IDEMPOTENCY_HEADER, "ltl-replay-1001".parse().unwrap());
        assert_eq!(
            ltl_idempotency_key(&headers).unwrap().as_str(),
            "ltl-replay-1001"
        );

        let request = normalize_ltl_replay_request(
            valid_replay_request("billing_handoff", "HANDOFF-99"),
            "Saber",
        )
        .expect("valid replay");
        assert_eq!(
            ltl_replay_duplicate_key(Uuid::nil(), &request),
            "billing_handoff:HANDOFF-99"
        );

        let dry_run = NormalizedLtlReplayRequest {
            dry_run: true,
            ..request
        };
        assert_eq!(ltl_replay_result_state(&dry_run), "dry_run");
    }

    #[test]
    fn ltl_replay_sql_logs_attempts_prevents_duplicates_and_audits_evidence() {
        let source = include_str!("ltl_orders.rs");
        let migration = include_str!("../../migrations/0287_ltl_order_replay_log.sql");

        for required in [
            ".route(\"/orders/:order_id/replay-runs\", post(create_ltl_replay_run))",
            "POST /api/ltl/orders/:order_id/replay-runs",
            "ltl_require_csrf(&headers)",
            "ltl_idempotency_claim(",
            "\"POST /api/ltl/orders/:order_id/replay-runs\"",
            "ltl_order_replay_log",
            "ltl_replay_duplicate_key",
            "provider_reference",
            "failed_correlation_id",
            "replay_correlation_id",
            "duplicate_prevented",
            "partial_failure_recovery",
            "insert_ltl_replay_audit",
            "insert into ltl_order_audit_events",
            "ltl_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &response_body)",
        ] {
            assert!(
                source.contains(required),
                "missing LTL replay source contract {required}"
            );
        }

        for required in [
            "create table if not exists ltl_order_replay_log",
            "company_name text not null",
            "order_id uuid not null",
            "operation text not null",
            "provider_reference text",
            "failed_correlation_id text",
            "replay_correlation_id text not null",
            "duplicate_key text not null",
            "result_state text not null",
            "partial_failure_recovery boolean not null default false",
            "ltl_replay_company_order_duplicate_uidx",
        ] {
            assert!(
                migration.contains(required),
                "missing LTL replay migration contract {required}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        for required in [
            "POST /api/ltl/orders/:order_id/replay-runs",
            "LTL disaster recovery replay API",
            "ltl_order_replay_log",
            "ltl_replay_duplicate_prevented",
            "partial failure recovery",
            "manual recovery steps",
        ] {
            assert!(
                route_docs.contains(required),
                "missing LTL replay route doc {required}"
            );
        }
    }

    fn execution_snapshot(status: &str) -> LtlOrderExecutionSnapshot {
        LtlOrderExecutionSnapshot {
            id: Uuid::nil(),
            company_name: "Saber Logistics".to_string(),
            order_number: "LTL-1001".to_string(),
            status: status.to_string(),
            billing_state: "not_ready".to_string(),
            updated_at: Utc::now(),
            rate_state: None,
            selected_quote_id: None,
            selected_carrier: None,
            tender_state: None,
            confirmed_pickup_count: 0,
            delivered_event_count: 0,
            pod_document_count: 0,
            carrier_invoice_count: 0,
            required_document_missing_count: 0,
            unresolved_exception_count: 0,
            open_claim_blocker_count: 0,
            unapproved_accessorial_count: 0,
        }
    }

    #[test]
    fn ltl_execution_v1_permissions_and_state_machine_are_stable() {
        assert!(can_rate_ltl_orders(&user(&["ltl.orders.rate"])));
        assert!(can_select_ltl_carrier(&user(&[
            "ltl.orders.select_carrier"
        ])));
        assert!(can_tender_ltl_orders(&user(&["ltl.orders.tender"])));
        assert!(can_manage_ltl_appointments(&user(&[
            "ltl.orders.appointments"
        ])));
        assert!(can_manage_ltl_documents(&user(&["ltl.orders.documents"])));
        assert!(can_manage_ltl_tracking(&user(&["ltl.orders.tracking"])));
        assert!(can_view_ltl_billing(&user(&["ltl.orders.billing"])));
        assert!(can_view_ltl_audit(&user(&["ltl.orders.audit"])));
        assert!(can_admin_ltl_orders(&user(&["ltl.orders.admin"])));
        assert!(!can_rate_ltl_orders(&user(&["ltl.orders.view"])));

        assert!(ltl_transition_allowed("draft", "rated"));
        assert!(ltl_transition_allowed("rated", "carrier_selected"));
        assert!(ltl_transition_allowed("carrier_selected", "tendered"));
        assert!(ltl_transition_allowed("tendered", "pickup_scheduled"));
        assert!(ltl_transition_allowed("pickup_scheduled", "picked_up"));
        assert!(ltl_transition_allowed("picked_up", "in_transit"));
        assert!(ltl_transition_allowed("in_transit", "delivered"));
        assert!(ltl_transition_allowed("delivered", "billing_ready"));
        assert!(!ltl_transition_allowed("draft", "delivered"));

        let mut snapshot = execution_snapshot("draft");
        assert_eq!(
            ltl_transition_prerequisite_missing(&snapshot, "rated"),
            Some("ltl_transition_prerequisite_missing")
        );
        snapshot.selected_quote_id = Some(Uuid::nil());
        snapshot.rate_state = Some("rated".to_string());
        assert_eq!(
            ltl_transition_prerequisite_missing(&snapshot, "rated"),
            None
        );
        assert_eq!(
            ltl_transition_prerequisite_missing(&snapshot, "carrier_selected"),
            Some("ltl_transition_prerequisite_missing")
        );
        snapshot.selected_carrier = Some("Carrier One".to_string());
        assert_eq!(
            ltl_transition_prerequisite_missing(&snapshot, "carrier_selected"),
            None
        );
        assert_eq!(
            ltl_transition_prerequisite_missing(&snapshot, "tendered"),
            Some("ltl_transition_prerequisite_missing")
        );
        snapshot.tender_state = Some("accepted".to_string());
        assert_eq!(
            ltl_transition_prerequisite_missing(&snapshot, "tendered"),
            None
        );
        assert_eq!(
            ltl_transition_prerequisite_missing(&snapshot, "pickup_scheduled"),
            Some("ltl_transition_prerequisite_missing")
        );
        snapshot.confirmed_pickup_count = 1;
        assert_eq!(
            ltl_transition_prerequisite_missing(&snapshot, "pickup_scheduled"),
            None
        );
    }

    #[test]
    fn ltl_billing_readiness_and_audit_redaction_are_operator_safe() {
        let mut snapshot = execution_snapshot("delivered");
        let blockers = ltl_billing_readiness_blockers(&snapshot);
        assert!(blockers.contains(&"missing POD".to_string()));
        assert!(blockers.contains(&"missing carrier invoice".to_string()));
        assert!(blockers.contains(&"missing selected quote or rate".to_string()));

        snapshot.delivered_event_count = 1;
        snapshot.pod_document_count = 1;
        snapshot.carrier_invoice_count = 1;
        snapshot.rate_state = Some("rated".to_string());
        assert!(ltl_billing_readiness_blockers(&snapshot).is_empty());

        let redacted = redact_ltl_value(json!({
            "public": "visible",
            "tokens": "secret",
            "restricted_margin": 17,
            "nested": {
                "credentials": "hidden",
                "note": "kept"
            }
        }));
        assert_eq!(redacted["public"], "visible");
        assert_eq!(redacted["tokens"], "redacted");
        assert_eq!(redacted["restricted_margin"], "redacted");
        assert_eq!(redacted["nested"]["credentials"], "redacted");
        assert_eq!(redacted["nested"]["note"], "kept");
    }

    #[test]
    fn ltl_execution_v1_routes_migration_and_docs_are_backed() {
        let source = include_str!("ltl_orders.rs");
        let migration = include_str!("../../migrations/0322_ltl_execution_v1.sql");
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            "\"/orders/:order_id/lifecycle-transitions\"",
            "post(create_ltl_lifecycle_transition)",
            "\"/orders/:order_id/manual-quotes\"",
            "get(list_ltl_manual_quotes).post(create_ltl_manual_quote)",
            "\"/orders/:order_id/manual-quotes/:manual_quote_id/select\"",
            "post(select_ltl_manual_quote)",
            "\"/orders/:order_id/carrier-selection\"",
            "post(select_ltl_order_carrier)",
            ".route(\"/orders/:order_id/tenders\", post(create_ltl_tender))",
            "\"/orders/:order_id/tenders/:tender_id/retry\"",
            "post(retry_ltl_tender)",
            "\"/orders/:order_id/appointments\"",
            "get(list_ltl_appointments).post(create_ltl_appointment)",
            "\"/orders/:order_id/documents\"",
            "get(list_ltl_documents).post(link_ltl_document)",
            "\"/orders/:order_id/documents/generate\"",
            "post(generate_ltl_document)",
            "\"/orders/:order_id/labels\"",
            "get(list_ltl_labels).post(record_ltl_label)",
            "\"/orders/:order_id/tracking-events\"",
            "get(list_ltl_tracking_events).post(create_ltl_tracking_event)",
            "\"/orders/:order_id/billing-readiness\"",
            "get(get_ltl_billing_readiness)",
            ".route(\"/orders/:order_id/audit\", get(list_ltl_audit_events))",
            "ltl_require_csrf(&headers)",
            "ltl_idempotency_claim(",
            "insert_ltl_audit_event(",
        ] {
            assert!(
                source.contains(required),
                "missing LTL execution source contract {required}"
            );
        }

        for required in [
            "create table if not exists ltl_order_manual_quotes",
            "create table if not exists ltl_order_tenders",
            "create table if not exists ltl_order_tracking_events",
            "ltl_orders_status_check",
            "billing_hold",
            "ltl_manual_quotes_company_order_idx",
            "ltl_tenders_company_order_idx",
            "ltl_tracking_events_company_order_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing LTL execution migration contract {required}"
            );
        }

        for required in [
            "POST /api/ltl/orders/:order_id/lifecycle-transitions",
            "GET/POST /api/ltl/orders/:order_id/manual-quotes",
            "POST /api/ltl/orders/:order_id/manual-quotes/:manual_quote_id/select",
            "POST /api/ltl/orders/:order_id/carrier-selection",
            "POST /api/ltl/orders/:order_id/tenders",
            "POST /api/ltl/orders/:order_id/tenders/:tender_id/retry",
            "GET/POST /api/ltl/orders/:order_id/appointments",
            "GET /api/ltl/orders/:order_id/documents",
            "POST /api/ltl/orders/:order_id/documents",
            "POST /api/ltl/orders/:order_id/documents/generate",
            "GET/POST /api/ltl/orders/:order_id/labels",
            "GET /api/ltl/orders/:order_id/tracking-events",
            "POST /api/ltl/orders/:order_id/tracking-events",
            "GET /api/ltl/orders/:order_id/billing-readiness",
            "GET /api/ltl/orders/:order_id/audit",
        ] {
            assert!(
                route_docs.contains(required),
                "missing LTL execution route doc {required}"
            );
        }
    }
}
