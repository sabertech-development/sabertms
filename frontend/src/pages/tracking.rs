use gloo_net::http::Request;
use gloo_timers::callback::Timeout;
use leptos::*;
use leptos_router::{use_navigate, use_query_map};
use serde::{Deserialize, Serialize};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

const TRACKING_LOADS_ROUTE: &str =
    "/api/loadboard/loads?archive_scope=all&sort=updated_desc&limit=50";
const TRACKING_SESSION_ROUTE: &str = "/api/auth/session";
const TRACKING_COLUMNS: usize = 20;
const TRACKING_DEFAULT_VIEW: &str = "active";
const TRACKING_CUSTOM_VIEW_LIMIT: usize = 12;
const TRACKING_SEARCH_DEBOUNCE_MS: u32 = 350;
const TRACKING_CSRF_HEADER: (&str, &str) = ("x-sabertms-csrf", "tracking.v1");
const TRACKING_IDEMPOTENCY_HEADER: &str = "idempotency-key";

const TRACKING_BUILT_IN_VIEWS: &[TrackingSavedView] = &[
    TrackingSavedView {
        id: "active",
        label: "Active Tracking",
        query: "archive_scope=all&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "needs_update",
        label: "Needs Update",
        query: "tracking_state=missing&archive_scope=all&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "late_pickup",
        label: "Late Pickup Risk",
        query: "tracking_state=late_pickup&archive_scope=all&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "late_delivery",
        label: "Late Delivery Risk",
        query: "tracking_state=late_delivery&archive_scope=all&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "no_gps",
        label: "No GPS",
        query: "tracking_state=no_gps&archive_scope=all&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "check_call_due",
        label: "Check Call Due",
        query: "tracking_state=check_call&archive_scope=all&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "in_transit",
        label: "In Transit",
        query: "status=in_transit&archive_scope=all&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "delivered_today",
        label: "Delivered Today",
        query: "status=delivered&date_range=today&archive_scope=all&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "customer_escalations",
        label: "Customer Escalations",
        query: "tracking_state=customer&archive_scope=all&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "stloads_visibility",
        label: "STLoads Visibility Issues",
        query: "stloads_state=failed&archive_scope=all&sort=updated_desc&limit=50",
    },
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct TrackingSavedView {
    id: &'static str,
    label: &'static str,
    query: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct TrackingExceptionTaxonomy {
    key: &'static str,
    label: &'static str,
    row_severity: &'static str,
    saved_view_id: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingStaleDetectionInput {
    now: String,
    status: String,
    customer: Option<String>,
    carrier: Option<String>,
    mode: Option<String>,
    priority: Option<String>,
    pickup_at: Option<String>,
    last_tracking_at: Option<String>,
    next_expected_at: Option<String>,
    create_or_update_task: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingStaleDetectionResult {
    state: &'static str,
    threshold_minutes: i64,
    reason: String,
    task_condition: Option<String>,
    task_action: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingLatePickupRiskInput {
    now: String,
    status: String,
    pickup_at: Option<String>,
    pickup_arrival_status: Option<String>,
    eta: Option<String>,
    current_location_at: Option<String>,
    current_location_freshness: Option<String>,
    last_check_call_at: Option<String>,
    carrier_response_state: Option<String>,
    create_or_update_task: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingLatePickupRiskResult {
    state: &'static str,
    reason: String,
    row_severity: &'static str,
    saved_view_id: Option<&'static str>,
    task_condition: Option<String>,
    task_action: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingLateDeliveryRiskInput {
    now: String,
    status: String,
    delivery_at: Option<String>,
    delivery_arrival_status: Option<String>,
    eta: Option<String>,
    current_location_at: Option<String>,
    current_location_freshness: Option<String>,
    last_check_call_at: Option<String>,
    route_progress_state: Option<String>,
    route_progress_percent: Option<i32>,
    weather_risk_state: Option<String>,
    provider_signal_state: Option<String>,
    carrier_response_state: Option<String>,
    create_or_update_task: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingLateDeliveryRiskResult {
    state: &'static str,
    reason: String,
    row_severity: &'static str,
    saved_view_id: Option<&'static str>,
    task_condition: Option<String>,
    task_action: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingDetentionRiskInput {
    now: String,
    status: String,
    stop_status: Option<String>,
    stop_kind: String,
    arrived_at: Option<String>,
    appointment_start: Option<String>,
    appointment_end: Option<String>,
    departed_at: Option<String>,
    facility_free_minutes: Option<i64>,
    facility_detention_grace_minutes: Option<i64>,
    create_or_update_task: bool,
    link_billing_accessorial: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingDetentionRiskResult {
    state: &'static str,
    reason: String,
    row_severity: &'static str,
    saved_view_id: Option<&'static str>,
    task_condition: Option<String>,
    task_action: &'static str,
    billing_action: &'static str,
    dwell_minutes: i64,
    detention_minutes: i64,
    timer_label: String,
}

#[derive(Clone, Debug, PartialEq)]
struct TrackingRoutePoint {
    latitude: f64,
    longitude: f64,
}

#[derive(Clone, Debug, PartialEq)]
struct TrackingRouteDeviationInput {
    status: String,
    current_latitude: Option<f64>,
    current_longitude: Option<f64>,
    current_location_source: Option<String>,
    current_location_confidence: Option<u8>,
    expected_route_points: Vec<TrackingRoutePoint>,
    deviation_threshold_miles: f64,
    create_or_update_task: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct TrackingRouteDeviationResult {
    state: &'static str,
    reason: String,
    row_severity: &'static str,
    saved_view_id: Option<&'static str>,
    task_condition: Option<String>,
    task_action: &'static str,
    confidence: u8,
    source: String,
    nearest_route_distance_miles: f64,
}

#[derive(Clone, Debug, PartialEq)]
struct TrackingTemperatureExceptionInput {
    now: String,
    status: String,
    equipment_type: Option<String>,
    reading_fahrenheit: Option<f64>,
    minimum_fahrenheit: Option<f64>,
    maximum_fahrenheit: Option<f64>,
    reading_at: Option<String>,
    source: Option<String>,
    sensor_state: Option<String>,
    customer_history_allowed: bool,
    create_or_update_task: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct TrackingTemperatureExceptionResult {
    state: &'static str,
    reason: String,
    row_severity: &'static str,
    saved_view_id: Option<&'static str>,
    task_condition: Option<String>,
    task_action: &'static str,
    reading_label: String,
    threshold_label: String,
    source: String,
    timestamp: String,
    customer_history_label: String,
}

#[derive(Clone, Debug, PartialEq)]
struct TrackingDriverContactAttempt {
    attempted_at: String,
    method: String,
    outcome: String,
    note: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct TrackingDriverUnreachableInput {
    now: String,
    status: String,
    attempts: Vec<TrackingDriverContactAttempt>,
    failed_attempt_threshold: usize,
    escalation_attempt_threshold: usize,
    create_or_update_task: bool,
    escalation_enabled: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct TrackingDriverUnreachableResult {
    state: &'static str,
    reason: String,
    row_severity: &'static str,
    saved_view_id: Option<&'static str>,
    task_condition: Option<String>,
    task_action: &'static str,
    escalation_action: &'static str,
    failed_attempts: usize,
    last_attempt_label: String,
    audit_summary: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct TrackingCarrierUpdateAttempt {
    attempted_at: String,
    channel: String,
    outcome: String,
    requested_update: String,
    note: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct TrackingCarrierNonResponsiveInput {
    now: String,
    status: String,
    carrier_name: Option<String>,
    attempts: Vec<TrackingCarrierUpdateAttempt>,
    failed_attempt_threshold: usize,
    escalation_attempt_threshold: usize,
    create_or_update_task: bool,
    escalation_enabled: bool,
    performance_reporting_enabled: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct TrackingCarrierNonResponsiveResult {
    state: &'static str,
    reason: String,
    row_severity: &'static str,
    saved_view_id: Option<&'static str>,
    task_condition: Option<String>,
    task_action: &'static str,
    escalation_action: &'static str,
    failed_attempts: usize,
    last_attempt_label: String,
    performance_event: Option<String>,
    audit_summary: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct TrackingCustomView {
    id: String,
    label: String,
    base_view_id: String,
}

#[derive(Clone, Debug, Deserialize)]
struct TrackingSessionResponse {
    user: Option<TrackingSessionUser>,
}

#[derive(Clone, Debug, Deserialize)]
struct TrackingSessionUser {
    email: String,
    #[serde(default)]
    permissions: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingLoadListResponse {
    loads: Vec<TrackingLoadRecord>,
    next_cursor: Option<usize>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingLoadRecord {
    id: String,
    load_number: String,
    status: String,
    customer: Option<String>,
    origin: Option<String>,
    destination: Option<String>,
    pickup_at: Option<String>,
    delivery_at: Option<String>,
    carrier: Option<String>,
    driver_contact: Option<String>,
    #[serde(default)]
    carrier_dispatch_contact: Option<String>,
    #[serde(default)]
    carrier_dispatch_phone: Option<String>,
    #[serde(default)]
    carrier_dispatch_email: Option<String>,
    #[serde(default)]
    driver_name: Option<String>,
    #[serde(default)]
    driver_phone: Option<String>,
    #[serde(default)]
    driver_email: Option<String>,
    tracking: Option<String>,
    exception_state: Option<String>,
    owner: Option<String>,
    updated_at: String,
    #[serde(default)]
    stloads_state: Option<String>,
    #[serde(default)]
    current_location: Option<String>,
    #[serde(default)]
    current_location_city: Option<String>,
    #[serde(default)]
    current_location_state: Option<String>,
    #[serde(default)]
    current_location_latitude: Option<String>,
    #[serde(default)]
    current_location_longitude: Option<String>,
    #[serde(default)]
    current_location_source: Option<String>,
    #[serde(default)]
    current_location_at: Option<String>,
    #[serde(default)]
    current_location_freshness: Option<String>,
    #[serde(default)]
    current_location_confidence: Option<String>,
    #[serde(default)]
    location_service_state: Option<String>,
    #[serde(default)]
    eta: Option<String>,
    #[serde(default)]
    eta_confidence: Option<String>,
    #[serde(default)]
    eta_history: Vec<TrackingEtaHistoryEvent>,
    #[serde(default)]
    gps_pings: Vec<TrackingGpsPing>,
    #[serde(default)]
    check_calls: Vec<TrackingCheckCall>,
    #[serde(default)]
    customer_updates: Vec<TrackingCustomerUpdate>,
    #[serde(default)]
    related_documents: Vec<TrackingRelatedDocument>,
    #[serde(default)]
    related_tasks: Vec<TrackingRelatedTask>,
    #[serde(default)]
    tracking_audit_events: Vec<TrackingAuditEvent>,
    #[serde(default)]
    next_check_call_due: Option<String>,
    #[serde(default)]
    gps_status: Option<String>,
    #[serde(default)]
    temperature_status: Option<String>,
    #[serde(default)]
    last_updated_by: Option<String>,
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    equipment_requirements: Option<String>,
    #[serde(default)]
    route_timeline: Vec<TrackingTimelineEvent>,
    #[serde(default)]
    appointment_state: Option<String>,
    #[serde(default)]
    appointment_timezone: Option<String>,
    #[serde(default)]
    pickup_window_start: Option<String>,
    #[serde(default)]
    pickup_window_end: Option<String>,
    #[serde(default)]
    delivery_window_start: Option<String>,
    #[serde(default)]
    delivery_window_end: Option<String>,
    #[serde(default)]
    pickup_arrival_status: Option<String>,
    #[serde(default)]
    pickup_departure_status: Option<String>,
    #[serde(default)]
    delivery_arrival_status: Option<String>,
    #[serde(default)]
    delivery_departure_status: Option<String>,
    #[serde(default)]
    appointment_risk: Option<String>,
    #[serde(default)]
    missed_appointment_reason: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingTimelineEvent {
    label: String,
    timestamp: String,
    #[serde(default)]
    actor: Option<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    stop_sequence: Option<u32>,
    #[serde(default)]
    location: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingEtaHistoryEvent {
    eta: String,
    #[serde(default)]
    previous_eta: Option<String>,
    timestamp: String,
    #[serde(default)]
    actor: Option<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    confidence: Option<String>,
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    shift_minutes: Option<i64>,
    #[serde(default)]
    customer_note: Option<String>,
    #[serde(default)]
    customer_visible: Option<bool>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingEtaHistoryRow {
    label: String,
    detail: String,
    large_shift: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingGpsPing {
    timestamp: String,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    latitude: Option<String>,
    #[serde(default)]
    longitude: Option<String>,
    #[serde(default)]
    freshness: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    movement_state: Option<String>,
    #[serde(default)]
    audit_id: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingGpsPingRow {
    label: String,
    detail: String,
    flagged: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingCheckCall {
    timestamp: String,
    #[serde(default)]
    caller: Option<String>,
    #[serde(default)]
    contact_method: Option<String>,
    #[serde(default)]
    contact_result: Option<String>,
    #[serde(default)]
    location: Option<String>,
    #[serde(default)]
    eta: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    audit_id: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingCheckCallRow {
    label: String,
    detail: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingCustomerUpdate {
    timestamp: String,
    #[serde(default)]
    recipient: Option<String>,
    #[serde(default)]
    channel: Option<String>,
    #[serde(default)]
    message_summary: Option<String>,
    #[serde(default)]
    actor: Option<String>,
    #[serde(default)]
    delivery_state: Option<String>,
    #[serde(default)]
    tracking_event_id: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingCustomerUpdateRow {
    label: String,
    detail: String,
    tracking_event_route: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingContactRow {
    label: String,
    detail: String,
    action_route: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingRelatedDocument {
    #[serde(default)]
    document_id: Option<String>,
    document_type: String,
    #[serde(default)]
    file_name: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
    #[serde(default)]
    tracking_event_id: Option<String>,
    #[serde(default)]
    sensitive: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingDocumentRow {
    label: String,
    detail: String,
    document_route: Option<String>,
    tracking_event_route: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingRelatedTask {
    task_id: String,
    title: String,
    #[serde(default)]
    task_type: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    queue: Option<String>,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    due_at: Option<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    condition_key: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingRelatedTaskRow {
    label: String,
    detail: String,
    task_route: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingAuditEvent {
    timestamp: String,
    #[serde(default)]
    operation: Option<String>,
    #[serde(default)]
    route: Option<String>,
    #[serde(default)]
    actor: Option<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    correlation_id: Option<String>,
    #[serde(default)]
    summary: Option<String>,
    #[serde(default)]
    sensitive_value: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingAuditRow {
    label: String,
    detail: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingManualCheckCallDraft {
    contact_result: String,
    location: String,
    eta: String,
    notes: String,
    timestamp: String,
    idempotency_key: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingManualCheckCallSubmissionPlan {
    route: String,
    csrf_header: (&'static str, &'static str),
    idempotency_header: (String, String),
    body: String,
    freshness_effect: &'static str,
    task_state_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingEtaUpdateDraft {
    eta: String,
    source: String,
    confidence: String,
    reason: String,
    timezone: String,
    idempotency_key: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingEtaUpdateSubmissionPlan {
    route: String,
    csrf_header: (&'static str, &'static str),
    idempotency_header: (String, String),
    body: String,
    appointment_window_effect: &'static str,
    audit_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingLocationUpdateDraft {
    location: String,
    city: String,
    state: String,
    latitude: String,
    longitude: String,
    timestamp: String,
    source: String,
    reason: String,
    movement_state: String,
    idempotency_key: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingLocationUpdateSubmissionPlan {
    route: String,
    csrf_header: (&'static str, &'static str),
    idempotency_header: (String, String),
    body: String,
    source_effect: &'static str,
    audit_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingPickupMilestoneDraft {
    milestone: String,
    timestamp: String,
    location: String,
    reason: String,
    idempotency_key: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingPickupMilestoneSubmissionPlan {
    route: String,
    csrf_header: (&'static str, &'static str),
    idempotency_header: (String, String),
    body: String,
    timeline_effect: &'static str,
    exception_effect: &'static str,
    audit_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingDeliveryMilestoneDraft {
    milestone: String,
    timestamp: String,
    location: String,
    reason: String,
    idempotency_key: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingDeliveryMilestoneSubmissionPlan {
    route: String,
    csrf_header: (&'static str, &'static str),
    idempotency_header: (String, String),
    body: String,
    timeline_effect: &'static str,
    closeout_effect: &'static str,
    audit_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingCarrierUpdateRequestDraft {
    channel: String,
    recipient: String,
    requested_at: String,
    requested_by: String,
    reason: String,
    response_state: String,
    rate_limit_state: String,
    idempotency_key: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingCarrierUpdateRequestSubmissionPlan {
    route: String,
    history_route: String,
    csrf_header: (&'static str, &'static str),
    idempotency_header: (String, String),
    body: String,
    rate_limit_effect: &'static str,
    response_state_effect: &'static str,
    audit_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingCustomerUpdateDraft {
    recipient: String,
    channel: String,
    message_mode: String,
    template_id: String,
    message: String,
    delivery_state: String,
    customer_visible_eta: String,
    requested_at: String,
    redaction_state: String,
    idempotency_key: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingCustomerUpdateSubmissionPlan {
    route: String,
    csrf_header: (&'static str, &'static str),
    idempotency_header: (String, String),
    body: String,
    delivery_effect: &'static str,
    redaction_effect: &'static str,
    audit_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingTaskCreationDraft {
    condition_key: String,
    title: String,
    task_type: String,
    queue: String,
    priority: String,
    due_at: String,
    source: String,
    reason: String,
    idempotency_key: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingTaskCreationSubmissionPlan {
    route: String,
    csrf_header: (&'static str, &'static str),
    idempotency_header: (String, String),
    body: String,
    link_effect: &'static str,
    duplicate_effect: &'static str,
    audit_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingExceptionEscalationDraft {
    exception_key: String,
    target_queue: String,
    target_user: String,
    escalated_at: String,
    reason: String,
    idempotency_key: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingExceptionEscalationSubmissionPlan {
    route: String,
    csrf_header: (&'static str, &'static str),
    idempotency_header: (String, String),
    body: String,
    owner_effect: &'static str,
    duplicate_effect: &'static str,
    audit_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingExceptionResolutionDraft {
    exception_key: String,
    resolved_at: String,
    resolved_by: String,
    reason: String,
    blocking_state: String,
    related_task_action: String,
    idempotency_key: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingExceptionResolutionSubmissionPlan {
    route: String,
    csrf_header: (&'static str, &'static str),
    idempotency_header: (String, String),
    body: String,
    severity_effect: &'static str,
    related_task_effect: &'static str,
    audit_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingAttachmentDraft {
    tracking_event_id: String,
    attachment_kind: String,
    file_name: String,
    content_type: String,
    file_size_bytes: String,
    scan_state: String,
    tenant_scope: String,
    operation: String,
    uploaded_by: String,
    idempotency_key: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingAttachmentSubmissionPlan {
    route: String,
    csrf_header: (&'static str, &'static str),
    idempotency_header: (String, String),
    body: String,
    metadata_effect: &'static str,
    security_effect: &'static str,
    audit_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingGpsRefreshDraft {
    provider: String,
    action: String,
    requested_at: String,
    rate_limit_state: String,
    sync_state: String,
    last_failure_reason: String,
    idempotency_key: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingGpsRefreshSubmissionPlan {
    route: String,
    csrf_header: (&'static str, &'static str),
    idempotency_header: (String, String),
    body: String,
    retry_state_effect: &'static str,
    provider_effect: &'static str,
    audit_effect: &'static str,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingTableState {
    loads: Vec<TrackingLoadRecord>,
    next_cursor: Option<usize>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct TrackingCommandFilters {
    query: String,
    status: String,
    date_range: String,
    customer: String,
    carrier: String,
    driver: String,
    owner: String,
    mode: String,
    pickup_window: String,
    delivery_window: String,
    last_update_age: String,
    eta_risk: String,
    gps_status: String,
    exception: String,
    temperature_state: String,
    stloads_state: String,
    sort: String,
    limit: String,
    cursor: String,
    selected_id: String,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct TrackingCommandPermissions {
    can_filter: bool,
    can_export: bool,
    can_create: bool,
    can_view_contact: bool,
    can_view_precise_location: bool,
    can_view_customer_notes: bool,
    can_view_documents: bool,
    can_view_sensitive_audit: bool,
    can_update_tracking: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingFilterChip {
    key: &'static str,
    label: &'static str,
    value: String,
}

#[component]
pub fn TrackingPage() -> impl IntoView {
    let query_map = use_query_map();
    let navigate = use_navigate();
    let refresh_key = create_rw_signal(0_u64);
    let selected_view_key = create_rw_signal(tracking_selected_view_storage_key(None));
    let custom_views_key = create_rw_signal(tracking_custom_views_storage_key(None));
    let initial_query = query_map.get_untracked().to_query_string();
    let selected_view = create_rw_signal(
        tracking_view_from_query_string(&initial_query).unwrap_or_else(|| {
            tracking_normalized_view_id(
                read_tracking_selected_view(&selected_view_key.get_untracked()).as_deref(),
            )
        }),
    );
    let custom_views = create_rw_signal(read_tracking_custom_views(
        &custom_views_key.get_untracked(),
    ));
    let permissions = create_rw_signal(Vec::<String>::new());
    let command_filters = create_rw_signal(tracking_filters_from_query_string(&initial_query));
    let custom_view_name = create_rw_signal(String::new());
    let navigation_token = create_rw_signal(0_u64);
    let tracking_state = create_resource(
        move || {
            (
                refresh_key.get(),
                selected_view.get(),
                custom_views.get(),
                command_filters.get(),
            )
        },
        |(_, view_id, custom_views, filters)| async move {
            load_tracking_table(&view_id, &custom_views, &filters).await
        },
    );

    create_effect(move |_| {
        let query = query_map.get().to_query_string();
        let next_filters = tracking_filters_from_query_string(&query);
        if command_filters.get_untracked() != next_filters {
            command_filters.set(next_filters);
        }
        if let Some(next_view) = tracking_view_from_query_string(&query) {
            if selected_view.get_untracked() != next_view {
                selected_view.set(next_view);
            }
        }
    });

    {
        let navigate = navigate.clone();
        create_effect(move |_| {
            let Some(Ok(state)) = tracking_state.get() else {
                return;
            };
            let filters = command_filters.get();
            if filters.selected_id.is_empty()
                || tracking_selected_load(&state.loads, &filters.selected_id).is_some()
            {
                return;
            }

            let mut next = filters;
            next.selected_id.clear();
            command_filters.set(next.clone());
            navigate(
                &tracking_page_url(&selected_view.get_untracked(), &next),
                Default::default(),
            );
        });
    }

    let schedule_tracking_navigation = {
        let navigate = navigate.clone();
        move |view_id: String, filters: TrackingCommandFilters| {
            let token = navigation_token.get_untracked().saturating_add(1);
            navigation_token.set(token);
            let url = tracking_page_url(&view_id, &filters);
            let navigate = navigate.clone();
            Timeout::new(TRACKING_SEARCH_DEBOUNCE_MS, move || {
                if navigation_token.get_untracked() == token {
                    navigate(&url, Default::default());
                }
            })
            .forget();
        }
    };

    spawn_local(async move {
        let Ok(response) = Request::get(TRACKING_SESSION_ROUTE).send().await else {
            return;
        };
        let Ok(session) = response.json::<TrackingSessionResponse>().await else {
            return;
        };
        let user_email = session.user.as_ref().map(|user| user.email.as_str());
        let user_selected_key = tracking_selected_view_storage_key(user_email);
        let user_custom_key = tracking_custom_views_storage_key(user_email);
        let stored_selected = read_tracking_selected_view(&user_selected_key);
        let stored_custom = read_tracking_custom_views(&user_custom_key);

        let _ = selected_view_key.try_set(user_selected_key);
        let _ = custom_views_key.try_set(user_custom_key);
        if let Some(user) = session.user {
            permissions.set(user.permissions);
        }
        if tracking_view_from_query_string(&query_map.get_untracked().to_query_string()).is_none() {
            let _ = selected_view.try_set(tracking_normalized_view_id(stored_selected.as_deref()));
        }
        let _ = custom_views.try_set(stored_custom);
    });

    view! {
        <section class="feature-page tracking-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>"Tracking"</h1>
                </div>
                <div class="tracking-header-actions">
                    <button
                        type="button"
                        class="secondary-action"
                        on:click=move |_| refresh_key.update(|key| *key = key.saturating_add(1))
                    >
                        "Refresh"
                    </button>
                </div>
            </header>

            <section class="tracking-layout">
                <section class="tracking-work-area" aria-label="Tracking work area">
                    <div class="tracking-panel-header">
                        <div>
                            <p class="eyebrow">"Load Tracking"</p>
                            <h2>"Tracking Console"</h2>
                        </div>
                        <div class="tracking-panel-status">
                            {move || match tracking_state.get() {
                                Some(Ok(state)) if state.next_cursor.is_some() => "More available".to_string(),
                                Some(Ok(_)) => "Current page".to_string(),
                                Some(Err(_)) => "Unavailable".to_string(),
                                None => "Loading".to_string(),
                            }}
                        </div>
                    </div>

                    <div class="tracking-command-bar" aria-label="Tracking command bar">
                        <input
                            type="search"
                            aria-label="Tracking search"
                            placeholder="Load, carrier, customer, location"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().query
                            on:input={
                                let schedule_tracking_navigation = schedule_tracking_navigation.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.query = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    schedule_tracking_navigation(selected_view.get_untracked(), next);
                                }
                            }
                        />
                        <select
                            aria-label="Tracking status"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().status
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.status = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                }
                            }
                        >
                            <option value="">"Status"</option>
                            <option value="entered">"Entered"</option>
                            <option value="covered">"Covered"</option>
                            <option value="dispatched">"Dispatched"</option>
                            <option value="in_transit">"In Transit"</option>
                            <option value="delivered">"Delivered"</option>
                            <option value="closed">"Closed"</option>
                        </select>
                        <select
                            aria-label="Tracking date range"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().date_range
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.date_range = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                }
                            }
                        >
                            <option value="">"Date"</option>
                            <option value="today">"Today"</option>
                            <option value="tomorrow">"Tomorrow"</option>
                            <option value="this_week">"This Week"</option>
                            <option value="next_week">"Next Week"</option>
                        </select>
                        <input
                            type="search"
                            aria-label="Customer"
                            placeholder="Customer"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().customer
                            on:input={
                                let schedule_tracking_navigation = schedule_tracking_navigation.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.customer = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    schedule_tracking_navigation(selected_view.get_untracked(), next);
                                }
                            }
                        />
                        <input
                            type="search"
                            aria-label="Carrier"
                            placeholder="Carrier"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().carrier
                            on:input={
                                let schedule_tracking_navigation = schedule_tracking_navigation.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.carrier = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    schedule_tracking_navigation(selected_view.get_untracked(), next);
                                }
                            }
                        />
                        <input
                            type="search"
                            aria-label="Driver"
                            placeholder="Driver"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().driver
                            on:input={
                                let schedule_tracking_navigation = schedule_tracking_navigation.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.driver = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    schedule_tracking_navigation(selected_view.get_untracked(), next);
                                }
                            }
                        />
                        <input
                            type="search"
                            aria-label="Owner"
                            placeholder="Owner"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().owner
                            on:input={
                                let schedule_tracking_navigation = schedule_tracking_navigation.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.owner = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    schedule_tracking_navigation(selected_view.get_untracked(), next);
                                }
                            }
                        />
                        <select
                            aria-label="Mode"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().mode
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.mode = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                }
                            }
                        >
                            <option value="">"Mode"</option>
                            <option value="truckload">"Truckload"</option>
                            <option value="ltl">"LTL"</option>
                            <option value="intermodal">"Intermodal"</option>
                            <option value="drayage">"Drayage"</option>
                        </select>
                        <select
                            aria-label="Pickup window"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().pickup_window
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.pickup_window = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                }
                            }
                        >
                            <option value="">"Pickup"</option>
                            <option value="today">"Today"</option>
                            <option value="tomorrow">"Tomorrow"</option>
                            <option value="this_week">"This Week"</option>
                            <option value="past_due">"Past Due"</option>
                        </select>
                        <select
                            aria-label="Delivery window"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().delivery_window
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.delivery_window = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                }
                            }
                        >
                            <option value="">"Delivery"</option>
                            <option value="today">"Today"</option>
                            <option value="tomorrow">"Tomorrow"</option>
                            <option value="this_week">"This Week"</option>
                            <option value="past_due">"Past Due"</option>
                        </select>
                        <select
                            aria-label="Last update age"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().last_update_age
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.last_update_age = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                }
                            }
                        >
                            <option value="">"Updated"</option>
                            <option value="stale_2h">"Stale 2h"</option>
                            <option value="stale_4h">"Stale 4h"</option>
                            <option value="stale_8h">"Stale 8h"</option>
                        </select>
                        <select
                            aria-label="ETA risk"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().eta_risk
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.eta_risk = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                }
                            }
                        >
                            <option value="">"ETA"</option>
                            <option value="late_pickup">"Late Pickup"</option>
                            <option value="late_delivery">"Late Delivery"</option>
                            <option value="low_confidence">"Low Confidence"</option>
                        </select>
                        <select
                            aria-label="GPS status"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().gps_status
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.gps_status = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                }
                            }
                        >
                            <option value="">"GPS"</option>
                            <option value="active">"Active"</option>
                            <option value="missing">"Missing"</option>
                            <option value="stale">"Stale"</option>
                            <option value="failed">"Failed"</option>
                        </select>
                        <select
                            aria-label="Exception"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().exception
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.exception = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                }
                            }
                        >
                            <option value="">"Exception"</option>
                            <option value="open">"Open"</option>
                            <option value="escalated">"Escalated"</option>
                            <option value="late_risk">"Late Risk"</option>
                            <option value="stale">"Stale"</option>
                        </select>
                        <select
                            aria-label="Temperature state"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().temperature_state
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.temperature_state = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                }
                            }
                        >
                            <option value="">"Temp"</option>
                            <option value="ok">"OK"</option>
                            <option value="watch">"Watch"</option>
                            <option value="exception">"Exception"</option>
                        </select>
                        <select
                            aria-label="STLoads visibility"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().stloads_state
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.stloads_state = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                }
                            }
                        >
                            <option value="">"STLoads"</option>
                            <option value="posted">"Posted"</option>
                            <option value="queued">"Queued"</option>
                            <option value="failed">"Failed"</option>
                            <option value="withdrawn">"Withdrawn"</option>
                        </select>
                        <select
                            aria-label="Sort tracking"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || tracking_sort_token(command_filters.get().sort.as_str())
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.sort = tracking_sort_token(&event_target_value(&event));
                                    command_filters.set(next.clone());
                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                }
                            }
                        >
                            <option value="updated_desc">"Updated newest"</option>
                            <option value="updated_asc">"Updated oldest"</option>
                            <option value="load_asc">"Load A-Z"</option>
                            <option value="load_desc">"Load Z-A"</option>
                            <option value="status_asc">"Status A-Z"</option>
                            <option value="status_desc">"Status Z-A"</option>
                            <option value="pickup_asc">"Pickup earliest"</option>
                            <option value="pickup_desc">"Pickup latest"</option>
                            <option value="delivery_asc">"Delivery earliest"</option>
                            <option value="delivery_desc">"Delivery latest"</option>
                            <option value="eta_asc">"ETA earliest"</option>
                            <option value="eta_desc">"ETA latest"</option>
                            <option value="eta_confidence_asc">"ETA confidence low"</option>
                            <option value="eta_confidence_desc">"ETA confidence high"</option>
                            <option value="next_check_call_asc">"Next call soonest"</option>
                            <option value="next_check_call_desc">"Next call latest"</option>
                            <option value="gps_status_asc">"GPS A-Z"</option>
                            <option value="gps_status_desc">"GPS Z-A"</option>
                            <option value="exception_asc">"Exception A-Z"</option>
                            <option value="exception_desc">"Exception Z-A"</option>
                            <option value="customer_asc">"Customer A-Z"</option>
                            <option value="customer_desc">"Customer Z-A"</option>
                            <option value="carrier_asc">"Carrier A-Z"</option>
                            <option value="carrier_desc">"Carrier Z-A"</option>
                            <option value="owner_asc">"Owner A-Z"</option>
                            <option value="owner_desc">"Owner Z-A"</option>
                        </select>
                        <button
                            type="button"
                            class="secondary-action"
                            on:click=move |_| refresh_key.update(|key| *key = key.saturating_add(1))
                        >
                            "Refresh"
                        </button>
                        <a
                            class="tracking-command-link"
                            class:disabled-action=move || !tracking_command_permissions(&permissions.get()).can_export
                            aria-disabled=move || (!tracking_command_permissions(&permissions.get()).can_export).to_string()
                            href=move || {
                                if tracking_command_permissions(&permissions.get()).can_export {
                                    tracking_export_route(&selected_view.get(), &custom_views.get(), &command_filters.get())
                                } else {
                                    "#".to_string()
                                }
                            }
                        >
                            "Export"
                        </a>
                        <a
                            class="tracking-command-link tracking-command-primary"
                            class:disabled-action=move || !tracking_command_permissions(&permissions.get()).can_create
                            aria-disabled=move || (!tracking_command_permissions(&permissions.get()).can_create).to_string()
                            href=move || {
                                if tracking_command_permissions(&permissions.get()).can_create {
                                    "/tasks?type=tracking_check".to_string()
                                } else {
                                    "#".to_string()
                                }
                            }
                        >
                            "Create Task"
                        </a>
                    </div>

                    <div class="tracking-filter-chip-row" aria-label="Active tracking filters">
                        {{
                        let chip_navigate = navigate.clone();
                        move || {
                            let chips = tracking_active_filter_chips(&command_filters.get());
                            if chips.is_empty() {
                                view! { <span class="tracking-filter-empty">"No filters"</span> }.into_view()
                            } else {
                                let navigate = chip_navigate.clone();
                                chips.into_iter().map(move |chip| {
                                    let chip_key = chip.key;
                                    let chip_label = chip.label;
                                    let chip_value = chip.value;
                                    let navigate = navigate.clone();
                                    view! {
                                        <button
                                            type="button"
                                            class="tracking-filter-chip"
                                            title="Clear filter"
                                            on:click=move |_| {
                                                let mut next = command_filters.get_untracked();
                                                tracking_clear_filter(&mut next, chip_key);
                                                command_filters.set(next.clone());
                                                navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                            }
                                        >
                                            <span>{chip_label}</span>
                                            <strong>{chip_value}</strong>
                                        </button>
                                    }
                                }).collect_view().into_view()
                            }
                        }
                        }}
                    </div>

                    <div class="tracking-saved-views" aria-label="Tracking saved views">
                        {TRACKING_BUILT_IN_VIEWS.iter().map(|saved_view| {
                            let view_id = saved_view.id.to_string();
                            let active_view_id = view_id.clone();
                            let click_view_id = view_id.clone();
                            let view_label = saved_view.label;
                            let navigate = navigate.clone();
                            view! {
                                <button
                                    type="button"
                                    class:active=move || selected_view.get() == active_view_id
                                    on:click=move |_| {
                                        selected_view.set(click_view_id.clone());
                                        write_tracking_selected_view(&selected_view_key.get_untracked(), &click_view_id);
                                        navigate(&tracking_page_url(&click_view_id, &command_filters.get_untracked()), Default::default());
                                    }
                                >
                                    {view_label}
                                </button>
                            }
                        }).collect_view()}
                        {{
                        let custom_view_navigate = navigate.clone();
                        move || custom_views.get().into_iter().map(|saved_view| {
                            let view_id = saved_view.id.clone();
                            let active_view_id = view_id.clone();
                            let click_view_id = view_id.clone();
                            let label = saved_view.label.clone();
                            let navigate = custom_view_navigate.clone();
                            view! {
                                <button
                                    type="button"
                                    class:active=move || selected_view.get() == active_view_id
                                    on:click=move |_| {
                                        selected_view.set(click_view_id.clone());
                                        write_tracking_selected_view(&selected_view_key.get_untracked(), &click_view_id);
                                        navigate(&tracking_page_url(&click_view_id, &command_filters.get_untracked()), Default::default());
                                    }
                                >
                                    {label.clone()}
                                </button>
                            }
                        }).collect_view()
                        }}
                        <label class="tracking-save-view">
                            <span>"Save view"</span>
                            <input
                                aria-label="Custom tracking view name"
                                prop:value=move || custom_view_name.get()
                                on:input=move |event| custom_view_name.set(event_target_value(&event))
                            />
                        </label>
                        <button
                            type="button"
                            class="tracking-save-view-button"
                            on:click=move |_| {
                                let label = custom_view_name.get_untracked();
                                let Some(next) = tracking_custom_view_from_label(&label, &selected_view.get_untracked()) else {
                                    return;
                                };
                                custom_views.update(|views| upsert_tracking_custom_view(views, next));
                                write_tracking_custom_views(&custom_views_key.get_untracked(), &custom_views.get_untracked());
                                custom_view_name.set(String::new());
                            }
                        >
                            "Save"
                        </button>
                    </div>

                    <div class="tracking-table-scroll">
                        <table class="tracking-table">
                            <thead>
                                <tr>
                                    <th>"Load"</th>
                                    <th>"Status"</th>
                                    <th>"Customer"</th>
                                    <th>"Carrier"</th>
                                    <th>"Driver"</th>
                                    <th>"Origin"</th>
                                    <th>"Destination"</th>
                                    <th>"Pickup"</th>
                                    <th>"Delivery"</th>
                                    <th>"Location"</th>
                                    <th>"Last Update"</th>
                                    <th>"ETA"</th>
                                    <th>"Confidence"</th>
                                    <th>"Next Call"</th>
                                    <th>"GPS"</th>
                                    <th>"Exception"</th>
                                    <th>"Temp"</th>
                                    <th>"Tracking"</th>
                                    <th>"Owner"</th>
                                    <th>"Updated By"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {{
                                let table_navigate = navigate.clone();
                                move || match tracking_state.get() {
                                    None => view! {
                                        <tr>
                                            <td colspan=TRACKING_COLUMNS.to_string() class="tracking-state-row">"Loading"</td>
                                        </tr>
                                    }.into_view(),
                                    Some(Err(message)) => view! {
                                        <tr>
                                            <td colspan=TRACKING_COLUMNS.to_string() class="tracking-state-row tracking-error-row">{message}</td>
                                        </tr>
                                    }.into_view(),
                                    Some(Ok(state)) if state.loads.is_empty() => view! {
                                        <tr>
                                            <td colspan=TRACKING_COLUMNS.to_string() class="tracking-state-row">"No records"</td>
                                        </tr>
                                    }.into_view(),
                                    Some(Ok(state)) => {
                                        let loads = state.loads;
                                        let selected_id = command_filters.get().selected_id;
                                        let table_navigate_for_rows = table_navigate.clone();
                                        loads.clone().into_iter().map(move |load| {
                                            let is_selected = load.id == selected_id;
                                            let row_loads = loads.clone();
                                            let row_id = load.id.clone();
                                            let select_id = row_id.clone();
                                            let key_id = row_id.clone();
                                            let clear_id = row_id.clone();
                                            let navigate = table_navigate_for_rows.clone();
                                            let key_navigate = navigate.clone();
                                            let clear_navigate = navigate.clone();
                                            tracking_row(
                                                load,
                                                is_selected,
                                                move || {
                                                    let mut next = command_filters.get_untracked();
                                                    next.selected_id = select_id.clone();
                                                    command_filters.set(next.clone());
                                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                                },
                                                move || {
                                                    let mut next = command_filters.get_untracked();
                                                    if next.selected_id == clear_id {
                                                        next.selected_id.clear();
                                                        command_filters.set(next.clone());
                                                        clear_navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                                    }
                                                },
                                                move |direction| {
                                                    let Some(next_id) = tracking_adjacent_selection_id(&row_loads, &key_id, direction) else {
                                                        return;
                                                    };
                                                    let mut next = command_filters.get_untracked();
                                                    next.selected_id = next_id;
                                                    command_filters.set(next.clone());
                                                    key_navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                                },
                                            )
                                        }).collect_view().into_view()
                                    },
                                }
                                }}
                            </tbody>
                        </table>
                    </div>
                    <div class="tracking-pager" aria-label="Tracking pagination">
                        <div>
                            {move || tracking_page_summary(&command_filters.get(), tracking_state.get().and_then(Result::ok))}
                        </div>
                        <div class="tracking-pager-controls">
                            <select
                                aria-label="Rows per page"
                                disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                                prop:value=move || tracking_limit_token(&command_filters.get().limit)
                                on:change={
                                    let navigate = navigate.clone();
                                    move |event| {
                                        let mut next = command_filters.get_untracked();
                                        next.limit = tracking_limit_token(&event_target_value(&event));
                                        next.cursor.clear();
                                        command_filters.set(next.clone());
                                        navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                    }
                                }
                            >
                                <option value="25">"25"</option>
                                <option value="50">"50"</option>
                                <option value="75">"75"</option>
                                <option value="100">"100"</option>
                            </select>
                            <button
                                type="button"
                                class="secondary-action"
                                disabled=move || !tracking_has_previous_page(&command_filters.get())
                                on:click={
                                    let navigate = navigate.clone();
                                    move |_| {
                                        let mut next = command_filters.get_untracked();
                                        next.cursor = tracking_previous_cursor(&next);
                                        command_filters.set(next.clone());
                                        navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                    }
                                }
                            >
                                "Previous"
                            </button>
                            <button
                                type="button"
                                class="secondary-action"
                                disabled=move || tracking_state.get().and_then(Result::ok).and_then(|state| state.next_cursor).is_none()
                                on:click={
                                    let navigate = navigate.clone();
                                    move |_| {
                                        let Some(state) = tracking_state.get().and_then(Result::ok) else {
                                            return;
                                        };
                                        let Some(next_cursor) = state.next_cursor else {
                                            return;
                                        };
                                        let mut next = command_filters.get_untracked();
                                        next.cursor = next_cursor.to_string();
                                        command_filters.set(next.clone());
                                        navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                    }
                                }
                            >
                                "Next"
                            </button>
                        </div>
                    </div>
                </section>

                <aside class="tracking-inspector" aria-label="Tracking inspector">
                    {move || {
                        let selected = tracking_state
                            .get()
                            .and_then(Result::ok)
                            .and_then(|state| tracking_selected_load(&state.loads, &command_filters.get().selected_id));
                        match selected {
                            Some(load) => tracking_inspector(load, tracking_command_permissions(&permissions.get())).into_view(),
                            None => view! {
                                <div class="inspector-header">
                                    <p class="eyebrow">"Inspector"</p>
                                    <h2>"No selection"</h2>
                                </div>
                                <p class="tracking-inspector-empty">"Select a tracking record."</p>
                            }.into_view(),
                        }
                    }}
                </aside>
            </section>
        </section>
    }
}

fn tracking_row(
    load: TrackingLoadRecord,
    is_selected: bool,
    on_select: impl Fn() + 'static,
    on_clear: impl Fn() + 'static,
    on_move: impl Fn(i32) + 'static,
) -> impl IntoView {
    let detail_href = format!("/loads/{}", urlencoding::encode(&load.id));
    let row_class = tracking_row_class(&load);
    let on_select = Rc::new(on_select);
    let on_clear = Rc::new(on_clear);
    let on_move = Rc::new(on_move);
    view! {
        <tr
            class=row_class
            class:tracking-row-selected=is_selected
            tabindex="0"
            aria-selected=is_selected.to_string()
            on:click={
                let on_select = on_select.clone();
                move |_| on_select()
            }
            on:keydown={
                let on_select = on_select.clone();
                let on_clear = on_clear.clone();
                let on_move = on_move.clone();
                move |event| {
                let key = event.key();
                if !tracking_keyboard_shortcut_allowed(&key, event_target_is_editable(&event)) {
                    return;
                }
                match key.as_str() {
                    "ArrowDown" => {
                        event.prevent_default();
                        on_move(1);
                    }
                    "ArrowUp" => {
                        event.prevent_default();
                        on_move(-1);
                    }
                    "Enter" => {
                        event.prevent_default();
                        on_select();
                    }
                    "Escape" => {
                        event.prevent_default();
                        on_clear();
                    }
                    _ => {}
                }
            }
            }
        >
            <td class="tracking-load-cell" data-label="Load">
                <a href=detail_href>{load.load_number}</a>
            </td>
            <td data-label="Status">{operator_text(Some(&load.status))}</td>
            <td data-label="Customer">{operator_text(load.customer.as_deref())}</td>
            <td data-label="Carrier">{operator_text(load.carrier.as_deref())}</td>
            <td data-label="Driver">{operator_text(load.driver_contact.as_deref())}</td>
            <td data-label="Origin">{operator_text(load.origin.as_deref())}</td>
            <td data-label="Destination">{operator_text(load.destination.as_deref())}</td>
            <td data-label="Pickup">{format_optional_timestamp(load.pickup_at.as_deref())}</td>
            <td data-label="Delivery">{format_optional_timestamp(load.delivery_at.as_deref())}</td>
            <td data-label="Location">{operator_text(load.current_location.as_deref())}</td>
            <td data-label="Last Update">{format_short_timestamp(&load.updated_at)}</td>
            <td data-label="ETA">{format_optional_timestamp(load.eta.as_deref())}</td>
            <td data-label="Confidence">{operator_text(load.eta_confidence.as_deref())}</td>
            <td data-label="Next Call">{format_optional_timestamp(load.next_check_call_due.as_deref())}</td>
            <td data-label="GPS">{operator_text(load.gps_status.as_deref())}</td>
            <td data-label="Exception">{tracking_exception_label(load.exception_state.as_deref())}</td>
            <td data-label="Temp">{operator_text(load.temperature_status.as_deref())}</td>
            <td data-label="Tracking">{tracking_state_label(load.tracking.as_deref())}</td>
            <td data-label="Owner">{operator_text(load.owner.as_deref())}</td>
            <td data-label="Updated By">{operator_text(load.last_updated_by.as_deref())}</td>
        </tr>
    }
}

fn tracking_inspector(
    load: TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> impl IntoView {
    let load_route = format!("/loads/{}", urlencoding::encode(&load.id));
    let task_route = format!(
        "/tasks?related_type=load&related={}",
        urlencoding::encode(&load.id)
    );
    let document_route = format!("/documents?load_id={}", urlencoding::encode(&load.id));
    let summary_rows = tracking_inspector_summary_rows(&load, permissions);
    let contact_rows = tracking_contact_rows(&load, permissions);
    let appointment_rows = tracking_appointment_detail_rows(&load);
    let current_location_rows = tracking_current_location_rows(&load, permissions);
    let document_rows = tracking_document_rows(&load, permissions);
    let related_task_rows = tracking_related_task_rows(&load, permissions);
    let related_task_create_route = tracking_related_task_create_route(&load, permissions);
    let audit_rows = tracking_audit_rows(&load, permissions);
    let gps_ping_rows = tracking_gps_ping_rows(&load, permissions);
    let check_call_rows = tracking_check_call_rows(&load, permissions);
    let customer_update_rows = tracking_customer_update_rows(&load, permissions);
    let eta_history_rows = tracking_eta_history_rows(&load, permissions);
    let timeline_rows = tracking_inspector_timeline_rows(&load);
    let action_links = tracking_inspector_action_links(&load);

    view! {
        <div class="inspector-header">
            <p class="eyebrow">"Inspector"</p>
            <h2>{load.load_number.clone()}</h2>
        </div>

        <section class="tracking-inspector-section">
            <h3>"Summary"</h3>
            <dl class="tracking-inspector-details">
                {summary_rows.into_iter().map(|row| view! {
                    <dt>{row.0}</dt>
                    <dd>{row.1}</dd>
                }).collect_view()}
            </dl>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Contacts"</h3>
            <div class="tracking-inspector-list">
                {contact_rows.into_iter().map(|row| view! {
                    <div class="tracking-inspector-list-row">
                        <span>{row.label}</span>
                        <strong>
                            {row.detail}
                            {row.action_route.map(|route| view! {
                                <a class="tracking-inline-link" href=route>" Contact"</a>
                            })}
                        </strong>
                    </div>
                }).collect_view()}
            </div>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Appointments"</h3>
            <dl class="tracking-inspector-details">
                {appointment_rows.into_iter().map(|row| view! {
                    <dt>{row.0}</dt>
                    <dd>{row.1}</dd>
                }).collect_view()}
            </dl>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Current Tracking"</h3>
            <dl class="tracking-inspector-details">
                {current_location_rows.into_iter().map(|row| view! {
                    <dt>{row.0}</dt>
                    <dd>{row.1}</dd>
                }).collect_view()}
                <dt>"ETA"</dt>
                <dd>{format_optional_timestamp(load.eta.as_deref())}</dd>
                <dt>"Confidence"</dt>
                <dd>{operator_text(load.eta_confidence.as_deref())}</dd>
                <dt>"GPS"</dt>
                <dd>{operator_text(load.gps_status.as_deref())}</dd>
                <dt>"Next Call"</dt>
                <dd>{format_optional_timestamp(load.next_check_call_due.as_deref())}</dd>
                <dt>"Tracking"</dt>
                <dd>{tracking_state_label(load.tracking.as_deref())}</dd>
                <dt>"Exception"</dt>
                <dd>{tracking_exception_label(load.exception_state.as_deref())}</dd>
                <dt>"Temp"</dt>
                <dd>{operator_text(load.temperature_status.as_deref())}</dd>
            </dl>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Documents"</h3>
            <div class="tracking-inspector-list">
                {if document_rows.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No tracking documents returned."</p> }.into_view()
                } else {
                    document_rows.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row">
                            <span>{row.label}</span>
                            <strong>
                                {row.detail}
                                {row.document_route.map(|route| view! {
                                    <a class="tracking-inline-link" href=route>" Document"</a>
                                })}
                                {row.tracking_event_route.map(|route| view! {
                                    <a class="tracking-inline-link" href=route>" Event"</a>
                                })}
                            </strong>
                        </div>
                    }).collect_view().into_view()
                }}
            </div>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Tasks"</h3>
            <div class="tracking-inspector-list">
                {if related_task_rows.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No open tracking tasks returned."</p> }.into_view()
                } else {
                    related_task_rows.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row">
                            <span>{row.label}</span>
                            <strong>
                                {row.detail}
                                {row.task_route.map(|route| view! {
                                    <a class="tracking-inline-link" href=route>" Task"</a>
                                })}
                            </strong>
                        </div>
                    }).collect_view().into_view()
                }}
            </div>
            {related_task_create_route.map(|route| view! {
                <div class="tracking-inspector-actions tracking-inspector-actions-compact">
                    <a href=route>"Create tracking task"</a>
                </div>
            })}
        </section>

        <section class="tracking-inspector-section">
            <h3>"Audit Trail"</h3>
            <div class="tracking-inspector-list">
                {if audit_rows.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No tracking audit events returned."</p> }.into_view()
                } else {
                    audit_rows.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row">
                            <span>{row.label}</span>
                            <strong>{row.detail}</strong>
                        </div>
                    }).collect_view().into_view()
                }}
            </div>
        </section>

        <section class="tracking-inspector-section">
            <h3>"GPS Pings"</h3>
            <div class="tracking-inspector-list">
                {if gps_ping_rows.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No GPS pings returned."</p> }.into_view()
                } else {
                    gps_ping_rows.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row" class:tracking-inspector-list-row-alert=row.flagged>
                            <span>{row.label}</span>
                            <strong>{row.detail}</strong>
                        </div>
                    }).collect_view().into_view()
                }}
            </div>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Check Calls"</h3>
            <div class="tracking-inspector-list">
                {if check_call_rows.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No check calls returned."</p> }.into_view()
                } else {
                    check_call_rows.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row">
                            <span>{row.label}</span>
                            <strong>{row.detail}</strong>
                        </div>
                    }).collect_view().into_view()
                }}
            </div>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Customer Updates"</h3>
            <div class="tracking-inspector-list">
                {if customer_update_rows.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No customer updates returned."</p> }.into_view()
                } else {
                    customer_update_rows.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row">
                            <span>{row.label}</span>
                            <strong>
                                {row.detail}
                                {row.tracking_event_route.map(|route| view! {
                                    <a class="tracking-inline-link" href=route>" Tracking event"</a>
                                })}
                            </strong>
                        </div>
                    }).collect_view().into_view()
                }}
            </div>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Route Timeline"</h3>
            <div class="tracking-inspector-list">
                {if timeline_rows.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No timeline records returned."</p> }.into_view()
                } else {
                    timeline_rows.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row">
                            <span>{row.0}</span>
                            <strong>{row.1}</strong>
                        </div>
                    }).collect_view().into_view()
                }}
            </div>
        </section>

        <section class="tracking-inspector-section">
            <h3>"ETA History"</h3>
            <div class="tracking-inspector-list">
                {if eta_history_rows.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No ETA history returned."</p> }.into_view()
                } else {
                    eta_history_rows.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row" class:tracking-inspector-list-row-large-shift=row.large_shift>
                            <span>{row.label}</span>
                            <strong>{row.detail}</strong>
                        </div>
                    }).collect_view().into_view()
                }}
            </div>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Related Work"</h3>
            <div class="tracking-inspector-actions">
                <a href=load_route>"Load details"</a>
                <a href=task_route>"Related tasks"</a>
                <a href=document_route>"Documents"</a>
            </div>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Actions"</h3>
            <div class="tracking-inspector-actions">
                {action_links.into_iter().map(|link| view! {
                    <a href=link.1>{link.0}</a>
                }).collect_view()}
            </div>
        </section>
    }
}

async fn load_tracking_table(
    selected_view: &str,
    custom_views: &[TrackingCustomView],
    filters: &TrackingCommandFilters,
) -> Result<TrackingTableState, String> {
    let route = tracking_view_data_route(selected_view, custom_views, filters);
    let response = Request::get(&route)
        .send()
        .await
        .map_err(|_| "Tracking unavailable".to_string())?;

    if response.status() == 401 {
        return Err("Sign in required".to_string());
    }

    if response.status() == 403 {
        return Err("Permission required".to_string());
    }

    if response.status() == 503 {
        return Err("Database unavailable".to_string());
    }

    if !response.ok() {
        return Err("Tracking unavailable".to_string());
    }

    let response = response
        .json::<TrackingLoadListResponse>()
        .await
        .map_err(|_| "Tracking unavailable".to_string())?;

    Ok(TrackingTableState {
        loads: response.loads,
        next_cursor: response.next_cursor,
    })
}

fn operator_text(value: Option<&str>) -> String {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("-")
        .to_string()
}

fn tracking_lane(origin: Option<&str>, destination: Option<&str>) -> String {
    let origin = operator_text(origin);
    let destination = operator_text(destination);

    if origin == "-" && destination == "-" {
        "-".to_string()
    } else {
        format!("{origin} -> {destination}")
    }
}

fn tracking_view_route(selected_view: &str, custom_views: &[TrackingCustomView]) -> String {
    tracking_view_data_route(
        selected_view,
        custom_views,
        &TrackingCommandFilters::default(),
    )
}

fn tracking_view_data_route(
    selected_view: &str,
    custom_views: &[TrackingCustomView],
    filters: &TrackingCommandFilters,
) -> String {
    let selected_view = tracking_normalized_view_id(Some(selected_view));
    let built_in_id = tracking_view_base_id(&selected_view, custom_views);
    let query = TRACKING_BUILT_IN_VIEWS
        .iter()
        .find(|view| view.id == built_in_id)
        .map(|view| view.query)
        .unwrap_or(TRACKING_BUILT_IN_VIEWS[0].query);
    let mut pairs = query_pairs_from_string(query);

    upsert_query_pair(
        &mut pairs,
        "q",
        &tracking_backend_search_value(&filters.query),
    );
    upsert_query_pair(&mut pairs, "status", &filters.status);
    upsert_query_pair(&mut pairs, "date_range", &filters.date_range);
    upsert_query_pair(&mut pairs, "customer", &filters.customer);
    upsert_query_pair(&mut pairs, "carrier", &filters.carrier);
    upsert_query_pair(&mut pairs, "owner", &filters.owner);
    upsert_query_pair(&mut pairs, "stloads_state", &filters.stloads_state);
    if let Some(tracking_state) = tracking_state_filter(filters) {
        upsert_query_pair(&mut pairs, "tracking_state", &tracking_state);
    }
    upsert_query_pair(&mut pairs, "sort", &tracking_sort_token(&filters.sort));
    upsert_query_pair(&mut pairs, "limit", &tracking_limit_token(&filters.limit));
    upsert_query_pair(
        &mut pairs,
        "cursor",
        &tracking_cursor_token(&filters.cursor),
    );

    format!("/api/loadboard/loads?{}", serialize_query_pairs(&pairs))
}

fn tracking_export_route(
    selected_view: &str,
    custom_views: &[TrackingCustomView],
    filters: &TrackingCommandFilters,
) -> String {
    tracking_view_data_route(selected_view, custom_views, filters).replacen(
        "/api/loadboard/loads?",
        "/api/loadboard/loads/export?",
        1,
    )
}

fn tracking_backend_search_value(value: &str) -> String {
    let value = value.trim();
    if value.chars().count() >= 2 {
        value.to_string()
    } else {
        String::new()
    }
}

fn tracking_view_base_id(selected_view: &str, custom_views: &[TrackingCustomView]) -> String {
    if TRACKING_BUILT_IN_VIEWS
        .iter()
        .any(|view| view.id == selected_view)
    {
        return selected_view.to_string();
    }

    custom_views
        .iter()
        .find(|view| view.id == selected_view)
        .map(|view| tracking_normalized_view_id(Some(&view.base_view_id)))
        .unwrap_or_else(|| TRACKING_DEFAULT_VIEW.to_string())
}

fn tracking_normalized_view_id(value: Option<&str>) -> String {
    let value = value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(TRACKING_DEFAULT_VIEW);

    let known =
        TRACKING_BUILT_IN_VIEWS.iter().any(|view| view.id == value) || value.starts_with("custom_");

    if known {
        value.to_string()
    } else {
        TRACKING_DEFAULT_VIEW.to_string()
    }
}

fn tracking_custom_view_from_label(label: &str, selected_view: &str) -> Option<TrackingCustomView> {
    let label = label.trim();
    if label.is_empty() {
        return None;
    }

    let label = label.chars().take(40).collect::<String>();
    let slug = label
        .chars()
        .filter_map(|character| {
            if character.is_ascii_alphanumeric() {
                Some(character.to_ascii_lowercase())
            } else if character.is_whitespace() || matches!(character, '-' | '_') {
                Some('_')
            } else {
                None
            }
        })
        .collect::<String>()
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_");

    if slug.is_empty() {
        return None;
    }

    Some(TrackingCustomView {
        id: format!("custom_{slug}"),
        label,
        base_view_id: tracking_normalized_view_id(Some(selected_view)),
    })
}

fn tracking_filters_from_query_string(query: &str) -> TrackingCommandFilters {
    TrackingCommandFilters {
        query: query_value(query, "q"),
        status: query_value(query, "status"),
        date_range: query_value(query, "date_range"),
        customer: query_value(query, "customer"),
        carrier: query_value(query, "carrier"),
        driver: query_value(query, "driver"),
        owner: query_value(query, "owner"),
        mode: query_value(query, "mode"),
        pickup_window: query_value(query, "pickup_window"),
        delivery_window: query_value(query, "delivery_window"),
        last_update_age: query_value(query, "last_update_age"),
        eta_risk: query_value(query, "eta_risk"),
        gps_status: query_value(query, "gps_status"),
        exception: query_value(query, "exception"),
        temperature_state: query_value(query, "temperature_state"),
        stloads_state: query_value(query, "stloads_state"),
        sort: tracking_sort_token(&query_value(query, "sort")),
        limit: tracking_limit_token(&query_value(query, "limit")),
        cursor: tracking_cursor_token(&query_value(query, "cursor")),
        selected_id: query_value(query, "selected_id"),
    }
}

fn tracking_view_from_query_string(query: &str) -> Option<String> {
    let value = query_value(query, "view");
    (!value.is_empty()).then(|| tracking_normalized_view_id(Some(&value)))
}

fn tracking_page_url(selected_view: &str, filters: &TrackingCommandFilters) -> String {
    let mut pairs = Vec::<(String, String)>::new();
    let view = tracking_normalized_view_id(Some(selected_view));
    if view != TRACKING_DEFAULT_VIEW {
        pairs.push(("view".to_string(), view));
    }
    upsert_query_pair(&mut pairs, "q", &filters.query);
    upsert_query_pair(&mut pairs, "status", &filters.status);
    upsert_query_pair(&mut pairs, "date_range", &filters.date_range);
    upsert_query_pair(&mut pairs, "customer", &filters.customer);
    upsert_query_pair(&mut pairs, "carrier", &filters.carrier);
    upsert_query_pair(&mut pairs, "driver", &filters.driver);
    upsert_query_pair(&mut pairs, "owner", &filters.owner);
    upsert_query_pair(&mut pairs, "mode", &filters.mode);
    upsert_query_pair(&mut pairs, "pickup_window", &filters.pickup_window);
    upsert_query_pair(&mut pairs, "delivery_window", &filters.delivery_window);
    upsert_query_pair(&mut pairs, "last_update_age", &filters.last_update_age);
    upsert_query_pair(&mut pairs, "eta_risk", &filters.eta_risk);
    upsert_query_pair(&mut pairs, "gps_status", &filters.gps_status);
    upsert_query_pair(&mut pairs, "exception", &filters.exception);
    upsert_query_pair(&mut pairs, "temperature_state", &filters.temperature_state);
    upsert_query_pair(&mut pairs, "stloads_state", &filters.stloads_state);
    if tracking_sort_token(&filters.sort) != "updated_desc" {
        upsert_query_pair(&mut pairs, "sort", &tracking_sort_token(&filters.sort));
    }
    if tracking_limit_token(&filters.limit) != "50" {
        upsert_query_pair(&mut pairs, "limit", &tracking_limit_token(&filters.limit));
    }
    upsert_query_pair(
        &mut pairs,
        "cursor",
        &tracking_cursor_token(&filters.cursor),
    );
    upsert_query_pair(&mut pairs, "selected_id", &filters.selected_id);

    if pairs.is_empty() {
        "/tracking".to_string()
    } else {
        format!("/tracking?{}", serialize_query_pairs(&pairs))
    }
}

fn tracking_limit_token(value: &str) -> String {
    match value.trim().parse::<usize>().unwrap_or(50).clamp(1, 100) {
        1..=25 => "25",
        26..=50 => "50",
        51..=75 => "75",
        _ => "100",
    }
    .to_string()
}

fn tracking_cursor_token(value: &str) -> String {
    let cursor = value.trim().parse::<usize>().unwrap_or(0).min(5000);
    if cursor == 0 {
        String::new()
    } else {
        cursor.to_string()
    }
}

fn tracking_cursor_value(filters: &TrackingCommandFilters) -> usize {
    filters
        .cursor
        .trim()
        .parse::<usize>()
        .unwrap_or(0)
        .min(5000)
}

fn tracking_limit_value(filters: &TrackingCommandFilters) -> usize {
    tracking_limit_token(&filters.limit)
        .parse::<usize>()
        .unwrap_or(50)
}

fn tracking_has_previous_page(filters: &TrackingCommandFilters) -> bool {
    tracking_cursor_value(filters) > 0
}

fn tracking_previous_cursor(filters: &TrackingCommandFilters) -> String {
    tracking_cursor_value(filters)
        .saturating_sub(tracking_limit_value(filters))
        .to_string()
}

fn tracking_page_summary(
    filters: &TrackingCommandFilters,
    state: Option<TrackingTableState>,
) -> String {
    let cursor = tracking_cursor_value(filters);
    let limit = tracking_limit_value(filters);
    match state {
        Some(state) => {
            let start = if state.loads.is_empty() {
                0
            } else {
                cursor + 1
            };
            let end = cursor + state.loads.len();
            let suffix = if state.next_cursor.is_some() {
                "more available"
            } else {
                "end"
            };
            format!("{start}-{end} of {suffix} | {limit} rows")
        }
        None => format!("Loading | {limit} rows"),
    }
}

fn tracking_sort_token(value: &str) -> String {
    match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "load_asc" => "load_asc",
        "load_desc" => "load_desc",
        "status_asc" => "status_asc",
        "status_desc" => "status_desc",
        "pickup_asc" => "pickup_asc",
        "pickup_desc" => "pickup_desc",
        "delivery_asc" => "delivery_asc",
        "delivery_desc" => "delivery_desc",
        "updated_asc" => "updated_asc",
        "updated_desc" => "updated_desc",
        "eta_asc" => "eta_asc",
        "eta_desc" => "eta_desc",
        "eta_confidence_asc" => "eta_confidence_asc",
        "eta_confidence_desc" => "eta_confidence_desc",
        "next_check_call_asc" => "next_check_call_asc",
        "next_check_call_desc" => "next_check_call_desc",
        "gps_status_asc" => "gps_status_asc",
        "gps_status_desc" => "gps_status_desc",
        "exception_asc" => "exception_asc",
        "exception_desc" => "exception_desc",
        "customer_asc" => "customer_asc",
        "customer_desc" => "customer_desc",
        "carrier_asc" => "carrier_asc",
        "carrier_desc" => "carrier_desc",
        "owner_asc" => "owner_asc",
        "owner_desc" => "owner_desc",
        _ => "updated_desc",
    }
    .to_string()
}

fn tracking_state_filter(filters: &TrackingCommandFilters) -> Option<String> {
    [
        filters.gps_status.as_str(),
        filters.eta_risk.as_str(),
        filters.exception.as_str(),
        filters.last_update_age.as_str(),
    ]
    .into_iter()
    .find_map(|value| match value {
        "missing" => Some("no_gps".to_string()),
        "late_pickup" => Some("late_pickup".to_string()),
        "late_delivery" => Some("late_delivery".to_string()),
        "low_confidence" => Some("eta_risk".to_string()),
        "open" | "escalated" | "late_risk" => Some(value.to_string()),
        "stale" | "stale_2h" | "stale_4h" | "stale_8h" => Some("stale".to_string()),
        _ => None,
    })
}

fn tracking_active_filter_chips(filters: &TrackingCommandFilters) -> Vec<TrackingFilterChip> {
    let mut chips = Vec::new();
    push_tracking_filter_chip(&mut chips, "q", "Search", &filters.query);
    push_tracking_filter_chip(&mut chips, "status", "Status", &filters.status);
    push_tracking_filter_chip(&mut chips, "date_range", "Date", &filters.date_range);
    push_tracking_filter_chip(&mut chips, "customer", "Customer", &filters.customer);
    push_tracking_filter_chip(&mut chips, "carrier", "Carrier", &filters.carrier);
    push_tracking_filter_chip(&mut chips, "driver", "Driver", &filters.driver);
    push_tracking_filter_chip(&mut chips, "owner", "Owner", &filters.owner);
    push_tracking_filter_chip(&mut chips, "mode", "Mode", &filters.mode);
    push_tracking_filter_chip(
        &mut chips,
        "pickup_window",
        "Pickup",
        &filters.pickup_window,
    );
    push_tracking_filter_chip(
        &mut chips,
        "delivery_window",
        "Delivery",
        &filters.delivery_window,
    );
    push_tracking_filter_chip(
        &mut chips,
        "last_update_age",
        "Updated",
        &filters.last_update_age,
    );
    push_tracking_filter_chip(&mut chips, "eta_risk", "ETA", &filters.eta_risk);
    push_tracking_filter_chip(&mut chips, "gps_status", "GPS", &filters.gps_status);
    push_tracking_filter_chip(&mut chips, "exception", "Exception", &filters.exception);
    push_tracking_filter_chip(
        &mut chips,
        "temperature_state",
        "Temp",
        &filters.temperature_state,
    );
    push_tracking_filter_chip(
        &mut chips,
        "stloads_state",
        "STLoads",
        &filters.stloads_state,
    );
    if tracking_sort_token(&filters.sort) != "updated_desc" {
        push_tracking_filter_chip(
            &mut chips,
            "sort",
            "Sort",
            &tracking_sort_token(&filters.sort),
        );
    }
    chips
}

fn push_tracking_filter_chip(
    chips: &mut Vec<TrackingFilterChip>,
    key: &'static str,
    label: &'static str,
    value: &str,
) {
    let value = value.trim();
    if !value.is_empty() {
        chips.push(TrackingFilterChip {
            key,
            label,
            value: tracking_filter_value_label(value),
        });
    }
}

fn tracking_filter_value_label(value: &str) -> String {
    value
        .split('_')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn tracking_clear_filter(filters: &mut TrackingCommandFilters, key: &str) {
    match key {
        "q" => filters.query.clear(),
        "status" => filters.status.clear(),
        "date_range" => filters.date_range.clear(),
        "customer" => filters.customer.clear(),
        "carrier" => filters.carrier.clear(),
        "driver" => filters.driver.clear(),
        "owner" => filters.owner.clear(),
        "mode" => filters.mode.clear(),
        "pickup_window" => filters.pickup_window.clear(),
        "delivery_window" => filters.delivery_window.clear(),
        "last_update_age" => filters.last_update_age.clear(),
        "eta_risk" => filters.eta_risk.clear(),
        "gps_status" => filters.gps_status.clear(),
        "exception" => filters.exception.clear(),
        "temperature_state" => filters.temperature_state.clear(),
        "stloads_state" => filters.stloads_state.clear(),
        "sort" => filters.sort.clear(),
        _ => {}
    }
}

fn query_pairs_from_string(query: &str) -> Vec<(String, String)> {
    let query = query.trim().trim_start_matches('?');
    if query.is_empty() {
        return Vec::new();
    }

    query
        .split('&')
        .filter_map(|pair| {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            let key = decode_query_value(key);
            if key.is_empty() {
                None
            } else {
                Some((key, decode_query_value(value)))
            }
        })
        .collect()
}

fn query_value(query: &str, key: &str) -> String {
    query_pairs_from_string(query)
        .into_iter()
        .find(|(candidate, _)| candidate == key)
        .map(|(_, value)| value)
        .unwrap_or_default()
}

fn upsert_query_pair(pairs: &mut Vec<(String, String)>, key: &str, value: &str) {
    let value = value.trim();
    if let Some((_, existing_value)) = pairs.iter_mut().find(|(candidate, _)| candidate == key) {
        if value.is_empty() {
            pairs.retain(|(candidate, _)| candidate != key);
        } else {
            *existing_value = value.to_string();
        }
    } else if !value.is_empty() {
        pairs.push((key.to_string(), value.to_string()));
    }
}

fn serialize_query_pairs(pairs: &[(String, String)]) -> String {
    pairs
        .iter()
        .map(|(key, value)| {
            format!(
                "{}={}",
                urlencoding::encode(key),
                urlencoding::encode(value)
            )
        })
        .collect::<Vec<_>>()
        .join("&")
}

fn decode_query_value(value: &str) -> String {
    urlencoding::decode(value)
        .map(|value| value.into_owned())
        .unwrap_or_else(|_| value.to_string())
}

fn tracking_command_permissions(permissions: &[String]) -> TrackingCommandPermissions {
    TrackingCommandPermissions {
        can_filter: has_tracking_permission(permissions, "loads.read")
            || has_tracking_permission(permissions, "search.loads")
            || has_tracking_permission(permissions, "search.read")
            || has_tracking_permission(permissions, "loads.admin")
            || has_tracking_permission(permissions, "search.admin"),
        can_export: has_tracking_permission(permissions, "loads.export")
            || has_tracking_permission(permissions, "search.export")
            || has_tracking_permission(permissions, "loads.admin")
            || has_tracking_permission(permissions, "search.admin"),
        can_create: has_tracking_permission(permissions, "tasks.create")
            || has_tracking_permission(permissions, "tasks.admin")
            || has_tracking_permission(permissions, "search.admin"),
        can_view_contact: has_tracking_permission(permissions, "loads.contact")
            || has_tracking_permission(permissions, "loads.admin")
            || has_tracking_permission(permissions, "search.admin"),
        can_view_precise_location: has_tracking_permission(permissions, "loads.location.precise")
            || has_tracking_permission(permissions, "loads.admin")
            || has_tracking_permission(permissions, "search.admin"),
        can_view_customer_notes: has_tracking_permission(permissions, "loads.customer_notes")
            || has_tracking_permission(permissions, "loads.admin")
            || has_tracking_permission(permissions, "search.admin"),
        can_view_documents: has_tracking_permission(permissions, "search.documents")
            || has_tracking_permission(permissions, "loads.documents")
            || has_tracking_permission(permissions, "loads.admin")
            || has_tracking_permission(permissions, "search.admin"),
        can_view_sensitive_audit: has_tracking_permission(permissions, "loads.admin")
            || has_tracking_permission(permissions, "search.admin"),
        can_update_tracking: has_tracking_permission(permissions, "loads.tracking")
            || has_tracking_permission(permissions, "loads.admin")
            || has_tracking_permission(permissions, "search.admin"),
    }
}

fn has_tracking_permission(permissions: &[String], permission: &str) -> bool {
    permissions.iter().any(|candidate| candidate == permission)
}

fn upsert_tracking_custom_view(views: &mut Vec<TrackingCustomView>, next: TrackingCustomView) {
    views.retain(|view| view.id != next.id);
    views.insert(0, next);
    views.truncate(TRACKING_CUSTOM_VIEW_LIMIT);
}

fn tracking_storage_user(user_email: Option<&str>) -> String {
    user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "workspace".to_string())
}

fn tracking_selected_view_storage_key(user_email: Option<&str>) -> String {
    format!(
        "sabertms.tracking.selected-view.{}",
        tracking_storage_user(user_email)
    )
}

fn tracking_custom_views_storage_key(user_email: Option<&str>) -> String {
    format!(
        "sabertms.tracking.custom-views.{}",
        tracking_storage_user(user_email)
    )
}

#[cfg(target_arch = "wasm32")]
fn read_tracking_selected_view(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_tracking_selected_view(_key: &str) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_tracking_selected_view(key: &str, view_id: &str) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, view_id);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_tracking_selected_view(_key: &str, _view_id: &str) {}

#[cfg(target_arch = "wasm32")]
fn read_tracking_custom_views(key: &str) -> Vec<TrackingCustomView> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
        .and_then(|value| serde_json::from_str::<Vec<TrackingCustomView>>(&value).ok())
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
fn read_tracking_custom_views(_key: &str) -> Vec<TrackingCustomView> {
    Vec::new()
}

#[cfg(target_arch = "wasm32")]
fn write_tracking_custom_views(key: &str, views: &[TrackingCustomView]) {
    let Ok(value) = serde_json::to_string(views) else {
        return;
    };
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, &value);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_tracking_custom_views(_key: &str, _views: &[TrackingCustomView]) {}

fn tracking_state_label(value: Option<&str>) -> String {
    let value = operator_text(value);
    match value.to_ascii_lowercase().replace(['_', '-'], " ").as_str() {
        "missing" => "Missing".to_string(),
        "stale" => "Stale".to_string(),
        "current" => "Current".to_string(),
        "tracking gap" => "Tracking gap".to_string(),
        _ => value,
    }
}

fn tracking_selected_load(
    loads: &[TrackingLoadRecord],
    selected_id: &str,
) -> Option<TrackingLoadRecord> {
    let selected_id = selected_id.trim();
    if selected_id.is_empty() {
        return None;
    }

    loads.iter().find(|load| load.id == selected_id).cloned()
}

fn tracking_inspector_timeline_rows(load: &TrackingLoadRecord) -> Vec<(String, String)> {
    if !load.route_timeline.is_empty() {
        let mut timeline = load.route_timeline.clone();
        timeline.sort_by(|left, right| {
            left.timestamp
                .cmp(&right.timestamp)
                .then_with(|| left.stop_sequence.cmp(&right.stop_sequence))
                .then_with(|| left.label.cmp(&right.label))
        });

        return timeline
            .into_iter()
            .filter_map(tracking_timeline_event_row)
            .collect();
    }

    let rows = [
        (
            "Pickup",
            format_optional_timestamp(load.pickup_at.as_deref()),
        ),
        ("Current", operator_text(load.current_location.as_deref())),
        ("ETA", format_optional_timestamp(load.eta.as_deref())),
        (
            "Delivery",
            format_optional_timestamp(load.delivery_at.as_deref()),
        ),
        ("Last update", format_short_timestamp(&load.updated_at)),
    ];

    rows.into_iter()
        .filter(|(_, value)| value != "-")
        .map(|(label, value)| (label.to_string(), value))
        .collect()
}

fn tracking_timeline_event_row(event: TrackingTimelineEvent) -> Option<(String, String)> {
    let timestamp = format_optional_timestamp(Some(&event.timestamp));
    if timestamp == "-" {
        return None;
    }

    let label = operator_text(Some(&event.label));
    if label == "-" {
        return None;
    }

    let label = event
        .stop_sequence
        .map(|stop| format!("Stop {stop} - {label}"))
        .unwrap_or(label);
    let detail = [
        Some(timestamp),
        normalized_timeline_detail(event.location.as_deref()),
        normalized_timeline_detail(event.actor.as_deref()),
        normalized_timeline_detail(event.source.as_deref()),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" | ");

    Some((label, detail))
}

fn normalized_timeline_detail(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn tracking_appointment_detail_rows(load: &TrackingLoadRecord) -> Vec<(String, String)> {
    vec![
        (
            "Pickup window".to_string(),
            tracking_appointment_window(
                load.pickup_window_start
                    .as_deref()
                    .or(load.pickup_at.as_deref()),
                load.pickup_window_end.as_deref(),
                load.appointment_timezone.as_deref(),
            ),
        ),
        (
            "Delivery window".to_string(),
            tracking_appointment_window(
                load.delivery_window_start
                    .as_deref()
                    .or(load.delivery_at.as_deref()),
                load.delivery_window_end.as_deref(),
                load.appointment_timezone.as_deref(),
            ),
        ),
        (
            "Appointment".to_string(),
            operator_text(load.appointment_state.as_deref()),
        ),
        (
            "Pickup arrival".to_string(),
            operator_text(load.pickup_arrival_status.as_deref()),
        ),
        (
            "Pickup departure".to_string(),
            operator_text(load.pickup_departure_status.as_deref()),
        ),
        (
            "Delivery arrival".to_string(),
            operator_text(load.delivery_arrival_status.as_deref()),
        ),
        (
            "Delivery departure".to_string(),
            operator_text(load.delivery_departure_status.as_deref()),
        ),
        (
            "Risk".to_string(),
            operator_text(load.appointment_risk.as_deref()),
        ),
        (
            "Missed reason".to_string(),
            operator_text(load.missed_appointment_reason.as_deref()),
        ),
    ]
    .into_iter()
    .map(|(label, value)| {
        if matches!(label.as_str(), "Pickup window" | "Delivery window") && value == "-" {
            (label, "Missing".to_string())
        } else {
            (label, value)
        }
    })
    .collect()
}

fn tracking_appointment_window(
    start: Option<&str>,
    end: Option<&str>,
    timezone: Option<&str>,
) -> String {
    let start = format_optional_timestamp(start);
    if start == "-" {
        return "-".to_string();
    }

    let timezone = normalized_timeline_detail(timezone);
    let end = format_optional_timestamp(end);
    let mut value = if end == "-" {
        start
    } else {
        format!("{start} to {end}")
    };

    if let Some(timezone) = timezone {
        value.push(' ');
        value.push_str(&timezone);
    }

    value
}

fn tracking_current_location_rows(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Vec<(String, String)> {
    vec![
        ("Location".to_string(), tracking_location_display(load)),
        (
            "Coordinates".to_string(),
            tracking_coordinates_display(load, permissions),
        ),
        (
            "Source".to_string(),
            operator_text(load.current_location_source.as_deref()),
        ),
        (
            "Timestamp".to_string(),
            format_optional_timestamp(load.current_location_at.as_deref()),
        ),
        (
            "Freshness".to_string(),
            tracking_location_signal(load.current_location_freshness.as_deref()),
        ),
        (
            "Confidence".to_string(),
            tracking_location_signal(load.current_location_confidence.as_deref()),
        ),
        (
            "Service".to_string(),
            tracking_location_signal(load.location_service_state.as_deref()),
        ),
    ]
}

fn tracking_location_display(load: &TrackingLoadRecord) -> String {
    let city_state = match (
        normalized_timeline_detail(load.current_location_city.as_deref()),
        normalized_timeline_detail(load.current_location_state.as_deref()),
    ) {
        (Some(city), Some(state)) => Some(format!("{city}, {state}")),
        (Some(city), None) => Some(city),
        (None, Some(state)) => Some(state),
        (None, None) => None,
    };

    city_state
        .or_else(|| normalized_timeline_detail(load.current_location.as_deref()))
        .unwrap_or_else(|| "Missing".to_string())
}

fn tracking_coordinates_display(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> String {
    let latitude = normalized_timeline_detail(load.current_location_latitude.as_deref());
    let longitude = normalized_timeline_detail(load.current_location_longitude.as_deref());

    match (latitude, longitude) {
        (Some(latitude), Some(longitude)) if permissions.can_view_precise_location => {
            format!("{latitude}, {longitude}")
        }
        (Some(_), Some(_)) => "Restricted".to_string(),
        _ => "-".to_string(),
    }
}

fn tracking_location_signal(value: Option<&str>) -> String {
    let value = operator_text(value);
    if value == "-" {
        return value;
    }

    let mut chars = value.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
        None => value,
    }
}

fn tracking_eta_history_rows(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Vec<TrackingEtaHistoryRow> {
    let mut history = load.eta_history.clone();
    history.sort_by(|left, right| {
        left.timestamp
            .cmp(&right.timestamp)
            .then_with(|| left.eta.cmp(&right.eta))
    });

    history
        .into_iter()
        .filter_map(|event| tracking_eta_history_row(event, permissions))
        .collect()
}

fn tracking_eta_history_row(
    event: TrackingEtaHistoryEvent,
    permissions: TrackingCommandPermissions,
) -> Option<TrackingEtaHistoryRow> {
    let label = format_optional_timestamp(Some(&event.timestamp));
    let eta = format_optional_timestamp(Some(&event.eta));
    if label == "-" || eta == "-" {
        return None;
    }

    let mut parts = vec![format!("ETA {eta}")];
    let previous = format_optional_timestamp(event.previous_eta.as_deref());
    if previous != "-" {
        parts.push(format!("was {previous}"));
    }

    for value in [
        event.actor.as_deref(),
        event.source.as_deref(),
        event.confidence.as_deref(),
        event.reason.as_deref(),
    ] {
        if let Some(value) = normalized_timeline_detail(value) {
            parts.push(value);
        }
    }

    if event.customer_visible.unwrap_or(false) || event.customer_note.as_deref().is_some() {
        if permissions.can_view_customer_notes {
            if let Some(note) = normalized_timeline_detail(event.customer_note.as_deref()) {
                parts.push(note);
            }
        } else {
            parts.push("Customer note restricted".to_string());
        }
    }

    Some(TrackingEtaHistoryRow {
        label,
        detail: parts.join(" | "),
        large_shift: event
            .shift_minutes
            .map(|minutes| minutes.abs() >= 60)
            .unwrap_or(false),
    })
}

fn tracking_gps_ping_rows(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Vec<TrackingGpsPingRow> {
    let mut pings = load.gps_pings.clone();
    pings.sort_by(|left, right| {
        right
            .timestamp
            .cmp(&left.timestamp)
            .then_with(|| right.source.cmp(&left.source))
    });

    pings
        .into_iter()
        .filter_map(|ping| tracking_gps_ping_row(ping, permissions))
        .collect()
}

fn tracking_gps_ping_row(
    ping: TrackingGpsPing,
    permissions: TrackingCommandPermissions,
) -> Option<TrackingGpsPingRow> {
    let label = format_optional_timestamp(Some(&ping.timestamp));
    if label == "-" {
        return None;
    }

    let mut parts = Vec::new();
    if let Some(source) = normalized_timeline_detail(ping.source.as_deref()) {
        parts.push(source);
    }
    if let Some(coordinates) = tracking_gps_coordinates_display(
        ping.latitude.as_deref(),
        ping.longitude.as_deref(),
        permissions,
    ) {
        parts.push(coordinates);
    }

    for value in [
        ping.freshness.as_deref(),
        ping.status.as_deref(),
        ping.movement_state.as_deref(),
    ] {
        if let Some(value) = normalized_timeline_detail(value) {
            parts.push(tracking_location_signal(Some(&value)));
        }
    }

    if let Some(audit_id) = normalized_timeline_detail(ping.audit_id.as_deref()) {
        parts.push(format!("Audit {audit_id}"));
    }

    Some(TrackingGpsPingRow {
        label,
        detail: if parts.is_empty() {
            "GPS ping received".to_string()
        } else {
            parts.join(" | ")
        },
        flagged: tracking_gps_ping_is_flagged(&ping),
    })
}

fn tracking_gps_coordinates_display(
    latitude: Option<&str>,
    longitude: Option<&str>,
    permissions: TrackingCommandPermissions,
) -> Option<String> {
    let latitude = normalized_timeline_detail(latitude);
    let longitude = normalized_timeline_detail(longitude);

    match (latitude, longitude) {
        (Some(latitude), Some(longitude)) if permissions.can_view_precise_location => {
            Some(format!("{latitude}, {longitude}"))
        }
        (Some(_), Some(_)) => Some("Coordinates restricted".to_string()),
        _ => None,
    }
}

fn tracking_gps_ping_is_flagged(ping: &TrackingGpsPing) -> bool {
    [
        ping.freshness.as_deref(),
        ping.status.as_deref(),
        ping.movement_state.as_deref(),
    ]
    .into_iter()
    .flatten()
    .map(str::to_ascii_lowercase)
    .any(|value| {
        value.contains("stale")
            || value.contains("offline")
            || value.contains("expired")
            || value.contains("failed")
            || value.contains("invalid")
            || value.contains("missing")
            || value.contains("impossible")
    })
}

fn tracking_check_call_rows(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Vec<TrackingCheckCallRow> {
    let mut calls = load.check_calls.clone();
    calls.sort_by(|left, right| {
        right
            .timestamp
            .cmp(&left.timestamp)
            .then_with(|| right.contact_result.cmp(&left.contact_result))
    });

    calls
        .into_iter()
        .filter_map(|call| tracking_check_call_row(call, permissions))
        .collect()
}

fn tracking_check_call_row(
    call: TrackingCheckCall,
    permissions: TrackingCommandPermissions,
) -> Option<TrackingCheckCallRow> {
    let label = format_optional_timestamp(Some(&call.timestamp));
    if label == "-" {
        return None;
    }

    let mut parts = Vec::new();
    if call.caller.as_deref().is_some() {
        if permissions.can_view_contact {
            if let Some(caller) = normalized_timeline_detail(call.caller.as_deref()) {
                parts.push(caller);
            }
        } else {
            parts.push("Caller restricted".to_string());
        }
    }

    for value in [
        call.contact_method.as_deref(),
        call.contact_result.as_deref(),
        call.location.as_deref(),
        call.source.as_deref(),
    ] {
        if let Some(value) = normalized_timeline_detail(value) {
            parts.push(value);
        }
    }

    let eta = format_optional_timestamp(call.eta.as_deref());
    if eta != "-" {
        parts.push(format!("ETA {eta}"));
    }

    if call.notes.as_deref().is_some() {
        if permissions.can_view_customer_notes {
            if let Some(notes) = normalized_timeline_detail(call.notes.as_deref()) {
                parts.push(notes);
            }
        } else {
            parts.push("Notes restricted".to_string());
        }
    }

    if let Some(audit_id) = normalized_timeline_detail(call.audit_id.as_deref()) {
        parts.push(format!("Audit {audit_id}"));
    }

    Some(TrackingCheckCallRow {
        label,
        detail: if parts.is_empty() {
            "Check call recorded".to_string()
        } else {
            parts.join(" | ")
        },
    })
}

fn tracking_customer_update_rows(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Vec<TrackingCustomerUpdateRow> {
    let mut updates = load.customer_updates.clone();
    updates.sort_by(|left, right| {
        right
            .timestamp
            .cmp(&left.timestamp)
            .then_with(|| right.delivery_state.cmp(&left.delivery_state))
    });

    updates
        .into_iter()
        .filter_map(|update| tracking_customer_update_row(update, load, permissions))
        .collect()
}

fn tracking_customer_update_row(
    update: TrackingCustomerUpdate,
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Option<TrackingCustomerUpdateRow> {
    let label = format_optional_timestamp(Some(&update.timestamp));
    if label == "-" {
        return None;
    }

    let mut parts = Vec::new();
    if update.recipient.as_deref().is_some() {
        if permissions.can_view_contact {
            if let Some(recipient) = normalized_timeline_detail(update.recipient.as_deref()) {
                parts.push(recipient);
            }
        } else {
            parts.push("Recipient restricted".to_string());
        }
    }

    for value in [update.channel.as_deref(), update.actor.as_deref()] {
        if let Some(value) = normalized_timeline_detail(value) {
            parts.push(value);
        }
    }

    if let Some(value) = normalized_timeline_detail(update.delivery_state.as_deref()) {
        parts.push(tracking_location_signal(Some(&value)));
    }

    if update.message_summary.as_deref().is_some() {
        if permissions.can_view_customer_notes {
            if let Some(summary) = normalized_timeline_detail(update.message_summary.as_deref()) {
                parts.push(summary);
            }
        } else {
            parts.push("Message restricted".to_string());
        }
    }

    Some(TrackingCustomerUpdateRow {
        label,
        detail: if parts.is_empty() {
            "Customer update sent".to_string()
        } else {
            parts.join(" | ")
        },
        tracking_event_route: tracking_customer_update_event_route(load, &update),
    })
}

fn tracking_customer_update_event_route(
    load: &TrackingLoadRecord,
    update: &TrackingCustomerUpdate,
) -> Option<String> {
    normalized_timeline_detail(update.tracking_event_id.as_deref()).map(|event_id| {
        format!(
            "/loads/{}?section=events&category=tracking&event_id={}",
            urlencoding::encode(&load.id),
            urlencoding::encode(&event_id)
        )
    })
}

fn tracking_contact_rows(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Vec<TrackingContactRow> {
    let carrier = TrackingContactRow {
        label: "Carrier".to_string(),
        detail: operator_text(load.carrier.as_deref()),
        action_route: None,
    };

    let carrier_dispatch = tracking_sensitive_contact_row(
        "Carrier Dispatch",
        load,
        permissions,
        "carrier_dispatch",
        [
            load.carrier_dispatch_contact.as_deref(),
            load.carrier_dispatch_phone.as_deref(),
            load.carrier_dispatch_email.as_deref(),
        ],
    );

    let driver = tracking_sensitive_contact_row(
        "Driver",
        load,
        permissions,
        "driver",
        [
            load.driver_name
                .as_deref()
                .or(load.driver_contact.as_deref()),
            load.driver_phone.as_deref(),
            load.driver_email.as_deref(),
        ],
    );

    vec![carrier, carrier_dispatch, driver]
}

fn tracking_sensitive_contact_row(
    label: &str,
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
    contact: &str,
    values: [Option<&str>; 3],
) -> TrackingContactRow {
    let details = values
        .into_iter()
        .filter_map(normalized_timeline_detail)
        .collect::<Vec<_>>();
    let has_contact = !details.is_empty();

    TrackingContactRow {
        label: label.to_string(),
        detail: if !has_contact {
            "-".to_string()
        } else if permissions.can_view_contact {
            details.join(" | ")
        } else {
            "Restricted".to_string()
        },
        action_route: if has_contact && permissions.can_view_contact {
            Some(format!(
                "/loads/{}?section=contacts&contact={}",
                urlencoding::encode(&load.id),
                urlencoding::encode(contact)
            ))
        } else {
            None
        },
    }
}

fn tracking_document_rows(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Vec<TrackingDocumentRow> {
    let mut documents = load.related_documents.clone();
    documents.sort_by(|left, right| {
        right
            .updated_at
            .cmp(&left.updated_at)
            .then_with(|| left.document_type.cmp(&right.document_type))
    });

    documents
        .into_iter()
        .filter_map(|document| tracking_document_row(document, load, permissions))
        .collect()
}

fn tracking_document_row(
    document: TrackingRelatedDocument,
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Option<TrackingDocumentRow> {
    let label = tracking_required_text(Some(&document.document_type));
    if label == "Missing" {
        return None;
    }

    let can_view_document = !document.sensitive || permissions.can_view_documents;
    let mut parts = Vec::new();
    if can_view_document {
        if let Some(file_name) = normalized_timeline_detail(document.file_name.as_deref()) {
            parts.push(file_name);
        }
    } else {
        parts.push("Sensitive document restricted".to_string());
    }

    if let Some(status) = normalized_timeline_detail(document.status.as_deref()) {
        parts.push(tracking_location_signal(Some(&status)));
    }

    let updated = format_optional_timestamp(document.updated_at.as_deref());
    if updated != "-" {
        parts.push(updated);
    }

    Some(TrackingDocumentRow {
        label,
        detail: if parts.is_empty() {
            "Document returned".to_string()
        } else {
            parts.join(" | ")
        },
        document_route: if can_view_document {
            normalized_timeline_detail(document.document_id.as_deref())
                .map(|id| format!("/documents/{}", urlencoding::encode(&id)))
        } else {
            None
        },
        tracking_event_route: normalized_timeline_detail(document.tracking_event_id.as_deref())
            .map(|event_id| {
                format!(
                    "/loads/{}?section=events&category=tracking&event_id={}",
                    urlencoding::encode(&load.id),
                    urlencoding::encode(&event_id)
                )
            }),
    })
}

fn tracking_related_task_rows(
    load: &TrackingLoadRecord,
    _permissions: TrackingCommandPermissions,
) -> Vec<TrackingRelatedTaskRow> {
    let mut tasks = load.related_tasks.clone();
    tasks.sort_by(|left, right| {
        left.due_at
            .cmp(&right.due_at)
            .then_with(|| left.title.cmp(&right.title))
    });

    tasks
        .into_iter()
        .filter(|task| tracking_related_task_is_open(task.status.as_deref()))
        .filter_map(tracking_related_task_row)
        .collect()
}

fn tracking_related_task_row(task: TrackingRelatedTask) -> Option<TrackingRelatedTaskRow> {
    let label = tracking_required_text(Some(&task.title));
    if label == "Missing" {
        return None;
    }

    let mut parts = Vec::new();
    if let Some(status) = normalized_timeline_detail(task.status.as_deref()) {
        parts.push(tracking_location_signal(Some(&status)));
    }

    for value in [
        task.queue.as_deref(),
        task.owner.as_deref(),
        task.source.as_deref(),
    ] {
        if let Some(value) = normalized_timeline_detail(value) {
            parts.push(value);
        }
    }

    let due_at = format_optional_timestamp(task.due_at.as_deref());
    if due_at != "-" {
        parts.push(format!("Due {due_at}"));
    }

    Some(TrackingRelatedTaskRow {
        label,
        detail: if parts.is_empty() {
            "Open task".to_string()
        } else {
            parts.join(" | ")
        },
        task_route: normalized_timeline_detail(Some(&task.task_id))
            .map(|id| format!("/tasks/{}", urlencoding::encode(&id))),
    })
}

fn tracking_related_task_create_route(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Option<String> {
    if !permissions.can_create || tracking_has_active_tracking_task(load) {
        return None;
    }

    Some(format!(
        "/tasks?type=tracking_check&related_type=load&related={}",
        urlencoding::encode(&load.id)
    ))
}

fn tracking_has_active_tracking_task(load: &TrackingLoadRecord) -> bool {
    load.related_tasks.iter().any(|task| {
        tracking_related_task_is_open(task.status.as_deref())
            && (tracking_task_matches_tracking_gap(task)
                || task
                    .task_type
                    .as_deref()
                    .map(|task_type| task_type.eq_ignore_ascii_case("tracking_check"))
                    .unwrap_or(false))
    })
}

fn tracking_task_matches_tracking_gap(task: &TrackingRelatedTask) -> bool {
    task.condition_key
        .as_deref()
        .map(|value| value.eq_ignore_ascii_case("tracking_gap"))
        .unwrap_or(false)
        || task
            .source
            .as_deref()
            .map(|value| value.eq_ignore_ascii_case("check_call"))
            .unwrap_or(false)
}

fn tracking_related_task_is_open(status: Option<&str>) -> bool {
    !matches!(
        status
            .map(str::trim)
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some("closed" | "done" | "complete" | "completed" | "cancelled" | "canceled")
    )
}

fn tracking_audit_rows(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Vec<TrackingAuditRow> {
    let mut events = load.tracking_audit_events.clone();
    events.sort_by(|left, right| {
        right
            .timestamp
            .cmp(&left.timestamp)
            .then_with(|| right.operation.cmp(&left.operation))
    });

    events
        .into_iter()
        .filter_map(|event| tracking_audit_row(event, permissions))
        .collect()
}

fn tracking_audit_row(
    event: TrackingAuditEvent,
    permissions: TrackingCommandPermissions,
) -> Option<TrackingAuditRow> {
    let label = format_optional_timestamp(Some(&event.timestamp));
    if label == "-" {
        return None;
    }

    let mut parts = Vec::new();
    for value in [
        event.operation.as_deref(),
        event.route.as_deref(),
        event.actor.as_deref(),
        event.source.as_deref(),
        event.correlation_id.as_deref(),
        event.summary.as_deref(),
    ] {
        if let Some(value) = normalized_timeline_detail(value) {
            parts.push(value);
        }
    }

    if event.sensitive_value.as_deref().is_some() {
        if permissions.can_view_sensitive_audit {
            if let Some(value) = normalized_timeline_detail(event.sensitive_value.as_deref()) {
                parts.push(value);
            }
        } else {
            parts.push("Sensitive value redacted".to_string());
        }
    }

    Some(TrackingAuditRow {
        label,
        detail: if parts.is_empty() {
            "Audit event recorded".to_string()
        } else {
            parts.join(" | ")
        },
    })
}

fn tracking_manual_check_call_submission_plan(
    load: &TrackingLoadRecord,
    draft: &TrackingManualCheckCallDraft,
    permissions: TrackingCommandPermissions,
) -> Result<TrackingManualCheckCallSubmissionPlan, String> {
    if !permissions.can_update_tracking {
        return Err("tracking_update_not_permitted".to_string());
    }

    let contact_result = tracking_required_draft_value(&draft.contact_result, "contact_result")?;
    let location = tracking_required_draft_value(&draft.location, "location")?;
    let timestamp = tracking_required_draft_timestamp(&draft.timestamp, "timestamp")?;
    let eta = tracking_optional_draft_timestamp(&draft.eta, "eta")?;
    let idempotency_key =
        tracking_required_draft_value(&draft.idempotency_key, "tracking_idempotency_key")?;

    let mut fields = vec![
        format!(
            "\"contact_result\":\"{}\"",
            tracking_json_string(&contact_result)
        ),
        format!("\"location\":\"{}\"", tracking_json_string(&location)),
        format!("\"timestamp\":\"{}\"", tracking_json_string(&timestamp)),
    ];

    if let Some(eta) = eta {
        fields.push(format!("\"eta\":\"{}\"", tracking_json_string(&eta)));
    }
    if let Some(notes) = normalized_timeline_detail(Some(&draft.notes)) {
        fields.push(format!("\"notes\":\"{}\"", tracking_json_string(&notes)));
    }

    Ok(TrackingManualCheckCallSubmissionPlan {
        route: format!(
            "POST /api/loadboard/loads/{}/tracking/check-calls",
            urlencoding::encode(&load.id)
        ),
        csrf_header: TRACKING_CSRF_HEADER,
        idempotency_header: (TRACKING_IDEMPOTENCY_HEADER.to_string(), idempotency_key),
        body: format!("{{{}}}", fields.join(",")),
        freshness_effect: "tracking freshness updates from check call timestamp",
        task_state_effect: "active tracking-gap tasks may resolve when the check call succeeds",
    })
}

fn tracking_eta_update_submission_plan(
    load: &TrackingLoadRecord,
    draft: &TrackingEtaUpdateDraft,
    permissions: TrackingCommandPermissions,
) -> Result<TrackingEtaUpdateSubmissionPlan, String> {
    if !permissions.can_update_tracking {
        return Err("tracking_update_not_permitted".to_string());
    }

    let eta = tracking_required_draft_timestamp(&draft.eta, "eta")?;
    let source = tracking_required_draft_value(&draft.source, "source")?;
    let confidence = tracking_required_draft_value(&draft.confidence, "confidence")?;
    let reason = tracking_required_draft_value(&draft.reason, "reason")?;
    let timezone = tracking_required_draft_value(&draft.timezone, "timezone")?;
    let idempotency_key =
        tracking_required_draft_value(&draft.idempotency_key, "tracking_idempotency_key")?;
    tracking_validate_eta_against_appointments(load, &eta, &timezone)?;

    let fields = [
        format!("\"eta\":\"{}\"", tracking_json_string(&eta)),
        format!("\"source\":\"{}\"", tracking_json_string(&source)),
        format!("\"confidence\":\"{}\"", tracking_json_string(&confidence)),
        format!("\"reason\":\"{}\"", tracking_json_string(&reason)),
        format!("\"timezone\":\"{}\"", tracking_json_string(&timezone)),
    ];

    Ok(TrackingEtaUpdateSubmissionPlan {
        route: format!(
            "POST /api/loadboard/loads/{}/tracking/eta",
            urlencoding::encode(&load.id)
        ),
        csrf_header: TRACKING_CSRF_HEADER,
        idempotency_header: (TRACKING_IDEMPOTENCY_HEADER.to_string(), idempotency_key),
        body: format!("{{{}}}", fields.join(",")),
        appointment_window_effect: "ETA validated against pickup and delivery appointment windows",
        audit_effect: "ETA change requires audit event",
    })
}

fn tracking_location_update_submission_plan(
    load: &TrackingLoadRecord,
    draft: &TrackingLocationUpdateDraft,
    permissions: TrackingCommandPermissions,
) -> Result<TrackingLocationUpdateSubmissionPlan, String> {
    if !permissions.can_update_tracking {
        return Err("tracking_update_not_permitted".to_string());
    }

    let location = tracking_required_draft_value(&draft.location, "location")?;
    let city = tracking_required_draft_value(&draft.city, "city")?;
    let state = tracking_required_draft_value(&draft.state, "state")?;
    let latitude = tracking_validated_coordinate(&draft.latitude, "latitude", -90.0, 90.0)?;
    let longitude = tracking_validated_coordinate(&draft.longitude, "longitude", -180.0, 180.0)?;
    let timestamp = tracking_required_draft_timestamp(&draft.timestamp, "timestamp")?;
    let source = tracking_required_draft_value(&draft.source, "source")?;
    let reason = tracking_required_draft_value(&draft.reason, "reason")?;
    let movement_state = tracking_required_draft_value(&draft.movement_state, "movement_state")?;
    let idempotency_key =
        tracking_required_draft_value(&draft.idempotency_key, "tracking_idempotency_key")?;
    tracking_validate_manual_location_source(&source)?;
    tracking_validate_manual_movement_state(&movement_state)?;

    let fields = [
        format!("\"location\":\"{}\"", tracking_json_string(&location)),
        format!("\"city\":\"{}\"", tracking_json_string(&city)),
        format!("\"state\":\"{}\"", tracking_json_string(&state)),
        format!("\"latitude\":\"{}\"", tracking_json_string(&latitude)),
        format!("\"longitude\":\"{}\"", tracking_json_string(&longitude)),
        format!("\"timestamp\":\"{}\"", tracking_json_string(&timestamp)),
        format!("\"source\":\"{}\"", tracking_json_string(&source)),
        format!("\"reason\":\"{}\"", tracking_json_string(&reason)),
        format!(
            "\"movement_state\":\"{}\"",
            tracking_json_string(&movement_state)
        ),
    ];

    Ok(TrackingLocationUpdateSubmissionPlan {
        route: format!(
            "POST /api/loadboard/loads/{}/tracking/location",
            urlencoding::encode(&load.id)
        ),
        csrf_header: TRACKING_CSRF_HEADER,
        idempotency_header: (TRACKING_IDEMPOTENCY_HEADER.to_string(), idempotency_key),
        body: format!("{{{}}}", fields.join(",")),
        source_effect: "manual source is marked on the tracking update",
        audit_effect: "location change requires audit event",
    })
}

fn tracking_pickup_milestone_submission_plan(
    load: &TrackingLoadRecord,
    draft: &TrackingPickupMilestoneDraft,
    permissions: TrackingCommandPermissions,
) -> Result<TrackingPickupMilestoneSubmissionPlan, String> {
    if !permissions.can_update_tracking {
        return Err("tracking_update_not_permitted".to_string());
    }

    let milestone = tracking_required_draft_value(&draft.milestone, "milestone")?;
    let timestamp = tracking_required_draft_timestamp(&draft.timestamp, "timestamp")?;
    let location = tracking_required_draft_value(&draft.location, "location")?;
    let reason = tracking_required_draft_value(&draft.reason, "reason")?;
    let idempotency_key =
        tracking_required_draft_value(&draft.idempotency_key, "tracking_idempotency_key")?;
    let route_suffix = tracking_validate_pickup_milestone_order(load, &milestone, &timestamp)?;

    let fields = [
        format!("\"milestone\":\"{}\"", tracking_json_string(&milestone)),
        format!("\"timestamp\":\"{}\"", tracking_json_string(&timestamp)),
        format!("\"location\":\"{}\"", tracking_json_string(&location)),
        format!("\"reason\":\"{}\"", tracking_json_string(&reason)),
    ];

    Ok(TrackingPickupMilestoneSubmissionPlan {
        route: format!(
            "POST /api/loadboard/loads/{}/tracking/{route_suffix}",
            urlencoding::encode(&load.id)
        ),
        csrf_header: TRACKING_CSRF_HEADER,
        idempotency_header: (TRACKING_IDEMPOTENCY_HEADER.to_string(), idempotency_key),
        body: format!("{{{}}}", fields.join(",")),
        timeline_effect: "pickup milestone updates route timeline",
        exception_effect: "pickup milestone may clear pickup exception state",
        audit_effect: "pickup milestone requires audit event",
    })
}

fn tracking_validate_pickup_milestone_order(
    load: &TrackingLoadRecord,
    milestone: &str,
    timestamp: &str,
) -> Result<&'static str, String> {
    match milestone.to_ascii_lowercase().as_str() {
        "arrived" | "arrival" => {
            if tracking_milestone_is_recorded(load.pickup_departure_status.as_deref()) {
                Err("pickup_departure_already_recorded".to_string())
            } else {
                Ok("pickup-arrival")
            }
        }
        "departed" | "departure" => {
            if !tracking_milestone_is_recorded(load.pickup_arrival_status.as_deref()) {
                return Err("pickup_arrival_required_before_departure".to_string());
            }
            if let Some(arrival_at) = normalized_timeline_detail(load.pickup_at.as_deref()) {
                if format_optional_timestamp(Some(&arrival_at)) != "-"
                    && timestamp < arrival_at.as_str()
                {
                    return Err("pickup_departure_before_arrival".to_string());
                }
            }
            Ok("pickup-departure")
        }
        _ => Err("invalid_pickup_milestone".to_string()),
    }
}

fn tracking_delivery_milestone_submission_plan(
    load: &TrackingLoadRecord,
    draft: &TrackingDeliveryMilestoneDraft,
    permissions: TrackingCommandPermissions,
) -> Result<TrackingDeliveryMilestoneSubmissionPlan, String> {
    if !permissions.can_update_tracking {
        return Err("tracking_update_not_permitted".to_string());
    }

    let milestone = tracking_required_draft_value(&draft.milestone, "milestone")?;
    let timestamp = tracking_required_draft_timestamp(&draft.timestamp, "timestamp")?;
    let location = tracking_required_draft_value(&draft.location, "location")?;
    let reason = tracking_required_draft_value(&draft.reason, "reason")?;
    let idempotency_key =
        tracking_required_draft_value(&draft.idempotency_key, "tracking_idempotency_key")?;
    let route_suffix = tracking_validate_delivery_milestone_order(load, &milestone, &timestamp)?;

    let fields = [
        format!("\"milestone\":\"{}\"", tracking_json_string(&milestone)),
        format!("\"timestamp\":\"{}\"", tracking_json_string(&timestamp)),
        format!("\"location\":\"{}\"", tracking_json_string(&location)),
        format!("\"reason\":\"{}\"", tracking_json_string(&reason)),
    ];

    Ok(TrackingDeliveryMilestoneSubmissionPlan {
        route: format!(
            "POST /api/loadboard/loads/{}/tracking/{route_suffix}",
            urlencoding::encode(&load.id)
        ),
        csrf_header: TRACKING_CSRF_HEADER,
        idempotency_header: (TRACKING_IDEMPOTENCY_HEADER.to_string(), idempotency_key),
        body: format!("{{{}}}", fields.join(",")),
        timeline_effect: "delivery milestone updates route timeline",
        closeout_effect: "delivery milestone updates closeout readiness",
        audit_effect: "delivery milestone requires audit event",
    })
}

fn tracking_validate_delivery_milestone_order(
    load: &TrackingLoadRecord,
    milestone: &str,
    timestamp: &str,
) -> Result<&'static str, String> {
    if !tracking_milestone_is_recorded(load.pickup_departure_status.as_deref()) {
        return Err("pickup_departure_required_before_delivery".to_string());
    }

    match milestone.to_ascii_lowercase().as_str() {
        "arrived" | "arrival" => {
            if tracking_milestone_is_recorded(load.delivery_departure_status.as_deref()) {
                Err("delivery_departure_already_recorded".to_string())
            } else {
                Ok("delivery-arrival")
            }
        }
        "departed" | "departure" => {
            if !tracking_milestone_is_recorded(load.delivery_arrival_status.as_deref()) {
                return Err("delivery_arrival_required_before_departure".to_string());
            }
            if let Some(arrival_at) = normalized_timeline_detail(load.delivery_at.as_deref()) {
                if format_optional_timestamp(Some(&arrival_at)) != "-"
                    && timestamp < arrival_at.as_str()
                {
                    return Err("delivery_departure_before_arrival".to_string());
                }
            }
            Ok("delivery-departure")
        }
        _ => Err("invalid_delivery_milestone".to_string()),
    }
}

fn tracking_carrier_update_request_submission_plan(
    load: &TrackingLoadRecord,
    draft: &TrackingCarrierUpdateRequestDraft,
    permissions: TrackingCommandPermissions,
) -> Result<TrackingCarrierUpdateRequestSubmissionPlan, String> {
    if !permissions.can_update_tracking {
        return Err("tracking_update_not_permitted".to_string());
    }

    let channel = tracking_required_draft_value(&draft.channel, "channel")?;
    tracking_validate_carrier_update_channel(&channel)?;
    let recipient = tracking_required_draft_value(&draft.recipient, "recipient")?;
    let requested_at = tracking_required_draft_timestamp(&draft.requested_at, "requested_at")?;
    let requested_by = tracking_required_draft_value(&draft.requested_by, "requested_by")?;
    let reason = tracking_required_draft_value(&draft.reason, "reason")?;
    let response_state = tracking_required_draft_value(&draft.response_state, "response_state")?;
    tracking_validate_carrier_update_response_state(&response_state)?;
    tracking_validate_carrier_update_rate_limit(&draft.rate_limit_state)?;
    let idempotency_key =
        tracking_required_draft_value(&draft.idempotency_key, "tracking_idempotency_key")?;

    let fields = [
        format!("\"channel\":\"{}\"", tracking_json_string(&channel)),
        format!("\"recipient\":\"{}\"", tracking_json_string(&recipient)),
        format!(
            "\"requested_at\":\"{}\"",
            tracking_json_string(&requested_at)
        ),
        format!(
            "\"requested_by\":\"{}\"",
            tracking_json_string(&requested_by)
        ),
        format!("\"reason\":\"{}\"", tracking_json_string(&reason)),
        format!(
            "\"response_state\":\"{}\"",
            tracking_json_string(&response_state)
        ),
    ];

    Ok(TrackingCarrierUpdateRequestSubmissionPlan {
        route: format!(
            "POST /api/loadboard/loads/{}/tracking/carrier-update-requests",
            urlencoding::encode(&load.id)
        ),
        history_route: format!(
            "/loads/{}?section=events&category=carrier_update_request",
            urlencoding::encode(&load.id)
        ),
        csrf_header: TRACKING_CSRF_HEADER,
        idempotency_header: (TRACKING_IDEMPOTENCY_HEADER.to_string(), idempotency_key),
        body: format!("{{{}}}", fields.join(",")),
        rate_limit_effect: "carrier update request consumes request rate-limit window",
        response_state_effect:
            "carrier response state starts pending and links to tracking history",
        audit_effect: "carrier update request requires audit event",
    })
}

fn tracking_validate_carrier_update_channel(channel: &str) -> Result<(), String> {
    match channel.to_ascii_lowercase().as_str() {
        "email" | "phone" | "sms" | "portal" | "edi" => Ok(()),
        _ => Err("invalid_carrier_update_channel".to_string()),
    }
}

fn tracking_validate_carrier_update_response_state(response_state: &str) -> Result<(), String> {
    match response_state.to_ascii_lowercase().as_str() {
        "pending" | "requested" => Ok(()),
        _ => Err("invalid_carrier_update_response_state".to_string()),
    }
}

fn tracking_validate_carrier_update_rate_limit(rate_limit_state: &str) -> Result<(), String> {
    let state = tracking_required_draft_value(rate_limit_state, "rate_limit_state")?;
    if state.eq_ignore_ascii_case("blocked") || state.eq_ignore_ascii_case("limited") {
        Err("carrier_update_request_rate_limited".to_string())
    } else {
        Ok(())
    }
}

fn tracking_customer_update_submission_plan(
    load: &TrackingLoadRecord,
    draft: &TrackingCustomerUpdateDraft,
    permissions: TrackingCommandPermissions,
) -> Result<TrackingCustomerUpdateSubmissionPlan, String> {
    if !permissions.can_update_tracking {
        return Err("tracking_update_not_permitted".to_string());
    }

    let recipient = tracking_required_draft_value(&draft.recipient, "recipient")?;
    let channel = tracking_required_draft_value(&draft.channel, "channel")?;
    tracking_validate_customer_update_channel(&channel)?;
    let message_mode = tracking_required_draft_value(&draft.message_mode, "message_mode")?;
    tracking_validate_customer_update_message_mode(&message_mode)?;
    let template_id = tracking_customer_update_template_id(&message_mode, &draft.template_id)?;
    let message = tracking_required_draft_value(&draft.message, "message")?;
    let delivery_state = tracking_required_draft_value(&draft.delivery_state, "delivery_state")?;
    tracking_validate_customer_update_delivery_state(&delivery_state)?;
    let customer_visible_eta =
        tracking_optional_draft_timestamp(&draft.customer_visible_eta, "customer_visible_eta")?;
    let requested_at = tracking_required_draft_timestamp(&draft.requested_at, "requested_at")?;
    tracking_validate_customer_update_redaction(&draft.redaction_state)?;
    let redaction_state = tracking_required_draft_value(&draft.redaction_state, "redaction_state")?;
    let idempotency_key =
        tracking_required_draft_value(&draft.idempotency_key, "tracking_idempotency_key")?;

    let mut fields = vec![
        format!("\"recipient\":\"{}\"", tracking_json_string(&recipient)),
        format!("\"channel\":\"{}\"", tracking_json_string(&channel)),
        format!(
            "\"message_mode\":\"{}\"",
            tracking_json_string(&message_mode)
        ),
        format!("\"message\":\"{}\"", tracking_json_string(&message)),
        format!(
            "\"delivery_state\":\"{}\"",
            tracking_json_string(&delivery_state)
        ),
        format!(
            "\"requested_at\":\"{}\"",
            tracking_json_string(&requested_at)
        ),
        format!(
            "\"redaction_state\":\"{}\"",
            tracking_json_string(&redaction_state)
        ),
    ];
    if let Some(template_id) = template_id {
        fields.push(format!(
            "\"template_id\":\"{}\"",
            tracking_json_string(&template_id)
        ));
    }
    if let Some(customer_visible_eta) = customer_visible_eta {
        fields.push(format!(
            "\"customer_visible_eta\":\"{}\"",
            tracking_json_string(&customer_visible_eta)
        ));
    }

    Ok(TrackingCustomerUpdateSubmissionPlan {
        route: format!(
            "POST /api/loadboard/loads/{}/tracking/customer-updates",
            urlencoding::encode(&load.id)
        ),
        csrf_header: TRACKING_CSRF_HEADER,
        idempotency_header: (TRACKING_IDEMPOTENCY_HEADER.to_string(), idempotency_key),
        body: format!("{{{}}}", fields.join(",")),
        delivery_effect: "customer update records delivery state and recipient",
        redaction_effect: "restricted tracking fields are redacted from customer content",
        audit_effect: "customer update requires audit event",
    })
}

fn tracking_validate_customer_update_channel(channel: &str) -> Result<(), String> {
    match channel.to_ascii_lowercase().as_str() {
        "email" | "portal" | "sms" | "edi" => Ok(()),
        _ => Err("invalid_customer_update_channel".to_string()),
    }
}

fn tracking_validate_customer_update_message_mode(message_mode: &str) -> Result<(), String> {
    match message_mode.to_ascii_lowercase().as_str() {
        "template" | "free_text" => Ok(()),
        _ => Err("invalid_customer_update_message_mode".to_string()),
    }
}

fn tracking_customer_update_template_id(
    message_mode: &str,
    template_id: &str,
) -> Result<Option<String>, String> {
    if message_mode.eq_ignore_ascii_case("template") {
        tracking_required_draft_value(template_id, "template_id").map(Some)
    } else {
        Ok(normalized_timeline_detail(Some(template_id)))
    }
}

fn tracking_validate_customer_update_delivery_state(delivery_state: &str) -> Result<(), String> {
    match delivery_state.to_ascii_lowercase().as_str() {
        "queued" | "sent" | "delivered" | "failed" => Ok(()),
        _ => Err("invalid_customer_update_delivery_state".to_string()),
    }
}

fn tracking_validate_customer_update_redaction(redaction_state: &str) -> Result<(), String> {
    let state = tracking_required_draft_value(redaction_state, "redaction_state")?;
    if state.eq_ignore_ascii_case("redacted") {
        Ok(())
    } else {
        Err("customer_update_redaction_required".to_string())
    }
}

fn tracking_task_creation_submission_plan(
    load: &TrackingLoadRecord,
    draft: &TrackingTaskCreationDraft,
    permissions: TrackingCommandPermissions,
) -> Result<TrackingTaskCreationSubmissionPlan, String> {
    if !permissions.can_create {
        return Err("tracking_task_create_not_permitted".to_string());
    }

    let condition_key = tracking_required_draft_value(&draft.condition_key, "condition_key")?;
    tracking_validate_task_condition_key(&condition_key)?;
    if tracking_has_active_task_for_condition(load, &condition_key) {
        return Err("active_tracking_task_already_exists".to_string());
    }
    let title = tracking_required_draft_value(&draft.title, "title")?;
    let task_type = tracking_required_draft_value(&draft.task_type, "task_type")?;
    let queue = tracking_required_draft_value(&draft.queue, "queue")?;
    let priority = tracking_required_draft_value(&draft.priority, "priority")?;
    let due_at = tracking_optional_draft_timestamp(&draft.due_at, "due_at")?;
    let source = tracking_required_draft_value(&draft.source, "source")?;
    let reason = tracking_required_draft_value(&draft.reason, "reason")?;
    let idempotency_key =
        tracking_required_draft_value(&draft.idempotency_key, "tracking_idempotency_key")?;

    let mut fields = vec![
        "\"related_type\":\"load\"".to_string(),
        format!("\"related_id\":\"{}\"", tracking_json_string(&load.id)),
        format!(
            "\"condition_key\":\"{}\"",
            tracking_json_string(&condition_key)
        ),
        format!("\"title\":\"{}\"", tracking_json_string(&title)),
        format!("\"task_type\":\"{}\"", tracking_json_string(&task_type)),
        format!("\"queue\":\"{}\"", tracking_json_string(&queue)),
        format!("\"priority\":\"{}\"", tracking_json_string(&priority)),
        format!("\"source\":\"{}\"", tracking_json_string(&source)),
        format!("\"reason\":\"{}\"", tracking_json_string(&reason)),
    ];
    if let Some(due_at) = due_at {
        fields.push(format!("\"due_at\":\"{}\"", tracking_json_string(&due_at)));
    }

    Ok(TrackingTaskCreationSubmissionPlan {
        route: "POST /api/dashboard/actions/create-task".to_string(),
        csrf_header: TRACKING_CSRF_HEADER,
        idempotency_header: (TRACKING_IDEMPOTENCY_HEADER.to_string(), idempotency_key),
        body: format!("{{{}}}", fields.join(",")),
        link_effect: "created task links to tracking load and condition",
        duplicate_effect: "active duplicate task for same condition is blocked",
        audit_effect: "tracking task creation requires audit event",
    })
}

fn tracking_validate_task_condition_key(condition_key: &str) -> Result<(), String> {
    match condition_key.to_ascii_lowercase().as_str() {
        "stale_tracking"
        | "no_gps"
        | "late_risk"
        | "missed_appointment"
        | "customer_escalation"
        | "route_deviation"
        | "detention_risk"
        | "integration_failure"
        | "tracking_gap" => Ok(()),
        _ => Err("invalid_tracking_task_condition".to_string()),
    }
}

fn tracking_has_active_task_for_condition(load: &TrackingLoadRecord, condition_key: &str) -> bool {
    load.related_tasks.iter().any(|task| {
        tracking_related_task_is_open(task.status.as_deref())
            && task
                .condition_key
                .as_deref()
                .map(|value| value.eq_ignore_ascii_case(condition_key))
                .unwrap_or(false)
    })
}

fn tracking_exception_escalation_submission_plan(
    load: &TrackingLoadRecord,
    draft: &TrackingExceptionEscalationDraft,
    permissions: TrackingCommandPermissions,
) -> Result<TrackingExceptionEscalationSubmissionPlan, String> {
    if !permissions.can_update_tracking {
        return Err("tracking_update_not_permitted".to_string());
    }
    if !tracking_has_unresolved_exception(load) {
        return Err("unresolved_tracking_exception_required".to_string());
    }

    let exception_key = tracking_required_draft_value(&draft.exception_key, "exception_key")?;
    tracking_validate_task_condition_key(&exception_key)?;
    if tracking_has_active_escalation_for_exception(load, &exception_key) {
        return Err("active_tracking_escalation_already_exists".to_string());
    }
    let target_queue = tracking_required_draft_value(&draft.target_queue, "target_queue")?;
    let target_user = tracking_required_draft_value(&draft.target_user, "target_user")?;
    let escalated_at = tracking_required_draft_timestamp(&draft.escalated_at, "escalated_at")?;
    let reason = tracking_required_draft_value(&draft.reason, "reason")?;
    let idempotency_key =
        tracking_required_draft_value(&draft.idempotency_key, "tracking_idempotency_key")?;

    let fields = [
        format!(
            "\"exception_key\":\"{}\"",
            tracking_json_string(&exception_key)
        ),
        format!(
            "\"target_queue\":\"{}\"",
            tracking_json_string(&target_queue)
        ),
        format!("\"target_user\":\"{}\"", tracking_json_string(&target_user)),
        format!(
            "\"escalated_at\":\"{}\"",
            tracking_json_string(&escalated_at)
        ),
        format!("\"reason\":\"{}\"", tracking_json_string(&reason)),
    ];

    Ok(TrackingExceptionEscalationSubmissionPlan {
        route: format!(
            "POST /api/loadboard/loads/{}/tracking/exceptions/escalations",
            urlencoding::encode(&load.id)
        ),
        csrf_header: TRACKING_CSRF_HEADER,
        idempotency_header: (TRACKING_IDEMPOTENCY_HEADER.to_string(), idempotency_key),
        body: format!("{{{}}}", fields.join(",")),
        owner_effect: "escalation records owner queue user and timestamp",
        duplicate_effect: "duplicate active escalation for same exception is blocked",
        audit_effect: "tracking exception escalation requires audit event",
    })
}

fn tracking_has_unresolved_exception(load: &TrackingLoadRecord) -> bool {
    normalized_timeline_detail(load.exception_state.as_deref())
        .map(|state| {
            let state = state.to_ascii_lowercase();
            !matches!(
                state.as_str(),
                "resolved" | "closed" | "cleared" | "none" | "missing"
            )
        })
        .unwrap_or(false)
}

fn tracking_has_active_escalation_for_exception(
    load: &TrackingLoadRecord,
    exception_key: &str,
) -> bool {
    let escalation_key = format!("tracking_escalation:{exception_key}");
    load.related_tasks.iter().any(|task| {
        tracking_related_task_is_open(task.status.as_deref())
            && (task
                .condition_key
                .as_deref()
                .map(|value| value.eq_ignore_ascii_case(&escalation_key))
                .unwrap_or(false)
                || (task
                    .task_type
                    .as_deref()
                    .map(|value| value.eq_ignore_ascii_case("tracking_escalation"))
                    .unwrap_or(false)
                    && task
                        .condition_key
                        .as_deref()
                        .map(|value| value.eq_ignore_ascii_case(exception_key))
                        .unwrap_or(false)))
    })
}

fn tracking_exception_resolution_submission_plan(
    load: &TrackingLoadRecord,
    draft: &TrackingExceptionResolutionDraft,
    permissions: TrackingCommandPermissions,
) -> Result<TrackingExceptionResolutionSubmissionPlan, String> {
    if !permissions.can_update_tracking {
        return Err("tracking_update_not_permitted".to_string());
    }
    if !tracking_has_unresolved_exception(load) {
        return Err("unresolved_tracking_exception_required".to_string());
    }

    let exception_key = tracking_required_draft_value(&draft.exception_key, "exception_key")?;
    tracking_validate_task_condition_key(&exception_key)?;
    let resolved_at = tracking_required_draft_timestamp(&draft.resolved_at, "resolved_at")?;
    let resolved_by = tracking_required_draft_value(&draft.resolved_by, "resolved_by")?;
    let reason = tracking_required_draft_value(&draft.reason, "reason")?;
    let blocking_state = tracking_required_draft_value(&draft.blocking_state, "blocking_state")?;
    tracking_validate_exception_resolution_blocking_state(&blocking_state)?;
    let related_task_action =
        tracking_required_draft_value(&draft.related_task_action, "related_task_action")?;
    tracking_validate_exception_resolution_task_action(&related_task_action)?;
    let idempotency_key =
        tracking_required_draft_value(&draft.idempotency_key, "tracking_idempotency_key")?;

    let fields = [
        format!(
            "\"exception_key\":\"{}\"",
            tracking_json_string(&exception_key)
        ),
        format!("\"resolved_at\":\"{}\"", tracking_json_string(&resolved_at)),
        format!("\"resolved_by\":\"{}\"", tracking_json_string(&resolved_by)),
        format!("\"reason\":\"{}\"", tracking_json_string(&reason)),
        format!(
            "\"blocking_state\":\"{}\"",
            tracking_json_string(&blocking_state)
        ),
        format!(
            "\"related_task_action\":\"{}\"",
            tracking_json_string(&related_task_action)
        ),
    ];

    Ok(TrackingExceptionResolutionSubmissionPlan {
        route: format!(
            "POST /api/loadboard/loads/{}/tracking/exceptions/resolutions",
            urlencoding::encode(&load.id)
        ),
        csrf_header: TRACKING_CSRF_HEADER,
        idempotency_header: (TRACKING_IDEMPOTENCY_HEADER.to_string(), idempotency_key),
        body: format!("{{{}}}", fields.join(",")),
        severity_effect: "exception resolution updates row severity and exception state",
        related_task_effect: "matching related tasks are closed or updated",
        audit_effect: "tracking exception resolution requires audit event",
    })
}

fn tracking_validate_exception_resolution_blocking_state(
    blocking_state: &str,
) -> Result<(), String> {
    match blocking_state.to_ascii_lowercase().as_str() {
        "cleared" | "resolved" => Ok(()),
        _ => Err("blocking_conditions_not_cleared".to_string()),
    }
}

fn tracking_validate_exception_resolution_task_action(action: &str) -> Result<(), String> {
    match action.to_ascii_lowercase().as_str() {
        "close_matching_tasks" | "update_matching_tasks" | "none" => Ok(()),
        _ => Err("invalid_related_task_action".to_string()),
    }
}

fn tracking_attachment_submission_plan(
    load: &TrackingLoadRecord,
    draft: &TrackingAttachmentDraft,
    permissions: TrackingCommandPermissions,
) -> Result<TrackingAttachmentSubmissionPlan, String> {
    if !permissions.can_view_documents {
        return Err("tracking_attachment_not_permitted".to_string());
    }

    let tracking_event_id =
        tracking_required_draft_value(&draft.tracking_event_id, "tracking_event_id")?;
    let attachment_kind = tracking_required_draft_value(&draft.attachment_kind, "attachment_kind")?;
    tracking_validate_attachment_kind(&attachment_kind)?;
    let file_name = tracking_required_draft_value(&draft.file_name, "file_name")?;
    let content_type = tracking_required_draft_value(&draft.content_type, "content_type")?;
    tracking_validate_attachment_content_type(&content_type)?;
    let file_size_bytes = tracking_validated_attachment_size(&draft.file_size_bytes)?;
    let scan_state = tracking_required_draft_value(&draft.scan_state, "scan_state")?;
    tracking_validate_attachment_scan_state(&scan_state)?;
    let tenant_scope = tracking_required_draft_value(&draft.tenant_scope, "tenant_scope")?;
    tracking_validate_attachment_tenant_scope(&tenant_scope)?;
    let operation = tracking_required_draft_value(&draft.operation, "operation")?;
    let route_suffix = tracking_attachment_route_suffix(&operation)?;
    let uploaded_by = tracking_required_draft_value(&draft.uploaded_by, "uploaded_by")?;
    let idempotency_key =
        tracking_required_draft_value(&draft.idempotency_key, "tracking_idempotency_key")?;

    let fields = [
        format!(
            "\"tracking_event_id\":\"{}\"",
            tracking_json_string(&tracking_event_id)
        ),
        format!(
            "\"attachment_kind\":\"{}\"",
            tracking_json_string(&attachment_kind)
        ),
        format!("\"file_name\":\"{}\"", tracking_json_string(&file_name)),
        format!(
            "\"content_type\":\"{}\"",
            tracking_json_string(&content_type)
        ),
        format!("\"file_size_bytes\":{file_size_bytes}"),
        format!("\"scan_state\":\"{}\"", tracking_json_string(&scan_state)),
        format!(
            "\"tenant_scope\":\"{}\"",
            tracking_json_string(&tenant_scope)
        ),
        format!("\"operation\":\"{}\"", tracking_json_string(&operation)),
        format!("\"uploaded_by\":\"{}\"", tracking_json_string(&uploaded_by)),
    ];

    Ok(TrackingAttachmentSubmissionPlan {
        route: format!(
            "POST /api/loadboard/loads/{}/tracking/events/{}/attachments{route_suffix}",
            urlencoding::encode(&load.id),
            urlencoding::encode(&tracking_event_id)
        ),
        csrf_header: TRACKING_CSRF_HEADER,
        idempotency_header: (TRACKING_IDEMPOTENCY_HEADER.to_string(), idempotency_key),
        body: format!("{{{}}}", fields.join(",")),
        metadata_effect: "attachment metadata is linked to the tracking event",
        security_effect: "file type size scan state and tenant scope are enforced",
        audit_effect: "tracking attachment upload download and removal require audit events",
    })
}

fn tracking_validate_attachment_kind(kind: &str) -> Result<(), String> {
    match kind.to_ascii_lowercase().as_str() {
        "document" | "photo" | "image" => Ok(()),
        _ => Err("invalid_tracking_attachment_kind".to_string()),
    }
}

fn tracking_validate_attachment_content_type(content_type: &str) -> Result<(), String> {
    match content_type.to_ascii_lowercase().as_str() {
        "application/pdf" | "image/jpeg" | "image/png" | "image/webp" | "text/plain"
        | "text/csv" => Ok(()),
        _ => Err("invalid_tracking_attachment_file_type".to_string()),
    }
}

fn tracking_validated_attachment_size(value: &str) -> Result<u64, String> {
    let value = tracking_required_draft_value(value, "file_size_bytes")?;
    let size = value
        .parse::<u64>()
        .map_err(|_| "invalid_tracking_attachment_file_size".to_string())?;
    if size == 0 {
        return Err("invalid_tracking_attachment_file_size".to_string());
    }
    if size > 52_428_800 {
        return Err("tracking_attachment_file_too_large".to_string());
    }
    Ok(size)
}

fn tracking_validate_attachment_scan_state(scan_state: &str) -> Result<(), String> {
    if scan_state.eq_ignore_ascii_case("clean") {
        Ok(())
    } else {
        Err("tracking_attachment_scan_required".to_string())
    }
}

fn tracking_validate_attachment_tenant_scope(tenant_scope: &str) -> Result<(), String> {
    match tenant_scope.to_ascii_lowercase().as_str() {
        "company" | "tenant" => Ok(()),
        _ => Err("invalid_tracking_attachment_tenant_scope".to_string()),
    }
}

fn tracking_attachment_route_suffix(operation: &str) -> Result<&'static str, String> {
    match operation.to_ascii_lowercase().as_str() {
        "upload" => Ok(""),
        "download" => Ok("/download"),
        "remove" | "delete" => Ok("/remove"),
        _ => Err("invalid_tracking_attachment_operation".to_string()),
    }
}

fn tracking_gps_refresh_submission_plan(
    load: &TrackingLoadRecord,
    draft: &TrackingGpsRefreshDraft,
    permissions: TrackingCommandPermissions,
) -> Result<TrackingGpsRefreshSubmissionPlan, String> {
    if !permissions.can_update_tracking {
        return Err("tracking_update_not_permitted".to_string());
    }
    tracking_validate_gps_refresh_eligibility(load)?;

    let provider = tracking_required_draft_value(&draft.provider, "provider")?;
    let action = tracking_required_draft_value(&draft.action, "action")?;
    let route_suffix = tracking_gps_refresh_route_suffix(&action)?;
    let requested_at = tracking_required_draft_timestamp(&draft.requested_at, "requested_at")?;
    tracking_validate_gps_refresh_rate_limit(&draft.rate_limit_state)?;
    let rate_limit_state =
        tracking_required_draft_value(&draft.rate_limit_state, "rate_limit_state")?;
    let sync_state = tracking_required_draft_value(&draft.sync_state, "sync_state")?;
    tracking_validate_gps_refresh_sync_state(&action, &sync_state)?;
    let last_failure_reason =
        tracking_required_draft_value(&draft.last_failure_reason, "last_failure_reason")?;
    let idempotency_key =
        tracking_required_draft_value(&draft.idempotency_key, "tracking_idempotency_key")?;

    let fields = [
        format!("\"provider\":\"{}\"", tracking_json_string(&provider)),
        format!("\"action\":\"{}\"", tracking_json_string(&action)),
        format!(
            "\"requested_at\":\"{}\"",
            tracking_json_string(&requested_at)
        ),
        format!(
            "\"rate_limit_state\":\"{}\"",
            tracking_json_string(&rate_limit_state)
        ),
        format!("\"sync_state\":\"{}\"", tracking_json_string(&sync_state)),
        format!(
            "\"last_failure_reason\":\"{}\"",
            tracking_json_string(&last_failure_reason)
        ),
    ];

    Ok(TrackingGpsRefreshSubmissionPlan {
        route: format!(
            "POST /api/loadboard/loads/{}/tracking/gps/{route_suffix}",
            urlencoding::encode(&load.id)
        ),
        csrf_header: TRACKING_CSRF_HEADER,
        idempotency_header: (TRACKING_IDEMPOTENCY_HEADER.to_string(), idempotency_key),
        body: format!("{{{}}}", fields.join(",")),
        retry_state_effect: "GPS refresh records retry state and last failure reason",
        provider_effect: "eligible visibility provider sync is queued",
        audit_effect: "GPS refresh or retry requires audit event",
    })
}

fn tracking_validate_gps_refresh_eligibility(load: &TrackingLoadRecord) -> Result<(), String> {
    let service_state = normalized_timeline_detail(load.location_service_state.as_deref())
        .or_else(|| normalized_timeline_detail(load.gps_status.as_deref()))
        .unwrap_or_default()
        .to_ascii_lowercase();
    if matches!(
        service_state.as_str(),
        "disabled" | "unavailable" | "not eligible" | "not_eligible" | "missing"
    ) {
        Err("visibility_provider_sync_not_eligible".to_string())
    } else {
        Ok(())
    }
}

fn tracking_gps_refresh_route_suffix(action: &str) -> Result<&'static str, String> {
    match action.to_ascii_lowercase().as_str() {
        "refresh" => Ok("refresh"),
        "retry" => Ok("retry"),
        _ => Err("invalid_tracking_gps_action".to_string()),
    }
}

fn tracking_validate_gps_refresh_rate_limit(rate_limit_state: &str) -> Result<(), String> {
    let state = tracking_required_draft_value(rate_limit_state, "rate_limit_state")?;
    if state.eq_ignore_ascii_case("blocked") || state.eq_ignore_ascii_case("limited") {
        Err("tracking_gps_refresh_rate_limited".to_string())
    } else {
        Ok(())
    }
}

fn tracking_validate_gps_refresh_sync_state(action: &str, sync_state: &str) -> Result<(), String> {
    let sync_state = sync_state.to_ascii_lowercase();
    match action.to_ascii_lowercase().as_str() {
        "refresh" if matches!(sync_state.as_str(), "eligible" | "stale" | "ready") => Ok(()),
        "retry" if matches!(sync_state.as_str(), "failed" | "retryable") => Ok(()),
        _ => Err("visibility_provider_sync_not_eligible".to_string()),
    }
}

fn tracking_milestone_is_recorded(value: Option<&str>) -> bool {
    normalized_timeline_detail(value)
        .map(|value| {
            let value = value.to_ascii_lowercase();
            value != "missing" && value != "pending" && value != "not started" && value != "none"
        })
        .unwrap_or(false)
}

fn tracking_validated_coordinate(
    value: &str,
    field: &str,
    min: f64,
    max: f64,
) -> Result<String, String> {
    let value = tracking_required_draft_value(value, field)?;
    let parsed = value
        .parse::<f64>()
        .map_err(|_| format!("invalid_{field}"))?;
    if !(min..=max).contains(&parsed) {
        return Err(format!("invalid_{field}"));
    }
    Ok(value)
}

fn tracking_validate_manual_location_source(source: &str) -> Result<(), String> {
    if source.eq_ignore_ascii_case("manual") {
        Ok(())
    } else {
        Err("manual_source_required".to_string())
    }
}

fn tracking_validate_manual_movement_state(movement_state: &str) -> Result<(), String> {
    if movement_state.to_ascii_lowercase().contains("impossible") {
        Err("impossible_movement_requires_review".to_string())
    } else {
        Ok(())
    }
}

fn tracking_validate_eta_against_appointments(
    load: &TrackingLoadRecord,
    eta: &str,
    timezone: &str,
) -> Result<(), String> {
    if normalized_timeline_detail(Some(timezone)).is_none() {
        return Err("timezone_required".to_string());
    }

    if let Some(expected_timezone) =
        normalized_timeline_detail(load.appointment_timezone.as_deref())
    {
        if expected_timezone != timezone {
            return Err("timezone_mismatch".to_string());
        }
    }

    if let Some(pickup_start) = normalized_timeline_detail(load.pickup_window_start.as_deref()) {
        if format_optional_timestamp(Some(&pickup_start)) != "-" && eta < pickup_start.as_str() {
            return Err("eta_before_pickup_window".to_string());
        }
    }

    if let (Some(delivery_start), Some(delivery_end)) = (
        normalized_timeline_detail(load.delivery_window_start.as_deref()),
        normalized_timeline_detail(load.delivery_window_end.as_deref()),
    ) {
        if format_optional_timestamp(Some(&delivery_start)) != "-"
            && format_optional_timestamp(Some(&delivery_end)) != "-"
            && delivery_end < delivery_start
        {
            return Err("invalid_delivery_window".to_string());
        }
    }

    Ok(())
}

fn tracking_required_draft_value(value: &str, field: &str) -> Result<String, String> {
    normalized_timeline_detail(Some(value)).ok_or_else(|| format!("{field}_required"))
}

fn tracking_required_draft_timestamp(value: &str, field: &str) -> Result<String, String> {
    let value = tracking_required_draft_value(value, field)?;
    if format_optional_timestamp(Some(&value)) == "-" {
        Err(format!("invalid_{field}"))
    } else {
        Ok(value)
    }
}

fn tracking_optional_draft_timestamp(value: &str, field: &str) -> Result<Option<String>, String> {
    let Some(value) = normalized_timeline_detail(Some(value)) else {
        return Ok(None);
    };
    if format_optional_timestamp(Some(&value)) == "-" {
        Err(format!("invalid_{field}"))
    } else {
        Ok(Some(value))
    }
}

fn tracking_json_string(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

fn tracking_inspector_summary_rows(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Vec<(String, String)> {
    vec![
        (
            "Load".to_string(),
            tracking_required_text(Some(&load.load_number)),
        ),
        (
            "Status".to_string(),
            tracking_required_text(Some(&load.status)),
        ),
        (
            "Customer".to_string(),
            tracking_required_text(load.customer.as_deref()),
        ),
        (
            "Carrier".to_string(),
            operator_text(load.carrier.as_deref()),
        ),
        (
            "Driver".to_string(),
            if permissions.can_view_contact {
                operator_text(load.driver_contact.as_deref())
            } else {
                "Restricted".to_string()
            },
        ),
        ("Owner".to_string(), operator_text(load.owner.as_deref())),
        (
            "Origin".to_string(),
            tracking_required_text(load.origin.as_deref()),
        ),
        (
            "Destination".to_string(),
            tracking_required_text(load.destination.as_deref()),
        ),
        (
            "Mode".to_string(),
            load.mode
                .as_deref()
                .map(|value| operator_text(Some(value)))
                .unwrap_or_else(|| "Not returned".to_string()),
        ),
        (
            "Equipment".to_string(),
            tracking_required_text(load.equipment_requirements.as_deref()),
        ),
        (
            "Pickup".to_string(),
            tracking_required_timestamp(load.pickup_at.as_deref()),
        ),
        (
            "Delivery".to_string(),
            tracking_required_timestamp(load.delivery_at.as_deref()),
        ),
        (
            "Updated".to_string(),
            format_short_timestamp(&load.updated_at),
        ),
    ]
}

fn tracking_required_text(value: Option<&str>) -> String {
    let text = operator_text(value);
    if text == "-" {
        "Missing".to_string()
    } else {
        text
    }
}

fn tracking_required_timestamp(value: Option<&str>) -> String {
    let text = format_optional_timestamp(value);
    if text == "-" {
        "Missing".to_string()
    } else {
        text
    }
}

fn tracking_inspector_action_links(load: &TrackingLoadRecord) -> Vec<(String, String)> {
    let encoded_id = urlencoding::encode(&load.id);
    vec![
        (
            "Create task".to_string(),
            format!("/tasks?type=tracking_check&related_type=load&related={encoded_id}"),
        ),
        (
            "Open timeline".to_string(),
            format!("/loads/{encoded_id}?section=events&category=tracking"),
        ),
        (
            "Customer update history".to_string(),
            format!("/loads/{encoded_id}?section=events&category=customer_update"),
        ),
        (
            "Audit trail".to_string(),
            format!("/loads/{encoded_id}?section=events&category=audit"),
        ),
    ]
}

fn tracking_adjacent_selection_id(
    loads: &[TrackingLoadRecord],
    current_id: &str,
    direction: i32,
) -> Option<String> {
    if loads.is_empty() {
        return None;
    }

    let current_index = loads
        .iter()
        .position(|load| load.id == current_id)
        .unwrap_or(0);
    let next_index = if direction < 0 {
        current_index.saturating_sub(1)
    } else {
        (current_index + 1).min(loads.len().saturating_sub(1))
    };

    loads.get(next_index).map(|load| load.id.clone())
}

fn tracking_keyboard_shortcut_allowed(key: &str, editing: bool) -> bool {
    match key {
        "ArrowDown" | "ArrowUp" | "Enter" | "Escape" => !editing,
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

fn tracking_row_class(load: &TrackingLoadRecord) -> String {
    let severity = tracking_row_severity(load);
    if severity.is_empty() {
        "tracking-row".to_string()
    } else {
        format!("tracking-row tracking-row-{severity}")
    }
}

fn tracking_row_severity(load: &TrackingLoadRecord) -> &'static str {
    if let Some(taxonomy) = load
        .exception_state
        .as_deref()
        .and_then(tracking_exception_taxonomy)
    {
        return taxonomy.row_severity;
    }

    let values = [
        load.tracking.as_deref(),
        load.exception_state.as_deref(),
        load.gps_status.as_deref(),
        load.temperature_status.as_deref(),
        load.stloads_state.as_deref(),
        load.eta_confidence.as_deref(),
    ]
    .into_iter()
    .flatten()
    .map(tracking_severity_token)
    .collect::<Vec<_>>()
    .join(" ");

    if values.contains("temperature exception") || values.contains("temperature critical") {
        "temperature"
    } else if values.contains("stloads failed")
        || values.contains("sync failed")
        || values.contains("loadboard failed")
    {
        "stloads"
    } else if values.contains("late pickup") || values.contains("late delivery") {
        "late-risk"
    } else if values.contains("route deviation") {
        "route"
    } else if values.contains("customer escalation") || values.contains("escalated") {
        "customer"
    } else if values.contains("detention") {
        "detention"
    } else if values.contains("no gps")
        || values.contains("gps missing")
        || values.contains("gps failed")
        || values == "missing"
    {
        "gps"
    } else if values.contains("check call due") || values.contains("checkcall due") {
        "check-call"
    } else if values.contains("stale")
        || values.contains("tracking gap")
        || values.contains("missing tracking")
    {
        "stale"
    } else {
        ""
    }
}

fn tracking_exception_taxonomy(value: &str) -> Option<TrackingExceptionTaxonomy> {
    match tracking_exception_key(value).as_str() {
        "no_tracking_update" | "tracking_gap" | "missing" => Some(TrackingExceptionTaxonomy {
            key: "no_tracking_update",
            label: "No tracking update",
            row_severity: "stale",
            saved_view_id: "needs_update",
        }),
        "gps_offline" | "no_gps" | "gps_failed" => Some(TrackingExceptionTaxonomy {
            key: "gps_offline",
            label: "GPS offline",
            row_severity: "gps",
            saved_view_id: "no_gps",
        }),
        "gps_stale" | "stale_gps" => Some(TrackingExceptionTaxonomy {
            key: "gps_stale",
            label: "GPS stale",
            row_severity: "gps",
            saved_view_id: "no_gps",
        }),
        "late_pickup_risk" | "late_pickup" => Some(TrackingExceptionTaxonomy {
            key: "late_pickup_risk",
            label: "Late pickup risk",
            row_severity: "late-risk",
            saved_view_id: "late_pickup",
        }),
        "late_delivery_risk" | "late_delivery" | "late_risk" => Some(TrackingExceptionTaxonomy {
            key: "late_delivery_risk",
            label: "Late delivery risk",
            row_severity: "late-risk",
            saved_view_id: "late_delivery",
        }),
        "missed_appointment" => Some(TrackingExceptionTaxonomy {
            key: "missed_appointment",
            label: "Missed appointment",
            row_severity: "late-risk",
            saved_view_id: "late_delivery",
        }),
        "detention_risk" | "detention" => Some(TrackingExceptionTaxonomy {
            key: "detention_risk",
            label: "Detention risk",
            row_severity: "detention",
            saved_view_id: "needs_update",
        }),
        "route_deviation" => Some(TrackingExceptionTaxonomy {
            key: "route_deviation",
            label: "Route deviation",
            row_severity: "route",
            saved_view_id: "needs_update",
        }),
        "temperature_exception" | "temperature_critical" => Some(TrackingExceptionTaxonomy {
            key: "temperature_exception",
            label: "Temperature exception",
            row_severity: "temperature",
            saved_view_id: "needs_update",
        }),
        "driver_unreachable" => Some(TrackingExceptionTaxonomy {
            key: "driver_unreachable",
            label: "Driver unreachable",
            row_severity: "customer",
            saved_view_id: "needs_update",
        }),
        "carrier_non_responsive" | "carrier_nonresponsive" => Some(TrackingExceptionTaxonomy {
            key: "carrier_non_responsive",
            label: "Carrier non-responsive",
            row_severity: "customer",
            saved_view_id: "needs_update",
        }),
        "customer_escalation" | "customer" => Some(TrackingExceptionTaxonomy {
            key: "customer_escalation",
            label: "Customer escalation",
            row_severity: "customer",
            saved_view_id: "customer_escalations",
        }),
        "stloads_sync_failure" | "stloads_failed" | "sync_failed" | "loadboard_failed" => {
            Some(TrackingExceptionTaxonomy {
                key: "stloads_sync_failure",
                label: "STLoads sync failure",
                row_severity: "stloads",
                saved_view_id: "stloads_visibility",
            })
        }
        _ => None,
    }
}

fn tracking_exception_key(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

fn tracking_exception_label(value: Option<&str>) -> String {
    value
        .and_then(tracking_exception_taxonomy)
        .map(|taxonomy| taxonomy.label.to_string())
        .unwrap_or_else(|| operator_text(value))
}

fn tracking_stale_detection(
    input: &TrackingStaleDetectionInput,
) -> Result<TrackingStaleDetectionResult, String> {
    let now = tracking_parse_policy_timestamp(&input.now, "invalid_tracking_now")?;
    let threshold_minutes = tracking_stale_threshold_minutes(input);

    if tracking_terminal_status(&input.status) {
        return Ok(TrackingStaleDetectionResult {
            state: "current",
            threshold_minutes,
            reason: "Tracking closed for terminal load".to_string(),
            task_condition: None,
            task_action: "none",
        });
    }

    if input
        .last_tracking_at
        .as_deref()
        .unwrap_or("")
        .trim()
        .is_empty()
        && input.pickup_at.as_deref().unwrap_or("").trim().is_empty()
    {
        return Ok(TrackingStaleDetectionResult {
            state: "current",
            threshold_minutes,
            reason: "Tracking not required before pickup is scheduled".to_string(),
            task_condition: None,
            task_action: "none",
        });
    }

    if input
        .last_tracking_at
        .as_deref()
        .unwrap_or("")
        .trim()
        .is_empty()
    {
        return Ok(tracking_stale_result(
            "missing",
            threshold_minutes,
            "Active load has no tracking update".to_string(),
            Some("tracking_gap"),
            input.create_or_update_task,
        ));
    }

    let last_tracking_at = tracking_parse_policy_timestamp(
        input.last_tracking_at.as_deref().unwrap_or_default(),
        "invalid_last_tracking_at",
    )?;

    if let Some(next_expected_at) = input
        .next_expected_at
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        let next_expected_at =
            tracking_parse_policy_timestamp(next_expected_at, "invalid_next_expected_at")?;
        if next_expected_at < now {
            return Ok(tracking_stale_result(
                "stale",
                threshold_minutes,
                "Expected tracking update is overdue".to_string(),
                Some("stale_tracking"),
                input.create_or_update_task,
            ));
        }
    }

    let age_seconds = (now - last_tracking_at).num_seconds();
    if age_seconds > threshold_minutes * 60 {
        return Ok(tracking_stale_result(
            "stale",
            threshold_minutes,
            format!("Last tracking update is older than {threshold_minutes} minutes"),
            Some("stale_tracking"),
            input.create_or_update_task,
        ));
    }

    Ok(TrackingStaleDetectionResult {
        state: "current",
        threshold_minutes,
        reason: "Tracking is current".to_string(),
        task_condition: None,
        task_action: "none",
    })
}

fn tracking_stale_result(
    state: &'static str,
    threshold_minutes: i64,
    reason: String,
    task_condition: Option<&str>,
    create_or_update_task: bool,
) -> TrackingStaleDetectionResult {
    TrackingStaleDetectionResult {
        state,
        threshold_minutes,
        reason,
        task_condition: task_condition.map(str::to_string),
        task_action: if create_or_update_task {
            "create_or_update"
        } else {
            "none"
        },
    }
}

fn tracking_stale_threshold_minutes(input: &TrackingStaleDetectionInput) -> i64 {
    let mut thresholds = vec![tracking_status_stale_threshold_minutes(&input.status)];

    if let Some(mode) = input.mode.as_deref() {
        thresholds.push(match tracking_policy_token(mode).as_str() {
            "expedited" | "team" => 120,
            "parcel" | "small_package" => 180,
            "ltl" => 360,
            "intermodal" | "rail" => 480,
            _ => 360,
        });
    }

    if let Some(priority) = input.priority.as_deref() {
        thresholds.push(match tracking_policy_token(priority).as_str() {
            "critical" | "hot" => 60,
            "high" | "expedite" => 120,
            "low" => 480,
            _ => 360,
        });
    }

    if let Some(customer) = input.customer.as_deref() {
        let customer = tracking_policy_token(customer);
        if customer.contains("high_touch")
            || customer.contains("critical")
            || customer.contains("vip")
        {
            thresholds.push(120);
        }
    }

    if let Some(carrier) = input.carrier.as_deref() {
        let carrier = tracking_policy_token(carrier);
        if carrier.contains("manual") || carrier.contains("watch") {
            thresholds.push(180);
        }
    }

    thresholds.into_iter().min().unwrap_or(360)
}

fn tracking_status_stale_threshold_minutes(status: &str) -> i64 {
    match tracking_policy_token(status).as_str() {
        "in_transit" | "dispatched" => 240,
        "covered" | "assigned" => 360,
        "tendered" | "planned" => 480,
        _ => 360,
    }
}

fn tracking_terminal_status(status: &str) -> bool {
    matches!(
        tracking_policy_token(status).as_str(),
        "delivered" | "closed" | "cancelled" | "canceled" | "void"
    )
}

fn tracking_policy_token(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

fn tracking_parse_policy_timestamp(
    value: &str,
    error: &'static str,
) -> Result<chrono::DateTime<chrono::FixedOffset>, String> {
    chrono::DateTime::parse_from_rfc3339(value.trim()).map_err(|_| error.to_string())
}

fn tracking_late_pickup_risk_detection(
    input: &TrackingLatePickupRiskInput,
) -> Result<TrackingLatePickupRiskResult, String> {
    let now = tracking_parse_policy_timestamp(&input.now, "invalid_tracking_now")?;

    if tracking_terminal_status(&input.status) || tracking_pickup_completed(input) {
        return Ok(tracking_late_pickup_result(
            "clear",
            "Pickup is complete or load is closed".to_string(),
            "",
            None,
            None,
            false,
        ));
    }

    let Some(pickup_at) = input
        .pickup_at
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return Ok(tracking_late_pickup_result(
            "clear",
            "Pickup appointment is not scheduled",
            "",
            None,
            None,
            false,
        ));
    };
    let pickup_at = tracking_parse_policy_timestamp(pickup_at, "invalid_pickup_at")?;

    if now > pickup_at {
        return Ok(tracking_late_pickup_result(
            "late",
            "Pickup appointment is past due",
            "late-risk",
            Some("late_pickup"),
            Some("late_risk"),
            input.create_or_update_task,
        ));
    }

    if let Some(eta) = input
        .eta
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        let eta = tracking_parse_policy_timestamp(eta, "invalid_eta")?;
        if eta > pickup_at {
            return Ok(tracking_late_pickup_result(
                "risk",
                "ETA is after the pickup appointment",
                "late-risk",
                Some("late_pickup"),
                Some("late_risk"),
                input.create_or_update_task,
            ));
        }
    }

    if tracking_token_matches(
        input.carrier_response_state.as_deref(),
        &["unresponsive", "no_response", "carrier_non_responsive"],
    ) {
        return Ok(tracking_late_pickup_result(
            "risk",
            "Carrier has not responded",
            "customer",
            Some("late_pickup"),
            Some("late_risk"),
            input.create_or_update_task,
        ));
    }

    if tracking_token_matches(
        input.current_location_freshness.as_deref(),
        &["missing", "stale", "offline"],
    ) {
        return Ok(tracking_late_pickup_result(
            "watch",
            "Current location is stale or missing",
            "stale",
            Some("needs_update"),
            Some("stale_tracking"),
            input.create_or_update_task,
        ));
    }

    if tracking_optional_timestamp_age_minutes(input.last_check_call_at.as_deref(), now)?
        > Some(120)
    {
        return Ok(tracking_late_pickup_result(
            "watch",
            "Check call is older than 120 minutes",
            "check-call",
            Some("check_call_due"),
            Some("tracking_gap"),
            input.create_or_update_task,
        ));
    }

    if tracking_optional_timestamp_age_minutes(input.current_location_at.as_deref(), now)?
        > Some(180)
    {
        return Ok(tracking_late_pickup_result(
            "watch",
            "Current location update is older than 180 minutes",
            "stale",
            Some("needs_update"),
            Some("stale_tracking"),
            input.create_or_update_task,
        ));
    }

    Ok(tracking_late_pickup_result(
        "clear",
        "Pickup risk is clear",
        "",
        None,
        None,
        false,
    ))
}

fn tracking_late_pickup_result(
    state: &'static str,
    reason: impl Into<String>,
    row_severity: &'static str,
    saved_view_id: Option<&'static str>,
    task_condition: Option<&str>,
    create_or_update_task: bool,
) -> TrackingLatePickupRiskResult {
    TrackingLatePickupRiskResult {
        state,
        reason: reason.into(),
        row_severity,
        saved_view_id,
        task_condition: task_condition.map(str::to_string),
        task_action: if create_or_update_task && task_condition.is_some() {
            "create_or_update"
        } else {
            "none"
        },
    }
}

fn tracking_pickup_completed(input: &TrackingLatePickupRiskInput) -> bool {
    tracking_token_matches(
        input.pickup_arrival_status.as_deref(),
        &["arrived", "departed", "complete", "completed"],
    )
}

fn tracking_late_delivery_risk_detection(
    input: &TrackingLateDeliveryRiskInput,
) -> Result<TrackingLateDeliveryRiskResult, String> {
    let now = tracking_parse_policy_timestamp(&input.now, "invalid_tracking_now")?;

    if tracking_terminal_status(&input.status) || tracking_delivery_completed(input) {
        return Ok(tracking_late_delivery_result(
            "clear",
            "Delivery is complete or load is closed",
            "",
            None,
            None,
            false,
        ));
    }

    let Some(delivery_at) = input
        .delivery_at
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return Ok(tracking_late_delivery_result(
            "clear",
            "Delivery appointment is not scheduled",
            "",
            None,
            None,
            false,
        ));
    };
    let delivery_at = tracking_parse_policy_timestamp(delivery_at, "invalid_delivery_at")?;

    if now > delivery_at {
        return Ok(tracking_late_delivery_result(
            "late",
            "Delivery appointment is past due",
            "late-risk",
            Some("late_delivery"),
            Some("late_risk"),
            input.create_or_update_task,
        ));
    }

    if let Some(eta) = input
        .eta
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        let eta = tracking_parse_policy_timestamp(eta, "invalid_eta")?;
        if eta > delivery_at {
            return Ok(tracking_late_delivery_result(
                "risk",
                "ETA is after the delivery appointment",
                "late-risk",
                Some("late_delivery"),
                Some("late_risk"),
                input.create_or_update_task,
            ));
        }
    }

    if tracking_route_progress_behind(input) {
        return Ok(tracking_late_delivery_result(
            "risk",
            "Route progress is behind the delivery plan",
            "late-risk",
            Some("late_delivery"),
            Some("late_risk"),
            input.create_or_update_task,
        ));
    }

    if tracking_token_matches(
        input.carrier_response_state.as_deref(),
        &["unresponsive", "no_response", "carrier_non_responsive"],
    ) {
        return Ok(tracking_late_delivery_result(
            "risk",
            "Carrier has not responded",
            "customer",
            Some("late_delivery"),
            Some("late_risk"),
            input.create_or_update_task,
        ));
    }

    if tracking_weather_or_provider_risk(input) {
        return Ok(tracking_late_delivery_result(
            "watch",
            "Weather or provider signal may delay delivery",
            "late-risk",
            Some("late_delivery"),
            Some("late_risk"),
            input.create_or_update_task,
        ));
    }

    if tracking_token_matches(
        input.current_location_freshness.as_deref(),
        &["missing", "stale", "offline"],
    ) {
        return Ok(tracking_late_delivery_result(
            "watch",
            "Current location is stale or missing",
            "stale",
            Some("needs_update"),
            Some("stale_tracking"),
            input.create_or_update_task,
        ));
    }

    if tracking_optional_timestamp_age_minutes(input.last_check_call_at.as_deref(), now)?
        > Some(240)
    {
        return Ok(tracking_late_delivery_result(
            "watch",
            "Check call is older than 240 minutes",
            "check-call",
            Some("check_call_due"),
            Some("tracking_gap"),
            input.create_or_update_task,
        ));
    }

    if tracking_optional_timestamp_age_minutes(input.current_location_at.as_deref(), now)?
        > Some(240)
    {
        return Ok(tracking_late_delivery_result(
            "watch",
            "Current location update is older than 240 minutes",
            "stale",
            Some("needs_update"),
            Some("stale_tracking"),
            input.create_or_update_task,
        ));
    }

    Ok(tracking_late_delivery_result(
        "clear",
        "Delivery risk is clear",
        "",
        None,
        None,
        false,
    ))
}

fn tracking_late_delivery_result(
    state: &'static str,
    reason: impl Into<String>,
    row_severity: &'static str,
    saved_view_id: Option<&'static str>,
    task_condition: Option<&str>,
    create_or_update_task: bool,
) -> TrackingLateDeliveryRiskResult {
    TrackingLateDeliveryRiskResult {
        state,
        reason: reason.into(),
        row_severity,
        saved_view_id,
        task_condition: task_condition.map(str::to_string),
        task_action: if create_or_update_task && task_condition.is_some() {
            "create_or_update"
        } else {
            "none"
        },
    }
}

fn tracking_delivery_completed(input: &TrackingLateDeliveryRiskInput) -> bool {
    tracking_token_matches(
        input.delivery_arrival_status.as_deref(),
        &["arrived", "departed", "delivered", "complete", "completed"],
    )
}

fn tracking_route_progress_behind(input: &TrackingLateDeliveryRiskInput) -> bool {
    tracking_token_matches(
        input.route_progress_state.as_deref(),
        &["behind", "delayed", "off_track", "not_on_track"],
    ) || input
        .route_progress_percent
        .map(|percent| percent < 50)
        .unwrap_or(false)
}

fn tracking_weather_or_provider_risk(input: &TrackingLateDeliveryRiskInput) -> bool {
    tracking_token_matches(
        input.weather_risk_state.as_deref(),
        &["risk", "warning", "severe", "delay", "delayed"],
    ) || tracking_token_matches(
        input.provider_signal_state.as_deref(),
        &["risk", "warning", "degraded", "delayed", "provider_delay"],
    )
}

fn tracking_detention_risk_detection(
    input: &TrackingDetentionRiskInput,
) -> Result<TrackingDetentionRiskResult, String> {
    let now = tracking_parse_policy_timestamp(&input.now, "invalid_tracking_now")?;

    if tracking_terminal_status(&input.status) {
        return Ok(tracking_detention_result(
            "clear",
            "Load is closed",
            "",
            None,
            None,
            false,
            false,
            0,
            0,
        ));
    }

    let Some(arrived_at) = input
        .arrived_at
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return Ok(tracking_detention_result(
            "clear",
            "Arrival has not been recorded",
            "",
            None,
            None,
            false,
            false,
            0,
            0,
        ));
    };
    let arrived_at = tracking_parse_policy_timestamp(arrived_at, "invalid_arrived_at")?;

    let departed_at = input
        .departed_at
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| tracking_parse_policy_timestamp(value, "invalid_departed_at"))
        .transpose()?;

    let timer_end = departed_at.unwrap_or(now);
    let dwell_minutes = (timer_end - arrived_at).num_minutes().max(0);
    let free_minutes = input.facility_free_minutes.unwrap_or(120).max(0);
    let grace_minutes = input.facility_detention_grace_minutes.unwrap_or(30).max(0);
    let detention_minutes = (dwell_minutes - free_minutes).max(0);

    if tracking_stop_completed(input) {
        return Ok(tracking_detention_result(
            "clear",
            "Stop is complete",
            "",
            None,
            None,
            false,
            false,
            dwell_minutes,
            detention_minutes,
        ));
    }

    if tracking_arrived_before_appointment(input, arrived_at)? {
        return Ok(tracking_detention_result(
            "watch",
            "Driver arrived before the appointment window",
            "detention",
            Some("needs_update"),
            Some("detention_risk"),
            input.create_or_update_task,
            false,
            dwell_minutes,
            detention_minutes,
        ));
    }

    if detention_minutes > 0 {
        return Ok(tracking_detention_result(
            "risk",
            "Detention time is accruing",
            "detention",
            Some("needs_update"),
            Some("detention_risk"),
            input.create_or_update_task,
            input.link_billing_accessorial,
            dwell_minutes,
            detention_minutes,
        ));
    }

    if dwell_minutes + grace_minutes > free_minutes {
        return Ok(tracking_detention_result(
            "watch",
            "Facility free time is nearly exhausted",
            "detention",
            Some("needs_update"),
            Some("detention_risk"),
            input.create_or_update_task,
            false,
            dwell_minutes,
            detention_minutes,
        ));
    }

    Ok(tracking_detention_result(
        "clear",
        "Detention risk is clear",
        "",
        None,
        None,
        false,
        false,
        dwell_minutes,
        detention_minutes,
    ))
}

fn tracking_detention_result(
    state: &'static str,
    reason: impl Into<String>,
    row_severity: &'static str,
    saved_view_id: Option<&'static str>,
    task_condition: Option<&str>,
    create_or_update_task: bool,
    link_billing_accessorial: bool,
    dwell_minutes: i64,
    detention_minutes: i64,
) -> TrackingDetentionRiskResult {
    TrackingDetentionRiskResult {
        state,
        reason: reason.into(),
        row_severity,
        saved_view_id,
        task_condition: task_condition.map(str::to_string),
        task_action: if create_or_update_task && task_condition.is_some() {
            "create_or_update"
        } else {
            "none"
        },
        billing_action: if link_billing_accessorial && detention_minutes > 0 {
            "prepare_accessorial"
        } else {
            "none"
        },
        dwell_minutes,
        detention_minutes,
        timer_label: tracking_duration_label(dwell_minutes, "on site"),
    }
}

fn tracking_stop_completed(input: &TrackingDetentionRiskInput) -> bool {
    input
        .departed_at
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty())
        || tracking_token_matches(
            input.stop_status.as_deref(),
            &["departed", "complete", "completed"],
        )
}

fn tracking_arrived_before_appointment(
    input: &TrackingDetentionRiskInput,
    arrived_at: chrono::DateTime<chrono::FixedOffset>,
) -> Result<bool, String> {
    let Some(appointment_start) = input
        .appointment_start
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return Ok(false);
    };
    let appointment_start =
        tracking_parse_policy_timestamp(appointment_start, "invalid_appointment_start")?;
    Ok(arrived_at < appointment_start)
}

fn tracking_duration_label(minutes: i64, suffix: &str) -> String {
    let safe_minutes = minutes.max(0);
    let hours = safe_minutes / 60;
    let remaining_minutes = safe_minutes % 60;
    if hours > 0 {
        format!("{hours}h {remaining_minutes}m {suffix}")
    } else {
        format!("{remaining_minutes}m {suffix}")
    }
}

fn tracking_route_deviation_detection(
    input: &TrackingRouteDeviationInput,
) -> Result<TrackingRouteDeviationResult, String> {
    let source = input
        .current_location_source
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("unknown")
        .to_string();
    let confidence = input.current_location_confidence.unwrap_or(0);

    if tracking_terminal_status(&input.status) {
        return Ok(tracking_route_deviation_result(
            "clear",
            "Route tracking closed for terminal load",
            "",
            None,
            None,
            false,
            confidence,
            source,
            0.0,
        ));
    }

    if input.expected_route_points.is_empty() {
        return Ok(tracking_route_deviation_result(
            "clear",
            "Expected route is not available",
            "",
            None,
            None,
            false,
            0,
            source,
            0.0,
        ));
    }

    let Some(latitude) = input.current_latitude else {
        return Ok(tracking_route_deviation_result(
            "clear",
            "Current location is not available",
            "",
            None,
            None,
            false,
            0,
            source,
            0.0,
        ));
    };
    let Some(longitude) = input.current_longitude else {
        return Ok(tracking_route_deviation_result(
            "clear",
            "Current location is not available",
            "",
            None,
            None,
            false,
            0,
            source,
            0.0,
        ));
    };

    if !tracking_valid_coordinate(latitude, longitude) {
        return Err("invalid_current_location".to_string());
    }
    if input
        .expected_route_points
        .iter()
        .any(|point| !tracking_valid_coordinate(point.latitude, point.longitude))
    {
        return Err("invalid_expected_route".to_string());
    }

    if confidence < 50 {
        return Ok(tracking_route_deviation_result(
            "watch",
            "Location confidence is too low for route deviation",
            "stale",
            Some("needs_update"),
            None,
            false,
            confidence,
            source,
            0.0,
        ));
    }

    let nearest_distance = input
        .expected_route_points
        .iter()
        .map(|point| tracking_distance_miles(latitude, longitude, point.latitude, point.longitude))
        .fold(f64::INFINITY, f64::min);

    if nearest_distance > input.deviation_threshold_miles.max(1.0) {
        return Ok(tracking_route_deviation_result(
            "risk",
            "Current location is off the expected route",
            "route",
            Some("needs_update"),
            Some("route_deviation"),
            input.create_or_update_task,
            confidence,
            source,
            nearest_distance,
        ));
    }

    Ok(tracking_route_deviation_result(
        "clear",
        "Route position is within expected range",
        "",
        None,
        None,
        false,
        confidence,
        source,
        nearest_distance,
    ))
}

fn tracking_route_deviation_result(
    state: &'static str,
    reason: impl Into<String>,
    row_severity: &'static str,
    saved_view_id: Option<&'static str>,
    task_condition: Option<&str>,
    create_or_update_task: bool,
    confidence: u8,
    source: String,
    nearest_route_distance_miles: f64,
) -> TrackingRouteDeviationResult {
    TrackingRouteDeviationResult {
        state,
        reason: reason.into(),
        row_severity,
        saved_view_id,
        task_condition: task_condition.map(str::to_string),
        task_action: if create_or_update_task && task_condition.is_some() {
            "create_or_update"
        } else {
            "none"
        },
        confidence,
        source,
        nearest_route_distance_miles,
    }
}

fn tracking_valid_coordinate(latitude: f64, longitude: f64) -> bool {
    latitude.is_finite()
        && longitude.is_finite()
        && (-90.0..=90.0).contains(&latitude)
        && (-180.0..=180.0).contains(&longitude)
}

fn tracking_distance_miles(
    latitude_a: f64,
    longitude_a: f64,
    latitude_b: f64,
    longitude_b: f64,
) -> f64 {
    let earth_radius_miles = 3958.8_f64;
    let lat_a = latitude_a.to_radians();
    let lat_b = latitude_b.to_radians();
    let delta_lat = (latitude_b - latitude_a).to_radians();
    let delta_lon = (longitude_b - longitude_a).to_radians();
    let haversine = (delta_lat / 2.0).sin().powi(2)
        + lat_a.cos() * lat_b.cos() * (delta_lon / 2.0).sin().powi(2);
    2.0 * earth_radius_miles * haversine.sqrt().asin()
}

fn tracking_temperature_exception_detection(
    input: &TrackingTemperatureExceptionInput,
) -> Result<TrackingTemperatureExceptionResult, String> {
    let now = tracking_parse_policy_timestamp(&input.now, "invalid_tracking_now")?;
    let source = input
        .source
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("unknown")
        .to_string();
    let timestamp = format_optional_timestamp(input.reading_at.as_deref());
    let reading_label = input
        .reading_fahrenheit
        .map(|value| format!("{value:.1} F"))
        .unwrap_or_else(|| "Missing".to_string());
    let threshold_label =
        tracking_temperature_threshold_label(input.minimum_fahrenheit, input.maximum_fahrenheit);
    let customer_history_label = if input.customer_history_allowed {
        "Available"
    } else {
        "Restricted"
    }
    .to_string();

    if tracking_terminal_status(&input.status) {
        return Ok(tracking_temperature_result(
            "clear",
            "Temperature tracking closed for terminal load",
            "",
            None,
            None,
            false,
            reading_label,
            threshold_label,
            source,
            timestamp,
            customer_history_label,
        ));
    }

    if !tracking_temperature_required(input.equipment_type.as_deref()) {
        return Ok(tracking_temperature_result(
            "clear",
            "Temperature tracking is not required for this equipment",
            "",
            None,
            None,
            false,
            reading_label,
            threshold_label,
            source,
            timestamp,
            customer_history_label,
        ));
    }

    if tracking_token_matches(
        input.sensor_state.as_deref(),
        &["offline", "failed", "missing", "sensor_gap"],
    ) {
        return Ok(tracking_temperature_result(
            "watch",
            "Temperature sensor is offline",
            "temperature",
            Some("needs_update"),
            Some("tracking_gap"),
            input.create_or_update_task,
            reading_label,
            threshold_label,
            source,
            timestamp,
            customer_history_label,
        ));
    }

    let Some(reading) = input.reading_fahrenheit else {
        return Ok(tracking_temperature_result(
            "watch",
            "Temperature reading is missing",
            "temperature",
            Some("needs_update"),
            Some("tracking_gap"),
            input.create_or_update_task,
            reading_label,
            threshold_label,
            source,
            timestamp,
            customer_history_label,
        ));
    };

    if !reading.is_finite() {
        return Err("invalid_temperature_reading".to_string());
    }

    if tracking_optional_timestamp_age_minutes(input.reading_at.as_deref(), now)? > Some(120) {
        return Ok(tracking_temperature_result(
            "watch",
            "Temperature sensor has not updated",
            "temperature",
            Some("needs_update"),
            Some("tracking_gap"),
            input.create_or_update_task,
            reading_label,
            threshold_label,
            source,
            timestamp,
            customer_history_label,
        ));
    }

    if let Some(minimum) = input.minimum_fahrenheit {
        if reading < minimum {
            return Ok(tracking_temperature_result(
                "exception",
                "Temperature is below minimum threshold",
                "temperature",
                Some("needs_update"),
                Some("temperature_exception"),
                input.create_or_update_task,
                reading_label,
                threshold_label,
                source,
                timestamp,
                customer_history_label,
            ));
        }
    }

    if let Some(maximum) = input.maximum_fahrenheit {
        if reading > maximum {
            return Ok(tracking_temperature_result(
                "exception",
                "Temperature is above maximum threshold",
                "temperature",
                Some("needs_update"),
                Some("temperature_exception"),
                input.create_or_update_task,
                reading_label,
                threshold_label,
                source,
                timestamp,
                customer_history_label,
            ));
        }
    }

    Ok(tracking_temperature_result(
        "clear",
        "Temperature is within threshold",
        "",
        None,
        None,
        false,
        reading_label,
        threshold_label,
        source,
        timestamp,
        customer_history_label,
    ))
}

fn tracking_temperature_result(
    state: &'static str,
    reason: impl Into<String>,
    row_severity: &'static str,
    saved_view_id: Option<&'static str>,
    task_condition: Option<&str>,
    create_or_update_task: bool,
    reading_label: String,
    threshold_label: String,
    source: String,
    timestamp: String,
    customer_history_label: String,
) -> TrackingTemperatureExceptionResult {
    TrackingTemperatureExceptionResult {
        state,
        reason: reason.into(),
        row_severity,
        saved_view_id,
        task_condition: task_condition.map(str::to_string),
        task_action: if create_or_update_task && task_condition.is_some() {
            "create_or_update"
        } else {
            "none"
        },
        reading_label,
        threshold_label,
        source,
        timestamp,
        customer_history_label,
    }
}

fn tracking_temperature_required(equipment_type: Option<&str>) -> bool {
    tracking_token_matches(
        equipment_type,
        &[
            "reefer",
            "refrigerated",
            "temperature_controlled",
            "temp_controlled",
        ],
    )
}

fn tracking_temperature_threshold_label(minimum: Option<f64>, maximum: Option<f64>) -> String {
    match (minimum, maximum) {
        (Some(minimum), Some(maximum)) => format!("{minimum:.1} F to {maximum:.1} F"),
        (Some(minimum), None) => format!("Minimum {minimum:.1} F"),
        (None, Some(maximum)) => format!("Maximum {maximum:.1} F"),
        (None, None) => "No threshold".to_string(),
    }
}

fn tracking_driver_unreachable_workflow(
    input: &TrackingDriverUnreachableInput,
) -> Result<TrackingDriverUnreachableResult, String> {
    let _now = tracking_parse_policy_timestamp(&input.now, "invalid_tracking_now")?;
    let audit_summary = tracking_driver_contact_audit_summary(&input.attempts)?;
    let last_attempt_label = input
        .attempts
        .iter()
        .filter_map(|attempt| {
            tracking_parse_policy_timestamp(&attempt.attempted_at, "invalid_contact_attempt_at")
                .ok()
        })
        .max()
        .map(|timestamp| format_short_timestamp(&timestamp.to_rfc3339()))
        .unwrap_or_else(|| "-".to_string());

    if tracking_terminal_status(&input.status) {
        return Ok(tracking_driver_unreachable_result(
            "clear",
            "Driver contact closed for terminal load",
            "",
            None,
            None,
            false,
            false,
            0,
            last_attempt_label,
            audit_summary,
        ));
    }

    if input
        .attempts
        .iter()
        .any(|attempt| tracking_driver_contact_success(&attempt.outcome))
    {
        return Ok(tracking_driver_unreachable_result(
            "clear",
            "Driver contact is resolved",
            "",
            None,
            None,
            false,
            false,
            0,
            last_attempt_label,
            audit_summary,
        ));
    }

    let failed_attempts = input
        .attempts
        .iter()
        .filter(|attempt| tracking_driver_contact_failure(&attempt.outcome))
        .count();

    if failed_attempts >= input.escalation_attempt_threshold.max(1) {
        return Ok(tracking_driver_unreachable_result(
            "escalate",
            "Driver unreachable escalation threshold reached",
            "customer",
            Some("needs_update"),
            Some("driver_unreachable"),
            input.create_or_update_task,
            input.escalation_enabled,
            failed_attempts,
            last_attempt_label,
            audit_summary,
        ));
    }

    if failed_attempts >= input.failed_attempt_threshold.max(1) {
        return Ok(tracking_driver_unreachable_result(
            "unresolved",
            "Driver is unreachable after configured attempts",
            "customer",
            Some("needs_update"),
            Some("driver_unreachable"),
            input.create_or_update_task,
            false,
            failed_attempts,
            last_attempt_label,
            audit_summary,
        ));
    }

    if failed_attempts > 0 {
        return Ok(tracking_driver_unreachable_result(
            "watch",
            "Driver contact attempts are unresolved",
            "check-call",
            Some("check_call_due"),
            None,
            false,
            false,
            failed_attempts,
            last_attempt_label,
            audit_summary,
        ));
    }

    Ok(tracking_driver_unreachable_result(
        "clear",
        "Driver contact is current",
        "",
        None,
        None,
        false,
        false,
        0,
        last_attempt_label,
        audit_summary,
    ))
}

fn tracking_driver_unreachable_result(
    state: &'static str,
    reason: impl Into<String>,
    row_severity: &'static str,
    saved_view_id: Option<&'static str>,
    task_condition: Option<&str>,
    create_or_update_task: bool,
    escalation_enabled: bool,
    failed_attempts: usize,
    last_attempt_label: String,
    audit_summary: Vec<String>,
) -> TrackingDriverUnreachableResult {
    TrackingDriverUnreachableResult {
        state,
        reason: reason.into(),
        row_severity,
        saved_view_id,
        task_condition: task_condition.map(str::to_string),
        task_action: if create_or_update_task && task_condition.is_some() {
            "create_or_update"
        } else {
            "none"
        },
        escalation_action: if escalation_enabled && task_condition.is_some() {
            "create_or_update"
        } else {
            "none"
        },
        failed_attempts,
        last_attempt_label,
        audit_summary,
    }
}

fn tracking_driver_contact_audit_summary(
    attempts: &[TrackingDriverContactAttempt],
) -> Result<Vec<String>, String> {
    attempts
        .iter()
        .map(|attempt| {
            let attempted_at = tracking_parse_policy_timestamp(
                &attempt.attempted_at,
                "invalid_contact_attempt_at",
            )?;
            Ok(format!(
                "{} | {} | {}",
                format_short_timestamp(&attempted_at.to_rfc3339()),
                tracking_policy_token(&attempt.method),
                tracking_policy_token(&attempt.outcome)
            ))
        })
        .collect()
}

fn tracking_driver_contact_success(outcome: &str) -> bool {
    matches!(
        tracking_policy_token(outcome).as_str(),
        "answered" | "reached" | "connected" | "resolved" | "callback"
    )
}

fn tracking_driver_contact_failure(outcome: &str) -> bool {
    matches!(
        tracking_policy_token(outcome).as_str(),
        "no_answer" | "failed" | "voicemail" | "busy" | "undelivered" | "no_response"
    )
}

fn tracking_carrier_non_responsive_workflow(
    input: &TrackingCarrierNonResponsiveInput,
) -> Result<TrackingCarrierNonResponsiveResult, String> {
    let _now = tracking_parse_policy_timestamp(&input.now, "invalid_tracking_now")?;
    let audit_summary = tracking_carrier_update_audit_summary(&input.attempts)?;
    let last_attempt_label = input
        .attempts
        .iter()
        .filter_map(|attempt| {
            tracking_parse_policy_timestamp(
                &attempt.attempted_at,
                "invalid_carrier_update_attempt_at",
            )
            .ok()
        })
        .max()
        .map(|timestamp| format_short_timestamp(&timestamp.to_rfc3339()))
        .unwrap_or_else(|| "-".to_string());

    if tracking_terminal_status(&input.status) {
        return Ok(tracking_carrier_non_responsive_result(
            "clear",
            "Carrier update workflow closed for terminal load",
            "",
            None,
            None,
            false,
            false,
            0,
            last_attempt_label,
            None,
            audit_summary,
        ));
    }

    if input
        .attempts
        .iter()
        .any(|attempt| tracking_carrier_update_success(&attempt.outcome))
    {
        return Ok(tracking_carrier_non_responsive_result(
            "clear",
            "Carrier update request is resolved",
            "",
            None,
            None,
            false,
            false,
            0,
            last_attempt_label,
            None,
            audit_summary,
        ));
    }

    let failed_attempts = input
        .attempts
        .iter()
        .filter(|attempt| tracking_carrier_update_unresolved(&attempt.outcome))
        .count();

    if failed_attempts >= input.escalation_attempt_threshold.max(1) {
        let performance_event = tracking_carrier_performance_event(input, failed_attempts);
        return Ok(tracking_carrier_non_responsive_result(
            "escalate",
            "Carrier non-response escalation threshold reached",
            "customer",
            Some("needs_update"),
            Some("carrier_non_responsive"),
            input.create_or_update_task,
            input.escalation_enabled,
            failed_attempts,
            last_attempt_label,
            performance_event,
            audit_summary,
        ));
    }

    if failed_attempts >= input.failed_attempt_threshold.max(1) {
        let performance_event = tracking_carrier_performance_event(input, failed_attempts);
        return Ok(tracking_carrier_non_responsive_result(
            "unresolved",
            "Carrier is non-responsive after configured update requests",
            "customer",
            Some("needs_update"),
            Some("carrier_non_responsive"),
            input.create_or_update_task,
            false,
            failed_attempts,
            last_attempt_label,
            performance_event,
            audit_summary,
        ));
    }

    if failed_attempts > 0 {
        return Ok(tracking_carrier_non_responsive_result(
            "watch",
            "Carrier update requests are unresolved",
            "check-call",
            Some("needs_update"),
            None,
            false,
            false,
            failed_attempts,
            last_attempt_label,
            None,
            audit_summary,
        ));
    }

    Ok(tracking_carrier_non_responsive_result(
        "clear",
        "Carrier update request is current",
        "",
        None,
        None,
        false,
        false,
        0,
        last_attempt_label,
        None,
        audit_summary,
    ))
}

fn tracking_carrier_non_responsive_result(
    state: &'static str,
    reason: impl Into<String>,
    row_severity: &'static str,
    saved_view_id: Option<&'static str>,
    task_condition: Option<&str>,
    create_or_update_task: bool,
    escalation_enabled: bool,
    failed_attempts: usize,
    last_attempt_label: String,
    performance_event: Option<String>,
    audit_summary: Vec<String>,
) -> TrackingCarrierNonResponsiveResult {
    TrackingCarrierNonResponsiveResult {
        state,
        reason: reason.into(),
        row_severity,
        saved_view_id,
        task_condition: task_condition.map(str::to_string),
        task_action: if create_or_update_task && task_condition.is_some() {
            "create_or_update"
        } else {
            "none"
        },
        escalation_action: if escalation_enabled && task_condition.is_some() {
            "create_or_update"
        } else {
            "none"
        },
        failed_attempts,
        last_attempt_label,
        performance_event,
        audit_summary,
    }
}

fn tracking_carrier_update_audit_summary(
    attempts: &[TrackingCarrierUpdateAttempt],
) -> Result<Vec<String>, String> {
    attempts
        .iter()
        .map(|attempt| {
            let attempted_at = tracking_parse_policy_timestamp(
                &attempt.attempted_at,
                "invalid_carrier_update_attempt_at",
            )?;
            Ok(format!(
                "{} | {} | {} | {}",
                format_short_timestamp(&attempted_at.to_rfc3339()),
                tracking_policy_token(&attempt.channel),
                tracking_policy_token(&attempt.outcome),
                tracking_policy_token(&attempt.requested_update)
            ))
        })
        .collect()
}

fn tracking_carrier_update_success(outcome: &str) -> bool {
    matches!(
        tracking_policy_token(outcome).as_str(),
        "received" | "responded" | "answered" | "updated" | "resolved"
    )
}

fn tracking_carrier_update_unresolved(outcome: &str) -> bool {
    matches!(
        tracking_policy_token(outcome).as_str(),
        "no_response" | "no_answer" | "failed" | "pending" | "voicemail" | "timeout"
    )
}

fn tracking_carrier_performance_event(
    input: &TrackingCarrierNonResponsiveInput,
    failed_attempts: usize,
) -> Option<String> {
    if !input.performance_reporting_enabled {
        return None;
    }
    let carrier = input
        .carrier_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("Unknown carrier");
    Some(format!(
        "carrier_non_responsive:{carrier}:{failed_attempts}"
    ))
}

fn tracking_token_matches(value: Option<&str>, matches: &[&str]) -> bool {
    value
        .map(tracking_policy_token)
        .map(|token| matches.iter().any(|candidate| token == *candidate))
        .unwrap_or(false)
}

fn tracking_optional_timestamp_age_minutes(
    value: Option<&str>,
    now: chrono::DateTime<chrono::FixedOffset>,
) -> Result<Option<i64>, String> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    let timestamp = tracking_parse_policy_timestamp(value, "invalid_tracking_timestamp")?;
    Ok(Some((now - timestamp).num_minutes()))
}

fn tracking_severity_token(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .replace(['_', '-'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn format_optional_timestamp(value: Option<&str>) -> String {
    value
        .map(format_short_timestamp)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "-".to_string())
}

fn format_short_timestamp(value: &str) -> String {
    let value = value.trim();
    if value.len() >= 16 {
        value[..16].replace('T', " ")
    } else if value.is_empty() {
        "-".to_string()
    } else {
        value.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracking_lane_uses_plain_operator_text() {
        assert_eq!(
            tracking_lane(Some("Dallas, TX"), Some("Tulsa, OK")),
            "Dallas, TX -> Tulsa, OK"
        );
        assert_eq!(tracking_lane(None, None), "-");
    }

    #[test]
    fn tracking_table_column_count_matches_rendered_headers() {
        assert_eq!(TRACKING_COLUMNS, 20);
    }

    #[test]
    fn tracking_state_labels_are_operator_facing() {
        assert_eq!(tracking_state_label(Some("missing")), "Missing");
        assert_eq!(tracking_state_label(Some("tracking_gap")), "Tracking gap");
        assert_eq!(tracking_state_label(None), "-");
    }

    #[test]
    fn tracking_exception_taxonomy_classifies_required_exception_keys() {
        let expected = [
            (
                "no_tracking_update",
                "No tracking update",
                "stale",
                "needs_update",
            ),
            ("gps_offline", "GPS offline", "gps", "no_gps"),
            ("gps_stale", "GPS stale", "gps", "no_gps"),
            (
                "late_pickup_risk",
                "Late pickup risk",
                "late-risk",
                "late_pickup",
            ),
            (
                "late_delivery_risk",
                "Late delivery risk",
                "late-risk",
                "late_delivery",
            ),
            (
                "missed_appointment",
                "Missed appointment",
                "late-risk",
                "late_delivery",
            ),
            (
                "detention_risk",
                "Detention risk",
                "detention",
                "needs_update",
            ),
            (
                "route_deviation",
                "Route deviation",
                "route",
                "needs_update",
            ),
            (
                "temperature_exception",
                "Temperature exception",
                "temperature",
                "needs_update",
            ),
            (
                "driver_unreachable",
                "Driver unreachable",
                "customer",
                "needs_update",
            ),
            (
                "carrier_non_responsive",
                "Carrier non-responsive",
                "customer",
                "needs_update",
            ),
            (
                "customer_escalation",
                "Customer escalation",
                "customer",
                "customer_escalations",
            ),
            (
                "stloads_sync_failure",
                "STLoads sync failure",
                "stloads",
                "stloads_visibility",
            ),
        ];

        for (key, label, severity, saved_view) in expected {
            let taxonomy = tracking_exception_taxonomy(key).expect("stable taxonomy key");
            assert_eq!(taxonomy.key, key);
            assert_eq!(taxonomy.label, label);
            assert_eq!(taxonomy.row_severity, severity);
            assert_eq!(taxonomy.saved_view_id, saved_view);
        }

        assert!(tracking_exception_taxonomy("unknown_exception").is_none());

        let mut load = tracking_test_load();
        load.exception_state = Some("carrier_non_responsive".to_string());
        assert_eq!(
            tracking_row_class(&load),
            "tracking-row tracking-row-customer"
        );

        load.exception_state = Some("stloads_sync_failure".to_string());
        assert_eq!(
            tracking_row_class(&load),
            "tracking-row tracking-row-stloads"
        );
    }

    #[test]
    fn tracking_stale_detection_applies_thresholds_and_task_policy_boundaries() {
        let base = TrackingStaleDetectionInput {
            now: "2026-05-27T20:00:00Z".to_string(),
            status: "in_transit".to_string(),
            customer: Some("Acme high touch".to_string()),
            carrier: Some("Manual carrier".to_string()),
            mode: Some("expedited".to_string()),
            priority: Some("critical".to_string()),
            pickup_at: Some("2026-05-27T08:00:00Z".to_string()),
            last_tracking_at: Some("2026-05-27T19:00:00Z".to_string()),
            next_expected_at: None,
            create_or_update_task: true,
        };

        let fresh = tracking_stale_detection(&base).expect("fresh policy");
        assert_eq!(fresh.state, "current");
        assert_eq!(fresh.threshold_minutes, 60);
        assert_eq!(fresh.reason, "Tracking is current");
        assert_eq!(fresh.task_action, "none");

        let mut stale = base.clone();
        stale.last_tracking_at = Some("2026-05-27T18:59:59Z".to_string());
        let stale_result = tracking_stale_detection(&stale).expect("stale policy");
        assert_eq!(stale_result.state, "stale");
        assert_eq!(
            stale_result.reason,
            "Last tracking update is older than 60 minutes"
        );
        assert_eq!(
            stale_result.task_condition,
            Some("stale_tracking".to_string())
        );
        assert_eq!(stale_result.task_action, "create_or_update");

        let mut missing = base.clone();
        missing.last_tracking_at = None;
        let missing_result = tracking_stale_detection(&missing).expect("missing policy");
        assert_eq!(missing_result.state, "missing");
        assert_eq!(missing_result.reason, "Active load has no tracking update");
        assert_eq!(
            missing_result.task_condition,
            Some("tracking_gap".to_string())
        );
        assert_eq!(missing_result.task_action, "create_or_update");

        let mut next_expected = base.clone();
        next_expected.last_tracking_at = Some("2026-05-27T19:50:00Z".to_string());
        next_expected.next_expected_at = Some("2026-05-27T19:45:00Z".to_string());
        let expected_result =
            tracking_stale_detection(&next_expected).expect("next expected policy");
        assert_eq!(expected_result.state, "stale");
        assert_eq!(
            expected_result.reason,
            "Expected tracking update is overdue"
        );

        let mut terminal = base.clone();
        terminal.status = "delivered".to_string();
        terminal.last_tracking_at = None;
        let terminal_result = tracking_stale_detection(&terminal).expect("terminal policy");
        assert_eq!(terminal_result.state, "current");
        assert_eq!(terminal_result.reason, "Tracking closed for terminal load");
        assert_eq!(terminal_result.task_action, "none");

        let mut invalid = base;
        invalid.now = "not-a-date".to_string();
        assert_eq!(
            tracking_stale_detection(&invalid).unwrap_err(),
            "invalid_tracking_now"
        );
    }

    #[test]
    fn tracking_late_pickup_risk_uses_eta_check_calls_location_and_carrier_response() {
        let base = TrackingLatePickupRiskInput {
            now: "2026-05-27T20:00:00Z".to_string(),
            status: "dispatched".to_string(),
            pickup_at: Some("2026-05-27T21:00:00Z".to_string()),
            pickup_arrival_status: None,
            eta: Some("2026-05-27T20:45:00Z".to_string()),
            current_location_at: Some("2026-05-27T19:00:00Z".to_string()),
            current_location_freshness: Some("current".to_string()),
            last_check_call_at: Some("2026-05-27T19:15:00Z".to_string()),
            carrier_response_state: Some("responsive".to_string()),
            create_or_update_task: true,
        };

        let clear = tracking_late_pickup_risk_detection(&base).expect("clear pickup risk");
        assert_eq!(clear.state, "clear");
        assert_eq!(clear.reason, "Pickup risk is clear");
        assert_eq!(clear.task_action, "none");

        let mut late = base.clone();
        late.now = "2026-05-27T21:01:00Z".to_string();
        let late_result = tracking_late_pickup_risk_detection(&late).expect("late pickup");
        assert_eq!(late_result.state, "late");
        assert_eq!(late_result.reason, "Pickup appointment is past due");
        assert_eq!(late_result.row_severity, "late-risk");
        assert_eq!(late_result.saved_view_id, Some("late_pickup"));
        assert_eq!(late_result.task_condition, Some("late_risk".to_string()));
        assert_eq!(late_result.task_action, "create_or_update");

        let mut eta = base.clone();
        eta.eta = Some("2026-05-27T21:30:00Z".to_string());
        let eta_result = tracking_late_pickup_risk_detection(&eta).expect("eta pickup risk");
        assert_eq!(eta_result.state, "risk");
        assert_eq!(eta_result.reason, "ETA is after the pickup appointment");

        let mut carrier = base.clone();
        carrier.carrier_response_state = Some("carrier_non_responsive".to_string());
        let carrier_result =
            tracking_late_pickup_risk_detection(&carrier).expect("carrier pickup risk");
        assert_eq!(carrier_result.state, "risk");
        assert_eq!(carrier_result.reason, "Carrier has not responded");
        assert_eq!(carrier_result.row_severity, "customer");

        let mut location = base.clone();
        location.current_location_freshness = Some("stale".to_string());
        let location_result =
            tracking_late_pickup_risk_detection(&location).expect("location pickup risk");
        assert_eq!(location_result.state, "watch");
        assert_eq!(
            location_result.reason,
            "Current location is stale or missing"
        );
        assert_eq!(
            location_result.task_condition,
            Some("stale_tracking".to_string())
        );

        let mut check_call = base.clone();
        check_call.last_check_call_at = Some("2026-05-27T17:59:00Z".to_string());
        let check_call_result =
            tracking_late_pickup_risk_detection(&check_call).expect("check call pickup risk");
        assert_eq!(check_call_result.state, "watch");
        assert_eq!(
            check_call_result.reason,
            "Check call is older than 120 minutes"
        );
        assert_eq!(check_call_result.saved_view_id, Some("check_call_due"));

        let mut completed = base.clone();
        completed.pickup_arrival_status = Some("arrived".to_string());
        completed.eta = Some("2026-05-27T22:00:00Z".to_string());
        let completed_result =
            tracking_late_pickup_risk_detection(&completed).expect("completed pickup");
        assert_eq!(completed_result.state, "clear");
        assert_eq!(
            completed_result.reason,
            "Pickup is complete or load is closed"
        );

        let mut invalid = base;
        invalid.pickup_at = Some("not-a-date".to_string());
        assert_eq!(
            tracking_late_pickup_risk_detection(&invalid).unwrap_err(),
            "invalid_pickup_at"
        );
    }

    #[test]
    fn tracking_late_delivery_risk_uses_eta_progress_weather_location_and_check_calls() {
        let base = TrackingLateDeliveryRiskInput {
            now: "2026-05-27T20:00:00Z".to_string(),
            status: "in_transit".to_string(),
            delivery_at: Some("2026-05-28T02:00:00Z".to_string()),
            delivery_arrival_status: None,
            eta: Some("2026-05-28T01:30:00Z".to_string()),
            current_location_at: Some("2026-05-27T19:15:00Z".to_string()),
            current_location_freshness: Some("current".to_string()),
            last_check_call_at: Some("2026-05-27T19:30:00Z".to_string()),
            route_progress_state: Some("on_track".to_string()),
            route_progress_percent: Some(82),
            weather_risk_state: Some("clear".to_string()),
            provider_signal_state: Some("healthy".to_string()),
            carrier_response_state: Some("responsive".to_string()),
            create_or_update_task: true,
        };

        let clear = tracking_late_delivery_risk_detection(&base).expect("clear delivery risk");
        assert_eq!(clear.state, "clear");
        assert_eq!(clear.reason, "Delivery risk is clear");
        assert_eq!(clear.task_action, "none");

        let mut late = base.clone();
        late.now = "2026-05-28T02:01:00Z".to_string();
        let late_result = tracking_late_delivery_risk_detection(&late).expect("late delivery");
        assert_eq!(late_result.state, "late");
        assert_eq!(late_result.reason, "Delivery appointment is past due");
        assert_eq!(late_result.row_severity, "late-risk");
        assert_eq!(late_result.saved_view_id, Some("late_delivery"));
        assert_eq!(late_result.task_condition, Some("late_risk".to_string()));
        assert_eq!(late_result.task_action, "create_or_update");

        let mut eta = base.clone();
        eta.eta = Some("2026-05-28T03:00:00Z".to_string());
        let eta_result = tracking_late_delivery_risk_detection(&eta).expect("eta delivery risk");
        assert_eq!(eta_result.state, "risk");
        assert_eq!(eta_result.reason, "ETA is after the delivery appointment");

        let mut progress = base.clone();
        progress.route_progress_state = Some("behind".to_string());
        progress.route_progress_percent = Some(35);
        let progress_result =
            tracking_late_delivery_risk_detection(&progress).expect("progress delivery risk");
        assert_eq!(progress_result.state, "risk");
        assert_eq!(
            progress_result.reason,
            "Route progress is behind the delivery plan"
        );

        let mut weather = base.clone();
        weather.weather_risk_state = Some("severe".to_string());
        let weather_result =
            tracking_late_delivery_risk_detection(&weather).expect("weather delivery risk");
        assert_eq!(weather_result.state, "watch");
        assert_eq!(
            weather_result.reason,
            "Weather or provider signal may delay delivery"
        );
        assert_eq!(weather_result.saved_view_id, Some("late_delivery"));

        let mut location = base.clone();
        location.current_location_freshness = Some("stale".to_string());
        let location_result =
            tracking_late_delivery_risk_detection(&location).expect("location delivery risk");
        assert_eq!(location_result.state, "watch");
        assert_eq!(
            location_result.reason,
            "Current location is stale or missing"
        );
        assert_eq!(
            location_result.task_condition,
            Some("stale_tracking".to_string())
        );

        let mut check_call = base.clone();
        check_call.last_check_call_at = Some("2026-05-27T15:59:00Z".to_string());
        let check_call_result =
            tracking_late_delivery_risk_detection(&check_call).expect("check call delivery risk");
        assert_eq!(check_call_result.state, "watch");
        assert_eq!(
            check_call_result.reason,
            "Check call is older than 240 minutes"
        );
        assert_eq!(check_call_result.saved_view_id, Some("check_call_due"));

        let mut completed = base.clone();
        completed.delivery_arrival_status = Some("delivered".to_string());
        completed.eta = Some("2026-05-28T03:00:00Z".to_string());
        let completed_result =
            tracking_late_delivery_risk_detection(&completed).expect("completed delivery");
        assert_eq!(completed_result.state, "clear");
        assert_eq!(
            completed_result.reason,
            "Delivery is complete or load is closed"
        );

        let mut invalid = base;
        invalid.delivery_at = Some("not-a-date".to_string());
        assert_eq!(
            tracking_late_delivery_risk_detection(&invalid).unwrap_err(),
            "invalid_delivery_at"
        );
    }

    #[test]
    fn tracking_detention_risk_uses_arrival_windows_dwell_rules_and_stop_status() {
        let base = TrackingDetentionRiskInput {
            now: "2026-05-27T20:00:00Z".to_string(),
            status: "at_pickup".to_string(),
            stop_status: Some("arrived".to_string()),
            stop_kind: "pickup".to_string(),
            arrived_at: Some("2026-05-27T18:30:00Z".to_string()),
            appointment_start: Some("2026-05-27T18:00:00Z".to_string()),
            appointment_end: Some("2026-05-27T19:00:00Z".to_string()),
            departed_at: None,
            facility_free_minutes: Some(120),
            facility_detention_grace_minutes: Some(30),
            create_or_update_task: true,
            link_billing_accessorial: true,
        };

        let clear = tracking_detention_risk_detection(&base).expect("clear detention risk");
        assert_eq!(clear.state, "clear");
        assert_eq!(clear.reason, "Detention risk is clear");
        assert_eq!(clear.dwell_minutes, 90);
        assert_eq!(clear.detention_minutes, 0);
        assert_eq!(clear.timer_label, "1h 30m on site");
        assert_eq!(clear.task_action, "none");
        assert_eq!(clear.billing_action, "none");

        let mut warning = base.clone();
        warning.now = "2026-05-27T20:15:00Z".to_string();
        let warning_result =
            tracking_detention_risk_detection(&warning).expect("detention warning");
        assert_eq!(warning_result.state, "watch");
        assert_eq!(
            warning_result.reason,
            "Facility free time is nearly exhausted"
        );
        assert_eq!(warning_result.row_severity, "detention");
        assert_eq!(warning_result.saved_view_id, Some("needs_update"));
        assert_eq!(
            warning_result.task_condition,
            Some("detention_risk".to_string())
        );
        assert_eq!(warning_result.task_action, "create_or_update");
        assert_eq!(warning_result.billing_action, "none");

        let mut risk = base.clone();
        risk.now = "2026-05-27T21:20:00Z".to_string();
        let risk_result = tracking_detention_risk_detection(&risk).expect("detention risk");
        assert_eq!(risk_result.state, "risk");
        assert_eq!(risk_result.reason, "Detention time is accruing");
        assert_eq!(risk_result.dwell_minutes, 170);
        assert_eq!(risk_result.detention_minutes, 50);
        assert_eq!(risk_result.timer_label, "2h 50m on site");
        assert_eq!(risk_result.billing_action, "prepare_accessorial");

        let mut early = base.clone();
        early.now = "2026-05-27T17:30:00Z".to_string();
        early.arrived_at = Some("2026-05-27T17:15:00Z".to_string());
        let early_result = tracking_detention_risk_detection(&early).expect("early arrival");
        assert_eq!(early_result.state, "watch");
        assert_eq!(
            early_result.reason,
            "Driver arrived before the appointment window"
        );
        assert_eq!(early_result.detention_minutes, 0);

        let mut departed = risk.clone();
        departed.stop_status = Some("departed".to_string());
        departed.departed_at = Some("2026-05-27T20:30:00Z".to_string());
        let departed_result = tracking_detention_risk_detection(&departed).expect("departed stop");
        assert_eq!(departed_result.state, "clear");
        assert_eq!(departed_result.reason, "Stop is complete");
        assert_eq!(departed_result.dwell_minutes, 120);
        assert_eq!(departed_result.task_action, "none");

        let mut missing_arrival = base.clone();
        missing_arrival.arrived_at = None;
        let missing_result =
            tracking_detention_risk_detection(&missing_arrival).expect("missing arrival");
        assert_eq!(missing_result.state, "clear");
        assert_eq!(missing_result.reason, "Arrival has not been recorded");

        let mut invalid = base;
        invalid.arrived_at = Some("not-a-date".to_string());
        assert_eq!(
            tracking_detention_risk_detection(&invalid).unwrap_err(),
            "invalid_arrived_at"
        );
    }

    #[test]
    fn tracking_route_deviation_compares_location_to_expected_route_with_confidence() {
        let route = vec![
            TrackingRoutePoint {
                latitude: 32.7767,
                longitude: -96.7970,
            },
            TrackingRoutePoint {
                latitude: 31.9686,
                longitude: -97.1340,
            },
            TrackingRoutePoint {
                latitude: 30.2672,
                longitude: -97.7431,
            },
        ];
        let base = TrackingRouteDeviationInput {
            status: "in_transit".to_string(),
            current_latitude: Some(31.9687),
            current_longitude: Some(-97.1342),
            current_location_source: Some("gps".to_string()),
            current_location_confidence: Some(91),
            expected_route_points: route.clone(),
            deviation_threshold_miles: 25.0,
            create_or_update_task: true,
        };

        let clear = tracking_route_deviation_detection(&base).expect("clear route deviation");
        assert_eq!(clear.state, "clear");
        assert_eq!(clear.reason, "Route position is within expected range");
        assert_eq!(clear.row_severity, "");
        assert_eq!(clear.task_action, "none");
        assert_eq!(clear.confidence, 91);
        assert_eq!(clear.source, "gps");
        assert!(clear.nearest_route_distance_miles < 1.0);

        let mut deviated = base.clone();
        deviated.current_latitude = Some(29.7604);
        deviated.current_longitude = Some(-95.3698);
        let deviated_result =
            tracking_route_deviation_detection(&deviated).expect("route deviation");
        assert_eq!(deviated_result.state, "risk");
        assert_eq!(
            deviated_result.reason,
            "Current location is off the expected route"
        );
        assert_eq!(deviated_result.row_severity, "route");
        assert_eq!(deviated_result.saved_view_id, Some("needs_update"));
        assert_eq!(
            deviated_result.task_condition,
            Some("route_deviation".to_string())
        );
        assert_eq!(deviated_result.task_action, "create_or_update");
        assert!(deviated_result.nearest_route_distance_miles > 100.0);

        let mut low_confidence = deviated.clone();
        low_confidence.current_location_confidence = Some(42);
        let low_confidence_result =
            tracking_route_deviation_detection(&low_confidence).expect("low confidence route");
        assert_eq!(low_confidence_result.state, "watch");
        assert_eq!(
            low_confidence_result.reason,
            "Location confidence is too low for route deviation"
        );
        assert_eq!(low_confidence_result.task_action, "none");

        let mut missing_route = base.clone();
        missing_route.expected_route_points.clear();
        let missing_route_result =
            tracking_route_deviation_detection(&missing_route).expect("missing route");
        assert_eq!(missing_route_result.state, "clear");
        assert_eq!(
            missing_route_result.reason,
            "Expected route is not available"
        );
        assert_eq!(missing_route_result.confidence, 0);
        assert_eq!(missing_route_result.task_action, "none");

        let mut terminal = deviated.clone();
        terminal.status = "delivered".to_string();
        let terminal_result = tracking_route_deviation_detection(&terminal).expect("closed route");
        assert_eq!(terminal_result.state, "clear");
        assert_eq!(
            terminal_result.reason,
            "Route tracking closed for terminal load"
        );

        let mut invalid = base;
        invalid.current_latitude = Some(95.0);
        assert_eq!(
            tracking_route_deviation_detection(&invalid).unwrap_err(),
            "invalid_current_location"
        );
    }

    #[test]
    fn tracking_temperature_exception_tracks_thresholds_sensor_gaps_and_customer_redaction() {
        let base = TrackingTemperatureExceptionInput {
            now: "2026-05-28T14:00:00Z".to_string(),
            status: "in_transit".to_string(),
            equipment_type: Some("reefer".to_string()),
            reading_fahrenheit: Some(35.2),
            minimum_fahrenheit: Some(33.0),
            maximum_fahrenheit: Some(38.0),
            reading_at: Some("2026-05-28T13:40:00Z".to_string()),
            source: Some("carrier_telematics".to_string()),
            sensor_state: Some("online".to_string()),
            customer_history_allowed: false,
            create_or_update_task: true,
        };

        let clear = tracking_temperature_exception_detection(&base).expect("clear temp");
        assert_eq!(clear.state, "clear");
        assert_eq!(clear.reason, "Temperature is within threshold");
        assert_eq!(clear.reading_label, "35.2 F");
        assert_eq!(clear.threshold_label, "33.0 F to 38.0 F");
        assert_eq!(clear.source, "carrier_telematics");
        assert_eq!(clear.timestamp, "2026-05-28 13:40");
        assert_eq!(clear.customer_history_label, "Restricted");
        assert_eq!(clear.task_action, "none");

        let mut high = base.clone();
        high.reading_fahrenheit = Some(41.4);
        high.customer_history_allowed = true;
        let high_result =
            tracking_temperature_exception_detection(&high).expect("high temp exception");
        assert_eq!(high_result.state, "exception");
        assert_eq!(high_result.reason, "Temperature is above maximum threshold");
        assert_eq!(high_result.row_severity, "temperature");
        assert_eq!(high_result.saved_view_id, Some("needs_update"));
        assert_eq!(
            high_result.task_condition,
            Some("temperature_exception".to_string())
        );
        assert_eq!(high_result.task_action, "create_or_update");
        assert_eq!(high_result.customer_history_label, "Available");

        let mut low = base.clone();
        low.reading_fahrenheit = Some(29.9);
        let low_result =
            tracking_temperature_exception_detection(&low).expect("low temp exception");
        assert_eq!(low_result.state, "exception");
        assert_eq!(low_result.reason, "Temperature is below minimum threshold");

        let mut stale = base.clone();
        stale.reading_at = Some("2026-05-28T11:59:00Z".to_string());
        let stale_result =
            tracking_temperature_exception_detection(&stale).expect("stale temp sensor");
        assert_eq!(stale_result.state, "watch");
        assert_eq!(stale_result.reason, "Temperature sensor has not updated");
        assert_eq!(
            stale_result.task_condition,
            Some("tracking_gap".to_string())
        );

        let mut offline = base.clone();
        offline.sensor_state = Some("offline".to_string());
        let offline_result =
            tracking_temperature_exception_detection(&offline).expect("offline temp sensor");
        assert_eq!(offline_result.state, "watch");
        assert_eq!(offline_result.reason, "Temperature sensor is offline");

        let mut dry_van = base.clone();
        dry_van.equipment_type = Some("dry van".to_string());
        let dry_van_result =
            tracking_temperature_exception_detection(&dry_van).expect("unsupported equipment");
        assert_eq!(dry_van_result.state, "clear");
        assert_eq!(
            dry_van_result.reason,
            "Temperature tracking is not required for this equipment"
        );

        let mut missing = base.clone();
        missing.reading_fahrenheit = None;
        let missing_result =
            tracking_temperature_exception_detection(&missing).expect("missing temp");
        assert_eq!(missing_result.state, "watch");
        assert_eq!(missing_result.reason, "Temperature reading is missing");

        let mut invalid = base;
        invalid.now = "not-a-date".to_string();
        assert_eq!(
            tracking_temperature_exception_detection(&invalid).unwrap_err(),
            "invalid_tracking_now"
        );
    }

    #[test]
    fn tracking_driver_unreachable_tracks_attempts_thresholds_tasks_and_audit() {
        let base = TrackingDriverUnreachableInput {
            now: "2026-05-28T14:00:00Z".to_string(),
            status: "in_transit".to_string(),
            attempts: vec![
                TrackingDriverContactAttempt {
                    attempted_at: "2026-05-28T13:00:00Z".to_string(),
                    method: "phone".to_string(),
                    outcome: "no_answer".to_string(),
                    note: Some("Called mobile".to_string()),
                },
                TrackingDriverContactAttempt {
                    attempted_at: "2026-05-28T13:20:00Z".to_string(),
                    method: "text".to_string(),
                    outcome: "failed".to_string(),
                    note: Some("No response from driver".to_string()),
                },
            ],
            failed_attempt_threshold: 3,
            escalation_attempt_threshold: 4,
            create_or_update_task: true,
            escalation_enabled: true,
        };

        let watch = tracking_driver_unreachable_workflow(&base).expect("driver watch");
        assert_eq!(watch.state, "watch");
        assert_eq!(watch.reason, "Driver contact attempts are unresolved");
        assert_eq!(watch.row_severity, "check-call");
        assert_eq!(watch.saved_view_id, Some("check_call_due"));
        assert_eq!(watch.task_action, "none");
        assert_eq!(watch.escalation_action, "none");
        assert_eq!(watch.failed_attempts, 2);
        assert_eq!(watch.last_attempt_label, "2026-05-28 13:20");
        assert_eq!(
            watch.audit_summary,
            vec![
                "2026-05-28 13:00 | phone | no_answer".to_string(),
                "2026-05-28 13:20 | text | failed".to_string()
            ]
        );
        assert!(!watch.audit_summary.join(" ").contains("mobile"));
        assert!(!watch.audit_summary.join(" ").contains("No response"));

        let mut task = base.clone();
        task.attempts.push(TrackingDriverContactAttempt {
            attempted_at: "2026-05-28T13:40:00Z".to_string(),
            method: "phone".to_string(),
            outcome: "voicemail".to_string(),
            note: None,
        });
        let task_result = tracking_driver_unreachable_workflow(&task).expect("driver task");
        assert_eq!(task_result.state, "unresolved");
        assert_eq!(
            task_result.reason,
            "Driver is unreachable after configured attempts"
        );
        assert_eq!(task_result.row_severity, "customer");
        assert_eq!(task_result.saved_view_id, Some("needs_update"));
        assert_eq!(
            task_result.task_condition,
            Some("driver_unreachable".to_string())
        );
        assert_eq!(task_result.task_action, "create_or_update");
        assert_eq!(task_result.escalation_action, "none");

        let mut escalate = task.clone();
        escalate.attempts.push(TrackingDriverContactAttempt {
            attempted_at: "2026-05-28T13:55:00Z".to_string(),
            method: "carrier_portal".to_string(),
            outcome: "failed".to_string(),
            note: None,
        });
        let escalation_result =
            tracking_driver_unreachable_workflow(&escalate).expect("driver escalation");
        assert_eq!(escalation_result.state, "escalate");
        assert_eq!(
            escalation_result.reason,
            "Driver unreachable escalation threshold reached"
        );
        assert_eq!(escalation_result.task_action, "create_or_update");
        assert_eq!(escalation_result.escalation_action, "create_or_update");

        let mut answered = escalate.clone();
        answered.attempts.push(TrackingDriverContactAttempt {
            attempted_at: "2026-05-28T13:59:00Z".to_string(),
            method: "phone".to_string(),
            outcome: "answered".to_string(),
            note: Some("Driver called back".to_string()),
        });
        let answered_result =
            tracking_driver_unreachable_workflow(&answered).expect("driver answered");
        assert_eq!(answered_result.state, "clear");
        assert_eq!(answered_result.reason, "Driver contact is resolved");
        assert_eq!(answered_result.task_action, "none");

        let mut terminal = escalate.clone();
        terminal.status = "delivered".to_string();
        let terminal_result =
            tracking_driver_unreachable_workflow(&terminal).expect("terminal driver workflow");
        assert_eq!(terminal_result.state, "clear");
        assert_eq!(
            terminal_result.reason,
            "Driver contact closed for terminal load"
        );

        let mut invalid = base;
        invalid.attempts[0].attempted_at = "not-a-date".to_string();
        assert_eq!(
            tracking_driver_unreachable_workflow(&invalid).unwrap_err(),
            "invalid_contact_attempt_at"
        );
    }

    #[test]
    fn tracking_carrier_non_responsive_tracks_update_attempts_escalation_and_performance() {
        let base = TrackingCarrierNonResponsiveInput {
            now: "2026-05-28T15:00:00Z".to_string(),
            status: "in_transit".to_string(),
            carrier_name: Some("Blue Line Logistics".to_string()),
            attempts: vec![
                TrackingCarrierUpdateAttempt {
                    attempted_at: "2026-05-28T14:00:00Z".to_string(),
                    channel: "phone".to_string(),
                    outcome: "no_response".to_string(),
                    requested_update: "eta".to_string(),
                    note: Some("Dispatcher voicemail".to_string()),
                },
                TrackingCarrierUpdateAttempt {
                    attempted_at: "2026-05-28T14:20:00Z".to_string(),
                    channel: "email".to_string(),
                    outcome: "pending".to_string(),
                    requested_update: "location".to_string(),
                    note: Some("Ops inbox".to_string()),
                },
            ],
            failed_attempt_threshold: 3,
            escalation_attempt_threshold: 4,
            create_or_update_task: true,
            escalation_enabled: true,
            performance_reporting_enabled: true,
        };

        let watch = tracking_carrier_non_responsive_workflow(&base).expect("carrier watch");
        assert_eq!(watch.state, "watch");
        assert_eq!(watch.reason, "Carrier update requests are unresolved");
        assert_eq!(watch.row_severity, "check-call");
        assert_eq!(watch.saved_view_id, Some("needs_update"));
        assert_eq!(watch.task_action, "none");
        assert_eq!(watch.escalation_action, "none");
        assert_eq!(watch.failed_attempts, 2);
        assert_eq!(watch.last_attempt_label, "2026-05-28 14:20");
        assert_eq!(watch.performance_event, None);
        assert_eq!(
            watch.audit_summary,
            vec![
                "2026-05-28 14:00 | phone | no_response | eta".to_string(),
                "2026-05-28 14:20 | email | pending | location".to_string()
            ]
        );
        assert!(!watch.audit_summary.join(" ").contains("Dispatcher"));
        assert!(!watch.audit_summary.join(" ").contains("Ops inbox"));

        let mut task = base.clone();
        task.attempts.push(TrackingCarrierUpdateAttempt {
            attempted_at: "2026-05-28T14:35:00Z".to_string(),
            channel: "portal".to_string(),
            outcome: "failed".to_string(),
            requested_update: "tracking".to_string(),
            note: None,
        });
        let task_result = tracking_carrier_non_responsive_workflow(&task).expect("carrier task");
        assert_eq!(task_result.state, "unresolved");
        assert_eq!(
            task_result.reason,
            "Carrier is non-responsive after configured update requests"
        );
        assert_eq!(task_result.row_severity, "customer");
        assert_eq!(task_result.saved_view_id, Some("needs_update"));
        assert_eq!(
            task_result.task_condition,
            Some("carrier_non_responsive".to_string())
        );
        assert_eq!(task_result.task_action, "create_or_update");
        assert_eq!(task_result.escalation_action, "none");
        assert_eq!(
            task_result.performance_event,
            Some("carrier_non_responsive:Blue Line Logistics:3".to_string())
        );

        let mut escalate = task.clone();
        escalate.attempts.push(TrackingCarrierUpdateAttempt {
            attempted_at: "2026-05-28T14:50:00Z".to_string(),
            channel: "phone".to_string(),
            outcome: "no_answer".to_string(),
            requested_update: "eta".to_string(),
            note: None,
        });
        let escalation_result =
            tracking_carrier_non_responsive_workflow(&escalate).expect("carrier escalation");
        assert_eq!(escalation_result.state, "escalate");
        assert_eq!(
            escalation_result.reason,
            "Carrier non-response escalation threshold reached"
        );
        assert_eq!(escalation_result.task_action, "create_or_update");
        assert_eq!(escalation_result.escalation_action, "create_or_update");

        let mut responded = escalate.clone();
        responded.attempts.push(TrackingCarrierUpdateAttempt {
            attempted_at: "2026-05-28T14:55:00Z".to_string(),
            channel: "phone".to_string(),
            outcome: "received".to_string(),
            requested_update: "eta".to_string(),
            note: Some("Carrier gave ETA".to_string()),
        });
        let responded_result =
            tracking_carrier_non_responsive_workflow(&responded).expect("carrier responded");
        assert_eq!(responded_result.state, "clear");
        assert_eq!(
            responded_result.reason,
            "Carrier update request is resolved"
        );
        assert_eq!(responded_result.task_action, "none");

        let mut terminal = escalate.clone();
        terminal.status = "delivered".to_string();
        let terminal_result =
            tracking_carrier_non_responsive_workflow(&terminal).expect("terminal carrier workflow");
        assert_eq!(terminal_result.state, "clear");
        assert_eq!(
            terminal_result.reason,
            "Carrier update workflow closed for terminal load"
        );

        let mut invalid = base;
        invalid.attempts[0].attempted_at = "not-a-date".to_string();
        assert_eq!(
            tracking_carrier_non_responsive_workflow(&invalid).unwrap_err(),
            "invalid_carrier_update_attempt_at"
        );
    }

    #[test]
    fn tracking_row_severity_class_maps_operational_risks() {
        let mut load = tracking_test_load();

        load.tracking = Some("late_delivery".to_string());
        assert_eq!(
            tracking_row_class(&load),
            "tracking-row tracking-row-late-risk"
        );

        load = tracking_test_load();
        load.gps_status = Some("missing".to_string());
        assert_eq!(tracking_row_class(&load), "tracking-row tracking-row-gps");

        load = tracking_test_load();
        load.tracking = Some("check_call_due".to_string());
        assert_eq!(
            tracking_row_class(&load),
            "tracking-row tracking-row-check-call"
        );

        load = tracking_test_load();
        load.exception_state = Some("customer_escalation".to_string());
        assert_eq!(
            tracking_row_class(&load),
            "tracking-row tracking-row-customer"
        );

        load = tracking_test_load();
        load.tracking = Some("route_deviation".to_string());
        assert_eq!(tracking_row_class(&load), "tracking-row tracking-row-route");

        load = tracking_test_load();
        load.tracking = Some("detention_risk".to_string());
        assert_eq!(
            tracking_row_class(&load),
            "tracking-row tracking-row-detention"
        );

        load = tracking_test_load();
        load.temperature_status = Some("temperature_exception".to_string());
        assert_eq!(
            tracking_row_class(&load),
            "tracking-row tracking-row-temperature"
        );

        load = tracking_test_load();
        load.stloads_state = Some("sync_failed".to_string());
        assert_eq!(
            tracking_row_class(&load),
            "tracking-row tracking-row-stloads"
        );

        load = tracking_test_load();
        load.tracking = Some("stale".to_string());
        assert_eq!(tracking_row_class(&load), "tracking-row tracking-row-stale");
    }

    #[test]
    fn tracking_selection_model_finds_clears_and_moves_within_page() {
        let loads = vec![
            tracking_test_load_with_id("load-1"),
            tracking_test_load_with_id("load-2"),
            tracking_test_load_with_id("load-3"),
        ];

        assert_eq!(
            tracking_selected_load(&loads, "load-2").map(|load| load.id),
            Some("load-2".to_string())
        );
        assert!(tracking_selected_load(&loads, "missing-load").is_none());
        assert_eq!(
            tracking_adjacent_selection_id(&loads, "load-2", 1),
            Some("load-3".to_string())
        );
        assert_eq!(
            tracking_adjacent_selection_id(&loads, "load-2", -1),
            Some("load-1".to_string())
        );
        assert_eq!(
            tracking_adjacent_selection_id(&loads, "load-3", 1),
            Some("load-3".to_string())
        );
        assert_eq!(
            tracking_adjacent_selection_id(&loads, "missing-load", -1),
            Some("load-1".to_string())
        );
        assert!(tracking_keyboard_shortcut_allowed("Enter", false));
        assert!(tracking_keyboard_shortcut_allowed("Escape", false));
        assert!(!tracking_keyboard_shortcut_allowed("Enter", true));
        assert!(!tracking_keyboard_shortcut_allowed("ArrowDown", true));
        assert!(!tracking_keyboard_shortcut_allowed("A", false));
    }

    #[test]
    fn tracking_inspector_uses_selected_load_without_placeholder_history() {
        let mut load = tracking_test_load_with_id("load-77");
        load.pickup_at = Some("2026-05-27T08:00:00Z".to_string());
        load.current_location = Some("Dallas, TX".to_string());
        load.eta = Some("2026-05-27T17:30:00Z".to_string());
        load.delivery_at = Some("2026-05-27T18:00:00Z".to_string());

        let rows = tracking_inspector_timeline_rows(&load);
        assert_eq!(
            rows.iter().map(|row| row.0.as_str()).collect::<Vec<_>>(),
            vec!["Pickup", "Current", "ETA", "Delivery", "Last update"]
        );
        assert!(!rows.iter().any(|(_, value)| value == "-"));

        let empty = tracking_test_load_with_id("load-empty");
        let empty_rows = tracking_inspector_timeline_rows(&empty);
        assert_eq!(
            empty_rows
                .iter()
                .map(|row| row.0.as_str())
                .collect::<Vec<_>>(),
            vec!["Last update"]
        );
    }

    #[test]
    fn tracking_route_timeline_sorts_backend_events_and_shows_context() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-99",
            "load_number": "SAB-99",
            "status": "in_transit",
            "updated_at": "2026-05-27T12:00:00Z",
            "route_timeline": [
                {
                    "label": "Delivery arrived",
                    "timestamp": "2026-05-27T17:00:00Z",
                    "actor": "dispatcher@saber.test",
                    "source": "manual",
                    "stop_sequence": 2,
                    "location": "Tulsa, OK"
                },
                {
                    "label": "Pickup departed",
                    "timestamp": "2026-05-27T09:00:00Z",
                    "actor": "gps-provider",
                    "source": "gps",
                    "stop_sequence": 1,
                    "location": "Dallas, TX"
                },
                {
                    "label": "Pickup arrived",
                    "timestamp": "2026-05-27T08:00:00Z",
                    "actor": "carrier",
                    "source": "check call",
                    "stop_sequence": 1,
                    "location": "Dallas, TX"
                }
            ]
        }))
        .expect("tracking load with backend timeline");

        let rows = tracking_inspector_timeline_rows(&load);

        assert_eq!(
            rows.iter().map(|row| row.0.as_str()).collect::<Vec<_>>(),
            vec![
                "Stop 1 - Pickup arrived",
                "Stop 1 - Pickup departed",
                "Stop 2 - Delivery arrived"
            ]
        );
        assert_eq!(
            rows.iter().map(|row| row.1.as_str()).collect::<Vec<_>>(),
            vec![
                "2026-05-27 08:00 | Dallas, TX | carrier | check call",
                "2026-05-27 09:00 | Dallas, TX | gps-provider | gps",
                "2026-05-27 17:00 | Tulsa, OK | dispatcher@saber.test | manual"
            ]
        );
    }

    #[test]
    fn tracking_appointment_detail_rows_show_timezone_status_risk_and_missed_reason() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-100",
            "load_number": "SAB-100",
            "status": "in_transit",
            "updated_at": "2026-05-27T12:00:00Z",
            "pickup_at": "2026-05-27T08:00:00-05:00",
            "delivery_at": "2026-05-28T17:00:00-05:00",
            "appointment_timezone": "America/Chicago",
            "appointment_state": "Scheduled",
            "pickup_window_start": "2026-05-27T08:00:00-05:00",
            "pickup_window_end": "2026-05-27T10:00:00-05:00",
            "delivery_window_start": "2026-05-28T17:00:00-05:00",
            "delivery_window_end": "2026-05-28T19:00:00-05:00",
            "pickup_arrival_status": "On site",
            "pickup_departure_status": "Departed",
            "delivery_arrival_status": "At risk",
            "delivery_departure_status": "Pending",
            "appointment_risk": "Delivery may miss window",
            "missed_appointment_reason": "Facility delay"
        }))
        .expect("tracking load with appointment details");

        let rows = tracking_appointment_detail_rows(&load);

        assert_eq!(
            rows,
            vec![
                (
                    "Pickup window".to_string(),
                    "2026-05-27 08:00 to 2026-05-27 10:00 America/Chicago".to_string()
                ),
                (
                    "Delivery window".to_string(),
                    "2026-05-28 17:00 to 2026-05-28 19:00 America/Chicago".to_string()
                ),
                ("Appointment".to_string(), "Scheduled".to_string()),
                ("Pickup arrival".to_string(), "On site".to_string()),
                ("Pickup departure".to_string(), "Departed".to_string()),
                ("Delivery arrival".to_string(), "At risk".to_string()),
                ("Delivery departure".to_string(), "Pending".to_string()),
                ("Risk".to_string(), "Delivery may miss window".to_string()),
                ("Missed reason".to_string(), "Facility delay".to_string()),
            ]
        );

        let empty = tracking_test_load_with_id("load-empty");
        let empty_rows = tracking_appointment_detail_rows(&empty);
        assert!(empty_rows.contains(&("Pickup window".to_string(), "Missing".to_string())));
        assert!(empty_rows.contains(&("Delivery window".to_string(), "Missing".to_string())));
    }

    #[test]
    fn tracking_current_location_rows_show_freshness_and_gate_coordinates() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-101",
            "load_number": "SAB-101",
            "status": "in_transit",
            "updated_at": "2026-05-27T12:00:00Z",
            "current_location": "Dallas, TX",
            "current_location_city": "Dallas",
            "current_location_state": "TX",
            "current_location_latitude": "32.7767",
            "current_location_longitude": "-96.7970",
            "current_location_source": "ELD",
            "current_location_at": "2026-05-27T11:45:00Z",
            "current_location_freshness": "Fresh",
            "current_location_confidence": "High",
            "location_service_state": "Available"
        }))
        .expect("tracking load with current location");

        let restricted =
            tracking_current_location_rows(&load, TrackingCommandPermissions::default());
        assert!(restricted.contains(&("Location".to_string(), "Dallas, TX".to_string())));
        assert!(restricted.contains(&("Coordinates".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("Source".to_string(), "ELD".to_string())));
        assert!(restricted.contains(&("Timestamp".to_string(), "2026-05-27 11:45".to_string())));
        assert!(restricted.contains(&("Freshness".to_string(), "Fresh".to_string())));
        assert!(restricted.contains(&("Confidence".to_string(), "High".to_string())));
        assert!(restricted.contains(&("Service".to_string(), "Available".to_string())));

        let allowed = tracking_current_location_rows(
            &load,
            TrackingCommandPermissions {
                can_view_precise_location: true,
                ..TrackingCommandPermissions::default()
            },
        );
        assert!(allowed.contains(&("Coordinates".to_string(), "32.7767, -96.7970".to_string())));

        let mut stale = tracking_test_load_with_id("load-stale");
        stale.current_location_freshness = Some("stale".to_string());
        stale.current_location_confidence = Some("low".to_string());
        stale.location_service_state = Some("provider unavailable".to_string());
        let stale_rows =
            tracking_current_location_rows(&stale, TrackingCommandPermissions::default());
        assert!(stale_rows.contains(&("Location".to_string(), "Missing".to_string())));
        assert!(stale_rows.contains(&("Freshness".to_string(), "Stale".to_string())));
        assert!(stale_rows.contains(&("Confidence".to_string(), "Low".to_string())));
        assert!(stale_rows.contains(&("Service".to_string(), "Provider unavailable".to_string())));
    }

    #[test]
    fn tracking_eta_history_rows_show_changes_and_gate_customer_notes() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-102",
            "load_number": "SAB-102",
            "status": "in_transit",
            "updated_at": "2026-05-27T12:00:00Z",
            "eta_history": [
                {
                    "eta": "2026-05-27T18:30:00Z",
                    "previous_eta": "2026-05-27T17:00:00Z",
                    "timestamp": "2026-05-27T12:00:00Z",
                    "actor": "ops@saber.test",
                    "source": "manual",
                    "confidence": "Low",
                    "reason": "Traffic delay",
                    "shift_minutes": 90,
                    "customer_note": "Customer told about 90 minute delay",
                    "customer_visible": true
                },
                {
                    "eta": "2026-05-27T17:00:00Z",
                    "timestamp": "2026-05-27T09:00:00Z",
                    "actor": "gps-provider",
                    "source": "gps",
                    "confidence": "High",
                    "reason": "Initial ETA",
                    "shift_minutes": 0
                }
            ]
        }))
        .expect("tracking load with ETA history");

        let restricted = tracking_eta_history_rows(&load, TrackingCommandPermissions::default());
        assert_eq!(
            restricted
                .iter()
                .map(|row| row.label.as_str())
                .collect::<Vec<_>>(),
            vec!["2026-05-27 09:00", "2026-05-27 12:00"]
        );
        assert_eq!(
            restricted[1].detail,
            "ETA 2026-05-27 18:30 | was 2026-05-27 17:00 | ops@saber.test | manual | Low | Traffic delay | Customer note restricted"
        );
        assert!(restricted[1].large_shift);

        let allowed = tracking_eta_history_rows(
            &load,
            TrackingCommandPermissions {
                can_view_customer_notes: true,
                ..TrackingCommandPermissions::default()
            },
        );
        assert!(allowed[1]
            .detail
            .contains("Customer told about 90 minute delay"));

        let empty = tracking_test_load_with_id("load-empty");
        assert!(
            tracking_eta_history_rows(&empty, TrackingCommandPermissions::default()).is_empty()
        );
    }

    #[test]
    fn tracking_gps_ping_rows_show_recent_pings_and_gate_coordinates() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-103",
            "load_number": "SAB-103",
            "status": "in_transit",
            "updated_at": "2026-05-27T12:00:00Z",
            "gps_pings": [
                {
                    "timestamp": "2026-05-27T11:55:00Z",
                    "source": "ELD",
                    "latitude": "32.7767",
                    "longitude": "-96.7970",
                    "freshness": "fresh",
                    "status": "ok",
                    "movement_state": "moving",
                    "audit_id": "audit-1"
                },
                {
                    "timestamp": "2026-05-27T10:00:00Z",
                    "source": "GPS provider",
                    "latitude": "36.0000",
                    "longitude": "-96.0000",
                    "freshness": "stale",
                    "status": "offline",
                    "movement_state": "impossible movement",
                    "audit_id": "audit-2"
                }
            ]
        }))
        .expect("tracking load with GPS ping history");

        let restricted = tracking_gps_ping_rows(&load, TrackingCommandPermissions::default());
        assert_eq!(
            restricted
                .iter()
                .map(|row| row.label.as_str())
                .collect::<Vec<_>>(),
            vec!["2026-05-27 11:55", "2026-05-27 10:00"]
        );
        assert!(restricted[0].detail.contains("ELD"));
        assert!(restricted[0].detail.contains("Coordinates restricted"));
        assert!(!restricted[0].flagged);
        assert!(restricted[1].flagged);
        assert!(restricted[1].detail.contains("Offline"));
        assert!(restricted[1].detail.contains("Impossible movement"));
        assert!(restricted[1].detail.contains("Audit audit-2"));

        let allowed = tracking_gps_ping_rows(
            &load,
            TrackingCommandPermissions {
                can_view_precise_location: true,
                ..TrackingCommandPermissions::default()
            },
        );
        assert!(allowed[0].detail.contains("32.7767, -96.7970"));

        let empty = tracking_test_load_with_id("load-empty");
        assert!(tracking_gps_ping_rows(&empty, TrackingCommandPermissions::default()).is_empty());
    }

    #[test]
    fn tracking_check_call_rows_show_history_and_redact_restricted_content() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-104",
            "load_number": "SAB-104",
            "status": "in_transit",
            "updated_at": "2026-05-27T12:00:00Z",
            "check_calls": [
                {
                    "timestamp": "2026-05-27T12:10:00Z",
                    "caller": "dispatch@saber.test",
                    "contact_method": "phone",
                    "contact_result": "driver answered",
                    "location": "Little Rock, AR",
                    "eta": "2026-05-27T18:00:00Z",
                    "notes": "Driver reported construction delay",
                    "source": "manual",
                    "audit_id": "audit-call-2"
                },
                {
                    "timestamp": "2026-05-27T09:15:00Z",
                    "caller": "scheduler@saber.test",
                    "contact_method": "automated SMS",
                    "contact_result": "delivered",
                    "location": "Memphis, TN",
                    "eta": "2026-05-27T17:30:00Z",
                    "notes": "Automated status request sent",
                    "source": "automated",
                    "audit_id": "audit-call-1"
                }
            ]
        }))
        .expect("tracking load with check-call history");

        let restricted = tracking_check_call_rows(&load, TrackingCommandPermissions::default());
        assert_eq!(
            restricted
                .iter()
                .map(|row| row.label.as_str())
                .collect::<Vec<_>>(),
            vec!["2026-05-27 12:10", "2026-05-27 09:15"]
        );
        assert!(restricted[0].detail.contains("Caller restricted"));
        assert!(restricted[0].detail.contains("phone"));
        assert!(restricted[0].detail.contains("driver answered"));
        assert!(restricted[0].detail.contains("Little Rock, AR"));
        assert!(restricted[0].detail.contains("ETA 2026-05-27 18:00"));
        assert!(restricted[0].detail.contains("Notes restricted"));
        assert!(restricted[0].detail.contains("Audit audit-call-2"));
        assert!(!restricted[0].detail.contains("dispatch@saber.test"));
        assert!(!restricted[0].detail.contains("construction delay"));

        let allowed = tracking_check_call_rows(
            &load,
            TrackingCommandPermissions {
                can_view_contact: true,
                can_view_customer_notes: true,
                ..TrackingCommandPermissions::default()
            },
        );
        assert!(allowed[0].detail.contains("dispatch@saber.test"));
        assert!(allowed[0]
            .detail
            .contains("Driver reported construction delay"));

        let empty = tracking_test_load_with_id("load-empty");
        assert!(tracking_check_call_rows(&empty, TrackingCommandPermissions::default()).is_empty());
    }

    #[test]
    fn tracking_customer_update_rows_show_delivery_state_and_redact_messages() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-105",
            "load_number": "SAB-105",
            "status": "in_transit",
            "updated_at": "2026-05-27T12:00:00Z",
            "customer_updates": [
                {
                    "timestamp": "2026-05-27T12:20:00Z",
                    "recipient": "shipper@example.test",
                    "channel": "email",
                    "message_summary": "Delivery ETA moved to 18:00 due to construction",
                    "actor": "ops@saber.test",
                    "delivery_state": "delivered",
                    "tracking_event_id": "track-2"
                },
                {
                    "timestamp": "2026-05-27T09:30:00Z",
                    "recipient": "customer portal",
                    "channel": "portal",
                    "message_summary": "Pickup confirmed",
                    "actor": "system",
                    "delivery_state": "posted",
                    "tracking_event_id": "track-1"
                }
            ]
        }))
        .expect("tracking load with customer update history");

        let restricted =
            tracking_customer_update_rows(&load, TrackingCommandPermissions::default());
        assert_eq!(
            restricted
                .iter()
                .map(|row| row.label.as_str())
                .collect::<Vec<_>>(),
            vec!["2026-05-27 12:20", "2026-05-27 09:30"]
        );
        assert!(restricted[0].detail.contains("Recipient restricted"));
        assert!(restricted[0].detail.contains("email"));
        assert!(restricted[0].detail.contains("ops@saber.test"));
        assert!(restricted[0].detail.contains("Delivered"));
        assert!(restricted[0].detail.contains("Message restricted"));
        assert!(restricted[0]
            .tracking_event_route
            .as_deref()
            .unwrap()
            .contains("track-2"));
        assert!(!restricted[0].detail.contains("shipper@example.test"));
        assert!(!restricted[0].detail.contains("construction"));

        let allowed = tracking_customer_update_rows(
            &load,
            TrackingCommandPermissions {
                can_view_contact: true,
                can_view_customer_notes: true,
                ..TrackingCommandPermissions::default()
            },
        );
        assert!(allowed[0].detail.contains("shipper@example.test"));
        assert!(allowed[0]
            .detail
            .contains("Delivery ETA moved to 18:00 due to construction"));

        let empty = tracking_test_load_with_id("load-empty");
        assert!(
            tracking_customer_update_rows(&empty, TrackingCommandPermissions::default()).is_empty()
        );
    }

    #[test]
    fn tracking_contact_rows_gate_carrier_driver_details_and_actions() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-106",
            "load_number": "SAB-106",
            "status": "in_transit",
            "updated_at": "2026-05-27T12:00:00Z",
            "carrier": "Blue Line",
            "driver_contact": "Maria Driver / 555-0100",
            "carrier_dispatch_contact": "Blue Dispatch",
            "carrier_dispatch_phone": "555-0200",
            "carrier_dispatch_email": "dispatch@blue.test",
            "driver_name": "Maria Driver",
            "driver_phone": "555-0100",
            "driver_email": "maria@driver.test"
        }))
        .expect("tracking load with carrier and driver contacts");

        let restricted = tracking_contact_rows(&load, TrackingCommandPermissions::default());
        assert_eq!(
            restricted,
            vec![
                TrackingContactRow {
                    label: "Carrier".to_string(),
                    detail: "Blue Line".to_string(),
                    action_route: None,
                },
                TrackingContactRow {
                    label: "Carrier Dispatch".to_string(),
                    detail: "Restricted".to_string(),
                    action_route: None,
                },
                TrackingContactRow {
                    label: "Driver".to_string(),
                    detail: "Restricted".to_string(),
                    action_route: None,
                },
            ]
        );

        let allowed = tracking_contact_rows(
            &load,
            TrackingCommandPermissions {
                can_view_contact: true,
                ..TrackingCommandPermissions::default()
            },
        );
        assert!(allowed[1].detail.contains("Blue Dispatch"));
        assert!(allowed[1].detail.contains("555-0200"));
        assert!(allowed[1].detail.contains("dispatch@blue.test"));
        assert_eq!(
            allowed[1].action_route.as_deref(),
            Some("/loads/load-106?section=contacts&contact=carrier_dispatch")
        );
        assert!(allowed[2].detail.contains("Maria Driver"));
        assert!(allowed[2].detail.contains("555-0100"));
        assert!(allowed[2].detail.contains("maria@driver.test"));
        assert_eq!(
            allowed[2].action_route.as_deref(),
            Some("/loads/load-106?section=contacts&contact=driver")
        );

        let empty = tracking_test_load_with_id("load-empty");
        let empty_rows = tracking_contact_rows(
            &empty,
            TrackingCommandPermissions {
                can_view_contact: true,
                ..TrackingCommandPermissions::default()
            },
        );
        assert_eq!(empty_rows[0].detail, "-");
        assert!(empty_rows[1].action_route.is_none());
        assert!(empty_rows[2].action_route.is_none());
    }

    #[test]
    fn tracking_document_rows_show_related_documents_and_gate_sensitive_files() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-107",
            "load_number": "SAB-107",
            "status": "in_transit",
            "updated_at": "2026-05-27T12:00:00Z",
            "related_documents": [
                {
                    "document_id": "doc-pod",
                    "document_type": "POD",
                    "file_name": "signed-pod.pdf",
                    "status": "received",
                    "updated_at": "2026-05-27T12:30:00Z",
                    "tracking_event_id": "track-delivered",
                    "sensitive": false
                },
                {
                    "document_id": "doc-temp",
                    "document_type": "Temperature log",
                    "file_name": "reefer-temp-log.pdf",
                    "status": "review",
                    "updated_at": "2026-05-27T11:00:00Z",
                    "tracking_event_id": "track-temp",
                    "sensitive": true
                }
            ]
        }))
        .expect("tracking load with related documents");

        let restricted = tracking_document_rows(&load, TrackingCommandPermissions::default());
        assert_eq!(
            restricted
                .iter()
                .map(|row| row.label.as_str())
                .collect::<Vec<_>>(),
            vec!["POD", "Temperature log"]
        );
        assert!(restricted[0].detail.contains("signed-pod.pdf"));
        assert!(restricted[0].detail.contains("Received"));
        assert_eq!(
            restricted[0].document_route.as_deref(),
            Some("/documents/doc-pod")
        );
        assert!(restricted[0]
            .tracking_event_route
            .as_deref()
            .unwrap()
            .contains("track-delivered"));
        assert!(restricted[1]
            .detail
            .contains("Sensitive document restricted"));
        assert!(!restricted[1].detail.contains("reefer-temp-log.pdf"));
        assert_eq!(restricted[1].document_route, None);

        let allowed = tracking_document_rows(
            &load,
            TrackingCommandPermissions {
                can_view_documents: true,
                ..TrackingCommandPermissions::default()
            },
        );
        assert!(allowed[1].detail.contains("reefer-temp-log.pdf"));
        assert_eq!(
            allowed[1].document_route.as_deref(),
            Some("/documents/doc-temp")
        );

        let empty = tracking_test_load_with_id("load-empty");
        assert!(tracking_document_rows(&empty, TrackingCommandPermissions::default()).is_empty());
    }

    #[test]
    fn tracking_related_task_rows_show_open_work_and_prevent_duplicate_create() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-108",
            "load_number": "SAB-108",
            "status": "in_transit",
            "updated_at": "2026-05-27T12:00:00Z",
            "related_tasks": [
                {
                    "task_id": "task-check",
                    "title": "Call driver for update",
                    "task_type": "tracking_check",
                    "status": "open",
                    "queue": "tracking",
                    "owner": "ops@saber.test",
                    "due_at": "2026-05-27T13:00:00Z",
                    "source": "check_call",
                    "condition_key": "tracking_gap"
                },
                {
                    "task_id": "task-doc",
                    "title": "Review POD",
                    "task_type": "document_followup",
                    "status": "in_progress",
                    "queue": "documents",
                    "owner": "docs@saber.test",
                    "due_at": "2026-05-27T14:00:00Z",
                    "source": "document",
                    "condition_key": "pod_review"
                },
                {
                    "task_id": "task-done",
                    "title": "Closed tracking call",
                    "task_type": "tracking_check",
                    "status": "closed",
                    "queue": "tracking",
                    "condition_key": "closed_task"
                }
            ]
        }))
        .expect("tracking load with related tasks");

        let restricted = tracking_related_task_rows(&load, TrackingCommandPermissions::default());
        assert_eq!(
            restricted
                .iter()
                .map(|row| row.label.as_str())
                .collect::<Vec<_>>(),
            vec!["Call driver for update", "Review POD"]
        );
        assert!(restricted[0].detail.contains("Open"));
        assert!(restricted[0].detail.contains("tracking"));
        assert!(restricted[0].detail.contains("ops@saber.test"));
        assert!(restricted[0].detail.contains("Due 2026-05-27 13:00"));
        assert_eq!(
            restricted[0].task_route.as_deref(),
            Some("/tasks/task-check")
        );

        let restricted_create =
            tracking_related_task_create_route(&load, TrackingCommandPermissions::default());
        assert_eq!(restricted_create, None);

        let allowed_create = tracking_related_task_create_route(
            &load,
            TrackingCommandPermissions {
                can_create: true,
                ..TrackingCommandPermissions::default()
            },
        );
        assert_eq!(allowed_create, None);

        let mut clear = load.clone();
        clear.related_tasks.clear();
        let allowed_clear = tracking_related_task_create_route(
            &clear,
            TrackingCommandPermissions {
                can_create: true,
                ..TrackingCommandPermissions::default()
            },
        );
        assert_eq!(
            allowed_clear.as_deref(),
            Some("/tasks?type=tracking_check&related_type=load&related=load-108")
        );

        let empty = tracking_test_load_with_id("load-empty");
        assert!(
            tracking_related_task_rows(&empty, TrackingCommandPermissions::default()).is_empty()
        );
    }

    #[test]
    fn tracking_audit_rows_show_mutations_and_redact_sensitive_values() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-109",
            "load_number": "SAB-109",
            "status": "in_transit",
            "updated_at": "2026-05-27T12:00:00Z",
            "tracking_audit_events": [
                {
                    "timestamp": "2026-05-27T12:30:00Z",
                    "operation": "eta_update",
                    "route": "POST /api/loadboard/loads/load-109/tracking/events",
                    "actor": "ops@saber.test",
                    "source": "manual",
                    "correlation_id": "corr-2",
                    "summary": "ETA moved to 18:30",
                    "sensitive_value": "Customer phone 555-0100"
                },
                {
                    "timestamp": "2026-05-27T11:00:00Z",
                    "operation": "gps_refresh",
                    "route": "POST /api/loadboard/loads/load-109/gps/refresh",
                    "actor": "system",
                    "source": "gps-provider",
                    "correlation_id": "corr-1",
                    "summary": "GPS refresh requested"
                }
            ]
        }))
        .expect("tracking load with audit trail");

        let restricted = tracking_audit_rows(&load, TrackingCommandPermissions::default());
        assert_eq!(
            restricted
                .iter()
                .map(|row| row.label.as_str())
                .collect::<Vec<_>>(),
            vec!["2026-05-27 12:30", "2026-05-27 11:00"]
        );
        assert!(restricted[0].detail.contains("eta_update"));
        assert!(restricted[0]
            .detail
            .contains("POST /api/loadboard/loads/load-109/tracking/events"));
        assert!(restricted[0].detail.contains("ops@saber.test"));
        assert!(restricted[0].detail.contains("manual"));
        assert!(restricted[0].detail.contains("corr-2"));
        assert!(restricted[0].detail.contains("ETA moved to 18:30"));
        assert!(restricted[0].detail.contains("Sensitive value redacted"));
        assert!(!restricted[0].detail.contains("555-0100"));

        let allowed = tracking_audit_rows(
            &load,
            TrackingCommandPermissions {
                can_view_sensitive_audit: true,
                ..TrackingCommandPermissions::default()
            },
        );
        assert!(allowed[0].detail.contains("Customer phone 555-0100"));

        let empty = tracking_test_load_with_id("load-empty");
        assert!(tracking_audit_rows(&empty, TrackingCommandPermissions::default()).is_empty());
    }

    #[test]
    fn tracking_manual_check_call_submission_requires_permission_validation_and_idempotency() {
        let load = tracking_test_load_with_id("load-110");
        let draft = TrackingManualCheckCallDraft {
            contact_result: "driver answered".to_string(),
            location: "Little Rock, AR".to_string(),
            eta: "2026-05-27T18:30:00Z".to_string(),
            notes: "Construction delay reported".to_string(),
            timestamp: "2026-05-27T12:30:00Z".to_string(),
            idempotency_key: "check-call-load-110-20260527T123000Z".to_string(),
        };

        assert_eq!(
            tracking_manual_check_call_submission_plan(
                &load,
                &draft,
                TrackingCommandPermissions::default()
            )
            .unwrap_err(),
            "tracking_update_not_permitted"
        );

        let permissions = TrackingCommandPermissions {
            can_update_tracking: true,
            ..TrackingCommandPermissions::default()
        };
        let plan = tracking_manual_check_call_submission_plan(&load, &draft, permissions)
            .expect("manual check-call plan");
        assert_eq!(
            plan.route,
            "POST /api/loadboard/loads/load-110/tracking/check-calls"
        );
        assert_eq!(plan.csrf_header, TRACKING_CSRF_HEADER);
        assert_eq!(
            plan.idempotency_header,
            (
                TRACKING_IDEMPOTENCY_HEADER.to_string(),
                "check-call-load-110-20260527T123000Z".to_string()
            )
        );
        assert!(plan.body.contains("\"contact_result\":\"driver answered\""));
        assert!(plan.body.contains("\"location\":\"Little Rock, AR\""));
        assert!(plan.body.contains("\"eta\":\"2026-05-27T18:30:00Z\""));
        assert_eq!(
            plan.freshness_effect,
            "tracking freshness updates from check call timestamp"
        );
        assert_eq!(
            plan.task_state_effect,
            "active tracking-gap tasks may resolve when the check call succeeds"
        );

        let missing_result = TrackingManualCheckCallDraft {
            contact_result: " ".to_string(),
            ..draft.clone()
        };
        assert_eq!(
            tracking_manual_check_call_submission_plan(&load, &missing_result, permissions)
                .unwrap_err(),
            "contact_result_required"
        );

        let missing_key = TrackingManualCheckCallDraft {
            idempotency_key: String::new(),
            ..draft
        };
        assert_eq!(
            tracking_manual_check_call_submission_plan(&load, &missing_key, permissions)
                .unwrap_err(),
            "tracking_idempotency_key_required"
        );
    }

    #[test]
    fn tracking_eta_update_submission_requires_override_context_and_window_validation() {
        let mut load = tracking_test_load_with_id("load-111");
        load.appointment_timezone = Some("America/Chicago".to_string());
        load.pickup_window_start = Some("2026-05-27T12:00:00Z".to_string());
        load.delivery_window_start = Some("2026-05-27T17:00:00Z".to_string());
        load.delivery_window_end = Some("2026-05-27T20:00:00Z".to_string());

        let draft = TrackingEtaUpdateDraft {
            eta: "2026-05-27T18:30:00Z".to_string(),
            source: "manual".to_string(),
            confidence: "Low".to_string(),
            reason: "Construction delay".to_string(),
            timezone: "America/Chicago".to_string(),
            idempotency_key: "eta-load-111-20260527T183000Z".to_string(),
        };

        assert_eq!(
            tracking_eta_update_submission_plan(
                &load,
                &draft,
                TrackingCommandPermissions::default()
            )
            .unwrap_err(),
            "tracking_update_not_permitted"
        );

        let permissions = TrackingCommandPermissions {
            can_update_tracking: true,
            ..TrackingCommandPermissions::default()
        };
        let plan =
            tracking_eta_update_submission_plan(&load, &draft, permissions).expect("ETA plan");
        assert_eq!(
            plan.route,
            "POST /api/loadboard/loads/load-111/tracking/eta"
        );
        assert_eq!(plan.csrf_header, TRACKING_CSRF_HEADER);
        assert_eq!(
            plan.idempotency_header,
            (
                TRACKING_IDEMPOTENCY_HEADER.to_string(),
                "eta-load-111-20260527T183000Z".to_string()
            )
        );
        assert!(plan.body.contains("\"eta\":\"2026-05-27T18:30:00Z\""));
        assert!(plan.body.contains("\"source\":\"manual\""));
        assert!(plan.body.contains("\"confidence\":\"Low\""));
        assert!(plan.body.contains("\"reason\":\"Construction delay\""));
        assert!(plan.body.contains("\"timezone\":\"America/Chicago\""));
        assert_eq!(
            plan.appointment_window_effect,
            "ETA validated against pickup and delivery appointment windows"
        );
        assert_eq!(plan.audit_effect, "ETA change requires audit event");

        let missing_reason = TrackingEtaUpdateDraft {
            reason: String::new(),
            ..draft.clone()
        };
        assert_eq!(
            tracking_eta_update_submission_plan(&load, &missing_reason, permissions).unwrap_err(),
            "reason_required"
        );

        let missing_timezone = TrackingEtaUpdateDraft {
            timezone: String::new(),
            ..draft.clone()
        };
        assert_eq!(
            tracking_eta_update_submission_plan(&load, &missing_timezone, permissions).unwrap_err(),
            "timezone_required"
        );

        let before_pickup = TrackingEtaUpdateDraft {
            eta: "2026-05-27T10:00:00Z".to_string(),
            ..draft
        };
        assert_eq!(
            tracking_eta_update_submission_plan(&load, &before_pickup, permissions).unwrap_err(),
            "eta_before_pickup_window"
        );
    }

    #[test]
    fn tracking_location_update_submission_validates_manual_source_and_impossible_movement() {
        let load = tracking_test_load_with_id("load-112");
        let draft = TrackingLocationUpdateDraft {
            location: "Little Rock, AR".to_string(),
            city: "Little Rock".to_string(),
            state: "AR".to_string(),
            latitude: "34.7465".to_string(),
            longitude: "-92.2896".to_string(),
            timestamp: "2026-05-27T12:45:00Z".to_string(),
            source: "manual".to_string(),
            reason: "Driver check call".to_string(),
            movement_state: "normal".to_string(),
            idempotency_key: "location-load-112-20260527T124500Z".to_string(),
        };

        assert_eq!(
            tracking_location_update_submission_plan(
                &load,
                &draft,
                TrackingCommandPermissions::default()
            )
            .unwrap_err(),
            "tracking_update_not_permitted"
        );

        let permissions = TrackingCommandPermissions {
            can_update_tracking: true,
            ..TrackingCommandPermissions::default()
        };
        let plan = tracking_location_update_submission_plan(&load, &draft, permissions)
            .expect("location update plan");
        assert_eq!(
            plan.route,
            "POST /api/loadboard/loads/load-112/tracking/location"
        );
        assert_eq!(plan.csrf_header, TRACKING_CSRF_HEADER);
        assert_eq!(
            plan.idempotency_header,
            (
                TRACKING_IDEMPOTENCY_HEADER.to_string(),
                "location-load-112-20260527T124500Z".to_string()
            )
        );
        assert!(plan.body.contains("\"location\":\"Little Rock, AR\""));
        assert!(plan.body.contains("\"city\":\"Little Rock\""));
        assert!(plan.body.contains("\"state\":\"AR\""));
        assert!(plan.body.contains("\"latitude\":\"34.7465\""));
        assert!(plan.body.contains("\"longitude\":\"-92.2896\""));
        assert!(plan.body.contains("\"source\":\"manual\""));
        assert_eq!(
            plan.source_effect,
            "manual source is marked on the tracking update"
        );
        assert_eq!(plan.audit_effect, "location change requires audit event");

        let missing_location = TrackingLocationUpdateDraft {
            location: String::new(),
            ..draft.clone()
        };
        assert_eq!(
            tracking_location_update_submission_plan(&load, &missing_location, permissions)
                .unwrap_err(),
            "location_required"
        );

        let bad_coordinates = TrackingLocationUpdateDraft {
            latitude: "120.00".to_string(),
            ..draft.clone()
        };
        assert_eq!(
            tracking_location_update_submission_plan(&load, &bad_coordinates, permissions)
                .unwrap_err(),
            "invalid_latitude"
        );

        let impossible = TrackingLocationUpdateDraft {
            movement_state: "impossible movement".to_string(),
            ..draft
        };
        assert_eq!(
            tracking_location_update_submission_plan(&load, &impossible, permissions).unwrap_err(),
            "impossible_movement_requires_review"
        );
    }

    #[test]
    fn tracking_pickup_milestone_submission_validates_order_and_audit_contract() {
        let load = tracking_test_load_with_id("load-113");
        let arrived = TrackingPickupMilestoneDraft {
            milestone: "arrived".to_string(),
            timestamp: "2026-05-27T12:00:00Z".to_string(),
            location: "Dallas, TX".to_string(),
            reason: "Driver arrived at shipper".to_string(),
            idempotency_key: "pickup-arrived-load-113-20260527T120000Z".to_string(),
        };

        assert_eq!(
            tracking_pickup_milestone_submission_plan(
                &load,
                &arrived,
                TrackingCommandPermissions::default()
            )
            .unwrap_err(),
            "tracking_update_not_permitted"
        );

        let permissions = TrackingCommandPermissions {
            can_update_tracking: true,
            ..TrackingCommandPermissions::default()
        };
        let arrival_plan = tracking_pickup_milestone_submission_plan(&load, &arrived, permissions)
            .expect("pickup arrival plan");
        assert_eq!(
            arrival_plan.route,
            "POST /api/loadboard/loads/load-113/tracking/pickup-arrival"
        );
        assert_eq!(arrival_plan.csrf_header, TRACKING_CSRF_HEADER);
        assert_eq!(
            arrival_plan.idempotency_header,
            (
                TRACKING_IDEMPOTENCY_HEADER.to_string(),
                "pickup-arrived-load-113-20260527T120000Z".to_string()
            )
        );
        assert!(arrival_plan.body.contains("\"milestone\":\"arrived\""));
        assert!(arrival_plan
            .body
            .contains("\"timestamp\":\"2026-05-27T12:00:00Z\""));
        assert!(arrival_plan.body.contains("\"location\":\"Dallas, TX\""));
        assert_eq!(
            arrival_plan.timeline_effect,
            "pickup milestone updates route timeline"
        );
        assert_eq!(
            arrival_plan.exception_effect,
            "pickup milestone may clear pickup exception state"
        );
        assert_eq!(
            arrival_plan.audit_effect,
            "pickup milestone requires audit event"
        );

        let departed_without_arrival = TrackingPickupMilestoneDraft {
            milestone: "departed".to_string(),
            timestamp: "2026-05-27T13:00:00Z".to_string(),
            location: "Dallas, TX".to_string(),
            reason: "Loaded and departed".to_string(),
            idempotency_key: "pickup-departed-load-113-20260527T130000Z".to_string(),
        };
        assert_eq!(
            tracking_pickup_milestone_submission_plan(
                &load,
                &departed_without_arrival,
                permissions
            )
            .unwrap_err(),
            "pickup_arrival_required_before_departure"
        );

        let mut arrived_load = load.clone();
        arrived_load.pickup_arrival_status = Some("arrived".to_string());
        arrived_load.pickup_at = Some("2026-05-27T12:00:00Z".to_string());
        let departure_plan = tracking_pickup_milestone_submission_plan(
            &arrived_load,
            &departed_without_arrival,
            permissions,
        )
        .expect("pickup departure plan");
        assert_eq!(
            departure_plan.route,
            "POST /api/loadboard/loads/load-113/tracking/pickup-departure"
        );
        assert!(departure_plan.body.contains("\"milestone\":\"departed\""));

        let bad_order = TrackingPickupMilestoneDraft {
            timestamp: "2026-05-27T11:30:00Z".to_string(),
            ..departed_without_arrival
        };
        assert_eq!(
            tracking_pickup_milestone_submission_plan(&arrived_load, &bad_order, permissions)
                .unwrap_err(),
            "pickup_departure_before_arrival"
        );
    }

    #[test]
    fn tracking_delivery_milestone_submission_validates_order_and_closeout_contract() {
        let mut load = tracking_test_load_with_id("load-114");
        load.pickup_departure_status = Some("departed".to_string());
        let arrived = TrackingDeliveryMilestoneDraft {
            milestone: "arrived".to_string(),
            timestamp: "2026-05-27T18:00:00Z".to_string(),
            location: "Tulsa, OK".to_string(),
            reason: "Driver arrived at receiver".to_string(),
            idempotency_key: "delivery-arrived-load-114-20260527T180000Z".to_string(),
        };

        assert_eq!(
            tracking_delivery_milestone_submission_plan(
                &load,
                &arrived,
                TrackingCommandPermissions::default()
            )
            .unwrap_err(),
            "tracking_update_not_permitted"
        );

        let permissions = TrackingCommandPermissions {
            can_update_tracking: true,
            ..TrackingCommandPermissions::default()
        };
        let arrival_plan =
            tracking_delivery_milestone_submission_plan(&load, &arrived, permissions)
                .expect("delivery arrival plan");
        assert_eq!(
            arrival_plan.route,
            "POST /api/loadboard/loads/load-114/tracking/delivery-arrival"
        );
        assert_eq!(arrival_plan.csrf_header, TRACKING_CSRF_HEADER);
        assert_eq!(
            arrival_plan.idempotency_header,
            (
                TRACKING_IDEMPOTENCY_HEADER.to_string(),
                "delivery-arrived-load-114-20260527T180000Z".to_string()
            )
        );
        assert!(arrival_plan.body.contains("\"milestone\":\"arrived\""));
        assert!(arrival_plan
            .body
            .contains("\"timestamp\":\"2026-05-27T18:00:00Z\""));
        assert!(arrival_plan.body.contains("\"location\":\"Tulsa, OK\""));
        assert_eq!(
            arrival_plan.timeline_effect,
            "delivery milestone updates route timeline"
        );
        assert_eq!(
            arrival_plan.closeout_effect,
            "delivery milestone updates closeout readiness"
        );
        assert_eq!(
            arrival_plan.audit_effect,
            "delivery milestone requires audit event"
        );

        let departed_without_arrival = TrackingDeliveryMilestoneDraft {
            milestone: "departed".to_string(),
            timestamp: "2026-05-27T19:00:00Z".to_string(),
            location: "Tulsa, OK".to_string(),
            reason: "Unloaded and departed".to_string(),
            idempotency_key: "delivery-departed-load-114-20260527T190000Z".to_string(),
        };
        assert_eq!(
            tracking_delivery_milestone_submission_plan(
                &load,
                &departed_without_arrival,
                permissions
            )
            .unwrap_err(),
            "delivery_arrival_required_before_departure"
        );

        let mut arrived_load = load.clone();
        arrived_load.delivery_arrival_status = Some("arrived".to_string());
        arrived_load.delivery_at = Some("2026-05-27T18:00:00Z".to_string());
        let departure_plan = tracking_delivery_milestone_submission_plan(
            &arrived_load,
            &departed_without_arrival,
            permissions,
        )
        .expect("delivery departure plan");
        assert_eq!(
            departure_plan.route,
            "POST /api/loadboard/loads/load-114/tracking/delivery-departure"
        );
        assert!(departure_plan.body.contains("\"milestone\":\"departed\""));

        let bad_order = TrackingDeliveryMilestoneDraft {
            timestamp: "2026-05-27T17:30:00Z".to_string(),
            ..departed_without_arrival
        };
        assert_eq!(
            tracking_delivery_milestone_submission_plan(&arrived_load, &bad_order, permissions)
                .unwrap_err(),
            "delivery_departure_before_arrival"
        );

        let no_pickup_departure = tracking_test_load_with_id("load-114");
        assert_eq!(
            tracking_delivery_milestone_submission_plan(
                &no_pickup_departure,
                &arrived,
                permissions
            )
            .unwrap_err(),
            "pickup_departure_required_before_delivery"
        );
    }

    #[test]
    fn tracking_carrier_update_request_submission_tracks_rate_limit_and_history_contract() {
        let mut load = tracking_test_load_with_id("load-115");
        load.carrier_dispatch_contact = Some("Blue Dispatch".to_string());
        load.carrier_dispatch_email = Some("dispatch@blue.example".to_string());

        let draft = TrackingCarrierUpdateRequestDraft {
            channel: "email".to_string(),
            recipient: "dispatch@blue.example".to_string(),
            requested_at: "2026-05-27T20:00:00Z".to_string(),
            requested_by: "ops@saber.local".to_string(),
            reason: "ETA confirmation needed".to_string(),
            response_state: "pending".to_string(),
            rate_limit_state: "ready".to_string(),
            idempotency_key: "carrier-update-load-115-20260527T200000Z".to_string(),
        };

        assert_eq!(
            tracking_carrier_update_request_submission_plan(
                &load,
                &draft,
                TrackingCommandPermissions::default()
            )
            .unwrap_err(),
            "tracking_update_not_permitted"
        );

        let permissions = TrackingCommandPermissions {
            can_update_tracking: true,
            ..TrackingCommandPermissions::default()
        };
        let plan = tracking_carrier_update_request_submission_plan(&load, &draft, permissions)
            .expect("carrier update request plan");
        assert_eq!(
            plan.route,
            "POST /api/loadboard/loads/load-115/tracking/carrier-update-requests"
        );
        assert_eq!(
            plan.history_route,
            "/loads/load-115?section=events&category=carrier_update_request"
        );
        assert_eq!(plan.csrf_header, TRACKING_CSRF_HEADER);
        assert_eq!(
            plan.idempotency_header,
            (
                TRACKING_IDEMPOTENCY_HEADER.to_string(),
                "carrier-update-load-115-20260527T200000Z".to_string()
            )
        );
        assert!(plan.body.contains("\"channel\":\"email\""));
        assert!(plan
            .body
            .contains("\"recipient\":\"dispatch@blue.example\""));
        assert!(plan
            .body
            .contains("\"requested_at\":\"2026-05-27T20:00:00Z\""));
        assert!(plan.body.contains("\"requested_by\":\"ops@saber.local\""));
        assert!(plan.body.contains("\"response_state\":\"pending\""));
        assert_eq!(
            plan.rate_limit_effect,
            "carrier update request consumes request rate-limit window"
        );
        assert_eq!(
            plan.response_state_effect,
            "carrier response state starts pending and links to tracking history"
        );
        assert_eq!(
            plan.audit_effect,
            "carrier update request requires audit event"
        );

        let blocked = TrackingCarrierUpdateRequestDraft {
            rate_limit_state: "blocked".to_string(),
            ..draft.clone()
        };
        assert_eq!(
            tracking_carrier_update_request_submission_plan(&load, &blocked, permissions)
                .unwrap_err(),
            "carrier_update_request_rate_limited"
        );

        let unsupported_channel = TrackingCarrierUpdateRequestDraft {
            channel: "fax".to_string(),
            ..draft.clone()
        };
        assert_eq!(
            tracking_carrier_update_request_submission_plan(
                &load,
                &unsupported_channel,
                permissions
            )
            .unwrap_err(),
            "invalid_carrier_update_channel"
        );

        let missing_recipient = TrackingCarrierUpdateRequestDraft {
            recipient: String::new(),
            ..draft
        };
        assert_eq!(
            tracking_carrier_update_request_submission_plan(&load, &missing_recipient, permissions)
                .unwrap_err(),
            "recipient_required"
        );
    }

    #[test]
    fn tracking_customer_update_submission_controls_templates_delivery_state_and_redaction() {
        let load = tracking_test_load_with_id("load-116");
        let draft = TrackingCustomerUpdateDraft {
            recipient: "customer.ops@example.com".to_string(),
            channel: "email".to_string(),
            message_mode: "template".to_string(),
            template_id: "late_eta_customer_notice".to_string(),
            message: "Load is moving with a late ETA.".to_string(),
            delivery_state: "queued".to_string(),
            customer_visible_eta: "2026-05-27T22:00:00Z".to_string(),
            requested_at: "2026-05-27T20:15:00Z".to_string(),
            redaction_state: "redacted".to_string(),
            idempotency_key: "customer-update-load-116-20260527T201500Z".to_string(),
        };

        assert_eq!(
            tracking_customer_update_submission_plan(
                &load,
                &draft,
                TrackingCommandPermissions::default()
            )
            .unwrap_err(),
            "tracking_update_not_permitted"
        );

        let permissions = TrackingCommandPermissions {
            can_update_tracking: true,
            ..TrackingCommandPermissions::default()
        };
        let plan = tracking_customer_update_submission_plan(&load, &draft, permissions)
            .expect("customer update plan");
        assert_eq!(
            plan.route,
            "POST /api/loadboard/loads/load-116/tracking/customer-updates"
        );
        assert_eq!(plan.csrf_header, TRACKING_CSRF_HEADER);
        assert_eq!(
            plan.idempotency_header,
            (
                TRACKING_IDEMPOTENCY_HEADER.to_string(),
                "customer-update-load-116-20260527T201500Z".to_string()
            )
        );
        assert!(plan
            .body
            .contains("\"recipient\":\"customer.ops@example.com\""));
        assert!(plan.body.contains("\"message_mode\":\"template\""));
        assert!(plan
            .body
            .contains("\"template_id\":\"late_eta_customer_notice\""));
        assert!(plan.body.contains("\"delivery_state\":\"queued\""));
        assert!(plan.body.contains("\"redaction_state\":\"redacted\""));
        assert_eq!(
            plan.delivery_effect,
            "customer update records delivery state and recipient"
        );
        assert_eq!(
            plan.redaction_effect,
            "restricted tracking fields are redacted from customer content"
        );
        assert_eq!(plan.audit_effect, "customer update requires audit event");

        let free_text = TrackingCustomerUpdateDraft {
            message_mode: "free_text".to_string(),
            template_id: String::new(),
            ..draft.clone()
        };
        assert!(tracking_customer_update_submission_plan(&load, &free_text, permissions).is_ok());

        let unredacted = TrackingCustomerUpdateDraft {
            redaction_state: "raw".to_string(),
            ..draft.clone()
        };
        assert_eq!(
            tracking_customer_update_submission_plan(&load, &unredacted, permissions).unwrap_err(),
            "customer_update_redaction_required"
        );

        let missing_template = TrackingCustomerUpdateDraft {
            template_id: String::new(),
            ..draft.clone()
        };
        assert_eq!(
            tracking_customer_update_submission_plan(&load, &missing_template, permissions)
                .unwrap_err(),
            "template_id_required"
        );

        let invalid_state = TrackingCustomerUpdateDraft {
            delivery_state: "lost".to_string(),
            ..draft
        };
        assert_eq!(
            tracking_customer_update_submission_plan(&load, &invalid_state, permissions)
                .unwrap_err(),
            "invalid_customer_update_delivery_state"
        );
    }

    #[test]
    fn tracking_task_creation_submission_links_condition_and_blocks_duplicates() {
        let mut load = tracking_test_load_with_id("load-117");
        load.related_tasks.push(TrackingRelatedTask {
            task_id: "task-open-gap".to_string(),
            title: "Call carrier for tracking gap".to_string(),
            task_type: Some("tracking_check".to_string()),
            status: Some("open".to_string()),
            queue: Some("tracking".to_string()),
            owner: None,
            due_at: Some("2026-05-27T21:00:00Z".to_string()),
            source: Some("tracking".to_string()),
            condition_key: Some("tracking_gap".to_string()),
        });

        let draft = TrackingTaskCreationDraft {
            condition_key: "late_risk".to_string(),
            title: "Review late delivery risk".to_string(),
            task_type: "tracking_exception".to_string(),
            queue: "tracking".to_string(),
            priority: "high".to_string(),
            due_at: "2026-05-27T21:30:00Z".to_string(),
            source: "tracking".to_string(),
            reason: "ETA is beyond delivery window".to_string(),
            idempotency_key: "tracking-task-load-117-late-risk".to_string(),
        };

        assert_eq!(
            tracking_task_creation_submission_plan(
                &load,
                &draft,
                TrackingCommandPermissions::default()
            )
            .unwrap_err(),
            "tracking_task_create_not_permitted"
        );

        let permissions = TrackingCommandPermissions {
            can_create: true,
            ..TrackingCommandPermissions::default()
        };
        let plan = tracking_task_creation_submission_plan(&load, &draft, permissions)
            .expect("tracking task creation plan");
        assert_eq!(plan.route, "POST /api/dashboard/actions/create-task");
        assert_eq!(plan.csrf_header, TRACKING_CSRF_HEADER);
        assert_eq!(
            plan.idempotency_header,
            (
                TRACKING_IDEMPOTENCY_HEADER.to_string(),
                "tracking-task-load-117-late-risk".to_string()
            )
        );
        assert!(plan.body.contains("\"related_type\":\"load\""));
        assert!(plan.body.contains("\"related_id\":\"load-117\""));
        assert!(plan.body.contains("\"condition_key\":\"late_risk\""));
        assert!(plan.body.contains("\"task_type\":\"tracking_exception\""));
        assert_eq!(
            plan.link_effect,
            "created task links to tracking load and condition"
        );
        assert_eq!(
            plan.duplicate_effect,
            "active duplicate task for same condition is blocked"
        );
        assert_eq!(
            plan.audit_effect,
            "tracking task creation requires audit event"
        );

        let duplicate_gap = TrackingTaskCreationDraft {
            condition_key: "tracking_gap".to_string(),
            ..draft.clone()
        };
        assert_eq!(
            tracking_task_creation_submission_plan(&load, &duplicate_gap, permissions).unwrap_err(),
            "active_tracking_task_already_exists"
        );

        let unsupported_condition = TrackingTaskCreationDraft {
            condition_key: "driver_lunch".to_string(),
            ..draft.clone()
        };
        assert_eq!(
            tracking_task_creation_submission_plan(&load, &unsupported_condition, permissions)
                .unwrap_err(),
            "invalid_tracking_task_condition"
        );

        let missing_reason = TrackingTaskCreationDraft {
            reason: String::new(),
            ..draft
        };
        assert_eq!(
            tracking_task_creation_submission_plan(&load, &missing_reason, permissions)
                .unwrap_err(),
            "reason_required"
        );
    }

    #[test]
    fn tracking_exception_escalation_submission_requires_unresolved_exception_and_blocks_duplicates(
    ) {
        let mut load = tracking_test_load_with_id("load-118");
        load.exception_state = Some("late_risk".to_string());
        load.related_tasks.push(TrackingRelatedTask {
            task_id: "task-active-escalation".to_string(),
            title: "Escalated stale tracking".to_string(),
            task_type: Some("tracking_escalation".to_string()),
            status: Some("open".to_string()),
            queue: Some("supervisor".to_string()),
            owner: Some("ops-lead".to_string()),
            due_at: Some("2026-05-27T22:00:00Z".to_string()),
            source: Some("tracking_escalation".to_string()),
            condition_key: Some("tracking_escalation:stale_tracking".to_string()),
        });

        let draft = TrackingExceptionEscalationDraft {
            exception_key: "late_risk".to_string(),
            target_queue: "supervisor".to_string(),
            target_user: "ops-lead".to_string(),
            escalated_at: "2026-05-27T22:15:00Z".to_string(),
            reason: "Delivery risk needs supervisor review".to_string(),
            idempotency_key: "tracking-escalation-load-118-late-risk".to_string(),
        };

        assert_eq!(
            tracking_exception_escalation_submission_plan(
                &load,
                &draft,
                TrackingCommandPermissions::default()
            )
            .unwrap_err(),
            "tracking_update_not_permitted"
        );

        let permissions = TrackingCommandPermissions {
            can_update_tracking: true,
            ..TrackingCommandPermissions::default()
        };
        let plan = tracking_exception_escalation_submission_plan(&load, &draft, permissions)
            .expect("tracking exception escalation plan");
        assert_eq!(
            plan.route,
            "POST /api/loadboard/loads/load-118/tracking/exceptions/escalations"
        );
        assert_eq!(plan.csrf_header, TRACKING_CSRF_HEADER);
        assert_eq!(
            plan.idempotency_header,
            (
                TRACKING_IDEMPOTENCY_HEADER.to_string(),
                "tracking-escalation-load-118-late-risk".to_string()
            )
        );
        assert!(plan.body.contains("\"exception_key\":\"late_risk\""));
        assert!(plan.body.contains("\"target_queue\":\"supervisor\""));
        assert!(plan.body.contains("\"target_user\":\"ops-lead\""));
        assert!(plan
            .body
            .contains("\"escalated_at\":\"2026-05-27T22:15:00Z\""));
        assert_eq!(
            plan.owner_effect,
            "escalation records owner queue user and timestamp"
        );
        assert_eq!(
            plan.duplicate_effect,
            "duplicate active escalation for same exception is blocked"
        );
        assert_eq!(
            plan.audit_effect,
            "tracking exception escalation requires audit event"
        );

        let duplicate = TrackingExceptionEscalationDraft {
            exception_key: "stale_tracking".to_string(),
            ..draft.clone()
        };
        assert_eq!(
            tracking_exception_escalation_submission_plan(&load, &duplicate, permissions)
                .unwrap_err(),
            "active_tracking_escalation_already_exists"
        );

        let mut clear = load.clone();
        clear.exception_state = Some("resolved".to_string());
        assert_eq!(
            tracking_exception_escalation_submission_plan(&clear, &draft, permissions).unwrap_err(),
            "unresolved_tracking_exception_required"
        );

        let missing_reason = TrackingExceptionEscalationDraft {
            reason: String::new(),
            ..draft
        };
        assert_eq!(
            tracking_exception_escalation_submission_plan(&load, &missing_reason, permissions)
                .unwrap_err(),
            "reason_required"
        );
    }

    #[test]
    fn tracking_exception_resolution_submission_requires_clear_blockers_and_updates_tasks() {
        let mut load = tracking_test_load_with_id("load-119");
        load.exception_state = Some("late_risk".to_string());
        load.related_tasks.push(TrackingRelatedTask {
            task_id: "task-late-risk".to_string(),
            title: "Review late delivery risk".to_string(),
            task_type: Some("tracking_exception".to_string()),
            status: Some("open".to_string()),
            queue: Some("tracking".to_string()),
            owner: Some("ops-lead".to_string()),
            due_at: Some("2026-05-27T22:30:00Z".to_string()),
            source: Some("tracking".to_string()),
            condition_key: Some("late_risk".to_string()),
        });

        let draft = TrackingExceptionResolutionDraft {
            exception_key: "late_risk".to_string(),
            resolved_at: "2026-05-27T22:45:00Z".to_string(),
            resolved_by: "ops-lead".to_string(),
            reason: "Carrier confirmed delivery appointment recovery".to_string(),
            blocking_state: "cleared".to_string(),
            related_task_action: "close_matching_tasks".to_string(),
            idempotency_key: "tracking-resolution-load-119-late-risk".to_string(),
        };

        assert_eq!(
            tracking_exception_resolution_submission_plan(
                &load,
                &draft,
                TrackingCommandPermissions::default()
            )
            .unwrap_err(),
            "tracking_update_not_permitted"
        );

        let permissions = TrackingCommandPermissions {
            can_update_tracking: true,
            ..TrackingCommandPermissions::default()
        };
        let plan = tracking_exception_resolution_submission_plan(&load, &draft, permissions)
            .expect("tracking exception resolution plan");
        assert_eq!(
            plan.route,
            "POST /api/loadboard/loads/load-119/tracking/exceptions/resolutions"
        );
        assert_eq!(plan.csrf_header, TRACKING_CSRF_HEADER);
        assert_eq!(
            plan.idempotency_header,
            (
                TRACKING_IDEMPOTENCY_HEADER.to_string(),
                "tracking-resolution-load-119-late-risk".to_string()
            )
        );
        assert!(plan.body.contains("\"exception_key\":\"late_risk\""));
        assert!(plan
            .body
            .contains("\"resolved_at\":\"2026-05-27T22:45:00Z\""));
        assert!(plan.body.contains("\"resolved_by\":\"ops-lead\""));
        assert!(plan.body.contains("\"blocking_state\":\"cleared\""));
        assert!(plan
            .body
            .contains("\"related_task_action\":\"close_matching_tasks\""));
        assert_eq!(
            plan.severity_effect,
            "exception resolution updates row severity and exception state"
        );
        assert_eq!(
            plan.related_task_effect,
            "matching related tasks are closed or updated"
        );
        assert_eq!(
            plan.audit_effect,
            "tracking exception resolution requires audit event"
        );

        let blocked = TrackingExceptionResolutionDraft {
            blocking_state: "still_blocked".to_string(),
            ..draft.clone()
        };
        assert_eq!(
            tracking_exception_resolution_submission_plan(&load, &blocked, permissions)
                .unwrap_err(),
            "blocking_conditions_not_cleared"
        );

        let mut clear = load.clone();
        clear.exception_state = Some("resolved".to_string());
        assert_eq!(
            tracking_exception_resolution_submission_plan(&clear, &draft, permissions).unwrap_err(),
            "unresolved_tracking_exception_required"
        );

        let missing_actor = TrackingExceptionResolutionDraft {
            resolved_by: String::new(),
            ..draft
        };
        assert_eq!(
            tracking_exception_resolution_submission_plan(&load, &missing_actor, permissions)
                .unwrap_err(),
            "resolved_by_required"
        );
    }

    #[test]
    fn tracking_attachment_submission_enforces_file_policy_metadata_and_audit() {
        let load = tracking_test_load_with_id("load-120");
        let draft = TrackingAttachmentDraft {
            tracking_event_id: "event-arrival-120".to_string(),
            attachment_kind: "photo".to_string(),
            file_name: "delivery-arrival.jpg".to_string(),
            content_type: "image/jpeg".to_string(),
            file_size_bytes: "524288".to_string(),
            scan_state: "clean".to_string(),
            tenant_scope: "company".to_string(),
            operation: "upload".to_string(),
            uploaded_by: "ops-lead".to_string(),
            idempotency_key: "tracking-attachment-load-120-arrival-photo".to_string(),
        };

        assert_eq!(
            tracking_attachment_submission_plan(
                &load,
                &draft,
                TrackingCommandPermissions::default()
            )
            .unwrap_err(),
            "tracking_attachment_not_permitted"
        );

        let permissions = TrackingCommandPermissions {
            can_view_documents: true,
            ..TrackingCommandPermissions::default()
        };
        let plan = tracking_attachment_submission_plan(&load, &draft, permissions)
            .expect("tracking attachment upload plan");
        assert_eq!(
            plan.route,
            "POST /api/loadboard/loads/load-120/tracking/events/event-arrival-120/attachments"
        );
        assert_eq!(plan.csrf_header, TRACKING_CSRF_HEADER);
        assert_eq!(
            plan.idempotency_header,
            (
                TRACKING_IDEMPOTENCY_HEADER.to_string(),
                "tracking-attachment-load-120-arrival-photo".to_string()
            )
        );
        assert!(plan.body.contains("\"attachment_kind\":\"photo\""));
        assert!(plan.body.contains("\"file_name\":\"delivery-arrival.jpg\""));
        assert!(plan.body.contains("\"content_type\":\"image/jpeg\""));
        assert!(plan.body.contains("\"file_size_bytes\":524288"));
        assert!(plan.body.contains("\"scan_state\":\"clean\""));
        assert_eq!(
            plan.metadata_effect,
            "attachment metadata is linked to the tracking event"
        );
        assert_eq!(
            plan.security_effect,
            "file type size scan state and tenant scope are enforced"
        );
        assert_eq!(
            plan.audit_effect,
            "tracking attachment upload download and removal require audit events"
        );

        let download = TrackingAttachmentDraft {
            operation: "download".to_string(),
            idempotency_key: "tracking-attachment-load-120-download".to_string(),
            ..draft.clone()
        };
        let download_plan = tracking_attachment_submission_plan(&load, &download, permissions)
            .expect("tracking attachment download plan");
        assert_eq!(
            download_plan.route,
            "POST /api/loadboard/loads/load-120/tracking/events/event-arrival-120/attachments/download"
        );

        let oversized = TrackingAttachmentDraft {
            file_size_bytes: "52428801".to_string(),
            ..draft.clone()
        };
        assert_eq!(
            tracking_attachment_submission_plan(&load, &oversized, permissions).unwrap_err(),
            "tracking_attachment_file_too_large"
        );

        let unscanned = TrackingAttachmentDraft {
            scan_state: "pending".to_string(),
            ..draft.clone()
        };
        assert_eq!(
            tracking_attachment_submission_plan(&load, &unscanned, permissions).unwrap_err(),
            "tracking_attachment_scan_required"
        );

        let bad_type = TrackingAttachmentDraft {
            content_type: "application/x-msdownload".to_string(),
            ..draft
        };
        assert_eq!(
            tracking_attachment_submission_plan(&load, &bad_type, permissions).unwrap_err(),
            "invalid_tracking_attachment_file_type"
        );
    }

    #[test]
    fn tracking_gps_refresh_submission_enforces_eligibility_rate_limits_and_audit() {
        let mut load = tracking_test_load_with_id("load-121");
        load.location_service_state = Some("eligible".to_string());
        load.gps_status = Some("stale".to_string());

        let draft = TrackingGpsRefreshDraft {
            provider: "visibility_provider".to_string(),
            action: "refresh".to_string(),
            requested_at: "2026-05-27T23:00:00Z".to_string(),
            rate_limit_state: "ready".to_string(),
            sync_state: "eligible".to_string(),
            last_failure_reason: "Provider timeout".to_string(),
            idempotency_key: "gps-refresh-load-121-20260527T230000Z".to_string(),
        };

        assert_eq!(
            tracking_gps_refresh_submission_plan(
                &load,
                &draft,
                TrackingCommandPermissions::default()
            )
            .unwrap_err(),
            "tracking_update_not_permitted"
        );

        let permissions = TrackingCommandPermissions {
            can_update_tracking: true,
            ..TrackingCommandPermissions::default()
        };
        let plan = tracking_gps_refresh_submission_plan(&load, &draft, permissions)
            .expect("GPS refresh plan");
        assert_eq!(
            plan.route,
            "POST /api/loadboard/loads/load-121/tracking/gps/refresh"
        );
        assert_eq!(plan.csrf_header, TRACKING_CSRF_HEADER);
        assert_eq!(
            plan.idempotency_header,
            (
                TRACKING_IDEMPOTENCY_HEADER.to_string(),
                "gps-refresh-load-121-20260527T230000Z".to_string()
            )
        );
        assert!(plan.body.contains("\"provider\":\"visibility_provider\""));
        assert!(plan.body.contains("\"action\":\"refresh\""));
        assert!(plan
            .body
            .contains("\"requested_at\":\"2026-05-27T23:00:00Z\""));
        assert!(plan
            .body
            .contains("\"last_failure_reason\":\"Provider timeout\""));
        assert_eq!(
            plan.retry_state_effect,
            "GPS refresh records retry state and last failure reason"
        );
        assert_eq!(
            plan.provider_effect,
            "eligible visibility provider sync is queued"
        );
        assert_eq!(
            plan.audit_effect,
            "GPS refresh or retry requires audit event"
        );

        let retry = TrackingGpsRefreshDraft {
            action: "retry".to_string(),
            sync_state: "failed".to_string(),
            idempotency_key: "gps-retry-load-121-20260527T230000Z".to_string(),
            ..draft.clone()
        };
        let retry_plan = tracking_gps_refresh_submission_plan(&load, &retry, permissions)
            .expect("GPS retry plan");
        assert_eq!(
            retry_plan.route,
            "POST /api/loadboard/loads/load-121/tracking/gps/retry"
        );

        let limited = TrackingGpsRefreshDraft {
            rate_limit_state: "blocked".to_string(),
            ..draft.clone()
        };
        assert_eq!(
            tracking_gps_refresh_submission_plan(&load, &limited, permissions).unwrap_err(),
            "tracking_gps_refresh_rate_limited"
        );

        let mut ineligible_load = load.clone();
        ineligible_load.location_service_state = Some("disabled".to_string());
        assert_eq!(
            tracking_gps_refresh_submission_plan(&ineligible_load, &draft, permissions)
                .unwrap_err(),
            "visibility_provider_sync_not_eligible"
        );

        let invalid_action = TrackingGpsRefreshDraft {
            action: "restart".to_string(),
            ..draft
        };
        assert_eq!(
            tracking_gps_refresh_submission_plan(&load, &invalid_action, permissions).unwrap_err(),
            "invalid_tracking_gps_action"
        );
    }

    #[test]
    fn tracking_inspector_action_routes_stay_in_existing_surfaces() {
        let load = tracking_test_load_with_id("load 77");
        let links = tracking_inspector_action_links(&load);

        assert_eq!(
            links,
            vec![
                (
                    "Create task".to_string(),
                    "/tasks?type=tracking_check&related_type=load&related=load%2077".to_string(),
                ),
                (
                    "Open timeline".to_string(),
                    "/loads/load%2077?section=events&category=tracking".to_string(),
                ),
                (
                    "Customer update history".to_string(),
                    "/loads/load%2077?section=events&category=customer_update".to_string(),
                ),
                (
                    "Audit trail".to_string(),
                    "/loads/load%2077?section=events&category=audit".to_string(),
                ),
            ]
        );
    }

    #[test]
    fn tracking_inspector_summary_shows_required_missing_and_restricted_fields() {
        let mut load = tracking_test_load_with_id("load-88");
        load.status = "in_transit".to_string();
        load.customer = Some("Acme".to_string());
        load.origin = Some("Dallas, TX".to_string());
        load.destination = Some("Tulsa, OK".to_string());
        load.pickup_at = Some("2026-05-27T08:00:00Z".to_string());
        load.delivery_at = Some("2026-05-27T18:00:00Z".to_string());
        load.driver_contact = Some("Maria / 555-0100".to_string());
        load.mode = Some("Truckload".to_string());
        load.equipment_requirements = Some("53 ft van".to_string());

        let restricted =
            tracking_inspector_summary_rows(&load, TrackingCommandPermissions::default());
        assert!(restricted.contains(&("Driver".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("Mode".to_string(), "Truckload".to_string())));
        assert!(restricted.contains(&("Equipment".to_string(), "53 ft van".to_string())));
        assert!(restricted.contains(&("Origin".to_string(), "Dallas, TX".to_string())));
        assert!(restricted.contains(&("Destination".to_string(), "Tulsa, OK".to_string())));

        let allowed = tracking_inspector_summary_rows(
            &load,
            TrackingCommandPermissions {
                can_view_contact: true,
                ..TrackingCommandPermissions::default()
            },
        );
        assert!(allowed.contains(&("Driver".to_string(), "Maria / 555-0100".to_string())));

        let empty = tracking_test_load_with_id("load-empty");
        let empty_rows = tracking_inspector_summary_rows(
            &empty,
            TrackingCommandPermissions {
                can_view_contact: true,
                ..TrackingCommandPermissions::default()
            },
        );
        assert!(empty_rows.contains(&("Customer".to_string(), "Missing".to_string())));
        assert!(empty_rows.contains(&("Origin".to_string(), "Missing".to_string())));
        assert!(empty_rows.contains(&("Destination".to_string(), "Missing".to_string())));
        assert!(empty_rows.contains(&("Mode".to_string(), "Not returned".to_string())));
        assert!(empty_rows.contains(&("Equipment".to_string(), "Missing".to_string())));
        assert!(empty_rows.contains(&("Pickup".to_string(), "Missing".to_string())));
        assert!(empty_rows.contains(&("Delivery".to_string(), "Missing".to_string())));
    }

    #[test]
    fn tracking_route_uses_real_load_backend() {
        assert_eq!(
            TRACKING_LOADS_ROUTE,
            "/api/loadboard/loads?archive_scope=all&sort=updated_desc&limit=50"
        );
    }

    #[test]
    fn tracking_saved_views_cover_required_operations() {
        let labels = TRACKING_BUILT_IN_VIEWS
            .iter()
            .map(|view| view.label)
            .collect::<Vec<_>>();

        for required in [
            "Active Tracking",
            "Needs Update",
            "Late Pickup Risk",
            "Late Delivery Risk",
            "No GPS",
            "Check Call Due",
            "In Transit",
            "Delivered Today",
            "Customer Escalations",
            "STLoads Visibility Issues",
        ] {
            assert!(labels.contains(&required), "missing {required}");
        }
    }

    #[test]
    fn tracking_view_routes_use_existing_load_endpoint() {
        assert_eq!(
            tracking_view_route("no_gps", &[]),
            "/api/loadboard/loads?tracking_state=no_gps&archive_scope=all&sort=updated_desc&limit=50"
        );
        assert_eq!(tracking_view_route("unknown", &[]), TRACKING_LOADS_ROUTE);
    }

    #[test]
    fn tracking_command_filters_preserve_url_state() {
        let filters = TrackingCommandFilters {
            query: "SBR".to_string(),
            status: "covered".to_string(),
            date_range: "today".to_string(),
            customer: "Acme".to_string(),
            carrier: "Blue Line".to_string(),
            driver: "Maria".to_string(),
            owner: "ops@saber.test".to_string(),
            mode: "truckload".to_string(),
            pickup_window: "today".to_string(),
            delivery_window: "tomorrow".to_string(),
            last_update_age: "stale_4h".to_string(),
            eta_risk: "late_delivery".to_string(),
            gps_status: "missing".to_string(),
            exception: "open".to_string(),
            temperature_state: "watch".to_string(),
            stloads_state: "failed".to_string(),
            sort: "eta_desc".to_string(),
            limit: "75".to_string(),
            cursor: "150".to_string(),
            selected_id: "load-123".to_string(),
        };

        assert_eq!(
            tracking_page_url("no_gps", &filters),
            "/tracking?view=no_gps&q=SBR&status=covered&date_range=today&customer=Acme&carrier=Blue%20Line&driver=Maria&owner=ops%40saber.test&mode=truckload&pickup_window=today&delivery_window=tomorrow&last_update_age=stale_4h&eta_risk=late_delivery&gps_status=missing&exception=open&temperature_state=watch&stloads_state=failed&sort=eta_desc&limit=75&cursor=150&selected_id=load-123"
        );
        assert_eq!(
            tracking_filters_from_query_string(
                "q=SBR&driver=Maria&mode=truckload&gps_status=missing&stloads_state=failed"
            )
            .gps_status,
            "missing"
        );
        assert_eq!(
            tracking_filters_from_query_string("sort=bad desc; drop table").sort,
            "updated_desc"
        );
    }

    #[test]
    fn tracking_pagination_uses_bounded_url_state_and_existing_cursor_route() {
        let filters = TrackingCommandFilters {
            limit: "500".to_string(),
            cursor: "9999".to_string(),
            selected_id: "load-42".to_string(),
            ..TrackingCommandFilters::default()
        };

        assert_eq!(tracking_limit_token(&filters.limit), "100");
        assert_eq!(tracking_cursor_token(&filters.cursor), "5000");
        assert_eq!(tracking_previous_cursor(&filters), "4900");
        assert_eq!(
            tracking_page_url("active", &filters),
            "/tracking?limit=100&cursor=5000&selected_id=load-42"
        );
        assert_eq!(
            tracking_view_data_route("active", &[], &filters),
            "/api/loadboard/loads?archive_scope=all&sort=updated_desc&limit=100&cursor=5000"
        );
    }

    #[test]
    fn tracking_page_summary_keeps_layout_text_stable() {
        let filters = TrackingCommandFilters {
            limit: "25".to_string(),
            cursor: "25".to_string(),
            ..TrackingCommandFilters::default()
        };
        let state = TrackingTableState {
            loads: vec![TrackingLoadRecord {
                id: "1".to_string(),
                load_number: "L-1".to_string(),
                status: "covered".to_string(),
                customer: None,
                origin: None,
                destination: None,
                pickup_at: None,
                delivery_at: None,
                carrier: None,
                driver_contact: None,
                carrier_dispatch_contact: None,
                carrier_dispatch_phone: None,
                carrier_dispatch_email: None,
                driver_name: None,
                driver_phone: None,
                driver_email: None,
                tracking: None,
                exception_state: None,
                owner: None,
                updated_at: "2026-05-27T12:00:00Z".to_string(),
                stloads_state: None,
                current_location: None,
                current_location_city: None,
                current_location_state: None,
                current_location_latitude: None,
                current_location_longitude: None,
                current_location_source: None,
                current_location_at: None,
                current_location_freshness: None,
                current_location_confidence: None,
                location_service_state: None,
                eta: None,
                eta_confidence: None,
                eta_history: Vec::new(),
                gps_pings: Vec::new(),
                check_calls: Vec::new(),
                customer_updates: Vec::new(),
                related_documents: Vec::new(),
                related_tasks: Vec::new(),
                tracking_audit_events: Vec::new(),
                next_check_call_due: None,
                gps_status: None,
                temperature_status: None,
                last_updated_by: None,
                mode: None,
                equipment_requirements: None,
                route_timeline: Vec::new(),
                appointment_state: None,
                appointment_timezone: None,
                pickup_window_start: None,
                pickup_window_end: None,
                delivery_window_start: None,
                delivery_window_end: None,
                pickup_arrival_status: None,
                pickup_departure_status: None,
                delivery_arrival_status: None,
                delivery_departure_status: None,
                appointment_risk: None,
                missed_appointment_reason: None,
            }],
            next_cursor: Some(50),
        };

        assert_eq!(
            tracking_page_summary(&filters, Some(state)),
            "26-26 of more available | 25 rows"
        );
    }

    #[test]
    fn tracking_data_route_uses_supported_backend_filters() {
        let filters = TrackingCommandFilters {
            query: "SBR".to_string(),
            customer: "Acme".to_string(),
            carrier: "Blue Line".to_string(),
            driver: "Maria".to_string(),
            owner: "ops@saber.test".to_string(),
            mode: "truckload".to_string(),
            eta_risk: "late_delivery".to_string(),
            gps_status: "missing".to_string(),
            stloads_state: "failed".to_string(),
            sort: "next_check_call_asc".to_string(),
            ..TrackingCommandFilters::default()
        };

        assert_eq!(
            tracking_view_data_route("active", &[], &filters),
            "/api/loadboard/loads?archive_scope=all&sort=next_check_call_asc&limit=50&q=SBR&customer=Acme&carrier=Blue%20Line&owner=ops%40saber.test&stloads_state=failed&tracking_state=no_gps"
        );
    }

    #[test]
    fn tracking_active_filter_chips_clear_individual_filters() {
        let mut filters = TrackingCommandFilters {
            query: "SBR".to_string(),
            owner: "ops@saber.test".to_string(),
            gps_status: "missing".to_string(),
            temperature_state: "watch".to_string(),
            ..TrackingCommandFilters::default()
        };

        let chips = tracking_active_filter_chips(&filters);
        assert_eq!(
            chips.iter().map(|chip| chip.key).collect::<Vec<_>>(),
            vec!["q", "owner", "gps_status", "temperature_state"]
        );
        assert_eq!(chips[2].value, "Missing");

        tracking_clear_filter(&mut filters, "gps_status");
        assert!(filters.gps_status.is_empty());
        assert_eq!(
            tracking_page_url("active", &filters),
            "/tracking?q=SBR&owner=ops%40saber.test&temperature_state=watch"
        );
    }

    #[test]
    fn tracking_search_requires_two_characters_before_backend_query() {
        let broad = TrackingCommandFilters {
            query: "S".to_string(),
            ..TrackingCommandFilters::default()
        };
        let valid = TrackingCommandFilters {
            query: "SB".to_string(),
            ..TrackingCommandFilters::default()
        };

        assert_eq!(
            tracking_view_data_route("active", &[], &broad),
            TRACKING_LOADS_ROUTE
        );
        assert_eq!(
            tracking_view_data_route("active", &[], &valid),
            "/api/loadboard/loads?archive_scope=all&sort=updated_desc&limit=50&q=SB"
        );
    }

    #[test]
    fn tracking_command_permissions_gate_actions() {
        let none = tracking_command_permissions(&[]);
        assert!(!none.can_filter);
        assert!(!none.can_export);
        assert!(!none.can_create);
        assert!(!none.can_view_contact);
        assert!(!none.can_view_precise_location);
        assert!(!none.can_view_customer_notes);
        assert!(!none.can_view_documents);
        assert!(!none.can_view_sensitive_audit);
        assert!(!none.can_update_tracking);

        let admin = tracking_command_permissions(&["search.admin".to_string()]);
        assert!(admin.can_filter);
        assert!(admin.can_export);
        assert!(admin.can_create);
        assert!(admin.can_view_contact);
        assert!(admin.can_view_precise_location);
        assert!(admin.can_view_customer_notes);
        assert!(admin.can_view_documents);
        assert!(admin.can_view_sensitive_audit);
        assert!(admin.can_update_tracking);
    }

    #[test]
    fn tracking_custom_views_store_base_view_without_route_drift() {
        let custom =
            tracking_custom_view_from_label("Night Shift", "late_delivery").expect("custom view");
        assert_eq!(custom.id, "custom_night_shift");
        assert_eq!(custom.base_view_id, "late_delivery");

        let mut views = Vec::new();
        upsert_tracking_custom_view(&mut views, custom);
        assert_eq!(
            tracking_view_route("custom_night_shift", &views),
            "/api/loadboard/loads?tracking_state=late_delivery&archive_scope=all&sort=updated_desc&limit=50"
        );
    }

    #[test]
    fn tracking_storage_keys_are_user_scoped() {
        assert_eq!(
            tracking_selected_view_storage_key(Some("Ops@Saber.Test")),
            "sabertms.tracking.selected-view.ops@saber.test"
        );
        assert_eq!(
            tracking_custom_views_storage_key(None),
            "sabertms.tracking.custom-views.workspace"
        );
    }

    fn tracking_test_load() -> TrackingLoadRecord {
        tracking_test_load_with_id("1")
    }

    fn tracking_test_load_with_id(id: &str) -> TrackingLoadRecord {
        TrackingLoadRecord {
            id: id.to_string(),
            load_number: format!("L-{id}"),
            status: "covered".to_string(),
            customer: None,
            origin: None,
            destination: None,
            pickup_at: None,
            delivery_at: None,
            carrier: None,
            driver_contact: None,
            carrier_dispatch_contact: None,
            carrier_dispatch_phone: None,
            carrier_dispatch_email: None,
            driver_name: None,
            driver_phone: None,
            driver_email: None,
            tracking: None,
            exception_state: None,
            owner: None,
            updated_at: "2026-05-27T12:00:00Z".to_string(),
            stloads_state: None,
            current_location: None,
            current_location_city: None,
            current_location_state: None,
            current_location_latitude: None,
            current_location_longitude: None,
            current_location_source: None,
            current_location_at: None,
            current_location_freshness: None,
            current_location_confidence: None,
            location_service_state: None,
            eta: None,
            eta_confidence: None,
            eta_history: Vec::new(),
            gps_pings: Vec::new(),
            check_calls: Vec::new(),
            customer_updates: Vec::new(),
            related_documents: Vec::new(),
            related_tasks: Vec::new(),
            tracking_audit_events: Vec::new(),
            next_check_call_due: None,
            gps_status: None,
            temperature_status: None,
            last_updated_by: None,
            mode: None,
            equipment_requirements: None,
            route_timeline: Vec::new(),
            appointment_state: None,
            appointment_timezone: None,
            pickup_window_start: None,
            pickup_window_end: None,
            delivery_window_start: None,
            delivery_window_end: None,
            pickup_arrival_status: None,
            pickup_departure_status: None,
            delivery_arrival_status: None,
            delivery_departure_status: None,
            appointment_risk: None,
            missed_appointment_reason: None,
        }
    }
}
