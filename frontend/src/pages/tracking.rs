use chrono::{Datelike, NaiveDate, NaiveDateTime, NaiveTime, TimeZone};
use chrono_tz::Tz;
use gloo_net::http::Request;
use gloo_timers::callback::Timeout;
use leptos::*;
use leptos_router::{use_navigate, use_query_map};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

const TRACKING_LOADS_ROUTE: &str =
    "/api/loadboard/loads?archive_scope=active&sort=updated_desc&limit=50";
const TRACKING_SESSION_ROUTE: &str = "/api/auth/session";
const TRACKING_PREFERENCES_ROUTE: &str = "/api/loadboard/loads/preferences";
const TRACKING_COLUMNS: usize = 24;
const TRACKING_ACTIVE_TABLE_HEADERS: [&str; TRACKING_COLUMNS] = [
    "Load",
    "Status",
    "Customer",
    "Carrier",
    "Driver",
    "Lane",
    "Origin",
    "Destination",
    "Stops",
    "Milestone",
    "Pickup",
    "Delivery",
    "Location",
    "Source",
    "Last Update",
    "ETA",
    "Confidence",
    "Next Call",
    "GPS",
    "Exception",
    "Temp",
    "Tracking",
    "Owner",
    "Updated By",
];
const TRACKING_DEFAULT_VIEW: &str = "active";
const TRACKING_CUSTOM_VIEW_LIMIT: usize = 12;
const TRACKING_SEARCH_DEBOUNCE_MS: u32 = 350;
const TRACKING_CSRF_HEADER: (&str, &str) = ("x-sabertms-csrf", "loads.v1");
const TRACKING_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const TRACKING_BULK_EXCEPTION_REVIEW_MAX: usize = 50;
const TRACKING_STANDARD_REASON_CODES: &[(&str, &str, &str)] = &[
    ("late_pickup", "Late pickup", "appointment"),
    ("late_delivery", "Late delivery", "appointment"),
    ("no_gps", "No GPS", "visibility"),
    ("carrier_unreachable", "Carrier unreachable", "carrier"),
    ("weather", "Weather", "external"),
    ("facility_delay", "Facility delay", "facility"),
    ("breakdown", "Breakdown", "carrier"),
    ("detention", "Detention", "accessorial"),
    ("customer_caused_delay", "Customer-caused delay", "customer"),
    ("route_deviation", "Route deviation", "tracking"),
    ("manual_correction", "Manual correction", "audit"),
];

const TRACKING_BUILT_IN_VIEWS: &[TrackingSavedView] = &[
    TrackingSavedView {
        id: "active",
        label: "Active Tracking",
        query: "archive_scope=active&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "needs_update",
        label: "Needs Update",
        query: "tracking_state=missing&archive_scope=active&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "late_pickup",
        label: "Late Pickup Risk",
        query: "tracking_state=late_pickup&archive_scope=active&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "late_delivery",
        label: "Late Delivery Risk",
        query: "tracking_state=late_delivery&archive_scope=active&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "no_gps",
        label: "No GPS",
        query: "tracking_state=no_gps&archive_scope=active&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "check_call_due",
        label: "Check Call Due",
        query: "tracking_state=check_call&archive_scope=active&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "in_transit",
        label: "In Transit",
        query: "status=in_transit&archive_scope=active&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "delivered_today",
        label: "Delivered Today",
        query: "status=delivered&date_range=today&archive_scope=all&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "customer_escalations",
        label: "Customer Escalations",
        query: "tracking_state=customer&archive_scope=active&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "stloads_visibility",
        label: "STLoads Visibility Issues",
        query: "stloads_state=failed&archive_scope=active&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "sla_breaches",
        label: "SLA Breaches",
        query: "tracking_state=sla_overdue&archive_scope=active&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "customer_requirements",
        label: "Customer Requirements",
        query:
            "tracking_state=customer_requirements&archive_scope=active&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "shift_handoff",
        label: "Shift Handoff",
        query: "tracking_state=shift_handoff&archive_scope=active&sort=updated_desc&limit=50",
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
    traffic_risk_state: Option<String>,
    road_closure_state: Option<String>,
    provider_signal_state: Option<String>,
    external_context: Vec<TrackingExternalContextSignal>,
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
struct TrackingEtaConfidenceInput {
    now: String,
    eta: Option<String>,
    current_location_at: Option<String>,
    current_location_freshness: Option<String>,
    gps_status: Option<String>,
    current_location_source: Option<String>,
    last_check_call_at: Option<String>,
    route_progress_state: Option<String>,
    route_progress_percent: Option<i32>,
    pickup_at: Option<String>,
    delivery_at: Option<String>,
    carrier_response_state: Option<String>,
    manual_override_state: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingEtaConfidenceResult {
    score: u8,
    label: &'static str,
    row_state: &'static str,
    reasons: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingEtaConfidenceExplanationRow {
    code: &'static str,
    label: String,
    customer_visible: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingDuplicateDetectionRow {
    key: String,
    label: String,
    detail: String,
    suppressed: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingDuplicateActiveStatePlan {
    total_event_count: usize,
    duplicate_count: usize,
    active_state_event_count: usize,
    audit_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingOutOfSequenceEventRow {
    key: &'static str,
    label: &'static str,
    detail: String,
    correction_route: String,
    active_state_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingOutOfSequenceActiveStatePlan {
    total_event_count: usize,
    invalid_event_count: usize,
    active_state_event_count: usize,
    audit_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingExternalContextRow {
    label: String,
    detail: String,
    severity: &'static str,
    relevant_to_eta: bool,
    active_state_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingExternalContextImpact {
    reason: String,
    eta_context_count: usize,
    degraded_provider_count: usize,
    row_severity: &'static str,
    saved_view_id: Option<&'static str>,
    task_condition: Option<String>,
    active_state_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingAppointmentEtaStatus {
    state: &'static str,
    label: &'static str,
    reason: String,
    row_severity: &'static str,
    saved_view_id: Option<&'static str>,
    task_condition: Option<String>,
    confidence: String,
    timezone_summary: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingSourceVisibility {
    label: String,
    freshness: String,
    trust_level: String,
    detail: String,
    history: Vec<TrackingSourceHistoryRow>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingSourceHistoryRow {
    label: String,
    detail: String,
    conflict: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingSourceFreshness {
    source: String,
    state: String,
    #[serde(default)]
    last_success_at: Option<String>,
    #[serde(default)]
    detail: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingDataFreshnessBannerModel {
    title: &'static str,
    detail: String,
    severity_class: &'static str,
    rows: Vec<TrackingDataFreshnessBannerRow>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingDataFreshnessBannerRow {
    source_key: String,
    source_label: String,
    state_label: String,
    last_success: String,
    detail: String,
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

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingCarrierScoreEvent {
    event_key: String,
    reason: String,
    impact: i32,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    audit_id: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    restricted: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingCarrierScoreSummary {
    summary: String,
    score_state: &'static str,
    total_impact: i32,
    rows: Vec<TrackingCarrierScoreRow>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingCarrierScoreRow {
    event_key: String,
    label: String,
    detail: String,
    impact: i32,
    audit_route: Option<String>,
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
    #[serde(default)]
    tracking_owner_source: Option<String>,
    #[serde(default)]
    tracking_owner_changed_at: Option<String>,
    #[serde(default)]
    tracking_owner_changed_by: Option<String>,
    #[serde(default)]
    tracking_owner_policy: TrackingOwnershipPolicy,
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
    eta_manual_override_state: Option<String>,
    #[serde(default)]
    route_progress_state: Option<String>,
    #[serde(default)]
    route_progress_percent: Option<i32>,
    #[serde(default)]
    carrier_response_state: Option<String>,
    #[serde(default)]
    tracking_source_health: Vec<TrackingSourceFreshness>,
    #[serde(default)]
    carrier_score_events: Vec<TrackingCarrierScoreEvent>,
    #[serde(default)]
    eta_history: Vec<TrackingEtaHistoryEvent>,
    #[serde(default)]
    gps_pings: Vec<TrackingGpsPing>,
    #[serde(default)]
    check_calls: Vec<TrackingCheckCall>,
    #[serde(default)]
    customer_updates: Vec<TrackingCustomerUpdate>,
    #[serde(default)]
    tracking_notes: Vec<TrackingNote>,
    #[serde(default)]
    tracking_sla_timers: Vec<TrackingSlaTimer>,
    #[serde(default)]
    customer_update_sla_timezone: Option<String>,
    #[serde(default)]
    carrier_timezone: Option<String>,
    #[serde(default)]
    system_timezone: Option<String>,
    #[serde(default)]
    customer_update_sla_business_days: Vec<String>,
    #[serde(default)]
    customer_update_sla_business_start: Option<String>,
    #[serde(default)]
    customer_update_sla_business_end: Option<String>,
    #[serde(default)]
    customer_update_sla_holiday_dates: Vec<String>,
    #[serde(default)]
    customer_update_sla_interval_minutes: Option<i64>,
    #[serde(default)]
    customer_update_sla_due_soon_minutes: Option<i64>,
    #[serde(default)]
    tracking_customer_requirements: Vec<TrackingCustomerTrackingRequirement>,
    #[serde(default)]
    tracking_carrier_requirements: Vec<TrackingCarrierTrackingRequirement>,
    #[serde(default)]
    customer_escalations: Vec<TrackingCustomerEscalation>,
    #[serde(default)]
    tracking_escalation_rules: Vec<TrackingEscalationRule>,
    #[serde(default)]
    tracking_escalation_events: Vec<TrackingEscalationEvent>,
    #[serde(default)]
    stloads_visibility_issues: Vec<TrackingStloadsVisibilityIssue>,
    #[serde(default)]
    integration_failures: Vec<TrackingIntegrationFailure>,
    #[serde(default)]
    notification_failures: Vec<TrackingNotificationFailure>,
    #[serde(default)]
    related_documents: Vec<TrackingRelatedDocument>,
    #[serde(default)]
    related_claims: Vec<TrackingRelatedClaim>,
    #[serde(default)]
    related_tasks: Vec<TrackingRelatedTask>,
    #[serde(default)]
    tracking_audit_events: Vec<TrackingAuditEvent>,
    #[serde(default)]
    tracking_handoffs: Vec<TrackingHandoff>,
    #[serde(default)]
    closeout_state: Option<String>,
    #[serde(default)]
    pod_required: bool,
    #[serde(default)]
    customer_update_state: Option<String>,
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
    tracking_stops: Vec<TrackingStop>,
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
    #[serde(default)]
    tracking_reason_codes: Vec<TrackingReasonCode>,
    #[serde(default)]
    facility_appointment_rules: Vec<TrackingFacilityAppointmentRule>,
    #[serde(default)]
    tracking_context: Vec<TrackingExternalContextSignal>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, Eq, PartialEq)]
struct TrackingExternalContextSignal {
    context_type: String,
    #[serde(default)]
    provider: Option<String>,
    #[serde(default)]
    state: String,
    #[serde(default)]
    severity: Option<String>,
    #[serde(default)]
    summary: Option<String>,
    #[serde(default)]
    observed_at: Option<String>,
    #[serde(default)]
    route_segment: Option<String>,
    #[serde(default)]
    eta_delay_minutes: Option<i64>,
    #[serde(default)]
    provider_state: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, Eq, PartialEq)]
struct TrackingOwnershipPolicy {
    #[serde(default)]
    dispatcher_owner: Option<String>,
    #[serde(default)]
    tracking_team_owner: Option<String>,
    #[serde(default)]
    account_owner: Option<String>,
    #[serde(default)]
    night_shift_owner: Option<String>,
    #[serde(default)]
    exception_queue_owner: Option<String>,
    #[serde(default)]
    company_rule_owner: Option<String>,
    #[serde(default)]
    current_shift: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingOwnershipState {
    owner: String,
    owner_token: String,
    source: &'static str,
    source_token: &'static str,
    previous_owner: Option<String>,
    reassignment_required: bool,
    reason: String,
    changed_at: String,
    changed_by: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingOwnerReassignmentPlan {
    route: String,
    csrf_header: (&'static str, &'static str),
    idempotency_header: (String, String),
    body: String,
    audit_effect: &'static str,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
struct TrackingReasonCode {
    code: String,
    label: String,
    #[serde(default)]
    category: Option<String>,
    #[serde(default)]
    required_actions: Vec<String>,
    #[serde(default)]
    company_specific: bool,
    #[serde(default)]
    active: Option<bool>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingReasonCodeRow {
    code: String,
    label: String,
    detail: String,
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
struct TrackingStop {
    stop_sequence: u32,
    #[serde(default)]
    stop_type: Option<String>,
    #[serde(default)]
    location: Option<String>,
    #[serde(default)]
    appointment_start: Option<String>,
    #[serde(default)]
    appointment_end: Option<String>,
    #[serde(default)]
    eta: Option<String>,
    #[serde(default)]
    arrival_status: Option<String>,
    #[serde(default)]
    departure_status: Option<String>,
    #[serde(default)]
    current_location: Option<String>,
    #[serde(default)]
    exception_state: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingStopRow {
    stop_sequence: u32,
    label: String,
    detail: String,
    risk_state: &'static str,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingFacilityAppointmentRule {
    #[serde(default)]
    facility_id: Option<String>,
    #[serde(default)]
    facility_name: Option<String>,
    #[serde(default)]
    stop_type: Option<String>,
    #[serde(default)]
    timezone: Option<String>,
    #[serde(default)]
    appointment_grace_minutes: Option<i64>,
    #[serde(default)]
    cutoff_time_local: Option<String>,
    #[serde(default)]
    check_in_minutes_before: Option<i64>,
    #[serde(default)]
    detention_free_minutes: Option<i64>,
    #[serde(default)]
    detention_grace_minutes: Option<i64>,
    #[serde(default)]
    holiday_dates: Vec<String>,
    #[serde(default)]
    weekend_behavior: Option<String>,
    #[serde(default)]
    yard_procedure: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingFacilityRuleImpact {
    facility: String,
    stop_type: String,
    timezone: String,
    eta_risk_state: &'static str,
    eta_impact: String,
    appointment_impact: String,
    detention_impact: String,
    yard_procedure: String,
    saved_view_id: Option<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingNextStopRisk {
    stop_sequence: u32,
    filter_value: &'static str,
    reason: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingMilestoneStatus {
    state: &'static str,
    label: String,
    detail: String,
    saved_view_id: Option<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingFeatureDegradation {
    dependency: &'static str,
    machine_state: &'static str,
    operator_state: &'static str,
    unavailable_section: &'static str,
    retry_label: &'static str,
    keeps_usable: &'static [&'static str],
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

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
struct TrackingCustomerTrackingRequirement {
    requirement_key: String,
    #[serde(default)]
    label: Option<String>,
    #[serde(default)]
    required: bool,
    #[serde(default)]
    interval_minutes: Option<i64>,
    #[serde(default)]
    due_soon_minutes: Option<i64>,
    #[serde(default)]
    last_completed_at: Option<String>,
    #[serde(default)]
    due_at: Option<String>,
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    applies_to: Vec<String>,
    #[serde(default)]
    escalation_owner: Option<String>,
    #[serde(default)]
    customer_visible: Option<bool>,
    #[serde(default)]
    closeout_blocking: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingCustomerRequirementRow {
    key: String,
    label: String,
    state: String,
    detail: String,
    alert: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
struct TrackingCarrierTrackingRequirement {
    #[serde(default)]
    carrier: Option<String>,
    #[serde(default)]
    preferred_methods: Vec<String>,
    #[serde(default)]
    allowed_methods: Vec<String>,
    #[serde(default)]
    restricted_methods: Vec<String>,
    #[serde(default)]
    expected_sources: Vec<String>,
    #[serde(default)]
    requires_reason_for_manual: bool,
    #[serde(default)]
    escalation_owner: Option<String>,
    #[serde(default)]
    active: Option<bool>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingCarrierRequirementRow {
    carrier: String,
    state: String,
    detail: String,
    alert: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
struct TrackingSlaTimer {
    timer_key: String,
    label: String,
    started_at: String,
    #[serde(default)]
    threshold_minutes: Option<i64>,
    #[serde(default)]
    due_soon_minutes: Option<i64>,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    resolved_at: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingSlaTimerRow {
    key: String,
    label: String,
    state: &'static str,
    elapsed_label: String,
    detail: String,
    alert: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingNote {
    note_id: String,
    visibility: String,
    body: String,
    #[serde(default)]
    author: Option<String>,
    created_at: String,
    #[serde(default)]
    audit_id: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingNoteRow {
    label: String,
    visibility: String,
    detail: String,
    audit_route: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingCustomerEscalation {
    escalation_id: String,
    owner: String,
    reason: String,
    severity: String,
    next_action: String,
    state: String,
    created_at: String,
    #[serde(default)]
    updated_at: Option<String>,
    #[serde(default)]
    resolved_at: Option<String>,
    #[serde(default)]
    route_target: Option<String>,
    #[serde(default)]
    audit_route: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingCustomerEscalationRow {
    label: String,
    detail: String,
    route_target: Option<String>,
    audit_route: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingEscalationRule {
    condition_key: String,
    owner: String,
    #[serde(default)]
    level_1_minutes: Option<i64>,
    #[serde(default)]
    level_2_minutes: Option<i64>,
    #[serde(default)]
    level_3_minutes: Option<i64>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingEscalationEvent {
    event_id: String,
    condition_key: String,
    level: u8,
    owner: String,
    state: String,
    created_at: String,
    #[serde(default)]
    updated_at: Option<String>,
    #[serde(default)]
    resolved_at: Option<String>,
    #[serde(default)]
    audit_id: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingEscalationLadder {
    current_level: u8,
    current_owner: String,
    table_label: String,
    rows: Vec<TrackingEscalationRow>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingEscalationRow {
    condition_key: String,
    label: String,
    level: u8,
    owner: String,
    detail: String,
    audit_route: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingStloadsVisibilityIssue {
    issue_id: String,
    issue_type: String,
    #[serde(default)]
    loadboard_record_id: Option<String>,
    #[serde(default)]
    portal_route: Option<String>,
    status: String,
    failure_reason: String,
    #[serde(default)]
    retry_eligible: bool,
    #[serde(default)]
    retry_count: u32,
    #[serde(default)]
    next_retry_at: Option<String>,
    last_seen_at: String,
    #[serde(default)]
    action_route: Option<String>,
    #[serde(default)]
    audit_route: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingStloadsVisibilityIssueRow {
    label: String,
    detail: String,
    portal_route: Option<String>,
    action_route: Option<String>,
    audit_route: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingIntegrationFailure {
    failure_id: String,
    failure_type: String,
    status: String,
    failure_reason: String,
    #[serde(default)]
    retry_eligible: bool,
    #[serde(default)]
    retry_count: u32,
    #[serde(default)]
    next_retry_at: Option<String>,
    last_seen_at: String,
    #[serde(default)]
    source_route: Option<String>,
    #[serde(default)]
    audit_route: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingIntegrationFailureRow {
    label: String,
    detail: String,
    retry_route: Option<String>,
    suppress_route: Option<String>,
    audit_route: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingNotificationFailure {
    failure_id: String,
    failure_type: String,
    #[serde(default)]
    channel: Option<String>,
    status: String,
    failure_reason: String,
    #[serde(default)]
    retry_eligible: bool,
    #[serde(default)]
    suppress_eligible: bool,
    #[serde(default)]
    escalate_eligible: bool,
    #[serde(default)]
    retry_count: u32,
    #[serde(default)]
    next_retry_at: Option<String>,
    last_failed_at: String,
    #[serde(default)]
    source_route: Option<String>,
    #[serde(default)]
    audit_id: Option<String>,
    #[serde(default)]
    audit_route: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingNotificationFailureRow {
    label: String,
    detail: String,
    retry_route: Option<String>,
    suppress_route: Option<String>,
    escalate_route: Option<String>,
    audit_route: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingBulkExceptionReviewRow {
    load_id: String,
    load_number: String,
    reason_key: String,
    reason_label: String,
    owner: String,
    review_route: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingMapPoint {
    label: String,
    latitude: String,
    longitude: String,
    detail: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingMapPanelModel {
    status: &'static str,
    current_point: Option<TrackingMapPoint>,
    route_context: Vec<String>,
    context_rows: Vec<(String, String)>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingEmptyStateModel {
    title: &'static str,
    detail: &'static str,
    clear_route: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TrackingLoadingScope {
    Initial,
    Refresh,
    Pagination,
    Inspector,
    GpsRefresh,
    Map,
    Mutation,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingLoadingStateModel {
    label: &'static str,
    detail: &'static str,
    aria_label: &'static str,
    row_class: &'static str,
    preserves_columns: usize,
    blocks_table: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingErrorStateModel {
    title: &'static str,
    detail: &'static str,
    aria_label: &'static str,
    severity_class: &'static str,
    retry_label: Option<&'static str>,
    preserves_columns: usize,
    preserve_existing_rows: bool,
    blocks_table: bool,
    can_retry: bool,
    operator_safe: bool,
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
struct TrackingRelatedClaim {
    claim_id: String,
    claim_type: String,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    evidence_kinds: Vec<String>,
    #[serde(default)]
    linked_event_ids: Vec<String>,
    #[serde(default)]
    route_target: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
    #[serde(default)]
    sensitive: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingClaimDisputeRow {
    label: String,
    detail: String,
    route: Option<String>,
    evidence_route: Option<String>,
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
    #[serde(default)]
    field_name: Option<String>,
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    original_value: Option<String>,
    #[serde(default)]
    corrected_value: Option<String>,
    #[serde(default)]
    corrected_event_id: Option<String>,
    #[serde(default)]
    correction_event_id: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingAuditRow {
    label: String,
    detail: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingAuditExportPackage {
    route: String,
    load_id: String,
    load_number: String,
    redaction_profile: &'static str,
    sections: Vec<TrackingAuditExportSection>,
    redacted_fields: Vec<&'static str>,
    audit_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingAuditExportSection {
    name: &'static str,
    rows: usize,
    redacted: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingHandoff {
    handoff_id: String,
    from_owner: String,
    to_owner: String,
    #[serde(default)]
    handoff_type: Option<String>,
    #[serde(default)]
    note: Option<String>,
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    created_by: Option<String>,
    created_at: String,
    #[serde(default)]
    audit_id: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingHandoffRow {
    label: String,
    detail: String,
    audit_route: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingHandoffDraft {
    handoff_type: String,
    to_owner: String,
    note: String,
    reason: String,
    created_at: String,
    idempotency_key: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingHandoffSubmissionPlan {
    route: String,
    csrf_header: (&'static str, &'static str),
    idempotency_header: (String, String),
    body: String,
    audit_effect: &'static str,
    owner_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingBillingHandoffEvidencePackage {
    route: &'static str,
    load_id: String,
    load_number: String,
    accessorial_kinds: Vec<&'static str>,
    document_ids: Vec<String>,
    required_document_types: Vec<&'static str>,
    timeline_event_count: usize,
    audit_event_count: usize,
    reason_codes: Vec<String>,
    reason: String,
    audit_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingBillingHandoffSubmissionPlan {
    route: &'static str,
    csrf_header: (&'static str, &'static str),
    idempotency_header: (String, String),
    body: String,
    audit_effect: &'static str,
    accounting_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingShiftHandoffBoard {
    route: &'static str,
    rows: Vec<TrackingShiftHandoffBoardRow>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingShiftHandoffBoardRow {
    load_id: String,
    load_number: String,
    previous_owner: String,
    next_owner: String,
    handoff_at: String,
    detail: String,
    priority: u8,
    requires_note: bool,
    action_route: String,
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
struct TrackingCloseoutDraft {
    delivered_at: String,
    final_location: String,
    customer_update_state: String,
    pod_document_id: String,
    reason: String,
    waiver_reason: String,
    idempotency_key: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingCloseoutSubmissionPlan {
    route: String,
    csrf_header: (&'static str, &'static str),
    idempotency_header: (String, String),
    body: String,
    status_effect: &'static str,
    document_effect: &'static str,
    audit_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingCloseoutBlocker {
    code: &'static str,
    label: String,
    detail: String,
    waivable: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingRouteMilestoneEvent {
    milestone: String,
    timestamp: String,
    source: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingRouteMilestoneValidationResult {
    state: &'static str,
    next_expected: &'static str,
    blocker: Option<String>,
    correction_route: Option<String>,
    audit_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingDataQualityIssue {
    key: &'static str,
    severity: &'static str,
    scope: &'static str,
    field: &'static str,
    detail: String,
    correction_route: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingDataQualityRow {
    label: String,
    detail: String,
    correction_route: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingDataQualityReport {
    company: String,
    customer: String,
    carrier: String,
    queue: String,
    issue_count: usize,
    blocker_count: usize,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct TrackingHistoricalAnalyticsFilters {
    customer: Option<String>,
    carrier: Option<String>,
    lane: Option<String>,
    facility: Option<String>,
    provider: Option<String>,
    team: Option<String>,
    date_from: Option<String>,
    date_to: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingHistoricalAnalyticsMetric {
    label: &'static str,
    value: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingHistoricalAnalyticsReport {
    route: &'static str,
    export_route: &'static str,
    tenant_scope: String,
    filtered_load_count: usize,
    late_reason_count: usize,
    stale_update_count: usize,
    customer_escalation_count: usize,
    detention_frequency: usize,
    provider_uptime_label: String,
    carrier_responsiveness_label: String,
    facility_dwell_label: String,
    metrics: Vec<TrackingHistoricalAnalyticsMetric>,
    redacted_fields: Vec<&'static str>,
    serialized_summary: String,
    audit_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingDataQualityScheduledCheckPlan {
    route: &'static str,
    rules: Vec<&'static str>,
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
struct TrackingCustomerCommunicationWorkflowItem {
    category: &'static str,
    template_id: &'static str,
    trigger: &'static str,
    enabled: bool,
    permission: &'static str,
    redaction_required: bool,
    audit_operation: &'static str,
    reason: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct TrackingCustomerNotificationTemplate {
    id: &'static str,
    category: &'static str,
    version: &'static str,
    approved: bool,
    allowed_channels: &'static [&'static str],
    redaction_profile: &'static str,
    customer_policy_required: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingCustomerUpdateSlaPolicy {
    timezone: String,
    business_days: Vec<String>,
    business_start: String,
    business_end: String,
    holiday_dates: Vec<String>,
    interval_business_minutes: i64,
    due_soon_minutes: i64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingCustomerUpdateSlaOverride {
    business_days: Vec<String>,
    business_start: String,
    business_end: String,
    interval_business_minutes: i64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingCustomerUpdateSlaInput {
    now: String,
    last_customer_update_at: Option<String>,
    policy: TrackingCustomerUpdateSlaPolicy,
    customer_override: Option<TrackingCustomerUpdateSlaOverride>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingCustomerUpdateSlaResult {
    state: &'static str,
    deadline: String,
    minutes_until_due: i64,
    reason: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingCustomerEscalationDraft {
    owner: String,
    reason: String,
    severity: String,
    next_action: String,
    eta_context: String,
    idempotency_key: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingCustomerEscalationSubmissionPlan {
    route: String,
    csrf_header: (&'static str, &'static str),
    idempotency_header: (String, String),
    body: String,
    saved_view_effect: &'static str,
    inspector_effect: &'static str,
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
struct TrackingCheckCallReminderRule {
    match_value: String,
    interval_minutes: i64,
    queue: Option<String>,
    assign_to_owner: bool,
    priority: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingCheckCallReminderPolicy {
    now: String,
    default_interval_minutes: i64,
    due_soon_minutes: i64,
    customer_rules: Vec<TrackingCheckCallReminderRule>,
    carrier_rules: Vec<TrackingCheckCallReminderRule>,
    status_rules: Vec<TrackingCheckCallReminderRule>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingCheckCallReminder {
    condition_key: &'static str,
    title: String,
    task_type: &'static str,
    queue: String,
    owner: Option<String>,
    priority: String,
    due_at: String,
    reason: String,
    route: &'static str,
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

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingStloadsVisibilityRetryDraft {
    issue_id: String,
    action: String,
    requested_at: String,
    reason: String,
    idempotency_key: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingStloadsVisibilityRetryPlan {
    route: String,
    csrf_header: (&'static str, &'static str),
    idempotency_header: (String, String),
    body: String,
    record_link_effect: &'static str,
    retry_effect: &'static str,
    audit_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingIntegrationFailureActionDraft {
    failure_id: String,
    action: String,
    requested_at: String,
    reason: String,
    idempotency_key: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingIntegrationFailureActionPlan {
    route: String,
    csrf_header: (&'static str, &'static str),
    idempotency_header: (String, String),
    body: String,
    retry_effect: &'static str,
    suppression_effect: &'static str,
    audit_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingNotificationFailureActionDraft {
    failure_id: String,
    action: String,
    requested_at: String,
    reason: String,
    actor: String,
    idempotency_key: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingNotificationFailureActionPlan {
    route: String,
    csrf_header: (&'static str, &'static str),
    idempotency_header: (String, String),
    body: String,
    delivery_effect: &'static str,
    audit_effect: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingBulkExceptionReviewDraft {
    load_ids: Vec<String>,
    action: String,
    reason: String,
    reviewer: String,
    idempotency_key: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingBulkExceptionReviewPlan {
    route: &'static str,
    csrf_header: (&'static str, &'static str),
    idempotency_header: (String, String),
    body: String,
    reviewed_count: usize,
    max_batch_size: usize,
    audit_effect: &'static str,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingTableState {
    loads: Vec<TrackingLoadRecord>,
    next_cursor: Option<usize>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct TrackingPreferenceApplyResult {
    selected_view: String,
    custom_views: Vec<TrackingCustomView>,
    filters: TrackingCommandFilters,
    map_panel_collapsed: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct TrackingUserPreferences {
    column_visibility: Vec<String>,
    density: String,
    selected_view: String,
    filters: TrackingCommandFilters,
    inspector_width_px: u16,
    map_panel_collapsed: bool,
    custom_views: Vec<TrackingCustomView>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct TrackingPreferenceEnvelope {
    tracking: Option<TrackingUserPreferences>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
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
    can_view_tracking: bool,
    can_filter: bool,
    can_export: bool,
    can_create: bool,
    can_view_contact: bool,
    can_view_precise_location: bool,
    can_view_customer_notes: bool,
    can_view_documents: bool,
    can_view_claims: bool,
    can_view_carrier_score: bool,
    can_view_sensitive_audit: bool,
    can_create_billing_handoff: bool,
    can_update_tracking: bool,
    can_update_eta: bool,
    can_update_location: bool,
    can_create_check_call: bool,
    can_update_milestone: bool,
    can_manage_exception: bool,
    can_send_customer_update: bool,
    can_retry_integration: bool,
    can_view_map: bool,
    can_admin_tracking: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingInspectorActionLink {
    label: String,
    route: Option<String>,
    enabled: bool,
    reason: Option<&'static str>,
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
    let preferences_key = create_rw_signal(tracking_preferences_storage_key(None));
    let initial_query = query_map.get_untracked().to_query_string();
    let initial_preferences = read_tracking_user_preferences(&preferences_key.get_untracked());
    let initial_apply = tracking_apply_user_preferences(
        initial_preferences.as_ref(),
        &initial_query,
        Vec::new(),
        read_tracking_selected_view(&selected_view_key.get_untracked()),
        read_tracking_custom_views(&custom_views_key.get_untracked()),
    );
    let selected_view = create_rw_signal(
        tracking_view_from_query_string(&initial_query)
            .unwrap_or_else(|| initial_apply.selected_view.clone()),
    );
    let custom_views = create_rw_signal(initial_apply.custom_views.clone());
    let permissions = create_rw_signal(Vec::<String>::new());
    let command_filters = create_rw_signal(initial_apply.filters.clone());
    let custom_view_name = create_rw_signal(String::new());
    let map_collapsed = create_rw_signal(initial_apply.map_panel_collapsed);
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
    let tracking_loading = tracking_state.loading();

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
            let Some(recovery_url) = tracking_selection_recovery_url(
                &state.loads,
                &filters,
                &selected_view.get_untracked(),
            ) else {
                return;
            };

            let mut next = filters;
            next.selected_id.clear();
            command_filters.set(next);
            navigate(&recovery_url, Default::default());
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
        let user_preferences_key = tracking_preferences_storage_key(user_email);
        let stored_selected = read_tracking_selected_view(&user_selected_key);
        let stored_custom = read_tracking_custom_views(&user_custom_key);
        let local_preferences = read_tracking_user_preferences(&user_preferences_key);
        let backend_preferences = load_tracking_user_preferences().await;
        let effective_preferences = backend_preferences.or(local_preferences);
        if let Some(preferences) = effective_preferences.as_ref() {
            write_tracking_user_preferences(&user_preferences_key, preferences);
        }

        let _ = selected_view_key.try_set(user_selected_key);
        let _ = custom_views_key.try_set(user_custom_key);
        let _ = preferences_key.try_set(user_preferences_key);
        if let Some(user) = session.user {
            permissions.set(user.permissions);
        }
        let query = query_map.get_untracked().to_query_string();
        let applied = tracking_apply_user_preferences(
            effective_preferences.as_ref(),
            &query,
            custom_views.get_untracked(),
            stored_selected,
            stored_custom,
        );
        if tracking_view_from_query_string(&query).is_none() {
            let _ = selected_view.try_set(applied.selected_view);
        }
        let _ = custom_views.try_set(applied.custom_views);
        let _ = command_filters.try_set(applied.filters);
        let _ = map_collapsed.try_set(applied.map_panel_collapsed);
    });

    create_effect(move |_| {
        let preferences = tracking_preferences_from_state(
            &selected_view.get(),
            &custom_views.get(),
            &command_filters.get(),
            map_collapsed.get(),
        );
        let key = preferences_key.get();
        write_tracking_user_preferences(&key, &preferences);
        spawn_local(async move {
            let _ = save_tracking_user_preferences(&preferences).await;
        });
    });

    view! {
        <section class="feature-page enterprise-route-shell phase5-route-aligned phase5-tracking-route tracking-page">
            <header class="feature-header enterprise-command-header">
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
                            {move || {
                                tracking_panel_status(
                                    tracking_state.get(),
                                    &command_filters.get(),
                                    tracking_loading.get(),
                                )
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
                            <option value="next_stop_risk">"Next Stop Risk"</option>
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
                            aria-label="Refresh tracking results"
                            on:click=move |_| refresh_key.update(|key| *key = key.saturating_add(1))
                        >
                            "Refresh"
                        </button>
                        <a
                            class="tracking-command-link"
                            class:disabled-action=move || !tracking_command_permissions(&permissions.get()).can_export
                            aria-disabled=move || (!tracking_command_permissions(&permissions.get()).can_export).to_string()
                            aria-label="Export tracking results"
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
                            aria-label="Create tracking task"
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
                                            aria-label=format!("Clear tracking filter {chip_label}: {chip_value}")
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
                            let pressed_view_id = view_id.clone();
                            let click_view_id = view_id.clone();
                            let view_label = saved_view.label;
                            let navigate = navigate.clone();
                            view! {
                                <button
                                    type="button"
                                    class:active=move || selected_view.get() == active_view_id
                                    aria-pressed=move || selected_view.get() == pressed_view_id
                                    aria-label=format!("Open tracking view {view_label}")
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
                            let pressed_view_id = view_id.clone();
                            let click_view_id = view_id.clone();
                            let label = saved_view.label.clone();
                            let navigate = custom_view_navigate.clone();
                            view! {
                                <button
                                    type="button"
                                    class:active=move || selected_view.get() == active_view_id
                                    aria-pressed=move || selected_view.get() == pressed_view_id
                                    aria-label=format!("Open tracking view {}", label.clone())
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
                            aria-label="Save tracking view"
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
                        <button
                            type="button"
                            class="tracking-save-view-button"
                            aria-label="Reset tracking preferences"
                            on:click={
                                let navigate = navigate.clone();
                                move |_| {
                                    let defaults = tracking_default_user_preferences();
                                    remove_tracking_user_preferences(&preferences_key.get_untracked());
                                    selected_view.set(defaults.selected_view.clone());
                                    custom_views.set(defaults.custom_views.clone());
                                    command_filters.set(defaults.filters.clone());
                                    map_collapsed.set(defaults.map_panel_collapsed);
                                    navigate("/tracking", Default::default());
                                }
                            }
                        >
                            "Reset"
                        </button>
                    </div>

                    {move || {
                        let selected = tracking_state
                            .get()
                            .and_then(Result::ok)
                            .and_then(|state| tracking_selected_load(&state.loads, &command_filters.get().selected_id));
                        if tracking_loading.get() && selected.is_none() && !command_filters.get().selected_id.is_empty() && !map_collapsed.get() {
                            return view! {
                                <section class="tracking-map-panel" aria-label="Tracking map panel">
                                    <div class="tracking-map-header">
                                        <div>
                                            <p class="eyebrow">"Map"</p>
                                            <h3>"Loading map"</h3>
                                        </div>
                                        <button
                                            type="button"
                                            class="secondary-action"
                                            on:click=move |_| map_collapsed.set(true)
                                        >
                                            "Hide map"
                                        </button>
                                    </div>
                                    <div class="tracking-map-body tracking-map-body-loading">
                                        {tracking_loading_state_view(tracking_loading_state_model(TrackingLoadingScope::Map))}
                                    </div>
                                </section>
                            }.into_view();
                        }
                        match tracking_map_panel_model(
                            selected.as_ref(),
                            tracking_command_permissions(&permissions.get()),
                            map_collapsed.get(),
                        ) {
                            None => view! {
                                <div class="tracking-map-collapsed">
                                    <button
                                        type="button"
                                        class="secondary-action"
                                        on:click=move |_| map_collapsed.set(false)
                                    >
                                        "Show map"
                                    </button>
                                </div>
                            }.into_view(),
                            Some(model) => view! {
                                <section class="tracking-map-panel" aria-label="Tracking map panel">
                                    <div class="tracking-map-header">
                                        <div>
                                            <p class="eyebrow">"Map"</p>
                                            <h3>{model.status}</h3>
                                        </div>
                                        <button
                                            type="button"
                                            class="secondary-action"
                                            on:click=move |_| map_collapsed.set(true)
                                        >
                                            "Hide map"
                                        </button>
                                    </div>
                                    <div class="tracking-map-body">
                                        <div class="tracking-map-stage" class:tracking-map-stage-empty=model.current_point.is_none()>
                                            {if let Some(point) = model.current_point.clone() {
                                                view! {
                                                    <div class="tracking-map-point">
                                                        <span>{point.label}</span>
                                                        <strong>{point.latitude}", "{point.longitude}</strong>
                                                        <small>{point.detail}</small>
                                                    </div>
                                                }.into_view()
                                            } else {
                                                view! { <p class="tracking-map-empty">"No permitted map point returned."</p> }.into_view()
                                            }}
                                            {if model.route_context.is_empty() {
                                                view! { <p class="tracking-map-route-empty">"No route context returned."</p> }.into_view()
                                            } else {
                                                model.route_context.clone().into_iter().map(|route| view! {
                                                    <div class="tracking-map-route">{route}</div>
                                                }).collect_view().into_view()
                                            }}
                                        </div>
                                        <dl class="tracking-map-context">
                                            {model.context_rows.into_iter().map(|row| view! {
                                                <dt>{row.0}</dt>
                                                <dd>{row.1}</dd>
                                            }).collect_view()}
                                        </dl>
                                    </div>
                                </section>
                            }.into_view(),
                        }
                    }}

                    {move || {
                        tracking_state
                            .get()
                            .and_then(Result::ok)
                            .and_then(|state| tracking_shift_handoff_board(&state.loads).ok())
                            .map(|board| tracking_shift_handoff_board_view(board))
                    }}

                    {move || {
                        tracking_state
                            .get()
                            .and_then(Result::ok)
                            .and_then(|state| tracking_data_freshness_banner(&state.loads))
                            .map(tracking_data_freshness_banner_view)
                    }}

                    <div class="tracking-table-scroll" tabindex="0" aria-label="Tracking table horizontal scroll">
                        <table class="tracking-table">
                            <caption class="sr-only">"Tracking records"</caption>
                            <thead>
                                <tr>
                                    {TRACKING_ACTIVE_TABLE_HEADERS.into_iter().map(|header| view! {
                                        <th scope="col">{header}</th>
                                    }).collect_view()}
                                </tr>
                            </thead>
                            <tbody>
                                {{
                                let table_navigate = navigate.clone();
                                move || match tracking_state.get() {
                                    None => view! {
                                        <tr>
                                            <td colspan=TRACKING_COLUMNS.to_string() class="tracking-state-row tracking-loading-row">
                                                {tracking_loading_state_view(tracking_loading_state_model(
                                                    tracking_loading_scope_for_filters(&command_filters.get())
                                                ))}
                                            </td>
                                        </tr>
                                    }.into_view(),
                                    Some(Err(message)) => {
                                        let error = tracking_error_state_model(&message, false);
                                        view! {
                                        <tr>
                                            <td colspan=TRACKING_COLUMNS.to_string() class="tracking-state-row tracking-error-row">
                                                {tracking_error_state_view(error, {
                                                    let retry_refresh_key = refresh_key;
                                                    move || retry_refresh_key.update(|key| *key = key.saturating_add(1))
                                                })}
                                            </td>
                                        </tr>
                                    }.into_view()
                                    },
                                    Some(Ok(state)) if state.loads.is_empty() => view! {
                                        <tr>
                                            <td colspan=TRACKING_COLUMNS.to_string() class="tracking-state-row">
                                                {tracking_empty_state_view(tracking_empty_state_model(
                                                    &selected_view.get(),
                                                    &command_filters.get(),
                                                ))}
                                            </td>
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
                                                tracking_command_permissions(&permissions.get()),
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
                        if tracking_loading.get() && selected.is_none() && !command_filters.get().selected_id.is_empty() {
                            return view! {
                                <div class="inspector-header">
                                    <p class="eyebrow">"Inspector"</p>
                                    <h2>"Loading details"</h2>
                                </div>
                                {tracking_loading_state_view(tracking_loading_state_model(TrackingLoadingScope::Inspector))}
                            }.into_view();
                        }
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
    permissions: TrackingCommandPermissions,
    on_select: impl Fn() + 'static,
    on_clear: impl Fn() + 'static,
    on_move: impl Fn(i32) + 'static,
) -> impl IntoView {
    let detail_href = format!("/loads/{}", urlencoding::encode(&load.id));
    let row_class = tracking_row_class(&load);
    let eta_confidence = tracking_eta_confidence_display(&load);
    let lane = tracking_lane(load.origin.as_deref(), load.destination.as_deref());
    let current_location = tracking_location_display_for_permissions(&load, permissions);
    let source_visibility = tracking_source_visibility(&load);
    let milestone_status = tracking_milestone_status(&load);
    let on_select = Rc::new(on_select);
    let on_clear = Rc::new(on_clear);
    let on_move = Rc::new(on_move);
    view! {
        <tr
            class=row_class
            class:tracking-row-selected=is_selected
            tabindex="0"
            aria-selected=is_selected.to_string()
            aria-label=tracking_row_aria_label(&load)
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
                <a href=detail_href>{load.load_number.clone()}</a>
            </td>
            <td data-label="Status">{operator_text(Some(&load.status))}</td>
            <td data-label="Customer">{operator_text(load.customer.as_deref())}</td>
            <td data-label="Carrier">{operator_text(load.carrier.as_deref())}</td>
            <td data-label="Driver">{operator_text(load.driver_contact.as_deref())}</td>
            <td data-label="Lane">{lane}</td>
            <td data-label="Origin">{operator_text(load.origin.as_deref())}</td>
            <td data-label="Destination">{operator_text(load.destination.as_deref())}</td>
            <td data-label="Stops">{tracking_stop_summary(&load)}</td>
            <td data-label="Milestone">{milestone_status.label}</td>
            <td data-label="Pickup">{format_optional_timestamp(load.pickup_at.as_deref())}</td>
            <td data-label="Delivery">{format_optional_timestamp(load.delivery_at.as_deref())}</td>
            <td data-label="Location">{current_location}</td>
            <td data-label="Source">{source_visibility.label}</td>
            <td data-label="Last Update">{format_short_timestamp(&load.updated_at)}</td>
            <td data-label="ETA">{format_optional_timestamp(load.eta.as_deref())}</td>
            <td data-label="Confidence">{eta_confidence}</td>
            <td data-label="Next Call">{format_optional_timestamp(load.next_check_call_due.as_deref())}</td>
            <td data-label="GPS">{operator_text(load.gps_status.as_deref())}</td>
            <td data-label="Exception">{tracking_exception_label(load.exception_state.as_deref())}</td>
            <td data-label="Temp">{operator_text(load.temperature_status.as_deref())}</td>
            <td data-label="Tracking">{tracking_state_label_with_escalation(&load)}</td>
            <td data-label="Owner">{tracking_owner_table_label(&load)}</td>
            <td data-label="Updated By">{operator_text(load.last_updated_by.as_deref())}</td>
        </tr>
    }
}

fn tracking_row_aria_label(load: &TrackingLoadRecord) -> String {
    format!(
        "Tracking load {}, status {}, from {}, to {}, carrier {}, tracking {}",
        operator_text(Some(&load.load_number)),
        operator_text(Some(&load.status)),
        operator_text(load.origin.as_deref()),
        operator_text(load.destination.as_deref()),
        operator_text(load.carrier.as_deref()),
        tracking_state_label_with_escalation(load)
    )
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
    let carrier_score = tracking_carrier_score_rows(&load, permissions).ok();
    let appointment_rows = tracking_appointment_detail_rows(&load);
    let multi_stop_sections = tracking_multi_stop_rows(&load)
        .into_iter()
        .map(|row| {
            let timeline = tracking_stop_timeline_rows(&load, row.stop_sequence);
            (row, timeline)
        })
        .collect::<Vec<_>>();
    let current_location_rows = tracking_current_location_rows(&load, permissions);
    let source_visibility = tracking_source_visibility(&load);
    let document_rows = tracking_document_rows(&load, permissions);
    let claim_dispute_rows = tracking_claim_dispute_rows(&load, permissions);
    let related_task_rows = tracking_related_task_rows(&load, permissions);
    let related_task_create_route = tracking_related_task_create_route(&load, permissions);
    let audit_rows = tracking_audit_rows(&load, permissions);
    let handoff_rows = tracking_handoff_rows(&load, permissions);
    let billing_handoff_rows = tracking_billing_handoff_rows(&load, permissions);
    let closeout_rows = tracking_closeout_rows(&load);
    let data_quality_rows = tracking_data_quality_rows(&load, &load.updated_at);
    let gps_ping_rows = tracking_gps_ping_rows(&load, permissions);
    let check_call_rows = tracking_check_call_rows(&load, permissions);
    let customer_update_rows = tracking_customer_update_rows(&load, permissions);
    let customer_requirement_rows = tracking_customer_requirement_rows(&load);
    let carrier_requirement_rows = tracking_carrier_requirement_rows(&load);
    let duplicate_rows = tracking_duplicate_detection_rows(&load);
    let sequence_rows = tracking_out_of_sequence_event_rows(&load);
    let external_context_rows = tracking_external_context_rows(&load);
    let note_rows = tracking_note_rows(&load, permissions);
    let sla_timer_rows = tracking_sla_timer_rows(&load).unwrap_or_default();
    let sla_alert_summary = tracking_sla_alert_summary(&load);
    let reason_code_rows = tracking_reason_code_rows(&load);
    let customer_escalation_rows = tracking_customer_escalation_rows(&load);
    let escalation_ladder = tracking_escalation_ladder(&load).ok();
    let stloads_visibility_rows = tracking_stloads_visibility_issue_rows(&load);
    let integration_failure_rows = tracking_integration_failure_rows(&load, permissions);
    let notification_failure_rows = tracking_notification_failure_rows(&load, permissions);
    let eta_history_rows = tracking_eta_history_rows(&load, permissions);
    let timeline_rows = tracking_inspector_timeline_rows(&load);
    let action_links = tracking_inspector_action_links(&load, permissions);
    let milestone_status = tracking_milestone_status(&load);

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
            <h3>"Carrier Performance"</h3>
            {match carrier_score {
                Some(score) => view! {
                    <dl class="tracking-inspector-details">
                        <dt>"Score impact"</dt>
                        <dd>{score.summary.clone()}</dd>
                        <dt>"State"</dt>
                        <dd>{tracking_operator_label(score.score_state)}</dd>
                    </dl>
                    <div class="tracking-inspector-list">
                        {if score.rows.is_empty() {
                            view! { <p class="tracking-inspector-empty">"No carrier score events returned."</p> }.into_view()
                        } else {
                            score.rows.into_iter().map(|row| view! {
                                <div class="tracking-inspector-list-row" class:tracking-inspector-list-row-alert=row.impact < 0>
                                    <span>{row.label}</span>
                                    <strong>
                                        {row.detail}
                                        {row.audit_route.map(|route| view! {
                                            <a class="tracking-inline-link" href=route>" Audit"</a>
                                        })}
                                    </strong>
                                </div>
                            }).collect_view().into_view()
                        }}
                    </div>
                }.into_view(),
                None => view! { <p class="tracking-inspector-empty">"Carrier performance unavailable."</p> }.into_view(),
            }}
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
            <h3>"Stops"</h3>
            <div class="tracking-inspector-list">
                {if multi_stop_sections.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No stop records returned."</p> }.into_view()
                } else {
                    multi_stop_sections.into_iter().map(|(row, timeline)| view! {
                        <div class="tracking-stop-card" class:tracking-stop-card-alert=row.risk_state == "risk">
                            <div class="tracking-inspector-list-row" class:tracking-inspector-list-row-alert=row.risk_state == "risk">
                                <span>{row.label}</span>
                                <strong>{row.detail}</strong>
                            </div>
                            {if timeline.is_empty() {
                                view! { <p class="tracking-stop-timeline-empty">"No stop timeline returned."</p> }.into_view()
                            } else {
                                timeline.into_iter().map(|event| view! {
                                    <div class="tracking-stop-timeline-row">
                                        <span>{event.0}</span>
                                        <strong>{event.1}</strong>
                                    </div>
                                }).collect_view().into_view()
                            }}
                        </div>
                    }).collect_view().into_view()
                }}
            </div>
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
                <dt>"ETA Status"</dt>
                <dd>{tracking_eta_status_detail(&load)}</dd>
                <dt>"Confidence"</dt>
                <dd>{tracking_eta_confidence_detail(&load)}</dd>
                <dt>"GPS"</dt>
                <dd>{operator_text(load.gps_status.as_deref())}</dd>
                <dt>"Milestone Status"</dt>
                <dd>{format!("{} | {}", milestone_status.label, milestone_status.detail)}</dd>
                <dt>"Customer Update SLA"</dt>
                <dd>{tracking_customer_update_sla_detail(&load)}</dd>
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
            <h3>"External Context"</h3>
            <div class="tracking-inspector-list">
                {if external_context_rows.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No weather, traffic, or road closure context returned."</p> }.into_view()
                } else {
                    external_context_rows.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row" class:tracking-inspector-list-row-alert=row.severity == "alert">
                            <span>{row.label}</span>
                            <strong>{row.detail}</strong>
                        </div>
                    }).collect_view().into_view()
                }}
            </div>
        </section>

        <section class="tracking-inspector-section">
            <h3>"SLA Timers"</h3>
            {sla_alert_summary.map(|summary| view! {
                <p class="tracking-inspector-empty tracking-inspector-alert">{summary}</p>
            })}
            <div class="tracking-inspector-list">
                {if sla_timer_rows.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No active SLA timers returned."</p> }.into_view()
                } else {
                    sla_timer_rows.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row" class:tracking-inspector-list-row-alert=row.alert>
                            <span>{row.label}</span>
                            <strong>{format!("{} | {}", tracking_operator_label(row.state), row.detail)}</strong>
                        </div>
                    }).collect_view().into_view()
                }}
            </div>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Customer Requirements"</h3>
            <div class="tracking-inspector-list">
                {if customer_requirement_rows.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No customer tracking requirements returned."</p> }.into_view()
                } else {
                    customer_requirement_rows.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row" class:tracking-inspector-list-row-alert=row.alert>
                            <span>{row.label}</span>
                            <strong>{format!("{} | {}", tracking_operator_label(&row.state), row.detail)}</strong>
                        </div>
                    }).collect_view().into_view()
                }}
            </div>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Carrier Requirements"</h3>
            <div class="tracking-inspector-list">
                {if carrier_requirement_rows.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No carrier tracking requirements returned."</p> }.into_view()
                } else {
                    carrier_requirement_rows.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row" class:tracking-inspector-list-row-alert=row.alert>
                            <span>{row.carrier}</span>
                            <strong>{format!("{} | {}", tracking_operator_label(&row.state), row.detail)}</strong>
                        </div>
                    }).collect_view().into_view()
                }}
            </div>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Duplicate Tracking"</h3>
            <div class="tracking-inspector-list">
                {if duplicate_rows.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No duplicate tracking events detected."</p> }.into_view()
                } else {
                    duplicate_rows.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row tracking-inspector-list-row-alert">
                            <span>{row.label}</span>
                            <strong>{format!("Suppressed | {}", row.detail)}</strong>
                        </div>
                    }).collect_view().into_view()
                }}
            </div>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Sequence Issues"</h3>
            <div class="tracking-inspector-list">
                {if sequence_rows.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No out-of-sequence tracking events detected."</p> }.into_view()
                } else {
                    sequence_rows.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row tracking-inspector-list-row-alert">
                            <span>{row.label}</span>
                            <strong>
                                {format!("Preserved | {}", row.detail)}
                                <a class="tracking-inline-link" href=row.correction_route>" Review"</a>
                            </strong>
                        </div>
                    }).collect_view().into_view()
                }}
            </div>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Source Visibility"</h3>
            <dl class="tracking-inspector-details">
                <dt>"Active Source"</dt>
                <dd>{source_visibility.label.clone()}</dd>
                <dt>"Freshness"</dt>
                <dd>{source_visibility.freshness.clone()}</dd>
                <dt>"Trust"</dt>
                <dd>{source_visibility.trust_level.clone()}</dd>
                <dt>"Detail"</dt>
                <dd>{source_visibility.detail.clone()}</dd>
            </dl>
            <div class="tracking-inspector-list">
                {if source_visibility.history.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No tracking source history returned."</p> }.into_view()
                } else {
                    source_visibility.history.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row" class:tracking-inspector-list-row-alert=row.conflict>
                            <span>{row.label}</span>
                            <strong>{row.detail}</strong>
                        </div>
                    }).collect_view().into_view()
                }}
            </div>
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
            <h3>"Claims And Disputes"</h3>
            <div class="tracking-inspector-list">
                {if claim_dispute_rows.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No claims or disputes returned."</p> }.into_view()
                } else {
                    claim_dispute_rows.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row">
                            <span>{row.label}</span>
                            <strong>
                                {row.detail}
                                {row.route.map(|route| view! {
                                    <a class="tracking-inline-link" href=route>" Claim"</a>
                                })}
                                {row.evidence_route.map(|route| view! {
                                    <a class="tracking-inline-link" href=route>" Evidence"</a>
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
            <h3>"Handoffs"</h3>
            <div class="tracking-inspector-list">
                {if handoff_rows.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No handoffs returned."</p> }.into_view()
                } else {
                    handoff_rows.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row">
                            <span>{row.label}</span>
                            <strong>
                                {row.detail}
                                {row.audit_route.map(|route| view! {
                                    <a class="tracking-inline-link" href=route>" Audit"</a>
                                })}
                            </strong>
                        </div>
                    }).collect_view().into_view()
                }}
            </div>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Billing Handoff"</h3>
            <dl class="tracking-inspector-details">
                {billing_handoff_rows.into_iter().map(|row| view! {
                    <dt>{row.0}</dt>
                    <dd>{row.1}</dd>
                }).collect_view()}
            </dl>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Closeout"</h3>
            <dl class="tracking-inspector-details">
                {closeout_rows.into_iter().map(|row| view! {
                    <dt>{row.0}</dt>
                    <dd>{row.1}</dd>
                }).collect_view()}
            </dl>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Data Quality"</h3>
            <div class="tracking-inspector-list">
                {if data_quality_rows.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No data quality issues returned."</p> }.into_view()
                } else {
                    data_quality_rows.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row">
                            <span>{row.label}</span>
                            <strong>
                                {row.detail}
                                {row.correction_route.map(|route| view! {
                                    <a class="tracking-inline-link" href=route>" Fix"</a>
                                })}
                            </strong>
                        </div>
                    }).collect_view().into_view()
                }}
            </div>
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
            <h3>"Tracking Notes"</h3>
            <div class="tracking-inspector-list">
                {if note_rows.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No tracking notes returned."</p> }.into_view()
                } else {
                    note_rows.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row">
                            <span>{row.label}</span>
                            <strong>
                                {row.detail}
                                {row.audit_route.map(|route| view! {
                                    <a class="tracking-inline-link" href=route>" Audit"</a>
                                })}
                            </strong>
                        </div>
                    }).collect_view().into_view()
                }}
            </div>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Reason Codes"</h3>
            <div class="tracking-inspector-list">
                {reason_code_rows.into_iter().map(|row| view! {
                    <div class="tracking-inspector-list-row">
                        <span>{row.label}</span>
                        <strong>{row.detail}</strong>
                    </div>
                }).collect_view()}
            </div>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Customer Escalations"</h3>
            <div class="tracking-inspector-list">
                {if customer_escalation_rows.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No customer escalations returned."</p> }.into_view()
                } else {
                    customer_escalation_rows.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row">
                            <span>{row.label}</span>
                            <strong>
                                {row.detail}
                                {row.route_target.map(|route| view! {
                                    <a class="tracking-inline-link" href=route>" Open"</a>
                                })}
                                {row.audit_route.map(|route| view! {
                                    <a class="tracking-inline-link" href=route>" Audit"</a>
                                })}
                            </strong>
                        </div>
                    }).collect_view().into_view()
                }}
            </div>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Integration Failures"</h3>
            <div class="tracking-inspector-list">
                {if integration_failure_rows.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No integration failures returned."</p> }.into_view()
                } else {
                    integration_failure_rows.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row">
                            <span>{row.label}</span>
                            <strong>
                                {row.detail}
                                {row.retry_route.map(|route| view! {
                                    <a class="tracking-inline-link" href=route>" Retry"</a>
                                })}
                                {row.suppress_route.map(|route| view! {
                                    <a class="tracking-inline-link" href=route>" Suppress"</a>
                                })}
                                {row.audit_route.map(|route| view! {
                                    <a class="tracking-inline-link" href=route>" Audit"</a>
                                })}
                            </strong>
                        </div>
                    }).collect_view().into_view()
                }}
            </div>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Notification Failures"</h3>
            <div class="tracking-inspector-list">
                {if notification_failure_rows.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No notification failures returned."</p> }.into_view()
                } else {
                    notification_failure_rows.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row tracking-inspector-list-row-alert">
                            <span>{row.label}</span>
                            <strong>
                                {row.detail}
                                {row.retry_route.map(|route| view! {
                                    <a class="tracking-inline-link" href=route>" Retry"</a>
                                })}
                                {row.suppress_route.map(|route| view! {
                                    <a class="tracking-inline-link" href=route>" Suppress"</a>
                                })}
                                {row.escalate_route.map(|route| view! {
                                    <a class="tracking-inline-link" href=route>" Escalate"</a>
                                })}
                                {row.audit_route.map(|route| view! {
                                    <a class="tracking-inline-link" href=route>" Audit"</a>
                                })}
                            </strong>
                        </div>
                    }).collect_view().into_view()
                }}
            </div>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Escalation Ladder"</h3>
            {match escalation_ladder {
                Some(ladder) => view! {
                    <dl class="tracking-inspector-details">
                        <dt>"Current level"</dt>
                        <dd>{ladder.table_label.clone()}</dd>
                        <dt>"Owner"</dt>
                        <dd>{ladder.current_owner.clone()}</dd>
                    </dl>
                    <div class="tracking-inspector-list">
                        {if ladder.rows.is_empty() {
                            view! { <p class="tracking-inspector-empty">"No escalation ladder rules returned."</p> }.into_view()
                        } else {
                            ladder.rows.into_iter().map(|row| {
                                let alert = row.level >= 2;
                                view! {
                                <div class="tracking-inspector-list-row" class:tracking-inspector-list-row-alert=alert>
                                    <span>{row.label}</span>
                                    <strong>
                                        {row.detail}
                                        {row.audit_route.map(|route| view! {
                                            <a class="tracking-inline-link" href=route>" Audit"</a>
                                        })}
                                    </strong>
                                </div>
                            }}).collect_view().into_view()
                        }}
                    </div>
                }.into_view(),
                None => view! { <p class="tracking-inspector-empty">"Escalation ladder unavailable."</p> }.into_view(),
            }}
        </section>

        <section class="tracking-inspector-section">
            <h3>"STLoads Visibility"</h3>
            <div class="tracking-inspector-list">
                {if stloads_visibility_rows.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No STLoads visibility issues returned."</p> }.into_view()
                } else {
                    stloads_visibility_rows.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row">
                            <span>{row.label}</span>
                            <strong>
                                {row.detail}
                                {row.portal_route.map(|route| view! {
                                    <a class="tracking-inline-link" href=route>" STLoads"</a>
                                })}
                                {row.action_route.map(|route| view! {
                                    <a class="tracking-inline-link" href=route>" Retry"</a>
                                })}
                                {row.audit_route.map(|route| view! {
                                    <a class="tracking-inline-link" href=route>" Audit"</a>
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
                {action_links.into_iter().map(|link| {
                    if let Some(route) = link.route {
                        view! { <a href=route>{link.label}</a> }.into_view()
                    } else {
                        view! {
                            <button
                                type="button"
                                class="disabled-action"
                                disabled=true
                                title=link.reason.unwrap_or("Permission required")
                                aria-label=format!("{} unavailable", link.label)
                            >
                                {link.label}
                            </button>
                        }.into_view()
                    }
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
    upsert_tracking_filter_override(&mut pairs, "status", &filters.status);
    upsert_tracking_filter_override(&mut pairs, "date_range", &filters.date_range);
    upsert_tracking_filter_override(&mut pairs, "customer", &filters.customer);
    upsert_tracking_filter_override(&mut pairs, "carrier", &filters.carrier);
    upsert_tracking_filter_override(&mut pairs, "owner", &filters.owner);
    upsert_tracking_filter_override(&mut pairs, "stloads_state", &filters.stloads_state);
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

fn upsert_tracking_filter_override(pairs: &mut Vec<(String, String)>, key: &str, value: &str) {
    if !value.trim().is_empty() {
        upsert_query_pair(pairs, key, value);
    }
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

fn tracking_empty_state_model(
    selected_view: &str,
    filters: &TrackingCommandFilters,
) -> TrackingEmptyStateModel {
    let default_view = tracking_normalized_view_id(Some(selected_view)) == TRACKING_DEFAULT_VIEW;
    let no_operator_filters = tracking_active_filter_chips(filters).is_empty()
        && filters.cursor.trim().is_empty()
        && filters.selected_id.trim().is_empty();

    if default_view && no_operator_filters {
        TrackingEmptyStateModel {
            title: "No tracking records",
            detail: "No tracking records returned.",
            clear_route: None,
        }
    } else {
        TrackingEmptyStateModel {
            title: "No matches",
            detail: "Clear filters to broaden results.",
            clear_route: Some("/tracking".to_string()),
        }
    }
}

fn tracking_empty_state_view(model: TrackingEmptyStateModel) -> impl IntoView {
    view! {
        <div class="tracking-empty-state" class:tracking-no-results=model.clear_route.is_some()>
            <strong>{model.title}</strong>
            <span>{model.detail}</span>
            {model.clear_route.map(|route| view! {
                <a href=route>"Clear filters"</a>
            })}
        </div>
    }
}

fn tracking_loading_scope_for_filters(filters: &TrackingCommandFilters) -> TrackingLoadingScope {
    if filters.cursor.trim().is_empty() {
        TrackingLoadingScope::Initial
    } else {
        TrackingLoadingScope::Pagination
    }
}

fn tracking_loading_state_model(scope: TrackingLoadingScope) -> TrackingLoadingStateModel {
    match scope {
        TrackingLoadingScope::Initial => TrackingLoadingStateModel {
            label: "Loading",
            detail: "Getting tracking records.",
            aria_label: "Tracking records loading",
            row_class: "tracking-loading-initial",
            preserves_columns: TRACKING_COLUMNS,
            blocks_table: true,
        },
        TrackingLoadingScope::Refresh => TrackingLoadingStateModel {
            label: "Refreshing",
            detail: "Keeping current rows.",
            aria_label: "Tracking records refreshing",
            row_class: "tracking-loading-refresh",
            preserves_columns: TRACKING_COLUMNS,
            blocks_table: false,
        },
        TrackingLoadingScope::Pagination => TrackingLoadingStateModel {
            label: "Loading page",
            detail: "Getting next rows.",
            aria_label: "Tracking page loading",
            row_class: "tracking-loading-page",
            preserves_columns: TRACKING_COLUMNS,
            blocks_table: true,
        },
        TrackingLoadingScope::Inspector => TrackingLoadingStateModel {
            label: "Loading details",
            detail: "Getting selected load.",
            aria_label: "Tracking inspector loading",
            row_class: "tracking-loading-inspector",
            preserves_columns: TRACKING_COLUMNS,
            blocks_table: false,
        },
        TrackingLoadingScope::GpsRefresh => TrackingLoadingStateModel {
            label: "Syncing GPS",
            detail: "Queuing GPS update.",
            aria_label: "Tracking GPS refresh loading",
            row_class: "tracking-loading-gps",
            preserves_columns: TRACKING_COLUMNS,
            blocks_table: false,
        },
        TrackingLoadingScope::Map => TrackingLoadingStateModel {
            label: "Loading map",
            detail: "Getting route view.",
            aria_label: "Tracking map loading",
            row_class: "tracking-loading-map",
            preserves_columns: TRACKING_COLUMNS,
            blocks_table: false,
        },
        TrackingLoadingScope::Mutation => TrackingLoadingStateModel {
            label: "Saving",
            detail: "Applying change.",
            aria_label: "Tracking change saving",
            row_class: "tracking-loading-mutation",
            preserves_columns: TRACKING_COLUMNS,
            blocks_table: false,
        },
    }
}

fn tracking_loading_state_view(model: TrackingLoadingStateModel) -> impl IntoView {
    view! {
        <div
            class=format!("tracking-loading-state {}", model.row_class)
            role="status"
            aria-label=model.aria_label
        >
            <strong>{model.label}</strong>
            <span>{model.detail}</span>
            <i class="tracking-loading-bar" aria-hidden="true"></i>
        </div>
    }
}

fn tracking_error_state_model(message: &str, has_existing_rows: bool) -> TrackingErrorStateModel {
    let normalized = message.trim().to_ascii_lowercase();
    let mut model = if normalized.contains("permission") || normalized.contains("forbidden") {
        TrackingErrorStateModel {
            title: "Access required",
            detail: "You do not have permission to view tracking.",
            aria_label: "Tracking permission error",
            severity_class: "tracking-error-permission",
            retry_label: None,
            preserves_columns: TRACKING_COLUMNS,
            preserve_existing_rows: false,
            blocks_table: true,
            can_retry: false,
            operator_safe: true,
        }
    } else if normalized.contains("offline")
        || normalized.contains("connection")
        || normalized.contains("network")
    {
        TrackingErrorStateModel {
            title: "Connection lost",
            detail: "Check connection and retry.",
            aria_label: "Tracking connection error",
            severity_class: "tracking-error-offline",
            retry_label: Some("Retry"),
            preserves_columns: TRACKING_COLUMNS,
            preserve_existing_rows: has_existing_rows,
            blocks_table: !has_existing_rows,
            can_retry: true,
            operator_safe: true,
        }
    } else if normalized.contains("load_updated_by_another_user")
        || normalized.contains("updated by another user")
        || normalized.contains("stale")
        || normalized.contains("changed")
    {
        TrackingErrorStateModel {
            title: "Data changed",
            detail: "Updated by another user. Refresh.",
            aria_label: "Tracking stale data error",
            severity_class: "tracking-error-stale",
            retry_label: Some("Refresh"),
            preserves_columns: TRACKING_COLUMNS,
            preserve_existing_rows: has_existing_rows,
            blocks_table: !has_existing_rows,
            can_retry: true,
            operator_safe: true,
        }
    } else if normalized.contains("partial") {
        TrackingErrorStateModel {
            title: "Some tracking data unavailable",
            detail: "Loaded records remain visible.",
            aria_label: "Tracking partial failure",
            severity_class: "tracking-error-partial",
            retry_label: Some("Retry failed"),
            preserves_columns: TRACKING_COLUMNS,
            preserve_existing_rows: has_existing_rows,
            blocks_table: !has_existing_rows,
            can_retry: true,
            operator_safe: true,
        }
    } else if normalized.contains("provider budget")
        || normalized.contains("cost limit")
        || normalized.contains("tracking_provider_cost_limit_exceeded")
    {
        TrackingErrorStateModel {
            title: "Provider budget reached",
            detail: "Use manual tracking or contact a supervisor.",
            aria_label: "Tracking provider cost control",
            severity_class: "tracking-error-rate-limit",
            retry_label: None,
            preserves_columns: TRACKING_COLUMNS,
            preserve_existing_rows: has_existing_rows,
            blocks_table: !has_existing_rows,
            can_retry: false,
            operator_safe: true,
        }
    } else if normalized.contains("rate") || normalized.contains("too many") {
        TrackingErrorStateModel {
            title: "Too many requests",
            detail: "Wait a moment and retry.",
            aria_label: "Tracking rate limit error",
            severity_class: "tracking-error-rate-limit",
            retry_label: Some("Retry later"),
            preserves_columns: TRACKING_COLUMNS,
            preserve_existing_rows: has_existing_rows,
            blocks_table: !has_existing_rows,
            can_retry: true,
            operator_safe: true,
        }
    } else if normalized.contains("visibility provider")
        || normalized.contains("provider unavailable")
    {
        TrackingErrorStateModel {
            title: "Visibility provider unavailable",
            detail: "Tracking can continue without provider data.",
            aria_label: "Tracking visibility provider error",
            severity_class: "tracking-error-provider",
            retry_label: Some("Retry provider"),
            preserves_columns: TRACKING_COLUMNS,
            preserve_existing_rows: has_existing_rows,
            blocks_table: !has_existing_rows,
            can_retry: true,
            operator_safe: true,
        }
    } else if normalized.contains("map") {
        TrackingErrorStateModel {
            title: "Map unavailable",
            detail: "Tracking records remain available.",
            aria_label: "Tracking map error",
            severity_class: "tracking-error-map",
            retry_label: Some("Retry map"),
            preserves_columns: TRACKING_COLUMNS,
            preserve_existing_rows: has_existing_rows,
            blocks_table: !has_existing_rows,
            can_retry: true,
            operator_safe: true,
        }
    } else if normalized.contains("related load") || normalized.contains("load no longer") {
        TrackingErrorStateModel {
            title: "Load no longer available",
            detail: "Clear selection or refresh tracking.",
            aria_label: "Tracking related load error",
            severity_class: "tracking-error-related-load",
            retry_label: Some("Clear selection"),
            preserves_columns: TRACKING_COLUMNS,
            preserve_existing_rows: has_existing_rows,
            blocks_table: !has_existing_rows,
            can_retry: true,
            operator_safe: true,
        }
    } else if normalized.contains("database") || normalized.contains("unavailable") {
        TrackingErrorStateModel {
            title: "Tracking unavailable",
            detail: "Backend is unavailable.",
            aria_label: "Tracking backend error",
            severity_class: "tracking-error-backend",
            retry_label: Some("Retry"),
            preserves_columns: TRACKING_COLUMNS,
            preserve_existing_rows: has_existing_rows,
            blocks_table: !has_existing_rows,
            can_retry: true,
            operator_safe: true,
        }
    } else {
        TrackingErrorStateModel {
            title: "Tracking unavailable",
            detail: "Try again or contact support.",
            aria_label: "Tracking error",
            severity_class: "tracking-error-unknown",
            retry_label: Some("Retry"),
            preserves_columns: TRACKING_COLUMNS,
            preserve_existing_rows: has_existing_rows,
            blocks_table: !has_existing_rows,
            can_retry: true,
            operator_safe: true,
        }
    };

    if has_existing_rows && model.can_retry {
        model.preserve_existing_rows = true;
        model.blocks_table = false;
    }

    model
}

fn tracking_error_state_view<F>(model: TrackingErrorStateModel, on_retry: F) -> impl IntoView
where
    F: Fn() + Clone + 'static,
{
    let retry_label = model.retry_label;
    view! {
        <div
            class=format!("tracking-error-state {}", model.severity_class)
            role="alert"
            aria-label=model.aria_label
        >
            <strong>{model.title}</strong>
            <span>{model.detail}</span>
            {retry_label.map(|label| {
                let on_retry = on_retry.clone();
                view! {
                    <button
                        type="button"
                        class="secondary-action tracking-error-action"
                        on:click=move |_| on_retry()
                    >
                        {label}
                    </button>
                }
            })}
        </div>
    }
}

fn tracking_panel_status(
    state: Option<Result<TrackingTableState, String>>,
    filters: &TrackingCommandFilters,
    is_loading: bool,
) -> String {
    if is_loading {
        if state.is_some() {
            return tracking_loading_state_model(TrackingLoadingScope::Refresh)
                .label
                .to_string();
        }

        return tracking_loading_state_model(tracking_loading_scope_for_filters(filters))
            .label
            .to_string();
    }

    match state {
        Some(Ok(state)) if state.next_cursor.is_some() => "More available".to_string(),
        Some(Ok(_)) => "Current page".to_string(),
        Some(Err(_)) => "Unavailable".to_string(),
        None => tracking_loading_state_model(tracking_loading_scope_for_filters(filters))
            .label
            .to_string(),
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
        "open" | "escalated" | "late_risk" | "next_stop_risk" => Some(value.to_string()),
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
    let can_view_tracking = has_tracking_permission(permissions, "loads.read")
        || has_tracking_permission(permissions, "search.loads")
        || has_tracking_permission(permissions, "search.read")
        || has_tracking_permission(permissions, "loads.tracking.read")
        || has_tracking_permission(permissions, "loads.admin")
        || has_tracking_permission(permissions, "search.admin")
        || has_tracking_permission(permissions, "loads.tracking.admin");
    let can_update_tracking = has_tracking_permission(permissions, "loads.tracking")
        || has_tracking_permission(permissions, "loads.admin")
        || has_tracking_permission(permissions, "search.admin")
        || has_tracking_permission(permissions, "loads.tracking.admin");
    let can_admin_tracking = has_tracking_permission(permissions, "loads.tracking.admin")
        || has_tracking_permission(permissions, "loads.admin")
        || has_tracking_permission(permissions, "search.admin");

    TrackingCommandPermissions {
        can_view_tracking,
        can_filter: can_view_tracking,
        can_export: has_tracking_permission(permissions, "loads.export")
            || has_tracking_permission(permissions, "loads.tracking.export")
            || has_tracking_permission(permissions, "search.export")
            || has_tracking_permission(permissions, "loads.admin")
            || has_tracking_permission(permissions, "search.admin")
            || can_admin_tracking,
        can_create: has_tracking_permission(permissions, "tasks.create")
            || has_tracking_permission(permissions, "tasks.admin")
            || has_tracking_permission(permissions, "search.admin")
            || can_admin_tracking,
        can_view_contact: has_tracking_permission(permissions, "loads.contact")
            || has_tracking_permission(permissions, "loads.tracking.contact")
            || has_tracking_permission(permissions, "loads.admin")
            || has_tracking_permission(permissions, "search.admin")
            || can_admin_tracking,
        can_view_precise_location: has_tracking_permission(permissions, "loads.location.precise")
            || has_tracking_permission(permissions, "loads.tracking.map")
            || has_tracking_permission(permissions, "loads.admin")
            || has_tracking_permission(permissions, "search.admin")
            || can_admin_tracking,
        can_view_customer_notes: has_tracking_permission(permissions, "loads.customer_notes")
            || has_tracking_permission(permissions, "loads.admin")
            || has_tracking_permission(permissions, "search.admin"),
        can_view_documents: has_tracking_permission(permissions, "search.documents")
            || has_tracking_permission(permissions, "loads.documents")
            || has_tracking_permission(permissions, "loads.admin")
            || has_tracking_permission(permissions, "search.admin"),
        can_view_claims: has_tracking_permission(permissions, "loads.claims")
            || has_tracking_permission(permissions, "loads.disputes")
            || has_tracking_permission(permissions, "loads.tracking.claims")
            || has_tracking_permission(permissions, "loads.tracking.disputes")
            || has_tracking_permission(permissions, "loads.admin")
            || has_tracking_permission(permissions, "search.admin")
            || can_admin_tracking,
        can_view_carrier_score: has_tracking_permission(permissions, "loads.carrier_score")
            || has_tracking_permission(permissions, "loads.tracking.carrier_score")
            || has_tracking_permission(permissions, "carriers.performance")
            || has_tracking_permission(permissions, "carriers.admin")
            || has_tracking_permission(permissions, "loads.admin")
            || has_tracking_permission(permissions, "search.admin")
            || can_admin_tracking,
        can_view_sensitive_audit: has_tracking_permission(permissions, "loads.admin")
            || has_tracking_permission(permissions, "loads.tracking.audit")
            || has_tracking_permission(permissions, "search.admin")
            || can_admin_tracking,
        can_create_billing_handoff: has_tracking_permission(permissions, "search.accounting")
            || has_tracking_permission(permissions, "loads.accounting")
            || has_tracking_permission(permissions, "loads.tracking.billing")
            || has_tracking_permission(permissions, "documents.export")
            || has_tracking_permission(permissions, "loads.admin")
            || has_tracking_permission(permissions, "search.admin")
            || can_admin_tracking,
        can_update_tracking,
        can_update_eta: can_update_tracking
            || has_tracking_permission(permissions, "loads.tracking.eta"),
        can_update_location: can_update_tracking
            || has_tracking_permission(permissions, "loads.tracking.location"),
        can_create_check_call: can_update_tracking
            || has_tracking_permission(permissions, "loads.tracking.check_call"),
        can_update_milestone: can_update_tracking
            || has_tracking_permission(permissions, "loads.tracking.milestone"),
        can_manage_exception: can_update_tracking
            || has_tracking_permission(permissions, "loads.tracking.exception"),
        can_send_customer_update: can_update_tracking
            || has_tracking_permission(permissions, "loads.tracking.customer_update"),
        can_retry_integration: can_update_tracking
            || has_tracking_permission(permissions, "loads.tracking.retry"),
        can_view_map: can_view_tracking
            && (has_tracking_permission(permissions, "loads.tracking.map")
                || has_tracking_permission(permissions, "loads.location.precise")
                || has_tracking_permission(permissions, "loads.admin")
                || has_tracking_permission(permissions, "search.admin")
                || can_admin_tracking),
        can_admin_tracking,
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

fn tracking_preferences_storage_key(user_email: Option<&str>) -> String {
    format!(
        "sabertms.tracking.preferences.{}",
        tracking_storage_user(user_email)
    )
}

fn tracking_default_columns() -> Vec<String> {
    [
        "load",
        "status",
        "customer",
        "carrier",
        "driver",
        "lane",
        "origin",
        "destination",
        "stops",
        "milestone",
        "pickup",
        "delivery",
        "location",
        "source",
        "last_update",
        "eta",
        "confidence",
        "next_call",
        "gps",
        "exception",
        "temperature",
        "tracking",
        "owner",
        "updated_by",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

fn tracking_default_user_preferences() -> TrackingUserPreferences {
    TrackingUserPreferences {
        column_visibility: tracking_default_columns(),
        density: "compact".to_string(),
        selected_view: TRACKING_DEFAULT_VIEW.to_string(),
        filters: TrackingCommandFilters {
            sort: "updated_desc".to_string(),
            limit: "50".to_string(),
            ..TrackingCommandFilters::default()
        },
        inspector_width_px: 360,
        map_panel_collapsed: false,
        custom_views: Vec::new(),
    }
}

fn tracking_preferences_from_state(
    selected_view: &str,
    custom_views: &[TrackingCustomView],
    filters: &TrackingCommandFilters,
    map_panel_collapsed: bool,
) -> TrackingUserPreferences {
    let mut preferences = tracking_default_user_preferences();
    preferences.selected_view = tracking_normalized_view_id(Some(selected_view));
    preferences.custom_views = custom_views.to_vec();
    preferences.filters = tracking_persisted_filters(filters);
    preferences.map_panel_collapsed = map_panel_collapsed;
    preferences
}

fn tracking_persisted_filters(filters: &TrackingCommandFilters) -> TrackingCommandFilters {
    let mut persisted = filters.clone();
    persisted.sort = tracking_sort_token(&persisted.sort);
    persisted.limit = tracking_limit_token(&persisted.limit);
    persisted.cursor.clear();
    persisted.selected_id.clear();
    persisted
}

fn tracking_query_has_state(query: &str) -> bool {
    !query.trim().trim_start_matches('?').trim().is_empty()
}

fn tracking_apply_user_preferences(
    preferences: Option<&TrackingUserPreferences>,
    query: &str,
    current_custom_views: Vec<TrackingCustomView>,
    legacy_selected_view: Option<String>,
    legacy_custom_views: Vec<TrackingCustomView>,
) -> TrackingPreferenceApplyResult {
    if tracking_query_has_state(query) {
        return TrackingPreferenceApplyResult {
            selected_view: tracking_view_from_query_string(query)
                .unwrap_or_else(|| tracking_normalized_view_id(legacy_selected_view.as_deref())),
            custom_views: current_custom_views
                .into_iter()
                .chain(legacy_custom_views)
                .take(TRACKING_CUSTOM_VIEW_LIMIT)
                .collect(),
            filters: tracking_filters_from_query_string(query),
            map_panel_collapsed: preferences
                .map(|preferences| preferences.map_panel_collapsed)
                .unwrap_or(false),
        };
    }

    let Some(preferences) = preferences else {
        return TrackingPreferenceApplyResult {
            selected_view: tracking_normalized_view_id(legacy_selected_view.as_deref()),
            custom_views: legacy_custom_views,
            filters: TrackingCommandFilters {
                sort: "updated_desc".to_string(),
                limit: "50".to_string(),
                ..TrackingCommandFilters::default()
            },
            map_panel_collapsed: false,
        };
    };

    TrackingPreferenceApplyResult {
        selected_view: tracking_normalized_view_id(Some(&preferences.selected_view)),
        custom_views: preferences.custom_views.clone(),
        filters: tracking_persisted_filters(&preferences.filters),
        map_panel_collapsed: preferences.map_panel_collapsed,
    }
}

async fn load_tracking_user_preferences() -> Option<TrackingUserPreferences> {
    let response = Request::get(TRACKING_PREFERENCES_ROUTE).send().await.ok()?;
    if !response.ok() || response.status() == 204 {
        return None;
    }
    response
        .json::<TrackingPreferenceEnvelope>()
        .await
        .ok()
        .and_then(|envelope| envelope.tracking)
}

async fn save_tracking_user_preferences(preferences: &TrackingUserPreferences) -> Result<(), ()> {
    let envelope = TrackingPreferenceEnvelope {
        tracking: Some(preferences.clone()),
    };
    let request = Request::put(TRACKING_PREFERENCES_ROUTE)
        .header(TRACKING_CSRF_HEADER.0, TRACKING_CSRF_HEADER.1)
        .json(&envelope)
        .map_err(|_| ())?;
    match request.send().await {
        Ok(response) if response.ok() || response.status() == 204 => Ok(()),
        _ => Err(()),
    }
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

#[cfg(target_arch = "wasm32")]
fn read_tracking_user_preferences(key: &str) -> Option<TrackingUserPreferences> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
        .and_then(|value| serde_json::from_str::<TrackingUserPreferences>(&value).ok())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_tracking_user_preferences(_key: &str) -> Option<TrackingUserPreferences> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_tracking_user_preferences(key: &str, preferences: &TrackingUserPreferences) {
    let Ok(value) = serde_json::to_string(preferences) else {
        return;
    };
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, &value);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_tracking_user_preferences(_key: &str, _preferences: &TrackingUserPreferences) {}

#[cfg(target_arch = "wasm32")]
fn remove_tracking_user_preferences(key: &str) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.remove_item(key);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn remove_tracking_user_preferences(_key: &str) {}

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

fn tracking_state_label_with_escalation(load: &TrackingLoadRecord) -> String {
    let mut label = tracking_state_label(load.tracking.as_deref());
    if let Some(ladder) = tracking_escalation_ladder(load)
        .ok()
        .filter(|ladder| ladder.current_level > 0)
    {
        label.push_str(&format!(" | Escalation L{}", ladder.current_level));
    }
    if tracking_sla_alert_summary(load).is_some() {
        label.push_str(" | SLA overdue");
    }
    if tracking_has_active_notification_failure(load) {
        label.push_str(" | Notification failure");
    }
    label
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

fn tracking_selection_recovery_url(
    loads: &[TrackingLoadRecord],
    filters: &TrackingCommandFilters,
    selected_view: &str,
) -> Option<String> {
    let selected_id = filters.selected_id.trim();
    if selected_id.is_empty() || tracking_selected_load(loads, selected_id).is_some() {
        return None;
    }

    let mut next = filters.clone();
    next.selected_id.clear();
    Some(tracking_page_url(selected_view, &next))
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

fn tracking_multi_stop_rows(load: &TrackingLoadRecord) -> Vec<TrackingStopRow> {
    let mut stops = load.tracking_stops.clone();
    stops.sort_by_key(|stop| stop.stop_sequence);

    stops
        .into_iter()
        .map(|stop| {
            let stop_type = tracking_stop_type_label(stop.stop_type.as_deref());
            let mut details = Vec::new();

            let location = operator_text(stop.location.as_deref());
            if location != "-" {
                details.push(location);
            }

            let appointment_start = format_optional_timestamp(stop.appointment_start.as_deref());
            let appointment_end = format_optional_timestamp(stop.appointment_end.as_deref());
            if appointment_start != "-" || appointment_end != "-" {
                details.push(format!("Appt {appointment_start} - {appointment_end}"));
            }

            let eta = format_optional_timestamp(stop.eta.as_deref());
            if eta != "-" {
                details.push(format!("ETA {eta}"));
            }

            let arrival = tracking_stop_status_label(stop.arrival_status.as_deref());
            if arrival != "-" {
                details.push(arrival);
            }

            let departure = tracking_stop_status_label(stop.departure_status.as_deref());
            if departure != "-" {
                details.push(departure);
            }

            let current_location = operator_text(stop.current_location.as_deref());
            if current_location != "-" {
                details.push(format!("Current {current_location}"));
            }

            let risk_reason = tracking_stop_risk_reason(stop.exception_state.as_deref());
            if risk_reason != "-" {
                details.push(risk_reason.clone());
            }

            TrackingStopRow {
                stop_sequence: stop.stop_sequence,
                label: format!("Stop {} - {stop_type}", stop.stop_sequence),
                detail: details.join(" | "),
                risk_state: tracking_stop_risk_state(stop.exception_state.as_deref()),
            }
        })
        .collect()
}

fn tracking_stop_timeline_rows(
    load: &TrackingLoadRecord,
    stop_sequence: u32,
) -> Vec<(String, String)> {
    let mut timeline: Vec<TrackingTimelineEvent> = load
        .route_timeline
        .iter()
        .filter(|event| event.stop_sequence == Some(stop_sequence))
        .cloned()
        .collect();
    timeline.sort_by(|left, right| {
        left.timestamp
            .cmp(&right.timestamp)
            .then_with(|| left.label.cmp(&right.label))
    });

    timeline
        .into_iter()
        .filter_map(tracking_timeline_event_row)
        .collect()
}

fn tracking_stop_summary(load: &TrackingLoadRecord) -> String {
    let stop_count = load.tracking_stops.len();
    if stop_count == 0 {
        return "-".to_string();
    }

    match tracking_next_stop_risk_filter(load) {
        Some(risk) => format!(
            "{stop_count} stops | Stop {} {}",
            risk.stop_sequence, risk.reason
        ),
        None => format!("{stop_count} stops"),
    }
}

fn tracking_milestone_status(load: &TrackingLoadRecord) -> TrackingMilestoneStatus {
    if let Some(risk) = tracking_next_stop_risk_filter(load) {
        return TrackingMilestoneStatus {
            state: "next_stop_risk",
            label: format!("Stop {} needs review", risk.stop_sequence),
            detail: format!(
                "{} | Stop {} {}",
                tracking_route_milestone_phase(load),
                risk.stop_sequence,
                risk.reason
            ),
            saved_view_id: Some(risk.filter_value),
        };
    }

    let phase = tracking_route_milestone_phase(load);
    let state = match phase.as_str() {
        "Route complete" => "complete",
        "Delivery arrived" | "Delivery departed" => "delivery",
        "Pickup arrived" | "Pickup departed" | "In transit" => "in_progress",
        _ => "pending",
    };

    TrackingMilestoneStatus {
        state,
        label: phase.clone(),
        detail: tracking_route_milestone_detail(load, &phase),
        saved_view_id: None,
    }
}

fn tracking_route_milestone_phase(load: &TrackingLoadRecord) -> String {
    if tracking_milestone_is_recorded(load.delivery_departure_status.as_deref()) {
        return "Route complete".to_string();
    }
    if tracking_milestone_is_recorded(load.delivery_arrival_status.as_deref()) {
        return "Delivery arrived".to_string();
    }
    if tracking_milestone_is_recorded(load.pickup_departure_status.as_deref()) {
        return "Pickup departed".to_string();
    }
    if tracking_milestone_is_recorded(load.pickup_arrival_status.as_deref()) {
        return "Pickup arrived".to_string();
    }

    let mut events = load.route_timeline.clone();
    events.sort_by(|left, right| right.timestamp.cmp(&left.timestamp));
    if let Some(event) = events.into_iter().find(|event| {
        let label = tracking_policy_token(&event.label);
        label.contains("pickup_arrived")
            || label.contains("pickup_arrival")
            || label.contains("pickup_departed")
            || label.contains("pickup_departure")
            || label.contains("delivery_arrived")
            || label.contains("delivery_arrival")
            || label.contains("delivery_departed")
            || label.contains("delivery_departure")
            || label.contains("delivered")
    }) {
        let label = tracking_policy_token(&event.label);
        if label.contains("delivery_departed")
            || label.contains("delivery_departure")
            || label == "delivered"
        {
            "Route complete".to_string()
        } else if label.contains("delivery_arrived") || label.contains("delivery_arrival") {
            "Delivery arrived".to_string()
        } else if label.contains("pickup_departed") || label.contains("pickup_departure") {
            "Pickup departed".to_string()
        } else {
            "Pickup arrived".to_string()
        }
    } else if load.tracking_stops.is_empty() {
        "-".to_string()
    } else {
        "Awaiting pickup".to_string()
    }
}

fn tracking_route_milestone_detail(load: &TrackingLoadRecord, phase: &str) -> String {
    let stop_count = load.tracking_stops.len();
    let timeline_count = load.route_timeline.len();
    let mut parts = vec![phase.to_string()];
    if stop_count > 0 {
        parts.push(format!("{stop_count} stops"));
    }
    if timeline_count > 0 {
        parts.push(format!("{timeline_count} timeline events"));
    }
    if parts.is_empty() {
        "-".to_string()
    } else {
        parts.join(" | ")
    }
}

fn tracking_next_stop_risk_filter(load: &TrackingLoadRecord) -> Option<TrackingNextStopRisk> {
    let mut stops = load.tracking_stops.clone();
    stops.sort_by_key(|stop| stop.stop_sequence);

    stops.into_iter().find_map(|stop| {
        let reason = tracking_stop_risk_reason(stop.exception_state.as_deref());
        (tracking_stop_risk_state(stop.exception_state.as_deref()) == "risk").then_some(
            TrackingNextStopRisk {
                stop_sequence: stop.stop_sequence,
                filter_value: "next_stop_risk",
                reason,
            },
        )
    })
}

fn tracking_stop_type_label(value: Option<&str>) -> String {
    match value
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "pickup" => "Pickup".to_string(),
        "delivery" => "Delivery".to_string(),
        other if !other.is_empty() => tracking_operator_label(other),
        _ => "Stop".to_string(),
    }
}

fn tracking_stop_status_label(value: Option<&str>) -> String {
    value
        .map(tracking_operator_label)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "-".to_string())
}

fn tracking_stop_risk_state(value: Option<&str>) -> &'static str {
    let value = value.unwrap_or_default().trim().to_ascii_lowercase();
    if value.is_empty() || matches!(value.as_str(), "clear" | "current" | "resolved") {
        "clear"
    } else {
        "risk"
    }
}

fn tracking_stop_risk_reason(value: Option<&str>) -> String {
    let value = value.unwrap_or_default().trim();
    if tracking_stop_risk_state(Some(value)) == "clear" {
        "-".to_string()
    } else {
        tracking_operator_label(value)
    }
}

fn tracking_map_panel_model(
    load: Option<&TrackingLoadRecord>,
    permissions: TrackingCommandPermissions,
    collapsed: bool,
) -> Option<TrackingMapPanelModel> {
    if collapsed {
        return None;
    }

    let Some(load) = load else {
        return Some(TrackingMapPanelModel {
            status: "No selection",
            current_point: None,
            route_context: Vec::new(),
            context_rows: vec![(
                "Selection".to_string(),
                "Select a tracking record.".to_string(),
            )],
        });
    };

    let service_unavailable =
        tracking_map_service_unavailable(load.location_service_state.as_deref());
    let current_location = tracking_location_display_for_permissions(load, permissions);
    let route_context = tracking_map_route_context(load, permissions);
    let mut context_rows = Vec::new();

    for (label, value) in [
        ("Origin", operator_text(load.origin.as_deref())),
        ("Current", current_location.clone()),
        ("Destination", operator_text(load.destination.as_deref())),
        (
            "Source",
            operator_text(load.current_location_source.as_deref()),
        ),
        (
            "Freshness",
            operator_text(load.current_location_freshness.as_deref()),
        ),
        (
            "Updated",
            format_optional_timestamp(load.current_location_at.as_deref()),
        ),
    ] {
        if value != "-" {
            context_rows.push((label.to_string(), value));
        }
    }

    if let Some(next_stop) = tracking_map_next_stop_context(load) {
        context_rows.push(("Next Stop".to_string(), next_stop));
    }
    let external_context = tracking_external_context_summary(load);
    if external_context != "None returned" {
        context_rows.push(("External Context".to_string(), external_context));
    }

    let current_point = tracking_map_current_point(load, permissions);
    let status = if service_unavailable {
        "Map unavailable"
    } else if !permissions.can_view_precise_location
        && tracking_has_current_coordinates(load)
        && current_location != "-"
    {
        "Precise location restricted"
    } else if current_point.is_some() {
        "Map ready"
    } else {
        "No map data returned"
    };

    Some(TrackingMapPanelModel {
        status,
        current_point,
        route_context,
        context_rows,
    })
}

fn tracking_map_current_point(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Option<TrackingMapPoint> {
    if !permissions.can_view_precise_location {
        return None;
    }

    let latitude =
        tracking_valid_map_coordinate(load.current_location_latitude.as_deref(), -90.0, 90.0)?;
    let longitude =
        tracking_valid_map_coordinate(load.current_location_longitude.as_deref(), -180.0, 180.0)?;
    let detail = [
        normalized_timeline_detail(load.current_location.as_deref()),
        normalized_timeline_detail(load.current_location_source.as_deref()),
        {
            let timestamp = format_optional_timestamp(load.current_location_at.as_deref());
            (timestamp != "-").then_some(timestamp)
        },
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" | ");

    Some(TrackingMapPoint {
        label: "Current".to_string(),
        latitude,
        longitude,
        detail: if detail.is_empty() {
            "Current location".to_string()
        } else {
            detail
        },
    })
}

fn tracking_valid_map_coordinate(value: Option<&str>, min: f64, max: f64) -> Option<String> {
    let value = normalized_timeline_detail(value)?;
    let parsed = value.parse::<f64>().ok()?;
    (min..=max).contains(&parsed).then_some(value)
}

fn tracking_has_current_coordinates(load: &TrackingLoadRecord) -> bool {
    normalized_timeline_detail(load.current_location_latitude.as_deref()).is_some()
        && normalized_timeline_detail(load.current_location_longitude.as_deref()).is_some()
}

fn tracking_map_service_unavailable(value: Option<&str>) -> bool {
    matches!(
        value
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase()
            .as_str(),
        "unavailable" | "failed" | "offline" | "provider_unavailable" | "service_unavailable"
    )
}

fn tracking_map_route_context(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Vec<String> {
    let current_location = tracking_location_display_for_permissions(load, permissions);
    let route = [
        normalized_timeline_detail(load.origin.as_deref()),
        normalized_timeline_detail(Some(current_location.as_str())),
        normalized_timeline_detail(load.destination.as_deref()),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();

    if route.len() >= 2 {
        vec![route.join(" -> ")]
    } else {
        Vec::new()
    }
}

fn tracking_map_next_stop_context(load: &TrackingLoadRecord) -> Option<String> {
    let mut stops = load.tracking_stops.clone();
    stops.sort_by_key(|stop| stop.stop_sequence);

    stops.into_iter().find_map(|stop| {
        let arrival = stop.arrival_status.unwrap_or_default().to_ascii_lowercase();
        let departure = stop
            .departure_status
            .unwrap_or_default()
            .to_ascii_lowercase();
        let completed = matches!(arrival.as_str(), "arrived" | "complete" | "completed")
            && matches!(departure.as_str(), "departed" | "complete" | "completed");
        if completed {
            return None;
        }

        let location = operator_text(stop.location.as_deref());
        Some(format!(
            "Stop {} {}",
            stop.stop_sequence,
            if location == "-" {
                "pending".to_string()
            } else {
                location
            }
        ))
    })
}

fn tracking_operator_label(value: &str) -> String {
    let normalized = value
        .replace(['_', '-'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase();

    let mut chars = normalized.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
        None => String::new(),
    }
}

fn normalized_timeline_detail(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn tracking_appointment_detail_rows(load: &TrackingLoadRecord) -> Vec<(String, String)> {
    let mut rows = vec![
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
    .collect::<Vec<_>>();

    if let Ok(impacts) = tracking_facility_rule_impacts(load) {
        rows.extend(impacts.into_iter().map(|impact| {
            (
                "Facility rule".to_string(),
                format!(
                    "{} | {} | {} | {} | {} | {}",
                    impact.facility,
                    tracking_facility_rule_state_label(impact.eta_risk_state),
                    impact.eta_impact,
                    impact.appointment_impact,
                    impact.detention_impact,
                    impact.yard_procedure
                ),
            )
        }));
    }

    rows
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

fn tracking_facility_rule_impacts(
    load: &TrackingLoadRecord,
) -> Result<Vec<TrackingFacilityRuleImpact>, String> {
    load.facility_appointment_rules
        .iter()
        .map(|rule| tracking_facility_rule_impact(load, rule))
        .collect()
}

fn tracking_facility_rule_impact(
    load: &TrackingLoadRecord,
    rule: &TrackingFacilityAppointmentRule,
) -> Result<TrackingFacilityRuleImpact, String> {
    let timezone = normalized_timeline_detail(rule.timezone.as_deref())
        .or_else(|| normalized_timeline_detail(load.appointment_timezone.as_deref()))
        .unwrap_or_else(|| "UTC".to_string());
    let timezone_id = tracking_parse_timezone(&timezone)?;
    let stop_type = normalized_timeline_detail(rule.stop_type.as_deref())
        .unwrap_or_else(|| "delivery".to_string())
        .to_ascii_lowercase();
    let facility = normalized_timeline_detail(rule.facility_name.as_deref())
        .or_else(|| tracking_facility_rule_stop_location(load, &stop_type))
        .or_else(|| normalized_timeline_detail(rule.facility_id.as_deref()))
        .unwrap_or_else(|| "Facility".to_string());

    let now = tracking_parse_local_or_rfc3339(
        &load.updated_at,
        normalized_timeline_detail(load.system_timezone.as_deref()).as_deref(),
        "invalid_tracking_now",
    )?
    .with_timezone(&timezone_id);
    let appointment_start = tracking_facility_rule_appointment_start(load, &stop_type, &timezone)?;
    let appointment_end = tracking_facility_rule_appointment_end(load, &stop_type, &timezone)?;
    let eta =
        tracking_optional_local_or_rfc3339(load.eta.as_deref(), Some(&timezone), "invalid_eta")?
            .map(|eta| eta.with_timezone(&timezone_id));

    let mut risk_state = "clear";
    let mut eta_impact = "ETA is inside facility rules".to_string();
    let saved_view_id = if stop_type.contains("pickup") {
        Some("late_pickup")
    } else {
        Some("late_delivery")
    };

    if let Some(appointment_start) = appointment_start {
        if tracking_facility_rule_date_closed(rule, appointment_start.date_naive()) {
            risk_state = "risk";
            eta_impact = if rule
                .holiday_dates
                .iter()
                .any(|date| date.trim() == appointment_start.date_naive().to_string())
            {
                "Appointment falls on a facility holiday".to_string()
            } else {
                "Appointment falls on a facility closed weekend".to_string()
            };
        }
    }

    if risk_state == "clear" {
        if let (Some(eta), Some(cutoff)) = (eta, tracking_facility_rule_cutoff(rule)?) {
            if eta.time() > cutoff {
                risk_state = "risk";
                eta_impact = format!(
                    "ETA is after the facility cutoff {}",
                    cutoff.format("%H:%M")
                );
            }
        }
    }

    if risk_state == "clear" {
        if let (Some(eta), Some(appointment_end)) = (eta, appointment_end) {
            let grace_minutes = rule.appointment_grace_minutes.unwrap_or(0).max(0);
            if eta > appointment_end + chrono::Duration::minutes(grace_minutes) {
                risk_state = "risk";
                eta_impact = if grace_minutes > 0 {
                    format!("ETA is after appointment grace period {grace_minutes}m")
                } else {
                    "ETA is after the appointment window".to_string()
                };
            } else if grace_minutes > 0 {
                eta_impact = format!("ETA respects appointment grace period {grace_minutes}m");
            }
        }
    }

    let appointment_impact =
        tracking_facility_rule_check_in_impact(rule, appointment_start, now, risk_state);
    if appointment_impact.contains("past due") || appointment_impact.contains("due before") {
        risk_state = "risk";
    }

    Ok(TrackingFacilityRuleImpact {
        facility,
        stop_type,
        timezone,
        eta_risk_state: risk_state,
        eta_impact,
        appointment_impact,
        detention_impact: format!(
            "Free time {}m, grace {}m",
            rule.detention_free_minutes.unwrap_or(120).max(0),
            rule.detention_grace_minutes.unwrap_or(30).max(0)
        ),
        yard_procedure: normalized_timeline_detail(rule.yard_procedure.as_deref())
            .unwrap_or_else(|| "No yard procedure provided".to_string()),
        saved_view_id: if risk_state == "risk" {
            saved_view_id
        } else {
            None
        },
    })
}

fn tracking_facility_rule_stop_location(
    load: &TrackingLoadRecord,
    stop_type: &str,
) -> Option<String> {
    load.tracking_stops
        .iter()
        .find(|stop| tracking_token_matches(stop.stop_type.as_deref(), &[stop_type]))
        .and_then(|stop| normalized_timeline_detail(stop.location.as_deref()))
}

fn tracking_facility_rule_appointment_start(
    load: &TrackingLoadRecord,
    stop_type: &str,
    timezone: &str,
) -> Result<Option<chrono::DateTime<chrono::FixedOffset>>, String> {
    let stop_value = load
        .tracking_stops
        .iter()
        .find(|stop| tracking_token_matches(stop.stop_type.as_deref(), &[stop_type]))
        .and_then(|stop| stop.appointment_start.as_deref());
    let load_value = if stop_type.contains("pickup") {
        load.pickup_window_start
            .as_deref()
            .or(load.pickup_at.as_deref())
    } else {
        load.delivery_window_start
            .as_deref()
            .or(load.delivery_at.as_deref())
    };
    tracking_optional_local_or_rfc3339(
        stop_value.or(load_value),
        Some(timezone),
        "invalid_facility_appointment_start",
    )
}

fn tracking_facility_rule_appointment_end(
    load: &TrackingLoadRecord,
    stop_type: &str,
    timezone: &str,
) -> Result<Option<chrono::DateTime<chrono::FixedOffset>>, String> {
    let stop_value = load
        .tracking_stops
        .iter()
        .find(|stop| tracking_token_matches(stop.stop_type.as_deref(), &[stop_type]))
        .and_then(|stop| stop.appointment_end.as_deref());
    let load_value = if stop_type.contains("pickup") {
        load.pickup_window_end
            .as_deref()
            .or(load.pickup_at.as_deref())
    } else {
        load.delivery_window_end
            .as_deref()
            .or(load.delivery_at.as_deref())
    };
    tracking_optional_local_or_rfc3339(
        stop_value.or(load_value),
        Some(timezone),
        "invalid_facility_appointment_end",
    )
}

fn tracking_facility_rule_cutoff(
    rule: &TrackingFacilityAppointmentRule,
) -> Result<Option<NaiveTime>, String> {
    let Some(value) = normalized_timeline_detail(rule.cutoff_time_local.as_deref()) else {
        return Ok(None);
    };
    NaiveTime::parse_from_str(&value, "%H:%M")
        .or_else(|_| NaiveTime::parse_from_str(&value, "%H:%M:%S"))
        .map(Some)
        .map_err(|_| "invalid_facility_cutoff".to_string())
}

fn tracking_facility_rule_date_closed(
    rule: &TrackingFacilityAppointmentRule,
    date: NaiveDate,
) -> bool {
    if rule
        .holiday_dates
        .iter()
        .any(|holiday| holiday.trim() == date.to_string())
    {
        return true;
    }

    tracking_token_matches(rule.weekend_behavior.as_deref(), &["closed", "no_service"])
        && matches!(date.weekday(), chrono::Weekday::Sat | chrono::Weekday::Sun)
}

fn tracking_facility_rule_check_in_impact(
    rule: &TrackingFacilityAppointmentRule,
    appointment_start: Option<chrono::DateTime<chrono::FixedOffset>>,
    now: chrono::DateTime<Tz>,
    current_risk_state: &'static str,
) -> String {
    let Some(minutes) = rule.check_in_minutes_before.map(|value| value.max(0)) else {
        return "No check-in rule".to_string();
    };
    let Some(appointment_start) = appointment_start else {
        return format!("Check-in required {minutes}m before appointment");
    };
    let timezone = now.timezone();
    let appointment_start = appointment_start.with_timezone(&timezone);
    let due_at = appointment_start - chrono::Duration::minutes(minutes);
    if now >= appointment_start {
        format!("Check-in is past due, required {minutes}m before appointment")
    } else if now >= due_at || current_risk_state == "risk" {
        "Check-in is due before appointment".to_string()
    } else {
        format!("Check-in required {minutes}m before appointment")
    }
}

fn tracking_facility_rule_state_label(state: &str) -> &'static str {
    match state {
        "risk" => "Risk",
        "watch" => "Watch",
        _ => "Clear",
    }
}

fn tracking_current_location_rows(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Vec<(String, String)> {
    vec![
        (
            "Location".to_string(),
            tracking_location_display_for_permissions(load, permissions),
        ),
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

fn tracking_feature_degradation_policy(
    load: &TrackingLoadRecord,
) -> Vec<TrackingFeatureDegradation> {
    let _policy = "Keep unaffected tracking workflows usable";
    let mut states = Vec::new();

    if tracking_dependency_unavailable(load.location_service_state.as_deref())
        || tracking_dependency_unavailable(load.gps_status.as_deref())
    {
        states.push(TrackingFeatureDegradation {
            dependency: "GPS provider",
            machine_state: "gps_provider_unavailable",
            operator_state: "GPS provider unavailable",
            unavailable_section: "GPS",
            retry_label: "Retry GPS",
            keeps_usable: &[
                "list",
                "detail",
                "check calls",
                "ETA",
                "customer updates",
                "export",
            ],
        });
    }

    if tracking_dependency_unavailable(load.current_location_freshness.as_deref())
        || tracking_dependency_unavailable(load.current_location_confidence.as_deref())
        || load
            .current_location_latitude
            .as_deref()
            .unwrap_or("")
            .trim()
            == "-"
        || load
            .current_location_longitude
            .as_deref()
            .unwrap_or("")
            .trim()
            == "-"
    {
        states.push(TrackingFeatureDegradation {
            dependency: "Map service",
            machine_state: "map_service_unavailable",
            operator_state: "Map unavailable",
            unavailable_section: "Map",
            retry_label: "Retry map",
            keeps_usable: &[
                "list",
                "detail",
                "events",
                "check calls",
                "customer updates",
                "export",
            ],
        });
    }

    if tracking_dependency_unavailable(load.customer_update_state.as_deref())
        || load.integration_failures.iter().any(|failure| {
            failure
                .failure_type
                .to_ascii_lowercase()
                .contains("customer")
        })
    {
        states.push(TrackingFeatureDegradation {
            dependency: "Customer update delivery",
            machine_state: "customer_update_delivery_unavailable",
            operator_state: "Customer update delivery unavailable",
            unavailable_section: "Customer updates",
            retry_label: "Retry customer update",
            keeps_usable: &["list", "detail", "GPS", "map", "check calls", "export"],
        });
    }

    states
}

fn tracking_degradation_rows(load: &TrackingLoadRecord) -> Vec<(String, String)> {
    let states = tracking_feature_degradation_policy(load);
    if states.is_empty() {
        return vec![("State".to_string(), "Normal".to_string())];
    }

    states
        .into_iter()
        .map(|state| {
            (
                state.dependency.to_string(),
                format!(
                    "{} | {} | {}",
                    state.operator_state,
                    state.retry_label,
                    state.keeps_usable.join(", ")
                ),
            )
        })
        .collect()
}

fn tracking_data_freshness_banner(
    loads: &[TrackingLoadRecord],
) -> Option<TrackingDataFreshnessBannerModel> {
    let mut rows = BTreeMap::new();
    for health in loads
        .iter()
        .flat_map(|load| load.tracking_source_health.iter())
    {
        let source_key = tracking_source_freshness_key(&health.source)?;
        if !tracking_source_freshness_degraded(&health.state) {
            continue;
        }
        let row = TrackingDataFreshnessBannerRow {
            source_key: source_key.to_string(),
            source_label: tracking_source_freshness_source_label(source_key).to_string(),
            state_label: tracking_source_freshness_state_label(&health.state),
            last_success: format_optional_timestamp(health.last_success_at.as_deref()),
            detail: normalized_timeline_detail(health.detail.as_deref())
                .unwrap_or_else(|| "No additional detail returned".to_string()),
        };
        rows.entry(source_key.to_string()).or_insert(row);
    }

    if rows.is_empty() {
        return None;
    }

    let rows = tracking_source_freshness_order()
        .iter()
        .filter_map(|source| rows.remove(*source))
        .collect::<Vec<_>>();
    let count = rows.len();
    let noun = if count == 1 { "source" } else { "sources" };

    Some(TrackingDataFreshnessBannerModel {
        title: "Tracking data delayed",
        detail: format!(
            "{count} {noun} need attention. Existing tracking records remain available."
        ),
        severity_class: "tracking-freshness-banner-warning",
        rows,
    })
}

fn tracking_data_freshness_banner_view(model: TrackingDataFreshnessBannerModel) -> impl IntoView {
    view! {
        <section
            class=format!("tracking-freshness-banner {}", model.severity_class)
            role="status"
            aria-label="Tracking data freshness"
        >
            <div>
                <strong>{model.title}</strong>
                <span>{model.detail}</span>
            </div>
            <dl>
                {model.rows.into_iter().map(|row| view! {
                    <div class="tracking-freshness-row">
                        <dt>{row.source_label}</dt>
                        <dd>{format!("{} | Last successful update {} | {}", row.state_label, row.last_success, row.detail)}</dd>
                    </div>
                }).collect_view()}
            </dl>
        </section>
    }
}

fn tracking_source_freshness_key(value: &str) -> Option<&'static str> {
    match tracking_policy_token(value).as_str() {
        "gps" | "gps_provider" | "eld" | "telematics" => Some("gps"),
        "webhook" | "provider_webhook" | "inbound_webhook" => Some("webhook"),
        "edi" | "edi_214" | "edi_tracking" => Some("edi"),
        "stloads" | "stloads_sync" | "loadboard" => Some("stloads"),
        "carrier_portal" | "carrier_tracking_portal" | "portal" => Some("carrier_portal"),
        "database_sync" | "database" | "postgres" | "replica" => Some("database_sync"),
        _ => None,
    }
}

fn tracking_source_freshness_order() -> &'static [&'static str] {
    &[
        "gps",
        "webhook",
        "edi",
        "stloads",
        "carrier_portal",
        "database_sync",
    ]
}

fn tracking_source_freshness_source_label(value: &str) -> &'static str {
    match value {
        "gps" => "GPS",
        "webhook" => "Webhook",
        "edi" => "EDI",
        "stloads" => "STLoads",
        "carrier_portal" => "Carrier portal",
        "database_sync" => "Database sync",
        _ => "Source",
    }
}

fn tracking_source_freshness_degraded(value: &str) -> bool {
    let value = tracking_policy_token(value);
    matches!(
        value.as_str(),
        "degraded"
            | "stale"
            | "delayed"
            | "failed"
            | "offline"
            | "out_of_sync"
            | "provider_unavailable"
            | "unavailable"
    )
}

fn tracking_source_freshness_state_label(value: &str) -> String {
    match tracking_policy_token(value).as_str() {
        "degraded" => "Degraded".to_string(),
        "stale" => "Stale".to_string(),
        "delayed" => "Delayed".to_string(),
        "failed" => "Failed".to_string(),
        "offline" => "Offline".to_string(),
        "out_of_sync" => "Review mismatch".to_string(),
        "provider_unavailable" | "unavailable" => "Unavailable".to_string(),
        _ => tracking_operator_label(value),
    }
}

fn tracking_dependency_unavailable(value: Option<&str>) -> bool {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return false;
    };
    let normalized = value.to_ascii_lowercase();
    normalized.contains("unavailable")
        || normalized.contains("provider failed")
        || normalized.contains("provider failure")
        || normalized.contains("delivery failed")
        || normalized.contains("failed")
        || normalized.contains("offline")
}

fn tracking_location_display(load: &TrackingLoadRecord) -> String {
    tracking_safe_location_label(load).unwrap_or_else(|| {
        normalized_timeline_detail(load.current_location.as_deref())
            .unwrap_or_else(|| "Missing".to_string())
    })
}

fn tracking_location_display_for_permissions(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> String {
    if permissions.can_view_precise_location {
        return tracking_location_display(load);
    }

    if let Some(label) = tracking_safe_location_label(load) {
        return label;
    }

    if tracking_location_text_contains_precise_coordinates(load) {
        "Restricted".to_string()
    } else {
        normalized_timeline_detail(load.current_location.as_deref())
            .unwrap_or_else(|| "Missing".to_string())
    }
}

fn tracking_safe_location_label(load: &TrackingLoadRecord) -> Option<String> {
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
}

fn tracking_location_text_contains_precise_coordinates(load: &TrackingLoadRecord) -> bool {
    let location = load
        .current_location
        .as_deref()
        .unwrap_or_default()
        .replace(' ', "");
    if location.is_empty() {
        return false;
    }

    let latitude = normalized_timeline_detail(load.current_location_latitude.as_deref())
        .map(|value| value.replace(' ', ""));
    let longitude = normalized_timeline_detail(load.current_location_longitude.as_deref())
        .map(|value| value.replace(' ', ""));

    match (latitude, longitude) {
        (Some(latitude), Some(longitude)) => {
            location.contains(&latitude) || location.contains(&longitude)
        }
        (Some(latitude), None) => location.contains(&latitude),
        (None, Some(longitude)) => location.contains(&longitude),
        (None, None) => false,
    }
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

fn tracking_source_visibility(load: &TrackingLoadRecord) -> TrackingSourceVisibility {
    let label = tracking_source_label(load.current_location_source.as_deref());
    let freshness = tracking_source_freshness_label(load.current_location_freshness.as_deref());
    let trust_level = tracking_source_trust_level(
        load.current_location_source.as_deref(),
        load.current_location_freshness.as_deref(),
        load.current_location_confidence.as_deref(),
    );
    let updated = format_optional_timestamp(load.current_location_at.as_deref());
    let mut detail_parts = vec![format!("{freshness} | {trust_level}")];
    if updated != "-" {
        detail_parts.push(format!("updated {updated}"));
    }
    if let Some(confidence) =
        normalized_timeline_detail(load.current_location_confidence.as_deref())
    {
        detail_parts.push(format!(
            "confidence {}",
            tracking_source_freshness_label(Some(&confidence))
        ));
    }

    TrackingSourceVisibility {
        label,
        freshness,
        trust_level,
        detail: detail_parts.join(" | "),
        history: tracking_source_history_rows(load),
    }
}

fn tracking_source_history_rows(load: &TrackingLoadRecord) -> Vec<TrackingSourceHistoryRow> {
    let mut rows = Vec::new();

    for ping in &load.gps_pings {
        let timestamp = format_optional_timestamp(Some(&ping.timestamp));
        if timestamp == "-" {
            continue;
        }
        let source = tracking_source_label(ping.source.as_deref());
        let mut parts = vec![source.clone()];
        for value in [
            ping.freshness.as_deref(),
            ping.status.as_deref(),
            ping.movement_state.as_deref(),
        ] {
            if let Some(value) = normalized_timeline_detail(value) {
                parts.push(tracking_source_freshness_label(Some(&value)));
            }
        }
        if let Some(audit_id) = normalized_timeline_detail(ping.audit_id.as_deref()) {
            parts.push(format!("Audit {audit_id}"));
        }
        rows.push(TrackingSourceHistoryRow {
            label: timestamp,
            detail: parts.join(" | "),
            conflict: false,
        });
    }

    for call in &load.check_calls {
        let timestamp = format_optional_timestamp(Some(&call.timestamp));
        if timestamp == "-" {
            continue;
        }
        let source = tracking_source_label(call.source.as_deref().or(Some("manual_check_call")));
        let mut parts = vec![source];
        for value in [
            call.contact_method.as_deref(),
            call.contact_result.as_deref(),
            call.location.as_deref(),
        ] {
            if let Some(value) = normalized_timeline_detail(value) {
                parts.push(tracking_operator_label(&value));
            }
        }
        if let Some(audit_id) = normalized_timeline_detail(call.audit_id.as_deref()) {
            parts.push(format!("Audit {audit_id}"));
        }
        rows.push(TrackingSourceHistoryRow {
            label: timestamp,
            detail: parts.join(" | "),
            conflict: false,
        });
    }

    for event in &load.route_timeline {
        let timestamp = format_optional_timestamp(Some(&event.timestamp));
        if timestamp == "-" {
            continue;
        }
        let mut parts = vec![tracking_source_label(event.source.as_deref())];
        for value in [
            Some(event.label.as_str()),
            event.location.as_deref(),
            event.actor.as_deref(),
        ] {
            if let Some(value) = normalized_timeline_detail(value) {
                parts.push(tracking_operator_label(&value));
            }
        }
        rows.push(TrackingSourceHistoryRow {
            label: timestamp,
            detail: parts.join(" | "),
            conflict: false,
        });
    }

    for event in &load.tracking_audit_events {
        let conflict = tracking_source_audit_conflict(event);
        if !conflict {
            continue;
        }
        let timestamp = format_optional_timestamp(Some(&event.timestamp));
        if timestamp == "-" {
            continue;
        }
        let mut parts = vec![
            "Conflict preserved".to_string(),
            tracking_source_label(event.source.as_deref()),
        ];
        for value in [
            event.summary.as_deref(),
            event.reason.as_deref(),
            event.original_value.as_deref(),
            event.corrected_value.as_deref(),
        ] {
            if let Some(value) = normalized_timeline_detail(value) {
                parts.push(tracking_operator_label(&value));
            }
        }
        rows.push(TrackingSourceHistoryRow {
            label: timestamp,
            detail: parts.join(" | "),
            conflict,
        });
    }

    rows.sort_by(|left, right| {
        right
            .label
            .cmp(&left.label)
            .then_with(|| right.detail.cmp(&left.detail))
    });
    rows
}

fn tracking_source_label(value: Option<&str>) -> String {
    match value
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase()
        .replace('-', "_")
        .as_str()
    {
        "gps" | "provider_gps" | "gps_provider" | "eld" | "telematics" => "GPS / ELD".to_string(),
        "driver_mobile" | "driver_app" => "Driver mobile".to_string(),
        "carrier_portal" => "Carrier portal".to_string(),
        "manual" | "phone" | "email" | "operator" | "manual_check_call" => {
            "Manual check call".to_string()
        }
        "edi" | "edi_214" => "EDI 214".to_string(),
        "provider_webhook" | "webhook" | "api" | "stloads" => "Webhook / API".to_string(),
        "geofence" | "verified_geofence" => "Geofence".to_string(),
        "customer_update" => "Customer update".to_string(),
        "weather" | "traffic" | "road_closure" | "external_context" => {
            "External context".to_string()
        }
        "supervisor_override" | "correction" | "override" => "Supervisor override".to_string(),
        other if !other.is_empty() => tracking_operator_label(other),
        _ => "-".to_string(),
    }
}

fn tracking_source_freshness_label(value: Option<&str>) -> String {
    normalized_timeline_detail(value)
        .map(|value| tracking_operator_label(&value))
        .unwrap_or_else(|| "-".to_string())
}

fn tracking_source_trust_level(
    source: Option<&str>,
    freshness: Option<&str>,
    confidence: Option<&str>,
) -> String {
    let source = source.unwrap_or_default().trim().to_ascii_lowercase();
    let freshness = freshness.unwrap_or_default().trim().to_ascii_lowercase();
    let confidence = confidence.unwrap_or_default().trim().to_ascii_lowercase();
    let stale = freshness.contains("stale")
        || freshness.contains("expired")
        || freshness.contains("offline")
        || freshness.contains("failed");
    if stale {
        return "Low trust".to_string();
    }
    if confidence.contains("low") || confidence.contains("review") {
        return "Review".to_string();
    }
    if confidence.contains("high")
        || matches!(
            source.as_str(),
            "gps" | "provider_gps" | "gps_provider" | "eld" | "telematics" | "geofence"
        )
    {
        return "High trust".to_string();
    }
    if matches!(
        source.as_str(),
        "driver_mobile" | "carrier_portal" | "edi" | "edi_214" | "provider_webhook" | "webhook"
    ) {
        return "Medium trust".to_string();
    }
    if source.is_empty() && confidence.is_empty() {
        "-".to_string()
    } else {
        "Review".to_string()
    }
}

fn tracking_source_audit_conflict(event: &TrackingAuditEvent) -> bool {
    [
        event.operation.as_deref(),
        event.summary.as_deref(),
        event.reason.as_deref(),
    ]
    .into_iter()
    .flatten()
    .map(str::to_ascii_lowercase)
    .any(|value| {
        value.contains("conflict")
            || value.contains("lower_priority")
            || value.contains("conflicting_source")
            || value.contains("preserved")
    })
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

fn tracking_customer_requirement_rows(
    load: &TrackingLoadRecord,
) -> Vec<TrackingCustomerRequirementRow> {
    let mut rows = load
        .tracking_customer_requirements
        .iter()
        .filter_map(|requirement| tracking_customer_requirement_row(load, requirement))
        .collect::<Vec<_>>();
    rows.sort_by(|left, right| {
        tracking_sla_state_rank(&left.state)
            .cmp(&tracking_sla_state_rank(&right.state))
            .then_with(|| left.label.cmp(&right.label))
    });
    rows
}

fn tracking_customer_requirement_row(
    load: &TrackingLoadRecord,
    requirement: &TrackingCustomerTrackingRequirement,
) -> Option<TrackingCustomerRequirementRow> {
    let key = tracking_policy_token(&requirement.requirement_key);
    if key.is_empty() {
        return None;
    }
    let label = normalized_timeline_detail(requirement.label.as_deref())
        .unwrap_or_else(|| tracking_customer_requirement_label(&key));
    let state = tracking_customer_requirement_state(load, requirement);
    let mut parts = Vec::new();

    if let Some(interval) = requirement.interval_minutes.filter(|value| *value > 0) {
        parts.push(format!("Every {}", tracking_elapsed_label(interval)));
    }
    if let Some(last) = normalized_timeline_detail(requirement.last_completed_at.as_deref()) {
        parts.push(format!("Last {}", format_optional_timestamp(Some(&last))));
    }
    if let Some(due) = normalized_timeline_detail(requirement.due_at.as_deref()) {
        parts.push(format!("Due {}", format_optional_timestamp(Some(&due))));
    }
    if !requirement.applies_to.is_empty() {
        parts.push(format!(
            "Applies {}",
            requirement
                .applies_to
                .iter()
                .map(|value| tracking_customer_requirement_scope_label(value))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if let Some(owner) = normalized_timeline_detail(requirement.escalation_owner.as_deref()) {
        parts.push(format!("Escalate {owner}"));
    }
    if requirement.customer_visible.unwrap_or(false) {
        parts.push("Customer visible".to_string());
    }
    if requirement.closeout_blocking {
        parts.push("Blocks closeout".to_string());
    }

    Some(TrackingCustomerRequirementRow {
        key,
        label,
        state: state.to_string(),
        detail: if parts.is_empty() {
            "Customer rule active".to_string()
        } else {
            parts.join(" | ")
        },
        alert: matches!(state, "overdue" | "required"),
    })
}

fn tracking_customer_requirement_state(
    load: &TrackingLoadRecord,
    requirement: &TrackingCustomerTrackingRequirement,
) -> &'static str {
    if let Some(state) = requirement
        .state
        .as_deref()
        .map(tracking_policy_token)
        .filter(|state| !state.is_empty())
    {
        return match state.as_str() {
            "overdue" => "overdue",
            "due_soon" => "due_soon",
            "current" | "complete" | "completed" | "met" | "waived" => "current",
            "required" | "missing" | "not_sent" | "not_received" => "required",
            _ => {
                if requirement.required {
                    "required"
                } else {
                    "current"
                }
            }
        };
    }

    let Some(due_at) = normalized_timeline_detail(requirement.due_at.as_deref()) else {
        return if requirement.required {
            "required"
        } else {
            "current"
        };
    };
    let Ok(due_at) = tracking_parse_policy_timestamp(&due_at, "invalid_customer_requirement_due")
    else {
        return if requirement.required {
            "required"
        } else {
            "current"
        };
    };
    let Ok(now) = tracking_parse_policy_timestamp(&load.updated_at, "invalid_tracking_now") else {
        return if requirement.required {
            "required"
        } else {
            "current"
        };
    };
    tracking_sla_state(
        (due_at - now).num_minutes(),
        requirement.due_soon_minutes.unwrap_or(30).max(0),
    )
}

fn tracking_customer_requirement_label(key: &str) -> String {
    match key {
        "check_call_frequency" => "Check call frequency".to_string(),
        "milestone_updates" => "Milestone updates".to_string(),
        "temperature_logs" => "Temperature logs".to_string(),
        "pod_timing" => "POD timing".to_string(),
        "escalation_behavior" => "Escalation behavior".to_string(),
        "customer_notification_timing" => "Customer notification timing".to_string(),
        _ => tracking_operator_label(key),
    }
}

fn tracking_customer_requirement_scope_label(value: &str) -> String {
    match tracking_policy_token(value).as_str() {
        "pod" => "POD".to_string(),
        "eta" => "ETA".to_string(),
        "gps" => "GPS".to_string(),
        "sla" => "SLA".to_string(),
        "edi" => "EDI".to_string(),
        "api" => "API".to_string(),
        "ltl" => "LTL".to_string(),
        "check_call" => "Check call".to_string(),
        "saved_view" => "Saved view".to_string(),
        "customer_update" => "Customer update".to_string(),
        "temperature" => "Temperature".to_string(),
        "milestone" => "Milestone".to_string(),
        "closeout" => "Closeout".to_string(),
        "escalation" => "Escalation".to_string(),
        normalized => tracking_operator_label(normalized),
    }
}

fn tracking_customer_requirements_saved_view_route() -> &'static str {
    TRACKING_BUILT_IN_VIEWS
        .iter()
        .find(|view| view.id == "customer_requirements")
        .map(|view| view.query)
        .unwrap_or(
            "tracking_state=customer_requirements&archive_scope=active&sort=updated_desc&limit=50",
        )
}

fn tracking_carrier_requirement_rows(
    load: &TrackingLoadRecord,
) -> Vec<TrackingCarrierRequirementRow> {
    load.tracking_carrier_requirements
        .iter()
        .filter(|requirement| requirement.active.unwrap_or(true))
        .map(|requirement| tracking_carrier_requirement_row(load, requirement))
        .collect()
}

fn tracking_carrier_requirement_row(
    load: &TrackingLoadRecord,
    requirement: &TrackingCarrierTrackingRequirement,
) -> TrackingCarrierRequirementRow {
    let expected_source_missing = tracking_carrier_expected_source_missing(load, requirement);
    let mut parts = Vec::new();
    if !requirement.preferred_methods.is_empty() {
        parts.push(format!(
            "Preferred {}",
            tracking_carrier_method_list(&requirement.preferred_methods)
        ));
    }
    if !requirement.allowed_methods.is_empty() {
        parts.push(format!(
            "Allowed {}",
            tracking_carrier_method_list(&requirement.allowed_methods)
        ));
    }
    if !requirement.restricted_methods.is_empty() {
        parts.push(format!(
            "Restricted {}",
            tracking_carrier_method_list(&requirement.restricted_methods)
        ));
    }
    if !requirement.expected_sources.is_empty() {
        parts.push(format!(
            "Expected sources {}",
            tracking_carrier_method_list(&requirement.expected_sources)
        ));
    }
    if expected_source_missing {
        parts.push("Expected source missing".to_string());
    }
    if requirement.requires_reason_for_manual {
        parts.push("Manual update requires reason".to_string());
    }
    if let Some(owner) = normalized_timeline_detail(requirement.escalation_owner.as_deref()) {
        parts.push(format!("Escalate {owner}"));
    }

    TrackingCarrierRequirementRow {
        carrier: normalized_timeline_detail(requirement.carrier.as_deref())
            .or_else(|| normalized_timeline_detail(load.carrier.as_deref()))
            .unwrap_or_else(|| "Carrier".to_string()),
        state: if expected_source_missing {
            "source_missing".to_string()
        } else {
            "current".to_string()
        },
        detail: if parts.is_empty() {
            "Carrier rule active".to_string()
        } else {
            parts.join(" | ")
        },
        alert: expected_source_missing,
    }
}

fn tracking_carrier_method_list(values: &[String]) -> String {
    values
        .iter()
        .map(|value| tracking_carrier_method_label(value))
        .collect::<Vec<_>>()
        .join(", ")
}

fn tracking_carrier_method_label(value: &str) -> String {
    match tracking_carrier_method_token(value).as_str() {
        "manual_update" => "Manual update".to_string(),
        "portal_update" | "carrier_portal" | "portal" => "Carrier portal".to_string(),
        "eld" => "ELD".to_string(),
        "gps_provider" | "gps" => "GPS provider".to_string(),
        "driver_phone" | "phone" => "Driver phone".to_string(),
        "email" => "Email".to_string(),
        "edi" => "EDI".to_string(),
        "webhook" => "Webhook".to_string(),
        "sms" => "SMS".to_string(),
        token => tracking_operator_label(token),
    }
}

fn tracking_carrier_method_token(value: &str) -> String {
    match tracking_policy_token(value).as_str() {
        "manual" | "manual_update" | "manual_tracking" => "manual_update".to_string(),
        "portal" | "portal_update" | "carrier_portal" => "carrier_portal".to_string(),
        "driver_phone" | "phone" | "call" => "driver_phone".to_string(),
        "gps" | "gps_provider" | "provider_gps" => "gps_provider".to_string(),
        "eld" | "telematics" => "eld".to_string(),
        "email" => "email".to_string(),
        "edi" | "edi_214" => "edi".to_string(),
        "webhook" | "api" => "webhook".to_string(),
        "sms" | "text" => "sms".to_string(),
        token => token.to_string(),
    }
}

fn tracking_carrier_expected_source_missing(
    load: &TrackingLoadRecord,
    requirement: &TrackingCarrierTrackingRequirement,
) -> bool {
    if requirement.expected_sources.is_empty() {
        return false;
    }
    let current = load
        .current_location_source
        .as_deref()
        .map(tracking_carrier_method_token)
        .unwrap_or_default();
    !requirement
        .expected_sources
        .iter()
        .map(|source| tracking_carrier_method_token(source))
        .any(|source| source == current)
}

fn tracking_carrier_requirement_for_load(
    load: &TrackingLoadRecord,
) -> Option<&TrackingCarrierTrackingRequirement> {
    let carrier = tracking_policy_token(load.carrier.as_deref().unwrap_or(""));
    load.tracking_carrier_requirements
        .iter()
        .filter(|requirement| requirement.active.unwrap_or(true))
        .find(|requirement| {
            requirement
                .carrier
                .as_deref()
                .map(tracking_policy_token)
                .filter(|value| !value.is_empty())
                .map(|value| value == carrier)
                .unwrap_or(true)
        })
}

fn tracking_validate_carrier_update_method_for_load(
    load: &TrackingLoadRecord,
    channel: &str,
    reason: &str,
) -> Result<(), String> {
    let Some(requirement) = tracking_carrier_requirement_for_load(load) else {
        return Ok(());
    };
    let channel = tracking_carrier_method_token(channel);
    if requirement
        .restricted_methods
        .iter()
        .map(|method| tracking_carrier_method_token(method))
        .any(|method| method == channel)
    {
        return Err("carrier_tracking_method_restricted".to_string());
    }
    if !requirement.allowed_methods.is_empty()
        && !requirement
            .allowed_methods
            .iter()
            .map(|method| tracking_carrier_method_token(method))
            .any(|method| method == channel)
    {
        return Err("carrier_tracking_method_not_allowed".to_string());
    }
    if requirement.requires_reason_for_manual
        && channel == "manual_update"
        && normalized_timeline_detail(Some(reason)).is_none()
    {
        return Err("carrier_tracking_manual_reason_required".to_string());
    }
    Ok(())
}

fn tracking_note_rows(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Vec<TrackingNoteRow> {
    let mut notes = load.tracking_notes.clone();
    notes.sort_by(|left, right| {
        right
            .created_at
            .cmp(&left.created_at)
            .then_with(|| left.note_id.cmp(&right.note_id))
    });

    notes
        .into_iter()
        .filter_map(|note| tracking_note_row(load, note, permissions))
        .collect()
}

fn tracking_note_row(
    load: &TrackingLoadRecord,
    note: TrackingNote,
    permissions: TrackingCommandPermissions,
) -> Option<TrackingNoteRow> {
    let visibility = tracking_note_visibility(&note.visibility)?;
    let label = tracking_note_visibility_label(visibility).to_string();
    let body = normalized_timeline_detail(Some(&note.body))?;
    let mut parts = Vec::new();

    if visibility == "internal" && !permissions.can_view_customer_notes {
        parts.push("Internal note restricted".to_string());
    } else {
        parts.push(body);
        if let Some(author) = normalized_timeline_detail(note.author.as_deref()) {
            parts.push(format!("By {author}"));
        }
        parts.push(format!(
            "Created {}",
            format_optional_timestamp(Some(&note.created_at))
        ));
    }

    Some(TrackingNoteRow {
        label,
        visibility: visibility.to_string(),
        detail: parts.join(" | "),
        audit_route: normalized_timeline_detail(note.audit_id.as_deref()).map(|audit_id| {
            format!(
                "/loads/{}?section=audit&tracking_note={}",
                urlencoding::encode(&load.id),
                urlencoding::encode(&audit_id)
            )
        }),
    })
}

fn tracking_customer_visible_note_rows(load: &TrackingLoadRecord) -> Vec<String> {
    load.tracking_notes
        .iter()
        .filter(|note| tracking_note_visibility(&note.visibility) == Some("customer"))
        .filter_map(|note| normalized_timeline_detail(Some(&note.body)))
        .filter(|body| !tracking_text_contains_restricted_customer_content(body))
        .collect()
}

fn tracking_export_note_rows(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Vec<TrackingNoteRow> {
    tracking_note_rows(load, permissions)
        .into_iter()
        .filter(|row| row.visibility == "customer" || permissions.can_view_customer_notes)
        .collect()
}

fn tracking_customer_update_log_safe_text(load: &TrackingLoadRecord) -> String {
    tracking_customer_visible_note_rows(load).join(" | ")
}

fn tracking_note_visibility(value: &str) -> Option<&'static str> {
    match tracking_policy_token(value).as_str() {
        "customer" | "customer_visible" | "external" => Some("customer"),
        "internal" | "private" | "ops" => Some("internal"),
        _ => None,
    }
}

fn tracking_note_visibility_label(visibility: &str) -> &'static str {
    match visibility {
        "customer" => "Customer-visible note",
        "internal" => "Internal note",
        _ => "Tracking note",
    }
}

fn tracking_text_contains_restricted_customer_content(value: &str) -> bool {
    let value = value.to_ascii_lowercase();
    [
        "internal note",
        "driver phone",
        "rate",
        "cost",
        "pay",
        "margin",
        "private",
        "credential",
    ]
    .iter()
    .any(|needle| value.contains(needle))
}

fn tracking_customer_update_sla_detail(load: &TrackingLoadRecord) -> String {
    let policy = tracking_customer_update_sla_policy(load);
    let last_customer_update_at = tracking_latest_customer_update_timestamp(load);
    match tracking_customer_update_sla(&TrackingCustomerUpdateSlaInput {
        now: load.updated_at.clone(),
        last_customer_update_at,
        policy,
        customer_override: None,
    }) {
        Ok(result) => format!(
            "{} | Due {} | {}",
            tracking_location_signal(Some(result.state)),
            format_optional_timestamp(Some(&result.deadline)),
            result.reason
        ),
        Err(_) => "-".to_string(),
    }
}

fn tracking_customer_update_sla_policy(
    load: &TrackingLoadRecord,
) -> TrackingCustomerUpdateSlaPolicy {
    TrackingCustomerUpdateSlaPolicy {
        timezone: normalized_timeline_detail(load.customer_update_sla_timezone.as_deref())
            .or_else(|| normalized_timeline_detail(load.appointment_timezone.as_deref()))
            .unwrap_or_else(|| "Company timezone".to_string()),
        business_days: if load.customer_update_sla_business_days.is_empty() {
            vec![
                "monday".to_string(),
                "tuesday".to_string(),
                "wednesday".to_string(),
                "thursday".to_string(),
                "friday".to_string(),
            ]
        } else {
            load.customer_update_sla_business_days.clone()
        },
        business_start: normalized_timeline_detail(
            load.customer_update_sla_business_start.as_deref(),
        )
        .unwrap_or_else(|| "08:00".to_string()),
        business_end: normalized_timeline_detail(load.customer_update_sla_business_end.as_deref())
            .unwrap_or_else(|| "17:00".to_string()),
        holiday_dates: load.customer_update_sla_holiday_dates.clone(),
        interval_business_minutes: load.customer_update_sla_interval_minutes.unwrap_or(240),
        due_soon_minutes: load.customer_update_sla_due_soon_minutes.unwrap_or(60),
    }
}

fn tracking_latest_customer_update_timestamp(load: &TrackingLoadRecord) -> Option<String> {
    load.customer_updates
        .iter()
        .filter_map(|update| normalized_timeline_detail(Some(&update.timestamp)))
        .max()
}

fn tracking_customer_update_sla(
    input: &TrackingCustomerUpdateSlaInput,
) -> Result<TrackingCustomerUpdateSlaResult, String> {
    let now = tracking_parse_policy_timestamp(&input.now, "invalid_tracking_now")?;
    let mut policy = input.policy.clone();
    if let Some(override_policy) = &input.customer_override {
        policy.business_days = override_policy.business_days.clone();
        policy.business_start = override_policy.business_start.clone();
        policy.business_end = override_policy.business_end.clone();
        policy.interval_business_minutes = override_policy.interval_business_minutes;
    }

    tracking_validate_customer_update_sla_policy(&policy)?;

    let anchor = match input
        .last_customer_update_at
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(value) => tracking_parse_policy_timestamp(value, "invalid_customer_update_at")?,
        None => now,
    };
    let deadline =
        tracking_add_business_minutes(anchor, policy.interval_business_minutes, &policy)?;
    let minutes_until_due = (deadline - now).num_minutes();
    let state = if minutes_until_due < 0 {
        "overdue"
    } else if minutes_until_due <= policy.due_soon_minutes {
        "due_soon"
    } else {
        "current"
    };
    let reason = match state {
        "overdue" => "Business deadline is overdue",
        "due_soon" => "Business deadline is approaching",
        _ => "Business deadline is current",
    }
    .to_string();

    Ok(TrackingCustomerUpdateSlaResult {
        state,
        deadline: tracking_policy_timestamp_string(deadline),
        minutes_until_due,
        reason,
    })
}

fn tracking_sla_timer_rows(load: &TrackingLoadRecord) -> Result<Vec<TrackingSlaTimerRow>, String> {
    let now = tracking_parse_policy_timestamp(&load.updated_at, "invalid_tracking_now")?;
    let mut rows = Vec::new();

    for timer in &load.tracking_sla_timers {
        if normalized_timeline_detail(timer.resolved_at.as_deref()).is_some() {
            continue;
        }
        rows.push(tracking_sla_timer_row_from_config(timer, now)?);
    }

    if !tracking_terminal_status(&load.status) {
        if let Ok(customer_row) = tracking_customer_update_sla_timer_row(load) {
            rows.push(customer_row);
        }
        for requirement in &load.tracking_customer_requirements {
            if let Some(row) = tracking_customer_requirement_sla_timer_row(load, requirement) {
                rows.push(row);
            }
        }
    }

    rows.sort_by(|left, right| {
        tracking_sla_state_rank(left.state)
            .cmp(&tracking_sla_state_rank(right.state))
            .then_with(|| left.label.cmp(&right.label))
    });
    Ok(rows)
}

fn tracking_sla_timer_row_from_config(
    timer: &TrackingSlaTimer,
    now: chrono::DateTime<chrono::FixedOffset>,
) -> Result<TrackingSlaTimerRow, String> {
    let key = tracking_policy_token(&timer.timer_key);
    let label = normalized_timeline_detail(Some(&timer.label))
        .unwrap_or_else(|| tracking_operator_label(&key));
    let started_at =
        tracking_parse_policy_timestamp(&timer.started_at, "invalid_tracking_sla_start")?;
    let threshold_minutes = timer
        .threshold_minutes
        .unwrap_or_else(|| tracking_default_sla_threshold_minutes(&key))
        .max(1);
    let due_soon_minutes = timer.due_soon_minutes.unwrap_or(15).max(0);
    let elapsed_minutes = (now - started_at).num_minutes().max(0);
    let minutes_until_due = threshold_minutes - elapsed_minutes;
    let state = tracking_sla_state(minutes_until_due, due_soon_minutes);
    let due_at = started_at + chrono::Duration::minutes(threshold_minutes);
    let owner = normalized_timeline_detail(timer.owner.as_deref())
        .unwrap_or_else(|| "Unassigned".to_string());

    Ok(TrackingSlaTimerRow {
        key,
        label,
        state,
        elapsed_label: tracking_elapsed_label(elapsed_minutes),
        detail: format!(
            "{} | Due {} | Owner {}",
            tracking_elapsed_label(elapsed_minutes),
            format_optional_timestamp(Some(&tracking_policy_timestamp_string(due_at))),
            owner
        ),
        alert: state == "overdue",
    })
}

fn tracking_customer_requirement_sla_timer_row(
    load: &TrackingLoadRecord,
    requirement: &TrackingCustomerTrackingRequirement,
) -> Option<TrackingSlaTimerRow> {
    let row = tracking_customer_requirement_row(load, requirement)?;
    let due_at = normalized_timeline_detail(requirement.due_at.as_deref())?;
    let due_label = format_optional_timestamp(Some(&due_at));
    if due_label == "-" {
        return None;
    }
    let elapsed_label = if let Some(last) =
        normalized_timeline_detail(requirement.last_completed_at.as_deref())
    {
        let now = tracking_parse_policy_timestamp(&load.updated_at, "invalid_tracking_now").ok()?;
        let last =
            tracking_parse_policy_timestamp(&last, "invalid_customer_requirement_last").ok()?;
        tracking_elapsed_label((now - last).num_minutes().max(0))
    } else {
        "No completion returned".to_string()
    };

    Some(TrackingSlaTimerRow {
        key: format!("customer_requirement:{}", row.key),
        label: row.label,
        state: match row.state.as_str() {
            "overdue" => "overdue",
            "due_soon" => "due_soon",
            "current" => "current",
            _ => "overdue",
        },
        elapsed_label: elapsed_label.clone(),
        detail: format!("{elapsed_label} | Due {due_label} | {}", row.detail),
        alert: row.alert,
    })
}

fn tracking_customer_update_sla_timer_row(
    load: &TrackingLoadRecord,
) -> Result<TrackingSlaTimerRow, String> {
    let policy = tracking_customer_update_sla_policy(load);
    let result = tracking_customer_update_sla(&TrackingCustomerUpdateSlaInput {
        now: load.updated_at.clone(),
        last_customer_update_at: tracking_latest_customer_update_timestamp(load),
        policy,
        customer_override: None,
    })?;
    let now = tracking_parse_policy_timestamp(&load.updated_at, "invalid_tracking_now")?;
    let elapsed_label = if let Some(last_update) = tracking_latest_customer_update_timestamp(load) {
        let last_update =
            tracking_parse_policy_timestamp(&last_update, "invalid_customer_update_at")?;
        tracking_elapsed_label((now - last_update).num_minutes().max(0))
    } else {
        "No customer update returned".to_string()
    };

    Ok(TrackingSlaTimerRow {
        key: "customer_unupdated".to_string(),
        label: "Customer unupdated".to_string(),
        state: result.state,
        elapsed_label: elapsed_label.clone(),
        detail: format!(
            "{} | Due {} | {}",
            elapsed_label,
            format_optional_timestamp(Some(&result.deadline)),
            result.reason
        ),
        alert: result.state == "overdue",
    })
}

fn tracking_sla_alert_summary(load: &TrackingLoadRecord) -> Option<String> {
    let overdue_count = tracking_sla_timer_rows(load)
        .ok()?
        .into_iter()
        .filter(|row| row.alert)
        .count();
    match overdue_count {
        0 => None,
        1 => Some("1 tracking SLA timer overdue".to_string()),
        count => Some(format!("{count} tracking SLA timers overdue")),
    }
}

fn tracking_default_sla_threshold_minutes(key: &str) -> i64 {
    match key {
        "exception_unowned" => 30,
        "exception_unresolved" => 120,
        "customer_unupdated" => 240,
        "carrier_unanswered" => 45,
        "tracking_stale" => 240,
        _ => 60,
    }
}

fn tracking_sla_state(minutes_until_due: i64, due_soon_minutes: i64) -> &'static str {
    if minutes_until_due < 0 {
        "overdue"
    } else if minutes_until_due <= due_soon_minutes {
        "due_soon"
    } else {
        "current"
    }
}

fn tracking_sla_state_rank(state: &str) -> u8 {
    match state {
        "overdue" => 0,
        "due_soon" => 1,
        _ => 2,
    }
}

fn tracking_elapsed_label(minutes: i64) -> String {
    format!("{} elapsed", tracking_duration_label(minutes, ""))
        .replace("  ", " ")
        .trim()
        .to_string()
}

fn tracking_validate_customer_update_sla_policy(
    policy: &TrackingCustomerUpdateSlaPolicy,
) -> Result<(), String> {
    if policy.interval_business_minutes <= 0 || policy.due_soon_minutes < 0 {
        return Err("invalid_customer_update_sla_minutes".to_string());
    }
    let start = tracking_parse_business_minutes(&policy.business_start)?;
    let end = tracking_parse_business_minutes(&policy.business_end)?;
    if start >= end {
        return Err("invalid_customer_update_business_hours".to_string());
    }
    if tracking_customer_update_business_days(policy).is_empty() {
        return Err("invalid_customer_update_business_days".to_string());
    }
    Ok(())
}

fn tracking_add_business_minutes(
    anchor: chrono::DateTime<chrono::FixedOffset>,
    mut minutes: i64,
    policy: &TrackingCustomerUpdateSlaPolicy,
) -> Result<chrono::DateTime<chrono::FixedOffset>, String> {
    let start = tracking_parse_business_minutes(&policy.business_start)?;
    let end = tracking_parse_business_minutes(&policy.business_end)?;
    let mut cursor = tracking_customer_update_business_cursor(anchor, start, end, policy)?;

    while minutes > 0 {
        if !tracking_is_customer_update_business_day(cursor, policy) {
            cursor = tracking_next_customer_update_business_start(cursor, start, policy)?;
            continue;
        }

        let end_at = tracking_timestamp_with_business_minutes(cursor, end)?;
        if cursor >= end_at {
            cursor = tracking_next_customer_update_business_start(cursor, start, policy)?;
            continue;
        }

        let available = (end_at - cursor).num_minutes();
        if minutes <= available {
            return Ok(cursor + chrono::Duration::minutes(minutes));
        }
        minutes -= available;
        cursor = tracking_next_customer_update_business_start(cursor, start, policy)?;
    }

    Ok(cursor)
}

fn tracking_customer_update_business_cursor(
    anchor: chrono::DateTime<chrono::FixedOffset>,
    start: i64,
    end: i64,
    policy: &TrackingCustomerUpdateSlaPolicy,
) -> Result<chrono::DateTime<chrono::FixedOffset>, String> {
    if !tracking_is_customer_update_business_day(anchor, policy) {
        return tracking_next_customer_update_business_start(anchor, start, policy);
    }

    let day_start = tracking_timestamp_with_business_minutes(anchor, start)?;
    let day_end = tracking_timestamp_with_business_minutes(anchor, end)?;
    if anchor < day_start {
        Ok(day_start)
    } else if anchor >= day_end {
        tracking_next_customer_update_business_start(anchor, start, policy)
    } else {
        Ok(anchor)
    }
}

fn tracking_next_customer_update_business_start(
    cursor: chrono::DateTime<chrono::FixedOffset>,
    start: i64,
    policy: &TrackingCustomerUpdateSlaPolicy,
) -> Result<chrono::DateTime<chrono::FixedOffset>, String> {
    let mut next = cursor + chrono::Duration::days(1);
    for _ in 0..14 {
        let candidate = tracking_timestamp_with_business_minutes(next, start)?;
        if tracking_is_customer_update_business_day(candidate, policy) {
            return Ok(candidate);
        }
        next = candidate + chrono::Duration::days(1);
    }
    Err("customer_update_business_day_unavailable".to_string())
}

fn tracking_is_customer_update_business_day(
    value: chrono::DateTime<chrono::FixedOffset>,
    policy: &TrackingCustomerUpdateSlaPolicy,
) -> bool {
    let days = tracking_customer_update_business_days(policy);
    let weekday = value.weekday().num_days_from_monday();
    let date = value.format("%Y-%m-%d").to_string();
    days.contains(&weekday) && !policy.holiday_dates.iter().any(|holiday| holiday == &date)
}

fn tracking_customer_update_business_days(policy: &TrackingCustomerUpdateSlaPolicy) -> Vec<u32> {
    policy
        .business_days
        .iter()
        .filter_map(|day| match tracking_policy_token(day).as_str() {
            "monday" | "mon" => Some(0),
            "tuesday" | "tue" | "tues" => Some(1),
            "wednesday" | "wed" => Some(2),
            "thursday" | "thu" | "thur" | "thurs" => Some(3),
            "friday" | "fri" => Some(4),
            "saturday" | "sat" => Some(5),
            "sunday" | "sun" => Some(6),
            _ => None,
        })
        .collect()
}

fn tracking_parse_business_minutes(value: &str) -> Result<i64, String> {
    let Some((hour, minute)) = value.trim().split_once(':') else {
        return Err("invalid_customer_update_business_hours".to_string());
    };
    let hour: i64 = hour
        .parse()
        .map_err(|_| "invalid_customer_update_business_hours".to_string())?;
    let minute: i64 = minute
        .parse()
        .map_err(|_| "invalid_customer_update_business_hours".to_string())?;
    if !(0..=23).contains(&hour) || !(0..=59).contains(&minute) {
        return Err("invalid_customer_update_business_hours".to_string());
    }
    Ok(hour * 60 + minute)
}

fn tracking_timestamp_with_business_minutes(
    value: chrono::DateTime<chrono::FixedOffset>,
    minutes: i64,
) -> Result<chrono::DateTime<chrono::FixedOffset>, String> {
    let hour = (minutes / 60) as u32;
    let minute = (minutes % 60) as u32;
    value
        .offset()
        .with_ymd_and_hms(value.year(), value.month(), value.day(), hour, minute, 0)
        .single()
        .ok_or_else(|| "invalid_customer_update_business_hours".to_string())
}

fn tracking_policy_timestamp_string(value: chrono::DateTime<chrono::FixedOffset>) -> String {
    value.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

fn tracking_customer_escalation_rows(
    load: &TrackingLoadRecord,
) -> Vec<TrackingCustomerEscalationRow> {
    let mut escalations = load.customer_escalations.clone();
    escalations.sort_by(|left, right| {
        tracking_customer_escalation_open_rank(&left.state)
            .cmp(&tracking_customer_escalation_open_rank(&right.state))
            .then_with(|| right.updated_at.cmp(&left.updated_at))
            .then_with(|| right.created_at.cmp(&left.created_at))
    });

    escalations
        .into_iter()
        .filter_map(tracking_customer_escalation_row)
        .collect()
}

fn tracking_customer_escalation_open_rank(state: &str) -> u8 {
    if matches!(
        state.trim().to_ascii_lowercase().as_str(),
        "resolved" | "closed"
    ) {
        1
    } else {
        0
    }
}

fn tracking_customer_escalation_row(
    escalation: TrackingCustomerEscalation,
) -> Option<TrackingCustomerEscalationRow> {
    let owner = normalized_timeline_detail(Some(&escalation.owner))?;
    let reason = normalized_timeline_detail(Some(&escalation.reason))?;
    let next_action = normalized_timeline_detail(Some(&escalation.next_action))?;
    let severity = tracking_customer_escalation_severity_label(&escalation.severity)?;
    let state = operator_text(Some(&escalation.state));
    let timestamp = escalation
        .updated_at
        .as_deref()
        .unwrap_or(escalation.created_at.as_str());
    let mut detail_parts = vec![
        format!("Owner {owner}"),
        format!("Reason {reason}"),
        format!("Next {next_action}"),
        format!("State {state}"),
        format!("Updated {}", format_optional_timestamp(Some(timestamp))),
    ];
    if let Some(resolved_at) = escalation.resolved_at.as_deref() {
        detail_parts.push(format!(
            "Resolved {}",
            format_optional_timestamp(Some(resolved_at))
        ));
    }

    Some(TrackingCustomerEscalationRow {
        label: format!("{severity} escalation"),
        detail: detail_parts.join(" | "),
        route_target: normalized_timeline_detail(escalation.route_target.as_deref()),
        audit_route: normalized_timeline_detail(escalation.audit_route.as_deref()),
    })
}

fn tracking_customer_escalation_severity_label(value: &str) -> Option<&'static str> {
    match value.trim().to_ascii_lowercase().as_str() {
        "low" => Some("Low"),
        "medium" => Some("Medium"),
        "high" => Some("High"),
        "critical" => Some("Critical"),
        _ => None,
    }
}

fn tracking_escalation_ladder(
    load: &TrackingLoadRecord,
) -> Result<TrackingEscalationLadder, String> {
    let mut rows = Vec::new();
    let now = tracking_parse_policy_timestamp(&load.updated_at, "invalid_tracking_now")?;

    for rule in &load.tracking_escalation_rules {
        let condition_key = tracking_policy_token(&rule.condition_key);
        if condition_key.is_empty() {
            continue;
        }
        let owner =
            normalized_timeline_detail(Some(&rule.owner)).unwrap_or_else(|| "tracking".to_string());
        let active_age = tracking_escalation_condition_age_minutes(load, &condition_key, now)?;
        let event = tracking_latest_escalation_event(load, &condition_key);
        let (level, detail, audit_route) = if let Some(event) = event {
            tracking_escalation_row_from_event(load, rule, event)
        } else if let Some(age) = active_age {
            let level = tracking_escalation_level_for_age(rule, age);
            if level > 0 {
                (
                    level,
                    format!(
                        "Create escalation | Age {}m | Owner {} | Timing 30/60/120 supported",
                        age, owner
                    ),
                    None,
                )
            } else {
                (
                    0,
                    format!("Watching | Age {}m | Owner {}", age, owner),
                    None,
                )
            }
        } else {
            (0, format!("Clear | Owner {}", owner), None)
        };

        rows.push(TrackingEscalationRow {
            condition_key: condition_key.clone(),
            label: tracking_escalation_condition_label(&condition_key),
            level,
            owner,
            detail,
            audit_route,
        });
    }

    rows.sort_by(|left, right| {
        right
            .level
            .cmp(&left.level)
            .then_with(|| left.condition_key.cmp(&right.condition_key))
    });

    let current_level = rows.iter().map(|row| row.level).max().unwrap_or(0);
    let current_owner = rows
        .iter()
        .find(|row| row.level == current_level && current_level > 0)
        .map(|row| row.owner.clone())
        .unwrap_or_else(|| "-".to_string());
    let table_label = if current_level > 0 {
        format!("L{} {}", current_level, current_owner)
    } else {
        "Clear".to_string()
    };

    Ok(TrackingEscalationLadder {
        current_level,
        current_owner,
        table_label,
        rows,
    })
}

fn tracking_latest_escalation_event<'a>(
    load: &'a TrackingLoadRecord,
    condition_key: &str,
) -> Option<&'a TrackingEscalationEvent> {
    load.tracking_escalation_events
        .iter()
        .filter(|event| tracking_policy_token(&event.condition_key) == condition_key)
        .max_by(|left, right| {
            left.updated_at
                .as_deref()
                .unwrap_or(left.created_at.as_str())
                .cmp(
                    right
                        .updated_at
                        .as_deref()
                        .unwrap_or(right.created_at.as_str()),
                )
        })
}

fn tracking_escalation_row_from_event(
    load: &TrackingLoadRecord,
    _rule: &TrackingEscalationRule,
    event: &TrackingEscalationEvent,
) -> (u8, String, Option<String>) {
    let state = tracking_policy_token(&event.state);
    let level = if matches!(
        state.as_str(),
        "resolved" | "closed" | "cancelled" | "canceled"
    ) {
        0
    } else {
        event.level
    };
    let label = match state.as_str() {
        "active" | "open" => "Existing active escalation",
        "reassigned" => "Reassigned escalation",
        "resolved" | "closed" => "Resolved escalation",
        _ => "Existing escalation",
    };
    let timestamp = event
        .updated_at
        .as_deref()
        .or(event.resolved_at.as_deref())
        .unwrap_or(event.created_at.as_str());
    (
        level,
        format!(
            "{} | L{} | Owner {} | Updated {}",
            label,
            event.level,
            operator_text(Some(&event.owner)),
            format_optional_timestamp(Some(timestamp))
        ),
        Some(format!(
            "/loads/{}?section=audit&tracking_escalation={}",
            urlencoding::encode(&load.id),
            urlencoding::encode(&event.event_id)
        )),
    )
}

fn tracking_escalation_condition_age_minutes(
    load: &TrackingLoadRecord,
    condition_key: &str,
    now: chrono::DateTime<chrono::FixedOffset>,
) -> Result<Option<i64>, String> {
    match condition_key {
        "no_update" => Ok(Some(
            (now - tracking_parse_policy_timestamp(&load.updated_at, "invalid_tracking_now")?)
                .num_minutes()
                .max(0),
        )),
        "no_gps" => {
            if tracking_token_matches(
                load.gps_status.as_deref(),
                &["missing", "stale", "offline", "failed", "no_gps"],
            ) {
                Ok(Some(
                    if let Some(location_at) = load.current_location_at.as_deref() {
                        (now - tracking_parse_policy_timestamp(location_at, "invalid_location_at")?)
                            .num_minutes()
                            .max(0)
                    } else {
                        120
                    },
                ))
            } else {
                Ok(None)
            }
        }
        "late_pickup_risk" => tracking_escalation_age_from_timestamp(
            load.pickup_at.as_deref(),
            now,
            "invalid_pickup_at",
        ),
        "late_delivery_risk" => tracking_escalation_age_from_timestamp(
            load.delivery_at.as_deref(),
            now,
            "invalid_delivery_at",
        ),
        "missed_appointment" => {
            if normalized_timeline_detail(load.missed_appointment_reason.as_deref()).is_some()
                || tracking_token_matches(
                    load.delivery_arrival_status.as_deref(),
                    &["missed", "late"],
                )
            {
                Ok(Some(0))
            } else {
                Ok(None)
            }
        }
        "detention_risk" => {
            if tracking_token_matches(load.tracking.as_deref(), &["detention", "detention_risk"]) {
                Ok(Some(0))
            } else {
                Ok(None)
            }
        }
        "customer_escalation" => {
            if tracking_token_matches(
                load.customer_update_state.as_deref(),
                &["due", "overdue", "escalated"],
            ) || tracking_token_matches(
                load.exception_state.as_deref(),
                &["customer_escalation"],
            ) {
                Ok(Some(
                    (now - tracking_parse_policy_timestamp(
                        &load.updated_at,
                        "invalid_tracking_now",
                    )?)
                    .num_minutes()
                    .max(0),
                ))
            } else {
                Ok(None)
            }
        }
        _ => Ok(None),
    }
}

fn tracking_escalation_age_from_timestamp(
    value: Option<&str>,
    now: chrono::DateTime<chrono::FixedOffset>,
    error: &'static str,
) -> Result<Option<i64>, String> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    let timestamp = tracking_parse_policy_timestamp(value, error)?;
    Ok((now > timestamp).then_some((now - timestamp).num_minutes()))
}

fn tracking_escalation_level_for_age(rule: &TrackingEscalationRule, age_minutes: i64) -> u8 {
    let level_1 = rule.level_1_minutes.unwrap_or(30).max(0);
    let level_2 = rule.level_2_minutes.unwrap_or(60).max(level_1);
    let level_3 = rule.level_3_minutes.unwrap_or(120).max(level_2);
    if age_minutes >= level_3 {
        3
    } else if age_minutes >= level_2 {
        2
    } else if age_minutes >= level_1 {
        1
    } else {
        0
    }
}

fn tracking_escalation_condition_label(condition_key: &str) -> String {
    match condition_key {
        "no_update" => "No update".to_string(),
        "no_gps" => "No GPS".to_string(),
        "late_pickup_risk" => "Late pickup risk".to_string(),
        "late_delivery_risk" => "Late delivery risk".to_string(),
        "missed_appointment" => "Missed appointment".to_string(),
        "detention_risk" => "Detention risk".to_string(),
        "customer_escalation" => "Customer escalation".to_string(),
        other => tracking_operator_label(other),
    }
}

fn tracking_stloads_visibility_issue_rows(
    load: &TrackingLoadRecord,
) -> Vec<TrackingStloadsVisibilityIssueRow> {
    let mut issues = load.stloads_visibility_issues.clone();
    issues.sort_by(|left, right| {
        tracking_stloads_visibility_retry_rank(right.retry_eligible)
            .cmp(&tracking_stloads_visibility_retry_rank(left.retry_eligible))
            .then_with(|| right.last_seen_at.cmp(&left.last_seen_at))
            .then_with(|| left.issue_id.cmp(&right.issue_id))
    });

    issues
        .into_iter()
        .filter_map(tracking_stloads_visibility_issue_row)
        .collect()
}

fn tracking_stloads_visibility_retry_rank(retry_eligible: bool) -> u8 {
    if retry_eligible {
        1
    } else {
        0
    }
}

fn tracking_stloads_visibility_issue_row(
    issue: TrackingStloadsVisibilityIssue,
) -> Option<TrackingStloadsVisibilityIssueRow> {
    let label = tracking_stloads_visibility_issue_label(&issue.issue_type)?.to_string();
    let reason = normalized_timeline_detail(Some(&issue.failure_reason))?;
    let record = normalized_timeline_detail(issue.loadboard_record_id.as_deref())
        .unwrap_or_else(|| "No STLoads record".to_string());
    let retry_state = if issue.retry_eligible {
        "Retry ready"
    } else {
        "Fix required"
    };
    let mut detail_parts = vec![
        format!("Record {record}"),
        format!("Reason {reason}"),
        retry_state.to_string(),
        format!("Retries {}", issue.retry_count),
        format!(
            "Seen {}",
            format_optional_timestamp(Some(&issue.last_seen_at))
        ),
    ];
    if let Some(status) = normalized_timeline_detail(Some(&issue.status)) {
        detail_parts.push(format!("State {status}"));
    }
    if let Some(next_retry_at) = issue.next_retry_at.as_deref() {
        detail_parts.push(format!(
            "Next {}",
            format_optional_timestamp(Some(next_retry_at))
        ));
    }

    Some(TrackingStloadsVisibilityIssueRow {
        label,
        detail: detail_parts.join(" | "),
        portal_route: normalized_timeline_detail(issue.portal_route.as_deref()),
        action_route: normalized_timeline_detail(issue.action_route.as_deref()),
        audit_route: normalized_timeline_detail(issue.audit_route.as_deref()),
    })
}

fn tracking_stloads_visibility_issue_label(value: &str) -> Option<&'static str> {
    match value.trim().to_ascii_lowercase().as_str() {
        "failed_publish" | "publish_failed" => Some("Failed publish"),
        "sync_mismatch" | "state_mismatch" => Some("Sync mismatch"),
        "stale_visibility" | "stale" => Some("Stale visibility"),
        "rejected_update" | "update_rejected" => Some("Rejected update"),
        "portal_update_failure" | "portal_failed" => Some("Portal update failure"),
        _ => None,
    }
}

fn tracking_integration_failure_rows(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Vec<TrackingIntegrationFailureRow> {
    let mut failures = load
        .integration_failures
        .iter()
        .filter_map(|failure| TrackingIntegrationFailureQueueItem::from_failure(load, failure))
        .collect::<Vec<_>>();

    failures.extend(
        load.stloads_visibility_issues.iter().filter_map(|issue| {
            TrackingIntegrationFailureQueueItem::from_stloads_issue(load, issue)
        }),
    );

    failures.sort_by(|left, right| {
        tracking_stloads_visibility_retry_rank(right.retry_eligible)
            .cmp(&tracking_stloads_visibility_retry_rank(left.retry_eligible))
            .then_with(|| right.last_seen_at.cmp(&left.last_seen_at))
            .then_with(|| left.failure_id.cmp(&right.failure_id))
    });

    failures
        .into_iter()
        .map(|failure| tracking_integration_failure_row(failure, permissions))
        .collect()
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingIntegrationFailureQueueItem {
    failure_id: String,
    failure_type: String,
    label: String,
    status: String,
    failure_reason: String,
    retry_eligible: bool,
    retry_count: u32,
    next_retry_at: Option<String>,
    last_seen_at: String,
    retry_route: String,
    suppress_route: String,
    audit_route: Option<String>,
}

impl TrackingIntegrationFailureQueueItem {
    fn from_failure(
        load: &TrackingLoadRecord,
        failure: &TrackingIntegrationFailure,
    ) -> Option<Self> {
        let label = tracking_integration_failure_label(&failure.failure_type)?.to_string();
        let failure_id = tracking_required_text(Some(&failure.failure_id));
        if failure_id == "Missing" {
            return None;
        }
        let route_base = format!(
            "/api/loadboard/loads/{}/tracking/integration-failures/{}",
            urlencoding::encode(&load.id),
            urlencoding::encode(&failure_id)
        );

        Some(Self {
            failure_id,
            failure_type: failure.failure_type.clone(),
            label,
            status: failure.status.clone(),
            failure_reason: failure.failure_reason.clone(),
            retry_eligible: failure.retry_eligible,
            retry_count: failure.retry_count,
            next_retry_at: failure.next_retry_at.clone(),
            last_seen_at: failure.last_seen_at.clone(),
            retry_route: format!("{route_base}/retry"),
            suppress_route: format!("{route_base}/suppress"),
            audit_route: normalized_timeline_detail(failure.audit_route.as_deref())
                .or_else(|| Some(format!("{route_base}/audit"))),
        })
    }

    fn from_stloads_issue(
        load: &TrackingLoadRecord,
        issue: &TrackingStloadsVisibilityIssue,
    ) -> Option<Self> {
        let failure_id = tracking_required_text(Some(&issue.issue_id));
        if failure_id == "Missing" {
            return None;
        }
        let route_base = format!(
            "/api/loadboard/loads/{}/tracking/stloads-visibility/{}",
            urlencoding::encode(&load.id),
            urlencoding::encode(&failure_id)
        );

        Some(Self {
            failure_id,
            failure_type: "stloads_sync".to_string(),
            label: "STLoads sync failure".to_string(),
            status: issue.status.clone(),
            failure_reason: issue.failure_reason.clone(),
            retry_eligible: issue.retry_eligible,
            retry_count: issue.retry_count,
            next_retry_at: issue.next_retry_at.clone(),
            last_seen_at: issue.last_seen_at.clone(),
            retry_route: format!("{route_base}/retry"),
            suppress_route: format!("{route_base}/suppress"),
            audit_route: normalized_timeline_detail(issue.audit_route.as_deref())
                .or_else(|| Some(format!("{route_base}/audit"))),
        })
    }
}

fn tracking_integration_failure_row(
    failure: TrackingIntegrationFailureQueueItem,
    permissions: TrackingCommandPermissions,
) -> TrackingIntegrationFailureRow {
    let reason = normalized_timeline_detail(Some(&failure.failure_reason))
        .unwrap_or_else(|| "Failure reason missing".to_string());
    let retry_state = if failure.retry_eligible {
        "Retry ready"
    } else {
        "Fix required"
    };
    let mut detail_parts = vec![
        format!("Reason {reason}"),
        retry_state.to_string(),
        format!("Retries {}", failure.retry_count),
        format!(
            "Seen {}",
            format_optional_timestamp(Some(&failure.last_seen_at))
        ),
    ];
    if let Some(status) = normalized_timeline_detail(Some(&failure.status)) {
        detail_parts.push(format!("State {status}"));
    }
    if let Some(next_retry_at) = failure.next_retry_at.as_deref() {
        detail_parts.push(format!(
            "Next {}",
            format_optional_timestamp(Some(next_retry_at))
        ));
    }

    TrackingIntegrationFailureRow {
        label: failure.label,
        detail: detail_parts.join(" | "),
        retry_route: if permissions.can_update_tracking && failure.retry_eligible {
            Some(failure.retry_route)
        } else {
            None
        },
        suppress_route: if permissions.can_update_tracking {
            Some(failure.suppress_route)
        } else {
            None
        },
        audit_route: failure.audit_route,
    }
}

fn tracking_integration_failure_label(value: &str) -> Option<&'static str> {
    match value.trim().to_ascii_lowercase().as_str() {
        "gps_provider_sync" | "gps_sync" | "visibility_provider_sync" => Some("GPS provider sync"),
        "stloads_sync" | "stloads_visibility" | "stloads_sync_failure" => {
            Some("STLoads sync failure")
        }
        "customer_update_delivery" | "customer_delivery" => Some("Customer update delivery"),
        "carrier_update" | "carrier_update_delivery" => Some("Carrier update"),
        "webhook" | "webhook_delivery" | "webhook_failure" => Some("Webhook delivery"),
        _ => None,
    }
}

fn tracking_notification_failure_rows(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Vec<TrackingNotificationFailureRow> {
    load.notification_failures
        .iter()
        .filter_map(|failure| tracking_notification_failure_row(load, failure, permissions))
        .collect()
}

fn tracking_notification_failure_row(
    load: &TrackingLoadRecord,
    failure: &TrackingNotificationFailure,
    permissions: TrackingCommandPermissions,
) -> Option<TrackingNotificationFailureRow> {
    let label = tracking_notification_failure_label(&failure.failure_type)?.to_string();
    let failure_id = tracking_required_text(Some(&failure.failure_id));
    if failure_id == "Missing" {
        return None;
    }

    let reason = normalized_timeline_detail(Some(&failure.failure_reason))
        .unwrap_or_else(|| "Failure reason missing".to_string());
    let channel = normalized_timeline_detail(failure.channel.as_deref())
        .map(|channel| format!("Channel {channel}"));
    let state =
        normalized_timeline_detail(Some(&failure.status)).map(|state| format!("State {state}"));
    let mut detail_parts = vec![
        format!("Reason {reason}"),
        format!("Retries {}", failure.retry_count),
        format!(
            "Failed {}",
            format_optional_timestamp(Some(&failure.last_failed_at))
        ),
    ];
    if let Some(channel) = channel {
        detail_parts.push(channel);
    }
    if let Some(state) = state {
        detail_parts.push(state);
    }
    if let Some(next_retry_at) = failure.next_retry_at.as_deref() {
        detail_parts.push(format!(
            "Next {}",
            format_optional_timestamp(Some(next_retry_at))
        ));
    }

    let route_base = tracking_notification_failure_route_base(load, &failure_id);
    let can_act = tracking_can_handle_notification_failure(permissions);

    Some(TrackingNotificationFailureRow {
        label,
        detail: detail_parts.join(" | "),
        retry_route: if can_act && failure.retry_eligible {
            Some(format!("{route_base}/retry"))
        } else {
            None
        },
        suppress_route: if can_act && failure.suppress_eligible {
            Some(format!("{route_base}/suppress"))
        } else {
            None
        },
        escalate_route: if can_act && failure.escalate_eligible {
            Some(format!("{route_base}/escalate"))
        } else {
            None
        },
        audit_route: tracking_notification_failure_audit_route(load, failure, &route_base),
    })
}

fn tracking_notification_failure_label(value: &str) -> Option<&'static str> {
    match value.trim().to_ascii_lowercase().as_str() {
        "customer_update" | "customer_update_delivery" | "customer_update_send" => {
            Some("Customer update failed")
        }
        "carrier_update_request" | "carrier_update" | "carrier_update_delivery" => {
            Some("Carrier update request failed")
        }
        "email_send" | "email" | "customer_email" => Some("Email send failed"),
        "sms_send" | "sms" | "text_message" => Some("SMS send failed"),
        "webhook_send" | "webhook" | "webhook_delivery" => Some("Webhook send failed"),
        "provider_notification" | "provider_send" | "provider" => {
            Some("Provider notification failed")
        }
        _ => None,
    }
}

fn tracking_has_active_notification_failure(load: &TrackingLoadRecord) -> bool {
    load.notification_failures.iter().any(|failure| {
        tracking_notification_failure_label(&failure.failure_type).is_some()
            && !matches!(
                failure.status.trim().to_ascii_lowercase().as_str(),
                "resolved" | "suppressed" | "ignored" | "delivered" | "sent"
            )
    })
}

fn tracking_notification_failure_route_base(load: &TrackingLoadRecord, failure_id: &str) -> String {
    format!(
        "/api/loadboard/loads/{}/tracking/notification-failures/{}",
        urlencoding::encode(&load.id),
        urlencoding::encode(failure_id)
    )
}

fn tracking_notification_failure_audit_route(
    load: &TrackingLoadRecord,
    failure: &TrackingNotificationFailure,
    route_base: &str,
) -> Option<String> {
    normalized_timeline_detail(failure.audit_route.as_deref())
        .or_else(|| {
            normalized_timeline_detail(failure.audit_id.as_deref()).map(|audit_id| {
                format!(
                    "/loads/{}?section=events&category=audit&event_id={}",
                    urlencoding::encode(&load.id),
                    urlencoding::encode(&audit_id)
                )
            })
        })
        .or_else(|| Some(format!("{route_base}/audit")))
}

fn tracking_can_handle_notification_failure(permissions: TrackingCommandPermissions) -> bool {
    permissions.can_update_tracking
        || permissions.can_manage_exception
        || permissions.can_send_customer_update
        || permissions.can_retry_integration
}

fn tracking_bulk_exception_review_rows(
    loads: &[TrackingLoadRecord],
    permissions: TrackingCommandPermissions,
) -> Vec<TrackingBulkExceptionReviewRow> {
    if !permissions.can_manage_exception {
        return Vec::new();
    }

    loads
        .iter()
        .filter_map(tracking_bulk_exception_review_row)
        .collect()
}

fn tracking_bulk_exception_review_row(
    load: &TrackingLoadRecord,
) -> Option<TrackingBulkExceptionReviewRow> {
    let (reason_key, reason_label) = tracking_bulk_exception_review_reason(load)?;

    Some(TrackingBulkExceptionReviewRow {
        load_id: load.id.clone(),
        load_number: tracking_required_text(Some(&load.load_number)),
        reason_key: reason_key.to_string(),
        reason_label: reason_label.to_string(),
        owner: operator_text(load.owner.as_deref()),
        review_route: format!(
            "/tracking?selected_id={}&action=bulk_exception_review",
            urlencoding::encode(&load.id)
        ),
    })
}

fn tracking_bulk_exception_review_reason(
    load: &TrackingLoadRecord,
) -> Option<(&'static str, &'static str)> {
    if load.status.trim().eq_ignore_ascii_case("delivered")
        || load.status.trim().eq_ignore_ascii_case("closed")
        || load.status.trim().eq_ignore_ascii_case("cancelled")
    {
        return None;
    }

    if tracking_has_active_notification_failure(load)
        || load
            .integration_failures
            .iter()
            .any(|failure| tracking_integration_failure_label(&failure.failure_type).is_some())
        || load.stloads_visibility_issues.iter().any(|issue| {
            !matches!(
                issue.status.trim().to_ascii_lowercase().as_str(),
                "resolved" | "suppressed" | "clear"
            )
        })
    {
        return Some(("provider_failure", "Provider failure"));
    }

    if matches!(
        load.exception_state
            .as_deref()
            .and_then(tracking_exception_taxonomy)
            .map(|taxonomy| taxonomy.key),
        Some("gps_offline")
    ) || tracking_severity_token(load.gps_status.as_deref().unwrap_or_default()).contains("gps")
    {
        return Some(("no_gps", "GPS offline"));
    }

    if tracking_state_label(load.tracking.as_deref())
        .to_ascii_lowercase()
        .contains("stale")
        || tracking_severity_token(load.tracking.as_deref().unwrap_or_default()).contains("stale")
    {
        return Some(("stale_tracking", "Stale tracking"));
    }

    if matches!(
        load.exception_state
            .as_deref()
            .and_then(tracking_exception_taxonomy)
            .map(|taxonomy| taxonomy.key),
        Some("late_delivery_risk") | Some("late_pickup_risk")
    ) {
        return Some(("late_risk", "Late delivery risk"));
    }

    if matches!(
        load.exception_state
            .as_deref()
            .and_then(tracking_exception_taxonomy)
            .map(|taxonomy| taxonomy.key),
        Some("customer_escalation")
    ) {
        return Some(("customer_escalation", "Customer escalation"));
    }

    None
}

fn tracking_bulk_exception_review_plan(
    loads: &[TrackingLoadRecord],
    draft: &TrackingBulkExceptionReviewDraft,
    permissions: TrackingCommandPermissions,
) -> Result<TrackingBulkExceptionReviewPlan, String> {
    if !permissions.can_manage_exception {
        return Err("tracking_bulk_review_not_permitted".to_string());
    }

    let action = tracking_required_draft_value(&draft.action, "action")?.to_ascii_lowercase();
    tracking_validate_bulk_exception_review_action(&action)?;
    let reason = tracking_required_draft_value(&draft.reason, "reason")?;
    let reviewer = tracking_required_draft_value(&draft.reviewer, "reviewer")?;
    let idempotency_key =
        tracking_required_draft_value(&draft.idempotency_key, "tracking_idempotency_key")?;
    let load_ids = tracking_validated_bulk_review_ids(&draft.load_ids)?;

    let eligible_rows = tracking_bulk_exception_review_rows(loads, permissions);
    let eligible_ids = eligible_rows
        .iter()
        .map(|row| row.load_id.as_str())
        .collect::<BTreeSet<_>>();
    if load_ids
        .iter()
        .any(|load_id| !eligible_ids.contains(load_id.as_str()))
    {
        return Err("tracking_bulk_review_ineligible_load".to_string());
    }

    let reviewed_rows = eligible_rows
        .into_iter()
        .filter(|row| load_ids.iter().any(|load_id| load_id == &row.load_id))
        .collect::<Vec<_>>();
    let load_id_json = load_ids
        .iter()
        .map(|load_id| format!("\"{}\"", tracking_json_string(load_id)))
        .collect::<Vec<_>>()
        .join(",");
    let review_reason_json = reviewed_rows
        .iter()
        .map(|row| {
            format!(
                "{{\"load_id\":\"{}\",\"reason_key\":\"{}\",\"reason_label\":\"{}\"}}",
                tracking_json_string(&row.load_id),
                tracking_json_string(&row.reason_key),
                tracking_json_string(&row.reason_label)
            )
        })
        .collect::<Vec<_>>()
        .join(",");

    Ok(TrackingBulkExceptionReviewPlan {
        route: "POST /api/loadboard/loads/tracking/bulk-exception-review",
        csrf_header: TRACKING_CSRF_HEADER,
        idempotency_header: (TRACKING_IDEMPOTENCY_HEADER.to_string(), idempotency_key),
        body: format!(
            "{{\"action\":\"{}\",\"reason\":\"{}\",\"reviewer\":\"{}\",\"load_ids\":[{}],\"reviewed\":[{}]}}",
            tracking_json_string(&action),
            tracking_json_string(&reason),
            tracking_json_string(&reviewer),
            load_id_json,
            review_reason_json
        ),
        reviewed_count: load_ids.len(),
        max_batch_size: TRACKING_BULK_EXCEPTION_REVIEW_MAX,
        audit_effect: "bulk tracking exception review writes one audit event per reviewed load",
    })
}

fn tracking_validated_bulk_review_ids(load_ids: &[String]) -> Result<Vec<String>, String> {
    if load_ids.is_empty() {
        return Err("tracking_bulk_review_load_required".to_string());
    }
    if load_ids.len() > TRACKING_BULK_EXCEPTION_REVIEW_MAX {
        return Err("tracking_bulk_review_batch_too_large".to_string());
    }

    let mut seen = BTreeSet::new();
    let mut validated = Vec::with_capacity(load_ids.len());
    for load_id in load_ids {
        let load_id = tracking_required_draft_value(load_id, "load_id")?;
        if seen.insert(load_id.clone()) {
            validated.push(load_id);
        }
    }
    Ok(validated)
}

fn tracking_validate_bulk_exception_review_action(action: &str) -> Result<(), String> {
    match action {
        "resolve" | "assign" | "escalate" | "snooze" => Ok(()),
        _ => Err("invalid_tracking_bulk_review_action".to_string()),
    }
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

fn tracking_carrier_score_rows(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Result<TrackingCarrierScoreSummary, String> {
    let mut seen = BTreeSet::<String>::new();
    let mut events = Vec::<TrackingCarrierScoreEvent>::new();

    for event in &load.carrier_score_events {
        let key = tracking_policy_token(&event.event_key);
        if key.is_empty() || !seen.insert(key.clone()) {
            continue;
        }
        let mut event = event.clone();
        event.event_key = key;
        events.push(event);
    }

    for event in tracking_carrier_score_inferred_events(load)? {
        if seen.insert(event.event_key.clone()) {
            events.push(event);
        }
    }

    let total_impact = events.iter().map(|event| event.impact).sum::<i32>();
    let carrier = normalized_timeline_detail(load.carrier.as_deref())
        .unwrap_or_else(|| "Carrier".to_string());
    let score_state = if total_impact <= -20 {
        "risk"
    } else if total_impact < 0 {
        "watch"
    } else {
        "clear"
    };

    let rows = events
        .into_iter()
        .map(|event| {
            let can_view = permissions.can_view_carrier_score || !event.restricted;
            TrackingCarrierScoreRow {
                event_key: event.event_key.clone(),
                label: tracking_carrier_score_event_label(&event.event_key),
                detail: if can_view {
                    tracking_carrier_score_event_detail(load, &carrier, &event)
                } else {
                    "Restricted carrier score detail".to_string()
                },
                impact: event.impact,
                audit_route: Some(format!(
                    "/loads/{}?section=audit&carrier_score_event={}",
                    urlencoding::encode(&load.id),
                    urlencoding::encode(&event.event_key)
                )),
            }
        })
        .collect();

    Ok(TrackingCarrierScoreSummary {
        summary: if permissions.can_view_carrier_score {
            format!("{carrier} tracking score impact {total_impact}")
        } else {
            format!("Carrier tracking score impact {total_impact}")
        },
        score_state,
        total_impact,
        rows,
    })
}

fn tracking_carrier_score_inferred_events(
    load: &TrackingLoadRecord,
) -> Result<Vec<TrackingCarrierScoreEvent>, String> {
    let mut events = Vec::new();
    let now = tracking_parse_policy_timestamp(&load.updated_at, "invalid_tracking_now")?;

    if tracking_token_matches(
        load.tracking.as_deref(),
        &["missing", "stale", "needs_update", "no_update"],
    ) {
        events.push(tracking_carrier_score_event(
            "missed_update",
            "Missed update",
            -10,
            "tracking_state",
            true,
        ));
    }

    if tracking_token_matches(
        load.gps_status.as_deref(),
        &["stale", "missing", "failed", "offline", "no_gps"],
    ) {
        events.push(tracking_carrier_score_event(
            "stale_gps",
            "GPS stale",
            -8,
            "gps_status",
            true,
        ));
    }

    if let Some(due_age) =
        tracking_optional_timestamp_age_minutes(load.next_check_call_due.as_deref(), now)?
    {
        if due_age > 0 {
            events.push(tracking_carrier_score_event(
                "late_check_call",
                "Late check call",
                -6,
                "check_call_due",
                false,
            ));
        }
    }

    if tracking_token_matches(
        load.delivery_arrival_status.as_deref(),
        &["missed", "late", "failed", "at_risk"],
    ) || normalized_timeline_detail(load.missed_appointment_reason.as_deref()).is_some()
    {
        events.push(tracking_carrier_score_event(
            "missed_appointment",
            "Missed appointment",
            -12,
            "appointment",
            false,
        ));
    }

    if tracking_carrier_score_bad_eta(load)? {
        events.push(tracking_carrier_score_event(
            "bad_eta", "Bad ETA", -7, "eta", false,
        ));
    }

    if tracking_token_matches(
        load.carrier_response_state.as_deref(),
        &["unresponsive", "no_response", "carrier_non_responsive"],
    ) {
        events.push(tracking_carrier_score_event(
            "carrier_non_response",
            "Carrier non-response",
            -4,
            "carrier_update",
            true,
        ));
    }

    Ok(events)
}

fn tracking_carrier_score_event(
    event_key: &str,
    reason: &str,
    impact: i32,
    source: &str,
    restricted: bool,
) -> TrackingCarrierScoreEvent {
    TrackingCarrierScoreEvent {
        event_key: event_key.to_string(),
        reason: reason.to_string(),
        impact,
        source: Some(source.to_string()),
        audit_id: None,
        created_at: None,
        restricted,
    }
}

fn tracking_carrier_score_bad_eta(load: &TrackingLoadRecord) -> Result<bool, String> {
    if tracking_token_matches(load.eta_confidence.as_deref(), &["low", "weak", "poor"]) {
        return Ok(true);
    }
    let Some(eta) = tracking_optional_local_or_rfc3339(
        load.eta.as_deref(),
        load.appointment_timezone.as_deref(),
        "invalid_eta",
    )?
    else {
        return Ok(false);
    };
    let Some(delivery_end) = tracking_optional_local_or_rfc3339(
        load.delivery_window_end
            .as_deref()
            .or(load.delivery_at.as_deref()),
        load.appointment_timezone.as_deref(),
        "invalid_delivery_window",
    )?
    else {
        return Ok(false);
    };
    Ok(eta > delivery_end)
}

fn tracking_carrier_score_event_label(event_key: &str) -> String {
    match event_key {
        "missed_update" => "Missed update".to_string(),
        "stale_gps" => "GPS stale".to_string(),
        "late_check_call" => "Late check call".to_string(),
        "missed_appointment" => "Missed appointment".to_string(),
        "bad_eta" => "Bad ETA".to_string(),
        "carrier_non_response" => "Carrier non-response".to_string(),
        other => tracking_operator_label(other),
    }
}

fn tracking_carrier_score_event_detail(
    load: &TrackingLoadRecord,
    _carrier: &str,
    event: &TrackingCarrierScoreEvent,
) -> String {
    let mut parts = vec![event.reason.clone(), format!("Impact {}", event.impact)];
    if let Some(source) = normalized_timeline_detail(event.source.as_deref()) {
        parts.push(format!("Source {source}"));
    }
    if let Some(audit_id) = normalized_timeline_detail(event.audit_id.as_deref()) {
        parts.push(format!("Audit {audit_id}"));
    }
    if let Some(created_at) = normalized_timeline_detail(event.created_at.as_deref()) {
        parts.push(format!(
            "Created {}",
            format_optional_timestamp(Some(&created_at))
        ));
    }
    if event.event_key == "late_check_call" {
        parts.push(format!(
            "Due {}",
            format_optional_timestamp(load.next_check_call_due.as_deref())
        ));
    }
    parts.join(" | ")
}

fn tracking_carrier_score_duplicate_suppression_keys(load: &TrackingLoadRecord) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut duplicate_keys = BTreeSet::new();
    for key in load
        .carrier_score_events
        .iter()
        .map(|event| tracking_policy_token(&event.event_key))
        .filter(|key| !key.is_empty())
    {
        if !seen.insert(key.clone()) {
            duplicate_keys.insert(key);
        }
    }
    duplicate_keys.into_iter().collect()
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

fn tracking_claim_dispute_rows(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Vec<TrackingClaimDisputeRow> {
    let mut claims = load.related_claims.clone();
    claims.sort_by(|left, right| {
        right
            .updated_at
            .cmp(&left.updated_at)
            .then_with(|| left.claim_type.cmp(&right.claim_type))
    });

    claims
        .into_iter()
        .filter_map(|claim| tracking_claim_dispute_row(claim, load, permissions))
        .collect()
}

fn tracking_claim_dispute_row(
    claim: TrackingRelatedClaim,
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Option<TrackingClaimDisputeRow> {
    let label = tracking_claim_dispute_label(&claim.claim_type);
    if label.is_empty() {
        return None;
    }

    let can_view_claim = permissions.can_view_claims || !claim.sensitive;
    if !can_view_claim {
        return Some(TrackingClaimDisputeRow {
            label,
            detail: "Restricted claim or dispute".to_string(),
            route: None,
            evidence_route: None,
        });
    }

    let mut parts = Vec::new();
    if let Some(status) = normalized_timeline_detail(claim.status.as_deref()) {
        parts.push(tracking_operator_label(&status));
    }
    if let Some(reason) = normalized_timeline_detail(claim.reason.as_deref()) {
        parts.push(reason);
    }

    let evidence = tracking_claim_evidence_labels(&claim.evidence_kinds);
    if !evidence.is_empty() {
        parts.push(evidence.join(", "));
    }

    let updated = format_optional_timestamp(claim.updated_at.as_deref());
    if updated != "-" {
        parts.push(updated);
    }

    Some(TrackingClaimDisputeRow {
        label,
        detail: if parts.is_empty() {
            "Claim or dispute linked".to_string()
        } else {
            parts.join(" | ")
        },
        route: claim
            .route_target
            .and_then(|route| normalized_timeline_detail(Some(&route))),
        evidence_route: normalized_timeline_detail(Some(&claim.claim_id)).map(|claim_id| {
            format!(
                "/loads/{}?section=events&category=tracking&claim_id={}",
                urlencoding::encode(&load.id),
                urlencoding::encode(&claim_id)
            )
        }),
    })
}

fn tracking_claim_dispute_label(value: &str) -> String {
    match value.trim().to_ascii_lowercase().as_str() {
        "late_arrival" | "late_delivery" | "late_pickup" => "Late arrival claim".to_string(),
        "temperature_exception" | "reefer_claim" => "Temperature claim".to_string(),
        "detention" | "detention_event" => "Detention dispute".to_string(),
        "missed_appointment" => "Missed appointment dispute".to_string(),
        "pod_timing" => "POD timing dispute".to_string(),
        "customer_dispute" => "Customer dispute".to_string(),
        "carrier_dispute" => "Carrier dispute".to_string(),
        "billing_dispute" => "Billing dispute".to_string(),
        "osd" | "shortage" | "overage" | "damage" => "OS&D claim".to_string(),
        other => tracking_operator_label(other),
    }
}

fn tracking_claim_evidence_labels(values: &[String]) -> Vec<String> {
    values
        .iter()
        .filter_map(|value| {
            let label = match value.trim().to_ascii_lowercase().as_str() {
                "late_arrival" | "late_delivery" | "late_pickup" => "Late arrival",
                "temperature_exception" | "temperature" => "Temperature exception",
                "detention" | "detention_event" => "Detention event",
                "missed_appointment" => "Missed appointment",
                "pod_timing" | "pod" => "POD timing",
                "customer_update_history" | "customer_updates" => "Customer update history",
                "check_call" | "check_calls" => "Check calls",
                "gps" | "gps_ping" | "gps_pings" => "GPS evidence",
                _ => return None,
            };
            Some(label.to_string())
        })
        .collect()
}

fn tracking_claim_or_dispute_preserves_evidence(load: &TrackingLoadRecord) -> bool {
    load.related_claims.iter().all(|claim| {
        let status = claim
            .status
            .as_deref()
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        let active = !matches!(
            status.as_str(),
            "closed" | "resolved" | "denied" | "cancelled" | "canceled"
        );
        !active || !claim.linked_event_ids.is_empty() || !claim.evidence_kinds.is_empty()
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
        event.field_name.as_deref(),
        event.reason.as_deref(),
    ] {
        if let Some(value) = normalized_timeline_detail(value) {
            parts.push(value);
        }
    }

    if event.operation.as_deref() == Some("tracking_event_corrected") {
        if let Some(value) = normalized_timeline_detail(event.corrected_event_id.as_deref()) {
            parts.push(format!("Corrected event {value}"));
        }
        if let Some(value) = normalized_timeline_detail(event.correction_event_id.as_deref()) {
            parts.push(format!("Correction event {value}"));
        }
        if permissions.can_view_sensitive_audit {
            if let Some(value) = normalized_timeline_detail(event.original_value.as_deref()) {
                parts.push(format!("Original: {value}"));
            }
            if let Some(value) = normalized_timeline_detail(event.corrected_value.as_deref()) {
                parts.push(format!("Corrected: {value}"));
            }
        } else {
            if event.original_value.as_deref().is_some() {
                parts.push("Original value redacted".to_string());
            }
            if event.corrected_value.as_deref().is_some() {
                parts.push("Corrected value redacted".to_string());
            }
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

fn tracking_audit_export_package(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Result<TrackingAuditExportPackage, String> {
    if !permissions.can_export && !permissions.can_admin_tracking {
        return Err("tracking_export_not_permitted".to_string());
    }

    let redact_location = !permissions.can_view_precise_location
        && (load.current_location_latitude.is_some()
            || load.current_location_longitude.is_some()
            || load.current_location.is_some());
    let redact_notes = !permissions.can_view_customer_notes
        && load.check_calls.iter().any(|call| {
            call.notes
                .as_deref()
                .is_some_and(tracking_text_contains_restricted_customer_content)
        });
    let redact_documents = !permissions.can_view_documents
        && load
            .related_documents
            .iter()
            .any(|document| document.sensitive);
    let redact_audit = !permissions.can_view_sensitive_audit
        && load
            .tracking_audit_events
            .iter()
            .any(|event| event.sensitive_value.is_some());
    let redaction_profile = if redact_location || redact_notes || redact_documents || redact_audit {
        "standard"
    } else {
        "full"
    };

    let mut redacted_fields = Vec::new();
    if redact_location {
        redacted_fields.push("precise_location");
    }
    if redact_notes {
        redacted_fields.push("internal_check_call_notes");
    }
    if redact_audit {
        redacted_fields.push("sensitive_audit_values");
    }
    if redact_documents {
        redacted_fields.push("sensitive_documents");
    }

    let exception_rows = usize::from(
        load.exception_state
            .as_deref()
            .and_then(tracking_exception_taxonomy)
            .is_some(),
    );
    let sections = vec![
        TrackingAuditExportSection {
            name: "Tracking timeline",
            rows: load.route_timeline.len(),
            redacted: false,
        },
        TrackingAuditExportSection {
            name: "GPS pings",
            rows: load.gps_pings.len(),
            redacted: redact_location,
        },
        TrackingAuditExportSection {
            name: "Check calls",
            rows: load.check_calls.len(),
            redacted: redact_notes,
        },
        TrackingAuditExportSection {
            name: "Customer updates",
            rows: load.customer_updates.len(),
            redacted: false,
        },
        TrackingAuditExportSection {
            name: "Exception history",
            rows: exception_rows
                + load.customer_escalations.len()
                + load.tracking_escalation_events.len()
                + load.integration_failures.len()
                + load.notification_failures.len(),
            redacted: false,
        },
        TrackingAuditExportSection {
            name: "Documents",
            rows: load.related_documents.len(),
            redacted: redact_documents,
        },
        TrackingAuditExportSection {
            name: "Audit trail",
            rows: load.tracking_audit_events.len(),
            redacted: redact_audit,
        },
    ];

    Ok(TrackingAuditExportPackage {
        route: format!(
            "GET /api/loadboard/loads/{}/tracking/audit-export?redaction={}",
            urlencoding::encode(&load.id),
            redaction_profile
        ),
        load_id: load.id.clone(),
        load_number: load.load_number.clone(),
        redaction_profile,
        sections,
        redacted_fields,
        audit_effect: "tracking audit export writes route-owned evidence before package delivery",
    })
}

fn tracking_handoff_rows(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Vec<TrackingHandoffRow> {
    let mut handoffs = load.tracking_handoffs.clone();
    handoffs.sort_by(|left, right| {
        right
            .created_at
            .cmp(&left.created_at)
            .then_with(|| right.handoff_id.cmp(&left.handoff_id))
    });

    handoffs
        .into_iter()
        .filter_map(|handoff| tracking_handoff_row(load, handoff, permissions))
        .collect()
}

fn tracking_handoff_row(
    load: &TrackingLoadRecord,
    handoff: TrackingHandoff,
    permissions: TrackingCommandPermissions,
) -> Option<TrackingHandoffRow> {
    let label = format_optional_timestamp(Some(&handoff.created_at));
    if label == "-" {
        return None;
    }

    let from_owner = operator_text(Some(&handoff.from_owner));
    let to_owner = operator_text(Some(&handoff.to_owner));
    let mut parts = vec![format!("{from_owner} to {to_owner}")];

    for value in [
        handoff.handoff_type.as_deref(),
        handoff.reason.as_deref(),
        handoff.created_by.as_deref(),
    ] {
        let value = operator_text(value);
        if value != "-" {
            parts.push(value);
        }
    }

    if let Some(note) = normalized_timeline_detail(handoff.note.as_deref()) {
        if permissions.can_update_tracking || permissions.can_view_sensitive_audit {
            parts.push(note);
        } else {
            parts.push("Handoff note restricted".to_string());
        }
    }

    let audit_route = handoff.audit_id.as_ref().map(|audit_id| {
        format!(
            "/loads/{}?section=events&category=audit&event_id={}",
            urlencoding::encode(&load.id),
            urlencoding::encode(audit_id)
        )
    });

    Some(TrackingHandoffRow {
        label,
        detail: parts.join(" | "),
        audit_route,
    })
}

fn tracking_handoff_submission_plan(
    load: &TrackingLoadRecord,
    draft: &TrackingHandoffDraft,
    permissions: TrackingCommandPermissions,
) -> Result<TrackingHandoffSubmissionPlan, String> {
    if !permissions.can_update_tracking {
        return Err("tracking_update_not_permitted".to_string());
    }

    let handoff_type = tracking_required_draft_value(&draft.handoff_type, "handoff_type")?;
    tracking_validate_handoff_type(&handoff_type)?;
    let to_owner = tracking_required_draft_value(&draft.to_owner, "to_owner")?;
    let reason = tracking_required_draft_value(&draft.reason, "handoff_reason")?;
    let created_at = tracking_required_draft_timestamp(&draft.created_at, "handoff_at")?;
    let idempotency_key =
        tracking_required_draft_value(&draft.idempotency_key, "tracking_idempotency_key")?;
    let note = normalized_timeline_detail(Some(&draft.note));

    if tracking_handoff_note_required(load) && note.is_none() {
        return Err("handoff_note_required".to_string());
    }

    let mut fields = vec![
        format!(
            "\"handoff_type\":\"{}\"",
            tracking_json_string(&handoff_type)
        ),
        format!("\"to_owner\":\"{}\"", tracking_json_string(&to_owner)),
        format!("\"reason\":\"{}\"", tracking_json_string(&reason)),
        format!("\"created_at\":\"{}\"", tracking_json_string(&created_at)),
    ];
    if let Some(note) = note {
        fields.push(format!("\"note\":\"{}\"", tracking_json_string(&note)));
    }

    Ok(TrackingHandoffSubmissionPlan {
        route: format!(
            "POST /api/loadboard/loads/{}/tracking/handoffs",
            urlencoding::encode(&load.id)
        ),
        csrf_header: TRACKING_CSRF_HEADER,
        idempotency_header: (TRACKING_IDEMPOTENCY_HEADER.to_string(), idempotency_key),
        body: format!("{{{}}}", fields.join(",")),
        audit_effect:
            "handoff writes tracking audit event with from owner, to owner, note, and actor",
        owner_effect: "tracking owner changes after the handoff succeeds",
    })
}

fn tracking_billing_handoff_rows(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Vec<(String, String)> {
    match tracking_billing_handoff_evidence_package(load, permissions) {
        Ok(package) => vec![
            (
                "Billing Handoff".to_string(),
                format!(
                    "{} accessorial signals | {}",
                    package.accessorial_kinds.len(),
                    if permissions.can_create_billing_handoff {
                        "Ready"
                    } else {
                        "Restricted"
                    }
                ),
            ),
            (
                "Evidence Package".to_string(),
                format!(
                    "{} documents | {} tracking events | {} audit events",
                    package.document_ids.len(),
                    package.timeline_event_count,
                    package.audit_event_count
                ),
            ),
            ("Route".to_string(), package.route.to_string()),
            ("Reason".to_string(), package.reason),
        ],
        Err(error) => vec![
            ("Billing Handoff".to_string(), "Not ready".to_string()),
            ("Reason".to_string(), tracking_operator_label(&error)),
        ],
    }
}

fn tracking_billing_handoff_submission_plan(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
    idempotency_key: &str,
) -> Result<TrackingBillingHandoffSubmissionPlan, String> {
    if !permissions.can_create_billing_handoff {
        return Err("tracking_billing_handoff_not_permitted".to_string());
    }
    let idempotency_key =
        tracking_required_draft_value(idempotency_key, "tracking_idempotency_key")?;
    let package = tracking_billing_handoff_evidence_package(load, permissions)?;
    let document_ids = tracking_json_array(&package.document_ids);
    let required_document_types = tracking_json_array(&package.required_document_types);
    let accessorial_evidence = tracking_json_array(&package.accessorial_kinds);
    let reason_codes = tracking_json_array(&package.reason_codes);

    Ok(TrackingBillingHandoffSubmissionPlan {
        route: package.route,
        csrf_header: TRACKING_CSRF_HEADER,
        idempotency_header: (TRACKING_IDEMPOTENCY_HEADER.to_string(), idempotency_key),
        body: format!(
            "{{\"load_id\":\"{}\",\"document_ids\":{},\"required_document_types\":{},\"reason\":\"{}\",\"accessorial_evidence\":{},\"timeline_event_count\":{},\"audit_event_count\":{},\"reason_codes\":{}}}",
            tracking_json_string(&package.load_id),
            document_ids,
            required_document_types,
            tracking_json_string(&package.reason),
            accessorial_evidence,
            package.timeline_event_count,
            package.audit_event_count,
            reason_codes
        ),
        audit_effect: package.audit_effect,
        accounting_effect:
            "accounting receives approved tracking evidence without direct tracking-state mutation",
    })
}

fn tracking_billing_handoff_evidence_package(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Result<TrackingBillingHandoffEvidencePackage, String> {
    let accessorial_kinds = tracking_billing_accessorial_kinds(load);
    if accessorial_kinds.is_empty() {
        return Err("tracking_billing_handoff_no_accessorial_evidence".to_string());
    }

    let document_ids = tracking_billing_handoff_document_ids(load, permissions);
    if document_ids.is_empty() {
        return Err("tracking_billing_handoff_document_required".to_string());
    }

    let timeline_event_count = load.route_timeline.len();
    let audit_event_count = load
        .tracking_audit_events
        .iter()
        .filter(|event| {
            [
                event.operation.as_deref(),
                event.reason.as_deref(),
                event.summary.as_deref(),
            ]
            .into_iter()
            .flatten()
            .any(|value| tracking_billing_event_accessorial_kind(value).is_some())
        })
        .count();
    let reason_codes = load
        .tracking_reason_codes
        .iter()
        .filter(|code| {
            tracking_token_matches(code.category.as_deref(), &["accessorial", "billing"])
                || code
                    .required_actions
                    .iter()
                    .any(|action| tracking_token_matches(Some(action), &["billing_handoff"]))
        })
        .map(|code| code.code.clone())
        .collect::<Vec<_>>();
    let reason = tracking_billing_handoff_reason(load, &accessorial_kinds, &reason_codes);

    Ok(TrackingBillingHandoffEvidencePackage {
        route: "POST /api/documents/billing/handoff",
        load_id: load.id.clone(),
        load_number: load.load_number.clone(),
        accessorial_kinds,
        document_ids,
        required_document_types: vec!["pod", "rate_confirmation"],
        timeline_event_count,
        audit_event_count,
        reason_codes,
        reason,
        audit_effect: "tracking billing handoff writes route-owned accessorial evidence package before accounting receives it",
    })
}

fn tracking_billing_accessorial_kinds(load: &TrackingLoadRecord) -> Vec<&'static str> {
    let mut kinds = Vec::new();
    let mut push_kind = |kind: &'static str| {
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
    };

    for value in [
        load.tracking.as_deref(),
        load.exception_state.as_deref(),
        load.missed_appointment_reason.as_deref(),
        load.appointment_risk.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        if let Some(kind) = tracking_billing_event_accessorial_kind(value) {
            push_kind(kind);
        }
    }

    for code in &load.tracking_reason_codes {
        for value in [
            Some(code.code.as_str()),
            Some(code.label.as_str()),
            code.category.as_deref(),
        ]
        .into_iter()
        .flatten()
        {
            if let Some(kind) = tracking_billing_event_accessorial_kind(value) {
                push_kind(kind);
            }
        }
    }

    for event in &load.route_timeline {
        if let Some(kind) = tracking_billing_event_accessorial_kind(&event.label) {
            push_kind(kind);
        }
    }

    for document in &load.related_documents {
        if let Some(kind) = tracking_billing_event_accessorial_kind(&document.document_type) {
            push_kind(kind);
        }
    }

    kinds
}

fn tracking_billing_handoff_document_ids(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Vec<String> {
    if !permissions.can_view_documents {
        return Vec::new();
    }
    load.related_documents
        .iter()
        .filter(|document| !document.sensitive || permissions.can_view_sensitive_audit)
        .filter(|document| {
            tracking_token_matches(
                document.status.as_deref(),
                &["approved", "ready", "clean", "received"],
            )
        })
        .filter(|document| tracking_billing_document_type_allowed(&document.document_type))
        .filter_map(|document| document.document_id.clone())
        .collect()
}

fn tracking_billing_document_type_allowed(document_type: &str) -> bool {
    tracking_token_matches(
        Some(document_type),
        &[
            "pod",
            "rate_confirmation",
            "invoice",
            "accessorial_proof",
            "lumper_receipt",
            "scale_ticket",
            "detention",
            "layover",
            "tonu",
            "truck_ordered_not_used",
            "custom",
        ],
    )
}

fn tracking_billing_event_accessorial_kind(value: &str) -> Option<&'static str> {
    let token = tracking_policy_token(value);
    if token.contains("detention") {
        Some("detention")
    } else if token.contains("layover") {
        Some("layover")
    } else if token.contains("tonu") || token.contains("truck_ordered_not_used") {
        Some("tonu")
    } else if token.contains("missed_appointment") {
        Some("missed_appointment")
    } else if token.contains("lumper") {
        Some("lumper_delay")
    } else if token.contains("facility_delay") || token.contains("facility") {
        Some("facility_delay")
    } else {
        None
    }
}

fn tracking_billing_handoff_reason(
    load: &TrackingLoadRecord,
    accessorial_kinds: &[&'static str],
    reason_codes: &[String],
) -> String {
    let mut parts = accessorial_kinds
        .iter()
        .map(|kind| tracking_operator_label(kind))
        .collect::<Vec<_>>();
    if let Some(reason) = normalized_timeline_detail(load.missed_appointment_reason.as_deref()) {
        parts.push(reason);
    }
    for code in reason_codes {
        let label = tracking_operator_label(code);
        if !parts.contains(&label) {
            parts.push(label);
        }
    }
    if parts.is_empty() {
        "Tracking accessorial evidence".to_string()
    } else {
        parts.join(" | ")
    }
}

fn tracking_json_array<T: AsRef<str>>(values: &[T]) -> String {
    format!(
        "[{}]",
        values
            .iter()
            .map(|value| format!("\"{}\"", tracking_json_string(value.as_ref())))
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn tracking_handoff_note_required(load: &TrackingLoadRecord) -> bool {
    tracking_stop_risk_state(load.exception_state.as_deref()) == "risk"
        || load
            .customer_escalations
            .iter()
            .any(|escalation| tracking_related_task_is_open(Some(&escalation.state)))
        || load
            .tracking
            .as_deref()
            .map(|value| {
                matches!(
                    value.trim().to_ascii_lowercase().as_str(),
                    "high_risk" | "escalated" | "customer_facing" | "customer_escalation"
                )
            })
            .unwrap_or(false)
}

fn tracking_validate_handoff_type(value: &str) -> Result<(), String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "user" | "team" | "shift" => Ok(()),
        _ => Err("invalid_handoff_type".to_string()),
    }
}

fn tracking_shift_handoff_board(
    loads: &[TrackingLoadRecord],
) -> Result<TrackingShiftHandoffBoard, String> {
    let mut rows = loads
        .iter()
        .filter_map(|load| tracking_shift_handoff_board_row(load).transpose())
        .collect::<Result<Vec<_>, _>>()?;
    rows.sort_by(|left, right| {
        right
            .priority
            .cmp(&left.priority)
            .then_with(|| left.handoff_at.cmp(&right.handoff_at))
            .then_with(|| left.load_number.cmp(&right.load_number))
    });

    Ok(TrackingShiftHandoffBoard {
        route: "/tracking?view=shift_handoff",
        rows,
    })
}

fn tracking_shift_handoff_board_row(
    load: &TrackingLoadRecord,
) -> Result<Option<TrackingShiftHandoffBoardRow>, String> {
    let reasons = tracking_shift_handoff_reasons(load)?;
    if reasons.is_empty() {
        return Ok(None);
    }

    let previous_owner = operator_text(load.owner.as_deref());
    let handoff_at = format_optional_timestamp(Some(&load.updated_at));
    let priority = tracking_shift_handoff_priority(&reasons);

    Ok(Some(TrackingShiftHandoffBoardRow {
        load_id: load.id.clone(),
        load_number: load.load_number.clone(),
        previous_owner,
        next_owner: "Next shift".to_string(),
        handoff_at,
        detail: reasons.join(" | "),
        priority,
        requires_note: tracking_handoff_note_required(load),
        action_route: format!(
            "/tracking?selected_id={}&action=handoff",
            urlencoding::encode(&load.id)
        ),
    }))
}

fn tracking_shift_handoff_reasons(load: &TrackingLoadRecord) -> Result<Vec<String>, String> {
    if tracking_terminal_status(&load.status) {
        return Ok(Vec::new());
    }

    let mut reasons = Vec::new();
    if tracking_handoff_note_required(load) {
        reasons.push("High risk".to_string());
    }
    if tracking_has_unresolved_exception(load) {
        reasons.push("Open exception".to_string());
    }
    if tracking_customer_update_sla_timer_row(load)
        .map(|row| matches!(row.state, "overdue" | "due_soon"))
        .unwrap_or(false)
    {
        reasons.push("Customer update overdue".to_string());
    }
    if tracking_check_call_due(load)? {
        reasons.push("Check call due".to_string());
    }
    if tracking_shift_handoff_late_risk(load) {
        reasons.push("Late-risk load".to_string());
    }
    if let Ok(ladder) = tracking_escalation_ladder(load) {
        if ladder.current_level > 0 {
            reasons.push(format!("Escalation L{}", ladder.current_level));
        }
    }
    if let Some(level) = tracking_active_escalation_event_level(load) {
        reasons.push(format!("Escalation L{}", level));
    }

    reasons.sort();
    reasons.dedup();
    Ok(reasons)
}

fn tracking_shift_handoff_priority(reasons: &[String]) -> u8 {
    let mut priority = 0;
    for reason in reasons {
        priority = priority.max(match reason.as_str() {
            "High risk" => 100,
            "Open exception" => 90,
            "Escalation L3" => 85,
            "Escalation L2" => 80,
            "Customer update overdue" => 75,
            "Check call due" => 65,
            "Late-risk load" => 60,
            _ => 40,
        });
    }
    priority
}

fn tracking_active_escalation_event_level(load: &TrackingLoadRecord) -> Option<u8> {
    load.tracking_escalation_events
        .iter()
        .filter(|event| {
            normalized_timeline_detail(event.resolved_at.as_deref()).is_none()
                && tracking_related_task_is_open(Some(&event.state))
        })
        .map(|event| event.level)
        .max()
}

fn tracking_check_call_due(load: &TrackingLoadRecord) -> Result<bool, String> {
    let Some(next_call) = normalized_timeline_detail(load.next_check_call_due.as_deref()) else {
        return Ok(false);
    };
    if format_optional_timestamp(Some(&next_call)) == "-" {
        return Ok(false);
    }
    let due_at = tracking_parse_policy_timestamp(&next_call, "invalid_next_check_call_due")?;
    let now = tracking_parse_policy_timestamp(&load.updated_at, "invalid_tracking_now")?;
    Ok(due_at <= now)
}

fn tracking_shift_handoff_late_risk(load: &TrackingLoadRecord) -> bool {
    [
        load.tracking.as_deref(),
        load.exception_state.as_deref(),
        load.appointment_risk.as_deref(),
    ]
    .into_iter()
    .flatten()
    .map(tracking_policy_token)
    .any(|token| token.contains("late") || token.contains("missed_appointment"))
}

fn tracking_shift_handoff_board_view(board: TrackingShiftHandoffBoard) -> impl IntoView {
    view! {
        <section class="tracking-shift-handoff-board" aria-label="Tracking shift handoff board">
            <div class="tracking-board-header">
                <div>
                    <p class="eyebrow">"Shift Handoff"</p>
                    <h3>"Next Shift Work"</h3>
                </div>
                <a class="tracking-board-action" href=board.route>"Open view"</a>
            </div>
            <div class="tracking-inspector-list">
                {if board.rows.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No shift handoff work returned."</p> }.into_view()
                } else {
                    board.rows.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row" class:tracking-inspector-list-row-alert=row.requires_note>
                            <span>{row.load_number}</span>
                            <strong>
                                {format!(
                                    "{} | {} to {} | {}",
                                    row.detail,
                                    row.previous_owner,
                                    row.next_owner,
                                    row.handoff_at
                                )}
                                <a class="tracking-inline-link" href=row.action_route>" Handoff"</a>
                            </strong>
                        </div>
                    }).collect_view().into_view()
                }}
            </div>
        </section>
    }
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
    let reason_code_field = tracking_reason_code_body_field(load, "eta", &reason)?;

    let mut fields = vec![
        format!("\"eta\":\"{}\"", tracking_json_string(&eta)),
        format!("\"source\":\"{}\"", tracking_json_string(&source)),
        format!("\"confidence\":\"{}\"", tracking_json_string(&confidence)),
        format!("\"reason\":\"{}\"", tracking_json_string(&reason)),
        format!("\"timezone\":\"{}\"", tracking_json_string(&timezone)),
    ];
    if let Some(reason_code_field) = reason_code_field {
        fields.push(reason_code_field);
    }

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
    let reason_code_field = tracking_reason_code_body_field(load, "milestone", &reason)?;

    let mut fields = vec![
        format!("\"milestone\":\"{}\"", tracking_json_string(&milestone)),
        format!("\"timestamp\":\"{}\"", tracking_json_string(&timestamp)),
        format!("\"location\":\"{}\"", tracking_json_string(&location)),
        format!("\"reason\":\"{}\"", tracking_json_string(&reason)),
    ];
    if let Some(reason_code_field) = reason_code_field {
        fields.push(reason_code_field);
    }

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
    let reason_code_field = tracking_reason_code_body_field(load, "milestone", &reason)?;

    let mut fields = vec![
        format!("\"milestone\":\"{}\"", tracking_json_string(&milestone)),
        format!("\"timestamp\":\"{}\"", tracking_json_string(&timestamp)),
        format!("\"location\":\"{}\"", tracking_json_string(&location)),
        format!("\"reason\":\"{}\"", tracking_json_string(&reason)),
    ];
    if let Some(reason_code_field) = reason_code_field {
        fields.push(reason_code_field);
    }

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

fn tracking_closeout_rows(load: &TrackingLoadRecord) -> Vec<(String, String)> {
    let blockers = tracking_closeout_blockers(
        load,
        load.delivery_at.as_deref().unwrap_or(""),
        load.customer_update_state.as_deref().unwrap_or(""),
    );
    let blocker_text = tracking_closeout_blocker_text(&blockers);
    vec![
        (
            "Status".to_string(),
            tracking_closeout_status_label(load).to_string(),
        ),
        (
            "Delivered".to_string(),
            format_optional_timestamp(load.delivery_at.as_deref()),
        ),
        ("Final Location".to_string(), tracking_final_location(load)),
        ("POD".to_string(), tracking_closeout_pod_state(load)),
        (
            "Customer Update".to_string(),
            tracking_location_signal(load.customer_update_state.as_deref()),
        ),
        (
            "Open Exceptions".to_string(),
            if tracking_closeout_has_open_exception(load) {
                tracking_exception_label(load.exception_state.as_deref())
            } else {
                "Clear".to_string()
            },
        ),
        (
            "Open Tasks".to_string(),
            if tracking_closeout_has_open_tasks(load) {
                "Open".to_string()
            } else {
                "Clear".to_string()
            },
        ),
        ("Blockers".to_string(), blocker_text),
    ]
}

fn tracking_closeout_submission_plan(
    load: &TrackingLoadRecord,
    draft: &TrackingCloseoutDraft,
    permissions: TrackingCommandPermissions,
) -> Result<TrackingCloseoutSubmissionPlan, String> {
    if !permissions.can_update_tracking {
        return Err("tracking_update_not_permitted".to_string());
    }

    let delivered_at = tracking_required_draft_timestamp(&draft.delivered_at, "delivered_at")?;
    let final_location = tracking_required_draft_value(&draft.final_location, "final_location")?;
    let customer_update_state =
        tracking_required_draft_value(&draft.customer_update_state, "customer_update_state")?;
    let reason = tracking_required_draft_value(&draft.reason, "reason")?;
    let idempotency_key =
        tracking_required_draft_value(&draft.idempotency_key, "tracking_idempotency_key")?;
    let blockers = tracking_closeout_blockers(load, &delivered_at, &customer_update_state);
    let waiver_reason = normalized_timeline_detail(Some(&draft.waiver_reason));
    if !blockers.is_empty() {
        if !permissions.can_admin_tracking {
            if waiver_reason.is_some() {
                return Err("closeout_waiver_not_permitted".to_string());
            }
            return Err(tracking_closeout_primary_blocker_error(&blockers));
        }
        if waiver_reason.is_none() {
            return Err("closeout_waiver_reason_required".to_string());
        }
    }

    let mut fields = vec![
        format!(
            "\"delivered_at\":\"{}\"",
            tracking_json_string(&delivered_at)
        ),
        format!(
            "\"final_location\":\"{}\"",
            tracking_json_string(&final_location)
        ),
        format!(
            "\"customer_update_state\":\"{}\"",
            tracking_json_string(&customer_update_state)
        ),
        format!("\"reason\":\"{}\"", tracking_json_string(&reason)),
    ];
    if let Some(pod_document_id) = normalized_timeline_detail(Some(&draft.pod_document_id)) {
        fields.push(format!(
            "\"pod_document_id\":\"{}\"",
            tracking_json_string(&pod_document_id)
        ));
    }
    if let Some(waiver_reason) = waiver_reason {
        fields.push(format!(
            "\"waiver_reason\":\"{}\"",
            tracking_json_string(&waiver_reason)
        ));
        fields.push(format!(
            "\"waived_blockers\":\"{}\"",
            tracking_json_string(&tracking_closeout_blocker_text(&blockers))
        ));
    }

    Ok(TrackingCloseoutSubmissionPlan {
        route: format!(
            "POST /api/loadboard/loads/{}/tracking/closeout",
            urlencoding::encode(&load.id)
        ),
        csrf_header: TRACKING_CSRF_HEADER,
        idempotency_header: (TRACKING_IDEMPOTENCY_HEADER.to_string(), idempotency_key),
        body: format!("{{{}}}", fields.join(",")),
        status_effect: "load tracking closes after blockers clear",
        document_effect: "POD evidence links to closeout",
        audit_effect: if blockers.is_empty() {
            "closeout writes tracking audit event"
        } else {
            "closeout writes tracking audit event with blocker waiver evidence"
        },
    })
}

fn tracking_closeout_status_label(load: &TrackingLoadRecord) -> &'static str {
    if !tracking_closeout_blockers(
        load,
        load.delivery_at.as_deref().unwrap_or(""),
        load.customer_update_state.as_deref().unwrap_or(""),
    )
    .is_empty()
    {
        "Blocked"
    } else {
        "Ready"
    }
}

fn tracking_closeout_blockers(
    load: &TrackingLoadRecord,
    delivered_at: &str,
    customer_update_state: &str,
) -> Vec<TrackingCloseoutBlocker> {
    let mut blockers = Vec::new();

    if !tracking_status_is_delivered(load) {
        blockers.push(TrackingCloseoutBlocker {
            code: "delivery_milestone_missing",
            label: "Delivery milestone missing".to_string(),
            detail: "Record delivery arrival or departure before closeout".to_string(),
            waivable: true,
        });
    }
    if load.pod_required && !tracking_closeout_pod_received(load) {
        blockers.push(TrackingCloseoutBlocker {
            code: "pod_missing",
            label: "POD missing".to_string(),
            detail: "Required proof of delivery is not received".to_string(),
            waivable: true,
        });
    }
    if tracking_closeout_eta_conflicts(load, delivered_at) {
        blockers.push(TrackingCloseoutBlocker {
            code: "eta_conflicts",
            label: "ETA conflicts with final delivery time".to_string(),
            detail: "Current ETA is after the final delivery time".to_string(),
            waivable: true,
        });
    }
    if tracking_closeout_has_open_exception(load) {
        blockers.push(TrackingCloseoutBlocker {
            code: "open_exception",
            label: "Open tracking exception".to_string(),
            detail: tracking_exception_label(load.exception_state.as_deref()),
            waivable: true,
        });
    }
    if tracking_validate_closeout_customer_update(customer_update_state).is_err() {
        blockers.push(TrackingCloseoutBlocker {
            code: "customer_update_required",
            label: "Customer update required".to_string(),
            detail: "Send or waive the final customer update before closeout".to_string(),
            waivable: true,
        });
    }
    if tracking_closeout_has_open_tasks(load) {
        blockers.push(TrackingCloseoutBlocker {
            code: "open_task",
            label: "Open tracking task".to_string(),
            detail: "Close or waive open tracking tasks before closeout".to_string(),
            waivable: true,
        });
    }
    for requirement in &load.tracking_customer_requirements {
        if !requirement.closeout_blocking {
            continue;
        }
        let state = tracking_customer_requirement_state(load, requirement);
        if matches!(state, "current") {
            continue;
        }
        let key = tracking_policy_token(&requirement.requirement_key);
        if key.is_empty() {
            continue;
        }
        let Some(code) = tracking_customer_requirement_blocker_code(&key) else {
            continue;
        };
        blockers.push(TrackingCloseoutBlocker {
            code,
            label: tracking_customer_requirement_label(&key),
            detail: format!("Customer requirement is {}", tracking_operator_label(state)),
            waivable: true,
        });
    }

    blockers
}

fn tracking_customer_requirement_blocker_code(key: &str) -> Option<&'static str> {
    match key {
        "check_call_frequency" => Some("customer_requirement_check_call_frequency"),
        "milestone_updates" => Some("customer_requirement_milestone_updates"),
        "temperature_logs" => Some("customer_requirement_temperature_logs"),
        "pod_timing" => Some("customer_requirement_pod_timing"),
        "escalation_behavior" => Some("customer_requirement_escalation_behavior"),
        "customer_notification_timing" => Some("customer_requirement_customer_notification_timing"),
        _ => None,
    }
}

fn tracking_closeout_eta_conflicts(load: &TrackingLoadRecord, delivered_at: &str) -> bool {
    let Some(eta) = normalized_timeline_detail(load.eta.as_deref()) else {
        return false;
    };
    let Ok(eta) = tracking_parse_policy_timestamp(&eta, "invalid_eta") else {
        return false;
    };
    let Ok(delivered_at) = tracking_parse_policy_timestamp(delivered_at, "invalid_delivered_at")
    else {
        return false;
    };
    eta > delivered_at + chrono::Duration::minutes(30)
}

fn tracking_closeout_blocker_text(blockers: &[TrackingCloseoutBlocker]) -> String {
    if blockers.is_empty() {
        "Clear".to_string()
    } else {
        blockers
            .iter()
            .map(|blocker| blocker.label.clone())
            .collect::<Vec<_>>()
            .join(" | ")
    }
}

fn tracking_closeout_primary_blocker_error(blockers: &[TrackingCloseoutBlocker]) -> String {
    if blockers
        .iter()
        .any(|blocker| blocker.code == "delivery_milestone_missing")
    {
        "delivery_required_before_closeout".to_string()
    } else if blockers
        .iter()
        .any(|blocker| blocker.code == "open_exception")
        || blockers.iter().any(|blocker| blocker.code == "open_task")
        || blockers
            .iter()
            .any(|blocker| blocker.code == "eta_conflicts")
        || blockers
            .iter()
            .any(|blocker| blocker.code == "customer_update_required")
    {
        "tracking_closeout_blocked".to_string()
    } else if blockers.iter().any(|blocker| blocker.code == "pod_missing") {
        "pod_required".to_string()
    } else {
        "tracking_closeout_blocked".to_string()
    }
}

fn tracking_status_is_delivered(load: &TrackingLoadRecord) -> bool {
    matches!(
        load.status.trim().to_ascii_lowercase().as_str(),
        "delivered" | "closed"
    ) || tracking_milestone_is_recorded(load.delivery_departure_status.as_deref())
}

fn tracking_final_location(load: &TrackingLoadRecord) -> String {
    normalized_timeline_detail(load.current_location.as_deref())
        .or_else(|| normalized_timeline_detail(load.destination.as_deref()))
        .unwrap_or_else(|| "Missing".to_string())
}

fn tracking_closeout_pod_state(load: &TrackingLoadRecord) -> String {
    if !load.pod_required {
        return "Not required".to_string();
    }
    if tracking_closeout_pod_received(load) {
        "Received".to_string()
    } else {
        "Missing".to_string()
    }
}

fn tracking_closeout_pod_received(load: &TrackingLoadRecord) -> bool {
    load.related_documents.iter().any(|document| {
        document.document_type.trim().eq_ignore_ascii_case("pod")
            && matches!(
                document
                    .status
                    .as_deref()
                    .unwrap_or_default()
                    .trim()
                    .to_ascii_lowercase()
                    .as_str(),
                "received" | "approved" | "accepted" | "complete" | "completed"
            )
    })
}

fn tracking_closeout_has_open_exception(load: &TrackingLoadRecord) -> bool {
    load.exception_state
        .as_deref()
        .map(|state| {
            let state = state.trim().to_ascii_lowercase();
            !state.is_empty()
                && !matches!(
                    state.as_str(),
                    "clear" | "cleared" | "none" | "resolved" | "closed"
                )
        })
        .unwrap_or(false)
}

fn tracking_closeout_has_open_tasks(load: &TrackingLoadRecord) -> bool {
    load.related_tasks
        .iter()
        .any(|task| tracking_related_task_is_open(task.status.as_deref()))
}

fn tracking_validate_closeout_customer_update(value: &str) -> Result<(), String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "sent" | "delivered" | "not_required" | "not required" => Ok(()),
        _ => Err("customer_update_required".to_string()),
    }
}

fn tracking_data_quality_issues(
    load: &TrackingLoadRecord,
    now: &str,
) -> Vec<TrackingDataQualityIssue> {
    let mut issues = Vec::new();

    if tracking_active_status(&load.status) {
        if normalized_timeline_detail(
            load.pickup_window_start
                .as_deref()
                .or(load.pickup_at.as_deref()),
        )
        .is_none()
        {
            issues.push(tracking_data_quality_issue(
                load,
                "missing_pickup_window",
                "blocker",
                "appointment",
                "pickup_window",
                "Pickup appointment window is missing",
            ));
        }
        if normalized_timeline_detail(
            load.delivery_window_start
                .as_deref()
                .or(load.delivery_at.as_deref()),
        )
        .is_none()
        {
            issues.push(tracking_data_quality_issue(
                load,
                "missing_delivery_window",
                "blocker",
                "appointment",
                "delivery_window",
                "Delivery appointment window is missing",
            ));
        }
        if tracking_active_load_is_stale(load, now) {
            issues.push(tracking_data_quality_issue(
                load,
                "stale_active_load",
                "warning",
                "tracking",
                "updated_at",
                "Active load tracking is stale",
            ));
        }
    }

    if let Some(timezone) = normalized_timeline_detail(load.appointment_timezone.as_deref()) {
        if !tracking_data_quality_timezone_valid(&timezone) {
            issues.push(tracking_data_quality_issue(
                load,
                "invalid_timezone",
                "blocker",
                "appointment",
                "appointment_timezone",
                "Appointment timezone is invalid",
            ));
        }
    }

    if tracking_has_orphaned_timeline_event(load) {
        issues.push(tracking_data_quality_issue(
            load,
            "orphaned_tracking_event",
            "warning",
            "events",
            "route_timeline",
            "Tracking event is not tied to a known stop",
        ));
    }

    if tracking_has_impossible_location(load) {
        issues.push(tracking_data_quality_issue(
            load,
            "impossible_location",
            "blocker",
            "location",
            "current_location",
            "Current location requires review",
        ));
    }

    if !tracking_out_of_sequence_event_rows(load).is_empty() {
        issues.push(tracking_data_quality_issue(
            load,
            "out_of_sequence_tracking_events",
            "blocker",
            "events",
            "route_timeline",
            "Tracking sequence issues require review",
        ));
    }

    if tracking_missing_carrier_contact(load) {
        issues.push(tracking_data_quality_issue(
            load,
            "missing_carrier_contact",
            "warning",
            "carrier",
            "carrier_contact",
            "Carrier or driver contact is missing",
        ));
    }

    if tracking_eta_invalid(load) {
        issues.push(tracking_data_quality_issue(
            load,
            "invalid_eta",
            "blocker",
            "eta",
            "eta",
            "ETA is missing, invalid, or outside delivery controls",
        ));
    }

    issues
}

fn tracking_data_quality_rows(load: &TrackingLoadRecord, now: &str) -> Vec<TrackingDataQualityRow> {
    let issues = tracking_data_quality_issues(load, now);
    if issues.is_empty() {
        return Vec::new();
    }

    let report = tracking_data_quality_report(std::slice::from_ref(load), now);
    let mut rows = vec![TrackingDataQualityRow {
        label: format!("{} issues", report.issue_count),
        detail: format!(
            "{} | {} | {} | {} blockers",
            report.customer, report.carrier, report.queue, report.blocker_count
        ),
        correction_route: Some(format!(
            "/tracking?selected_id={}&quality=summary",
            urlencoding::encode(&load.id)
        )),
    }];

    rows.extend(issues.into_iter().map(|issue| TrackingDataQualityRow {
        label: tracking_location_signal(Some(issue.key)),
        detail: format!(
            "{} | {} | {} | {}",
            tracking_location_signal(Some(issue.severity)),
            issue.scope,
            issue.field,
            issue.detail
        ),
        correction_route: Some(issue.correction_route),
    }));
    rows
}

fn tracking_data_quality_report(
    loads: &[TrackingLoadRecord],
    now: &str,
) -> TrackingDataQualityReport {
    let mut issue_count = 0;
    let mut blocker_count = 0;
    let mut customer = None;
    let mut carrier = None;
    let mut queue = None;

    for load in loads {
        let issues = tracking_data_quality_issues(load, now);
        issue_count += issues.len();
        blocker_count += issues
            .iter()
            .filter(|issue| issue.severity == "blocker")
            .count();
        customer.get_or_insert_with(|| operator_text(load.customer.as_deref()));
        carrier.get_or_insert_with(|| operator_text(load.carrier.as_deref()));
        queue.get_or_insert_with(|| tracking_data_quality_queue(load));
    }

    TrackingDataQualityReport {
        company: "Company scope".to_string(),
        customer: customer.unwrap_or_else(|| "-".to_string()),
        carrier: carrier.unwrap_or_else(|| "-".to_string()),
        queue: queue.unwrap_or_else(|| "tracking".to_string()),
        issue_count,
        blocker_count,
    }
}

fn tracking_data_quality_scheduled_check_plan() -> TrackingDataQualityScheduledCheckPlan {
    TrackingDataQualityScheduledCheckPlan {
        route: "POST /api/loadboard/tracking/data-quality/run",
        rules: vec![
            "missing_pickup_window",
            "missing_delivery_window",
            "invalid_timezone",
            "orphaned_tracking_event",
            "impossible_location",
            "stale_active_load",
            "missing_carrier_contact",
            "invalid_eta",
        ],
        audit_effect: "scheduled quality checks write audit evidence",
    }
}

fn tracking_historical_analytics_report(
    loads: &[TrackingLoadRecord],
    filters: &TrackingHistoricalAnalyticsFilters,
    permissions: TrackingCommandPermissions,
    tenant_scope: &str,
) -> Result<TrackingHistoricalAnalyticsReport, String> {
    if !(permissions.can_view_tracking || permissions.can_export || permissions.can_admin_tracking)
    {
        return Err("tracking_analytics_not_permitted".to_string());
    }
    if tenant_scope.trim().is_empty() {
        return Err("company_scope_required".to_string());
    }

    let filtered = loads
        .iter()
        .filter(|load| tracking_historical_analytics_matches(load, filters))
        .collect::<Vec<_>>();
    let filtered_load_count = filtered.len();

    let mut late_reasons = BTreeMap::<String, usize>::new();
    let mut stale_update_count = 0;
    let mut detention_frequency = 0;
    let mut customer_escalation_count = 0;
    let mut reached_count = 0;
    let mut degraded_provider_signals = 0;
    let mut provider_signal_count = 0;
    let mut dwell_risk_by_facility = BTreeMap::<String, usize>::new();
    let mut closeout_complete_count = 0;

    for load in filtered.iter().copied() {
        if tracking_historical_is_stale(load) {
            stale_update_count += 1;
        }
        if tracking_historical_has_detention(load) {
            detention_frequency += 1;
        }
        customer_escalation_count += load
            .customer_escalations
            .iter()
            .filter(|escalation| !tracking_terminal_status(&escalation.state))
            .count();
        if tracking_historical_carrier_reached(load) {
            reached_count += 1;
        }
        if tracking_historical_closeout_complete(load) {
            closeout_complete_count += 1;
        }
        for reason in tracking_historical_late_reasons(load) {
            *late_reasons.entry(reason).or_insert(0) += 1;
        }
        for signal in &load.tracking_context {
            if tracking_historical_context_is_provider_signal(signal) {
                provider_signal_count += 1;
                if tracking_historical_provider_degraded(signal) {
                    degraded_provider_signals += 1;
                }
            }
        }
        for facility in tracking_historical_dwell_facilities(load) {
            *dwell_risk_by_facility.entry(facility).or_insert(0) += 1;
        }
    }

    let late_reason_count = late_reasons.values().sum();
    let late_reason_label = if late_reasons.is_empty() {
        "None".to_string()
    } else {
        late_reasons
            .iter()
            .map(|(reason, count)| format!("{reason}: {count}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let provider_uptime_label = if degraded_provider_signals == 0 {
        format!("{provider_signal_count} provider signals healthy")
    } else {
        format!(
            "{} degraded provider signal{}",
            degraded_provider_signals,
            if degraded_provider_signals == 1 {
                ""
            } else {
                "s"
            }
        )
    };
    let carrier_responsiveness_label = format!("{reached_count} of {filtered_load_count} reached");
    let facility_dwell_label = dwell_risk_by_facility
        .iter()
        .next()
        .map(|(facility, count)| {
            format!(
                "{} dwell risk{} at {}",
                count,
                if *count == 1 { "" } else { "s" },
                facility
            )
        })
        .unwrap_or_else(|| "No dwell risk".to_string());
    let metrics = vec![
        TrackingHistoricalAnalyticsMetric {
            label: "Late Reasons",
            value: late_reason_label,
        },
        TrackingHistoricalAnalyticsMetric {
            label: "Stale Update Frequency",
            value: format!("{stale_update_count} stale"),
        },
        TrackingHistoricalAnalyticsMetric {
            label: "Carrier Responsiveness",
            value: carrier_responsiveness_label.clone(),
        },
        TrackingHistoricalAnalyticsMetric {
            label: "Customer Escalations",
            value: format!("{customer_escalation_count} open"),
        },
        TrackingHistoricalAnalyticsMetric {
            label: "Provider Uptime",
            value: provider_uptime_label.clone(),
        },
        TrackingHistoricalAnalyticsMetric {
            label: "Facility Dwell",
            value: facility_dwell_label.clone(),
        },
        TrackingHistoricalAnalyticsMetric {
            label: "Detention Frequency",
            value: detention_frequency.to_string(),
        },
        TrackingHistoricalAnalyticsMetric {
            label: "Closeout Quality",
            value: format!("{closeout_complete_count} of {filtered_load_count} complete"),
        },
    ];
    let serialized_summary = tracking_historical_analytics_summary(
        filtered_load_count,
        stale_update_count,
        customer_escalation_count,
        detention_frequency,
        &metrics,
    );

    Ok(TrackingHistoricalAnalyticsReport {
        route: "GET /api/loadboard/loads/tracking/dashboard",
        export_route: "GET /api/loadboard/loads/tracking/export",
        tenant_scope: tenant_scope.trim().to_string(),
        filtered_load_count,
        late_reason_count,
        stale_update_count,
        customer_escalation_count,
        detention_frequency,
        provider_uptime_label,
        carrier_responsiveness_label,
        facility_dwell_label,
        metrics,
        redacted_fields: vec![
            "driver_contact",
            "precise_coordinates",
            "contact_details",
            "cost_data",
            "audit_sensitive_values",
            "internal_notes",
        ],
        serialized_summary,
        audit_effect: "tracking historical analytics emits tenant-scoped redacted aggregates only",
    })
}

fn tracking_historical_analytics_matches(
    load: &TrackingLoadRecord,
    filters: &TrackingHistoricalAnalyticsFilters,
) -> bool {
    tracking_optional_filter_matches(load.customer.as_deref(), filters.customer.as_deref())
        && tracking_optional_filter_matches(load.carrier.as_deref(), filters.carrier.as_deref())
        && tracking_optional_filter_matches(
            Some(&tracking_historical_lane(load)),
            filters.lane.as_deref(),
        )
        && tracking_historical_facility_matches(load, filters.facility.as_deref())
        && tracking_historical_provider_matches(load, filters.provider.as_deref())
        && tracking_optional_filter_matches(load.owner.as_deref(), filters.team.as_deref())
        && tracking_historical_date_matches(
            load,
            filters.date_from.as_deref(),
            filters.date_to.as_deref(),
        )
}

fn tracking_optional_filter_matches(value: Option<&str>, filter: Option<&str>) -> bool {
    let Some(filter) = filter
        .map(tracking_policy_token)
        .filter(|value| !value.is_empty())
    else {
        return true;
    };
    value
        .map(tracking_policy_token)
        .map(|value| value == filter)
        .unwrap_or(false)
}

fn tracking_historical_lane(load: &TrackingLoadRecord) -> String {
    format!(
        "{} -> {}",
        operator_text(load.origin.as_deref()),
        operator_text(load.destination.as_deref())
    )
}

fn tracking_historical_facility_matches(load: &TrackingLoadRecord, filter: Option<&str>) -> bool {
    let Some(filter) = filter
        .map(tracking_policy_token)
        .filter(|value| !value.is_empty())
    else {
        return true;
    };
    load.tracking_stops.iter().any(|stop| {
        stop.location
            .as_deref()
            .map(tracking_policy_token)
            .map(|value| value == filter)
            .unwrap_or(false)
    }) || load.facility_appointment_rules.iter().any(|rule| {
        rule.facility_name
            .as_deref()
            .map(tracking_policy_token)
            .map(|value| value == filter)
            .unwrap_or(false)
    })
}

fn tracking_historical_provider_matches(load: &TrackingLoadRecord, filter: Option<&str>) -> bool {
    let Some(filter) = filter
        .map(tracking_policy_token)
        .filter(|value| !value.is_empty())
    else {
        return true;
    };
    load.tracking_context.iter().any(|signal| {
        signal
            .provider
            .as_deref()
            .map(tracking_policy_token)
            .map(|value| value == filter)
            .unwrap_or(false)
    }) || load
        .tracking_source_health
        .iter()
        .any(|source| tracking_policy_token(&source.source) == filter)
        || load.gps_pings.iter().any(|ping| {
            ping.source
                .as_deref()
                .map(tracking_policy_token)
                .map(|value| value == filter)
                .unwrap_or(false)
        })
}

fn tracking_historical_date_matches(
    load: &TrackingLoadRecord,
    date_from: Option<&str>,
    date_to: Option<&str>,
) -> bool {
    let Some(date) = tracking_historical_load_date(load) else {
        return date_from.is_none() && date_to.is_none();
    };
    if let Some(from) = tracking_normalize_filter_date(date_from) {
        if date < from {
            return false;
        }
    }
    if let Some(to) = tracking_normalize_filter_date(date_to) {
        if date > to {
            return false;
        }
    }
    true
}

fn tracking_historical_load_date(load: &TrackingLoadRecord) -> Option<String> {
    [
        load.updated_at.as_str(),
        load.delivery_at.as_deref().unwrap_or_default(),
        load.pickup_at.as_deref().unwrap_or_default(),
    ]
    .iter()
    .filter_map(|value| tracking_normalize_filter_date(Some(value)))
    .next()
}

fn tracking_normalize_filter_date(value: Option<&str>) -> Option<String> {
    let value = value?.trim();
    if value.len() < 10 {
        return None;
    }
    let date = &value[..10];
    if date.chars().enumerate().all(|(index, ch)| {
        matches!(index, 4 | 7) && ch == '-' || !matches!(index, 4 | 7) && ch.is_ascii_digit()
    }) {
        Some(date.to_string())
    } else {
        None
    }
}

fn tracking_historical_is_stale(load: &TrackingLoadRecord) -> bool {
    [
        load.tracking.as_deref(),
        load.current_location_freshness.as_deref(),
        load.gps_status.as_deref(),
    ]
    .iter()
    .flatten()
    .any(|value| {
        let token = tracking_policy_token(value);
        token.contains("stale") || token.contains("missing") || token.contains("gap")
    })
}

fn tracking_historical_has_detention(load: &TrackingLoadRecord) -> bool {
    [
        load.tracking.as_deref(),
        load.exception_state.as_deref(),
        load.missed_appointment_reason.as_deref(),
    ]
    .iter()
    .flatten()
    .any(|value| tracking_policy_token(value).contains("detention"))
        || load.tracking_stops.iter().any(|stop| {
            tracking_policy_token(stop.exception_state.as_deref().unwrap_or_default())
                .contains("detention")
        })
        || load
            .tracking_reason_codes
            .iter()
            .any(|reason| tracking_policy_token(&reason.code).contains("detention"))
}

fn tracking_historical_carrier_reached(load: &TrackingLoadRecord) -> bool {
    load.check_calls.iter().any(|call| {
        call.contact_result
            .as_deref()
            .map(tracking_policy_token)
            .map(|value| matches!(value.as_str(), "reached" | "answered" | "confirmed"))
            .unwrap_or(false)
    }) || load
        .carrier_response_state
        .as_deref()
        .map(tracking_policy_token)
        .map(|value| matches!(value.as_str(), "reached" | "responsive" | "confirmed"))
        .unwrap_or(false)
}

fn tracking_historical_closeout_complete(load: &TrackingLoadRecord) -> bool {
    load.closeout_state
        .as_deref()
        .map(tracking_policy_token)
        .map(|value| {
            matches!(
                value.as_str(),
                "ready" | "complete" | "completed" | "closed"
            )
        })
        .unwrap_or(false)
        || (tracking_terminal_status(&load.status)
            && load.related_documents.iter().any(|document| {
                tracking_policy_token(&document.document_type) == "pod"
                    && matches!(
                        tracking_policy_token(document.status.as_deref().unwrap_or_default())
                            .as_str(),
                        "approved" | "ready" | "received"
                    )
            }))
}

fn tracking_historical_late_reasons(load: &TrackingLoadRecord) -> Vec<String> {
    let mut reasons = BTreeSet::new();
    for reason in &load.tracking_reason_codes {
        let category = tracking_policy_token(reason.category.as_deref().unwrap_or_default());
        let code = tracking_policy_token(&reason.code);
        let has_analytics_action = reason
            .required_actions
            .iter()
            .any(|action| tracking_policy_token(action) == "analytics");
        if category.contains("late")
            || category.contains("facility")
            || code.contains("late")
            || code.contains("delay")
            || has_analytics_action
        {
            reasons.insert(operator_text(Some(&reason.label)));
        }
    }
    if let Some(reason) = normalized_timeline_detail(load.missed_appointment_reason.as_deref()) {
        reasons.insert(reason);
    }
    if reasons.is_empty()
        && [
            load.tracking.as_deref(),
            load.exception_state.as_deref(),
            load.appointment_risk.as_deref(),
        ]
        .iter()
        .flatten()
        .any(|value| {
            let token = tracking_policy_token(value);
            token.contains("late") || token.contains("delay")
        })
    {
        reasons.insert("Late tracking".to_string());
    }
    reasons.into_iter().collect()
}

fn tracking_historical_context_is_provider_signal(signal: &TrackingExternalContextSignal) -> bool {
    normalized_timeline_detail(signal.provider.as_deref()).is_some()
        || normalized_timeline_detail(Some(&signal.context_type)).is_some()
}

fn tracking_historical_provider_degraded(signal: &TrackingExternalContextSignal) -> bool {
    [
        Some(signal.state.as_str()),
        signal.provider_state.as_deref(),
        signal.severity.as_deref(),
    ]
    .iter()
    .flatten()
    .any(|value| {
        matches!(
            tracking_policy_token(value).as_str(),
            "degraded" | "unavailable" | "offline" | "timeout" | "warning" | "critical" | "outage"
        )
    })
}

fn tracking_historical_dwell_facilities(load: &TrackingLoadRecord) -> Vec<String> {
    let mut facilities = BTreeSet::new();
    let has_dwell = tracking_historical_has_detention(load)
        || [
            load.tracking.as_deref(),
            load.exception_state.as_deref(),
            load.appointment_risk.as_deref(),
        ]
        .iter()
        .flatten()
        .any(|value| {
            let token = tracking_policy_token(value);
            token.contains("dwell") || token.contains("facility") || token.contains("waiting")
        });
    if has_dwell {
        for stop in &load.tracking_stops {
            if let Some(location) = normalized_timeline_detail(stop.location.as_deref()) {
                facilities.insert(location);
            }
        }
        for rule in &load.facility_appointment_rules {
            if let Some(facility) = normalized_timeline_detail(rule.facility_name.as_deref()) {
                facilities.insert(facility);
            }
        }
    }
    facilities.into_iter().collect()
}

fn tracking_historical_analytics_summary(
    filtered_load_count: usize,
    stale_update_count: usize,
    customer_escalation_count: usize,
    detention_frequency: usize,
    metrics: &[TrackingHistoricalAnalyticsMetric],
) -> String {
    let metric_summary = metrics
        .iter()
        .map(|metric| format!("{}={}", metric.label, metric.value))
        .collect::<Vec<_>>()
        .join("; ");
    format!(
        "tracking historical analytics loads={filtered_load_count}; stale={stale_update_count}; escalations={customer_escalation_count}; detention={detention_frequency}; {metric_summary}"
    )
}

fn tracking_data_quality_issue(
    load: &TrackingLoadRecord,
    key: &'static str,
    severity: &'static str,
    scope: &'static str,
    field: &'static str,
    detail: &str,
) -> TrackingDataQualityIssue {
    TrackingDataQualityIssue {
        key,
        severity,
        scope,
        field,
        detail: detail.to_string(),
        correction_route: format!(
            "/tracking?selected_id={}&quality={}",
            urlencoding::encode(&load.id),
            key
        ),
    }
}

fn tracking_active_status(status: &str) -> bool {
    !tracking_terminal_status(status)
}

fn tracking_active_load_is_stale(load: &TrackingLoadRecord, now: &str) -> bool {
    if load
        .current_location_freshness
        .as_deref()
        .map(|value| value.trim().eq_ignore_ascii_case("stale"))
        .unwrap_or(false)
    {
        return true;
    }

    let Ok(now) = tracking_parse_policy_timestamp(now, "invalid_tracking_now") else {
        return false;
    };
    let Ok(updated_at) =
        tracking_parse_policy_timestamp(&load.updated_at, "invalid_tracking_updated_at")
    else {
        return true;
    };
    (now - updated_at).num_minutes() > 240
}

fn tracking_data_quality_timezone_valid(value: &str) -> bool {
    matches!(value, "UTC" | "GMT" | "Company timezone") || value.starts_with("America/")
}

fn tracking_has_orphaned_timeline_event(load: &TrackingLoadRecord) -> bool {
    load.route_timeline.iter().any(|event| {
        event
            .stop_sequence
            .map(|sequence| {
                !load
                    .tracking_stops
                    .iter()
                    .any(|stop| stop.stop_sequence == sequence)
            })
            .unwrap_or(false)
    })
}

fn tracking_has_impossible_location(load: &TrackingLoadRecord) -> bool {
    [
        load.current_location.as_deref(),
        load.current_location_freshness.as_deref(),
        load.current_location_confidence.as_deref(),
        load.location_service_state.as_deref(),
    ]
    .into_iter()
    .flatten()
    .any(|value| {
        let value = value.to_ascii_lowercase();
        value.contains("impossible") || value.contains("invalid movement")
    })
}

fn tracking_missing_carrier_contact(load: &TrackingLoadRecord) -> bool {
    normalized_timeline_detail(load.carrier.as_deref()).is_some()
        && normalized_timeline_detail(load.carrier_dispatch_contact.as_deref()).is_none()
        && normalized_timeline_detail(load.carrier_dispatch_phone.as_deref()).is_none()
        && normalized_timeline_detail(load.carrier_dispatch_email.as_deref()).is_none()
        && normalized_timeline_detail(load.driver_contact.as_deref()).is_none()
        && normalized_timeline_detail(load.driver_phone.as_deref()).is_none()
}

fn tracking_eta_invalid(load: &TrackingLoadRecord) -> bool {
    let Some(eta) = normalized_timeline_detail(load.eta.as_deref()) else {
        return true;
    };
    if tracking_parse_policy_timestamp(&eta, "invalid_eta").is_err() {
        return true;
    }
    if let Some(delivery_end) = normalized_timeline_detail(load.delivery_window_end.as_deref()) {
        if tracking_parse_policy_timestamp(&delivery_end, "invalid_delivery_window").is_ok()
            && eta > delivery_end
        {
            return true;
        }
    }
    false
}

fn tracking_data_quality_queue(load: &TrackingLoadRecord) -> String {
    load.related_tasks
        .iter()
        .filter(|task| tracking_related_task_is_open(task.status.as_deref()))
        .find_map(|task| normalized_timeline_detail(task.queue.as_deref()))
        .unwrap_or_else(|| "tracking".to_string())
}

fn tracking_validate_route_milestone_sequence(
    load_id: &str,
    events: &[TrackingRouteMilestoneEvent],
) -> Result<TrackingRouteMilestoneValidationResult, String> {
    let mut prior_rank = 0_u8;
    let mut prior_timestamp: Option<chrono::DateTime<chrono::FixedOffset>> = None;
    let mut seen = Vec::new();

    for event in events {
        let milestone = tracking_route_milestone_key(&event.milestone)?;
        let rank = tracking_route_milestone_rank(milestone);
        let timestamp =
            tracking_parse_policy_timestamp(&event.timestamp, "invalid_route_milestone_timestamp")?;
        let source = tracking_required_draft_value(&event.source, "source")?;

        if seen.iter().any(|seen| *seen == milestone) {
            return Ok(tracking_route_milestone_invalid(
                load_id,
                "duplicate_route_milestone",
                tracking_route_milestone_next_expected(prior_rank),
            ));
        }
        if let Some(prior_timestamp) = prior_timestamp {
            if timestamp < prior_timestamp {
                return Ok(tracking_route_milestone_invalid(
                    load_id,
                    "milestone_timestamp_before_prior_event",
                    tracking_route_milestone_next_expected(prior_rank),
                ));
            }
        }

        if rank <= prior_rank {
            return Ok(tracking_route_milestone_invalid(
                load_id,
                "route_milestone_out_of_order",
                tracking_route_milestone_next_expected(prior_rank),
            ));
        }

        if let Some(required) = tracking_route_milestone_missing_requirement(rank, &seen) {
            return Ok(tracking_route_milestone_invalid(
                load_id,
                required,
                tracking_route_milestone_next_expected(prior_rank),
            ));
        }

        if tracking_policy_token(&source).is_empty() {
            return Err("source_required".to_string());
        }
        seen.push(milestone);
        prior_rank = rank;
        prior_timestamp = Some(timestamp);
    }

    Ok(TrackingRouteMilestoneValidationResult {
        state: "valid",
        next_expected: tracking_route_milestone_next_expected(prior_rank),
        blocker: None,
        correction_route: None,
        audit_effect: "route milestone validation and correction require audit evidence",
    })
}

fn tracking_route_milestone_invalid(
    load_id: &str,
    blocker: &str,
    next_expected: &'static str,
) -> TrackingRouteMilestoneValidationResult {
    TrackingRouteMilestoneValidationResult {
        state: "invalid",
        next_expected,
        blocker: Some(blocker.to_string()),
        correction_route: Some(format!(
            "/loads/{}?section=events&correction=route_milestone",
            urlencoding::encode(load_id)
        )),
        audit_effect: "route milestone validation and correction require audit evidence",
    }
}

fn tracking_route_milestone_key(value: &str) -> Result<&'static str, String> {
    match tracking_policy_token(value).as_str() {
        "pickup_arrival" | "pickup_arrived" | "pickup_at_shipper" => Ok("pickup_arrival"),
        "pickup_departure" | "pickup_departed" | "departed_shipper" => Ok("pickup_departure"),
        "in_transit" | "transit" | "enroute" | "en_route" => Ok("in_transit"),
        "delivery_arrival" | "delivery_arrived" | "arrived_receiver" => Ok("delivery_arrival"),
        "delivery_departure" | "delivery_departed" | "departed_receiver" | "delivered" => {
            Ok("delivery_departure")
        }
        "closeout" | "closed" | "tracking_closeout" => Ok("closeout"),
        _ => Err("invalid_route_milestone".to_string()),
    }
}

fn tracking_route_milestone_rank(value: &str) -> u8 {
    match value {
        "pickup_arrival" => 1,
        "pickup_departure" => 2,
        "in_transit" => 3,
        "delivery_arrival" => 4,
        "delivery_departure" => 5,
        "closeout" => 6,
        _ => 0,
    }
}

fn tracking_route_milestone_missing_requirement(
    rank: u8,
    seen: &[&'static str],
) -> Option<&'static str> {
    match rank {
        2 if !seen.contains(&"pickup_arrival") => Some("pickup_arrival_required"),
        3 if !seen.contains(&"pickup_departure") => Some("pickup_departure_required"),
        4 if !seen.contains(&"pickup_arrival") => Some("pickup_arrival_required"),
        4 if !seen.contains(&"pickup_departure") => Some("pickup_departure_required"),
        5 if !seen.contains(&"delivery_arrival") => Some("delivery_arrival_required"),
        6 if !seen.contains(&"delivery_departure") => Some("delivery_departure_required"),
        _ => None,
    }
}

fn tracking_route_milestone_next_expected(rank: u8) -> &'static str {
    match rank {
        0 => "pickup arrival",
        1 => "pickup departure",
        2 => "in transit",
        3 => "delivery arrival",
        4 => "delivery departure",
        5 => "closeout",
        _ => "route complete",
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
    tracking_validate_carrier_update_method_for_load(load, &channel, &draft.reason)?;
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
    match tracking_carrier_method_token(channel).as_str() {
        "email" | "driver_phone" | "sms" | "carrier_portal" | "edi" | "manual_update" | "eld"
        | "gps_provider" | "webhook" => Ok(()),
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
    if !permissions.can_send_customer_update {
        return Err("customer_update_not_permitted".to_string());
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
    let message = tracking_redact_customer_update_message(&message, &redaction_state)?;
    let idempotency_key =
        tracking_required_draft_value(&draft.idempotency_key, "tracking_idempotency_key")?;
    let template = template_id
        .as_deref()
        .map(|template_id| {
            tracking_customer_notification_template(template_id, &channel, &redaction_state)
        })
        .transpose()?;
    let customer_policy_id = tracking_customer_update_policy_id(load);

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
        format!(
            "\"customer_policy_id\":\"{}\"",
            tracking_json_string(&customer_policy_id)
        ),
    ];
    if let (Some(template_id), Some(template)) = (template_id, template) {
        fields.push(format!(
            "\"template_id\":\"{}\"",
            tracking_json_string(&template_id)
        ));
        fields.push(format!(
            "\"template_category\":\"{}\"",
            tracking_json_string(template.category)
        ));
        fields.push(format!(
            "\"template_version\":\"{}\"",
            tracking_json_string(template.version)
        ));
        fields.push(format!(
            "\"redaction_profile\":\"{}\"",
            tracking_json_string(template.redaction_profile)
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
        audit_effect: if message_mode.eq_ignore_ascii_case("template") {
            "customer update template usage is audited"
        } else {
            "customer update requires audit event"
        },
    })
}

fn tracking_customer_communication_workflow(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Vec<TrackingCustomerCommunicationWorkflowItem> {
    let _route = format!(
        "POST /api/loadboard/loads/{}/tracking/customer-updates",
        urlencoding::encode(&load.id)
    );
    let enabled = permissions.can_send_customer_update;
    let reason = if enabled {
        None
    } else {
        Some("Customer update permission required")
    };

    [
        (
            "eta_change",
            "eta_change_customer_notice",
            "ETA change approved for customer notice",
        ),
        (
            "late_risk",
            "late_risk_customer_notice",
            "Late risk approved for customer notice",
        ),
        (
            "delivered",
            "delivered_customer_notice",
            "Delivered status approved for customer notice",
        ),
        (
            "exception_update",
            "exception_update_customer_notice",
            "Exception update approved for customer notice",
        ),
        (
            "tracking_restored",
            "tracking_restored_customer_notice",
            "Tracking restored approved for customer notice",
        ),
    ]
    .into_iter()
    .filter_map(|(category, template_id, trigger)| {
        tracking_customer_notification_templates()
            .iter()
            .any(|template| {
                template.category == category
                    && template.id == template_id
                    && template.approved
                    && template.customer_policy_required
            })
            .then_some(TrackingCustomerCommunicationWorkflowItem {
                category,
                template_id,
                trigger,
                enabled,
                permission: "loads.tracking.customer_update",
                redaction_required: true,
                audit_operation: "tracking_customer_update_logged",
                reason,
            })
    })
    .collect()
}

fn tracking_customer_notification_templates() -> &'static [TrackingCustomerNotificationTemplate] {
    &[
        TrackingCustomerNotificationTemplate {
            id: "late_risk_customer_notice",
            category: "late_risk",
            version: "v1",
            approved: true,
            allowed_channels: &["email", "portal", "sms"],
            redaction_profile: "customer_tracking_standard",
            customer_policy_required: true,
        },
        TrackingCustomerNotificationTemplate {
            id: "eta_change_customer_notice",
            category: "eta_change",
            version: "v1",
            approved: true,
            allowed_channels: &["email", "portal", "sms", "edi"],
            redaction_profile: "customer_tracking_standard",
            customer_policy_required: true,
        },
        TrackingCustomerNotificationTemplate {
            id: "late_eta_customer_notice",
            category: "eta_change",
            version: "v1",
            approved: true,
            allowed_channels: &["email", "portal", "sms", "edi"],
            redaction_profile: "customer_tracking_standard",
            customer_policy_required: true,
        },
        TrackingCustomerNotificationTemplate {
            id: "delivered_customer_notice",
            category: "delivered",
            version: "v1",
            approved: true,
            allowed_channels: &["email", "portal", "sms", "edi"],
            redaction_profile: "customer_tracking_standard",
            customer_policy_required: true,
        },
        TrackingCustomerNotificationTemplate {
            id: "missed_appointment_customer_notice",
            category: "missed_appointment",
            version: "v1",
            approved: true,
            allowed_channels: &["email", "portal"],
            redaction_profile: "customer_tracking_exception",
            customer_policy_required: true,
        },
        TrackingCustomerNotificationTemplate {
            id: "exception_update_customer_notice",
            category: "exception_update",
            version: "v1",
            approved: true,
            allowed_channels: &["email", "portal"],
            redaction_profile: "customer_tracking_exception",
            customer_policy_required: true,
        },
        TrackingCustomerNotificationTemplate {
            id: "tracking_restored_customer_notice",
            category: "tracking_restored",
            version: "v1",
            approved: true,
            allowed_channels: &["email", "portal"],
            redaction_profile: "customer_tracking_standard",
            customer_policy_required: true,
        },
    ]
}

fn tracking_customer_notification_template(
    template_id: &str,
    channel: &str,
    redaction_state: &str,
) -> Result<TrackingCustomerNotificationTemplate, String> {
    let template = tracking_customer_notification_templates()
        .iter()
        .copied()
        .find(|template| template.id == template_id && template.approved)
        .ok_or_else(|| "customer_update_template_not_approved".to_string())?;
    if !template
        .allowed_channels
        .iter()
        .any(|allowed| allowed.eq_ignore_ascii_case(channel))
    {
        return Err("customer_update_template_channel_not_allowed".to_string());
    }
    if !redaction_state.eq_ignore_ascii_case("redacted") {
        return Err("customer_update_redaction_required".to_string());
    }
    Ok(template)
}

fn tracking_customer_update_policy_id(load: &TrackingLoadRecord) -> String {
    let customer = load
        .customer
        .as_deref()
        .map(|value| {
            value
                .trim()
                .to_ascii_lowercase()
                .chars()
                .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
                .collect::<String>()
        })
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "default_customer".to_string());
    format!("{customer}_tracking_policy")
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

fn tracking_redact_customer_update_message(
    message: &str,
    redaction_state: &str,
) -> Result<String, String> {
    if !redaction_state.eq_ignore_ascii_case("redacted") {
        return Err("customer_update_redaction_required".to_string());
    }

    let normalized = message.to_ascii_lowercase();
    let restricted_markers = [
        "driver_phone",
        "driver phone",
        "driver_email",
        "driver email",
        "internal note",
        "internal_notes",
        "rate ",
        "rate:",
        "margin",
        "cost",
        "precise coordinate",
        "gps coordinate",
    ];
    let contains_restricted_marker = restricted_markers
        .iter()
        .any(|marker| normalized.contains(marker));
    let contains_phone_like_value = normalized
        .split_whitespace()
        .any(|token| token.chars().filter(|ch| ch.is_ascii_digit()).count() >= 7);
    let contains_money_like_value = normalized.contains('$');

    if contains_restricted_marker || contains_phone_like_value || contains_money_like_value {
        Ok("[redacted]".to_string())
    } else {
        Ok(message.to_string())
    }
}

fn tracking_customer_escalation_submission_plan(
    load: &TrackingLoadRecord,
    draft: &TrackingCustomerEscalationDraft,
    permissions: TrackingCommandPermissions,
) -> Result<TrackingCustomerEscalationSubmissionPlan, String> {
    if !permissions.can_update_tracking {
        return Err("tracking_update_not_permitted".to_string());
    }

    let owner = tracking_required_draft_value(&draft.owner, "owner")?;
    let reason = tracking_required_draft_value(&draft.reason, "reason")?;
    let severity = tracking_required_draft_value(&draft.severity, "severity")?;
    tracking_validate_customer_escalation_severity(&severity)?;
    let next_action = tracking_required_draft_value(&draft.next_action, "next_action")?;
    let eta_context =
        tracking_optional_draft_timestamp(&draft.eta_context, "customer_escalation_eta")?;
    let idempotency_key =
        tracking_required_draft_value(&draft.idempotency_key, "tracking_idempotency_key")?;

    let mut fields = vec![
        format!("\"owner\":\"{}\"", tracking_json_string(&owner)),
        format!("\"reason\":\"{}\"", tracking_json_string(&reason)),
        format!("\"severity\":\"{}\"", tracking_json_string(&severity)),
        format!("\"next_action\":\"{}\"", tracking_json_string(&next_action)),
        "\"saved_view\":\"customer_escalations\"".to_string(),
    ];
    if let Some(eta_context) = eta_context {
        fields.push(format!(
            "\"eta_context\":\"{}\"",
            tracking_json_string(&eta_context)
        ));
    }

    Ok(TrackingCustomerEscalationSubmissionPlan {
        route: format!(
            "POST /api/loadboard/loads/{}/tracking/customer-escalations",
            urlencoding::encode(&load.id)
        ),
        csrf_header: TRACKING_CSRF_HEADER,
        idempotency_header: (TRACKING_IDEMPOTENCY_HEADER.to_string(), idempotency_key),
        body: format!("{{{}}}", fields.join(",")),
        saved_view_effect: "customer escalation appears in the Customer Escalations saved view",
        inspector_effect:
            "customer escalation owner reason severity next action and audit route appear in inspector",
        audit_effect: "customer escalation create update and resolution require audit events",
    })
}

fn tracking_validate_customer_escalation_severity(severity: &str) -> Result<(), String> {
    if tracking_customer_escalation_severity_label(severity).is_some() {
        Ok(())
    } else {
        Err("invalid_customer_escalation_severity".to_string())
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
        | "check_call_due"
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

fn tracking_check_call_reminders(
    load: &TrackingLoadRecord,
    policy: &TrackingCheckCallReminderPolicy,
) -> Result<Vec<TrackingCheckCallReminder>, String> {
    if tracking_terminal_status(&load.status)
        || tracking_has_active_task_for_condition(load, "check_call_due")
    {
        return Ok(Vec::new());
    }

    let now = tracking_parse_policy_timestamp(&policy.now, "invalid_tracking_now")?;
    if policy.default_interval_minutes <= 0 || policy.due_soon_minutes < 0 {
        return Err("invalid_check_call_reminder_policy".to_string());
    }

    let mut applied_interval = policy.default_interval_minutes;
    let mut queue = "tracking".to_string();
    let mut priority = "normal".to_string();
    let mut assign_to_owner = false;
    let mut reasons = vec!["default tracking rule".to_string()];

    for (source, value, rules) in [
        (
            "status rule",
            Some(load.status.as_str()),
            policy.status_rules.as_slice(),
        ),
        (
            "carrier rule",
            load.carrier.as_deref(),
            policy.carrier_rules.as_slice(),
        ),
        (
            "customer rule",
            load.customer.as_deref(),
            policy.customer_rules.as_slice(),
        ),
    ] {
        if let Some(rule) = tracking_check_call_matching_rule(value, rules) {
            if rule.interval_minutes <= 0 {
                return Err("invalid_check_call_reminder_policy".to_string());
            }
            if rule.interval_minutes <= applied_interval {
                applied_interval = rule.interval_minutes;
                if let Some(rule_queue) = normalized_timeline_detail(rule.queue.as_deref()) {
                    queue = rule_queue;
                }
                if let Some(rule_priority) = normalized_timeline_detail(Some(&rule.priority)) {
                    priority = rule_priority;
                }
                assign_to_owner = rule.assign_to_owner;
            }
            reasons.push(format!("{source}: {}", rule.match_value));
        }
    }

    if tracking_check_call_has_open_exception(load.exception_state.as_deref()) {
        reasons.push("open exception".to_string());
    }
    if tracking_check_call_appointment_watch(load, now)? {
        reasons.push("appointment window".to_string());
    }

    let anchor = match tracking_latest_check_call_timestamp(load) {
        Some(value) => tracking_parse_policy_timestamp(&value, "invalid_tracking_timestamp")?,
        None => {
            reasons.push("no check call on record".to_string());
            now
        }
    };
    let due_at = anchor + chrono::Duration::minutes(applied_interval);
    let minutes_until_due = (due_at - now).num_minutes();
    if minutes_until_due > policy.due_soon_minutes {
        return Ok(Vec::new());
    }

    Ok(vec![TrackingCheckCallReminder {
        condition_key: "check_call_due",
        title: format!("Call carrier for {}", load.load_number),
        task_type: "tracking_check",
        queue,
        owner: if assign_to_owner {
            normalized_timeline_detail(load.owner.as_deref())
        } else {
            None
        },
        priority,
        due_at: tracking_policy_timestamp_string(due_at),
        reason: reasons.join(" | "),
        route: "POST /api/dashboard/actions/create-task",
        audit_effect: "check-call reminder generation requires audit evidence",
    }])
}

fn tracking_check_call_matching_rule<'a>(
    value: Option<&str>,
    rules: &'a [TrackingCheckCallReminderRule],
) -> Option<&'a TrackingCheckCallReminderRule> {
    let value = tracking_policy_token(value?);
    rules
        .iter()
        .filter(|rule| tracking_policy_token(&rule.match_value) == value)
        .min_by_key(|rule| rule.interval_minutes)
}

fn tracking_check_call_has_open_exception(value: Option<&str>) -> bool {
    value
        .map(tracking_policy_token)
        .map(|token| !token.is_empty() && !matches!(token.as_str(), "clear" | "none" | "resolved"))
        .unwrap_or(false)
}

fn tracking_check_call_appointment_watch(
    load: &TrackingLoadRecord,
    now: chrono::DateTime<chrono::FixedOffset>,
) -> Result<bool, String> {
    for value in [load.pickup_at.as_deref(), load.delivery_at.as_deref()] {
        if let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) {
            let timestamp = tracking_parse_policy_timestamp(value, "invalid_tracking_timestamp")?;
            let minutes = (timestamp - now).num_minutes();
            if (-30..=120).contains(&minutes) {
                return Ok(true);
            }
        }
    }
    Ok(false)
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
    let reason_code_field = tracking_reason_code_body_field(load, "exception", &reason)?;

    let mut fields = vec![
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
    if let Some(reason_code_field) = reason_code_field {
        fields.push(reason_code_field);
    }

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
    let reason_code_field = tracking_reason_code_body_field(load, "exception", &reason)?;

    let mut fields = vec![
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
    if let Some(reason_code_field) = reason_code_field {
        fields.push(reason_code_field);
    }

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

fn tracking_stloads_visibility_retry_plan(
    load: &TrackingLoadRecord,
    draft: &TrackingStloadsVisibilityRetryDraft,
    permissions: TrackingCommandPermissions,
) -> Result<TrackingStloadsVisibilityRetryPlan, String> {
    if !permissions.can_update_tracking {
        return Err("tracking_update_not_permitted".to_string());
    }

    let issue_id = tracking_required_draft_value(&draft.issue_id, "issue_id")?;
    let action = tracking_required_draft_value(&draft.action, "action")?.to_ascii_lowercase();
    tracking_validate_stloads_visibility_action(&action)?;
    let requested_at = tracking_required_draft_timestamp(&draft.requested_at, "requested_at")?;
    let reason = tracking_required_draft_value(&draft.reason, "reason")?;
    let idempotency_key =
        tracking_required_draft_value(&draft.idempotency_key, "tracking_idempotency_key")?;
    let issue = load
        .stloads_visibility_issues
        .iter()
        .find(|issue| issue.issue_id.eq_ignore_ascii_case(&issue_id))
        .ok_or_else(|| "stloads_visibility_issue_not_found".to_string())?;

    if !issue.retry_eligible {
        return Err("stloads_visibility_retry_not_eligible".to_string());
    }
    let issue_type = tracking_stloads_visibility_issue_label(&issue.issue_type)
        .ok_or_else(|| "invalid_stloads_visibility_issue_type".to_string())?;
    let loadboard_record_id = normalized_timeline_detail(issue.loadboard_record_id.as_deref())
        .ok_or_else(|| "stloads_record_required".to_string())?;

    let fields = vec![
        format!("\"issue_id\":\"{}\"", tracking_json_string(&issue_id)),
        format!("\"action\":\"{}\"", tracking_json_string(&action)),
        format!(
            "\"requested_at\":\"{}\"",
            tracking_json_string(&requested_at)
        ),
        format!("\"reason\":\"{}\"", tracking_json_string(&reason)),
        format!(
            "\"issue_type\":\"{}\"",
            tracking_json_string(&issue.issue_type)
        ),
        format!("\"issue_label\":\"{}\"", tracking_json_string(issue_type)),
        format!(
            "\"loadboard_record_id\":\"{}\"",
            tracking_json_string(&loadboard_record_id)
        ),
    ];

    Ok(TrackingStloadsVisibilityRetryPlan {
        route: format!(
            "POST /api/loadboard/loads/{}/tracking/stloads-visibility/{}/{}",
            urlencoding::encode(&load.id),
            urlencoding::encode(&issue_id),
            urlencoding::encode(&action)
        ),
        csrf_header: TRACKING_CSRF_HEADER,
        idempotency_header: (TRACKING_IDEMPOTENCY_HEADER.to_string(), idempotency_key),
        body: format!("{{{}}}", fields.join(",")),
        record_link_effect: "STLoads visibility issue links to the loadboard record of record",
        retry_effect: "retry is queued only for retryable STLoads visibility issues",
        audit_effect:
            "STLoads visibility retry suppress and resolution actions require audit events",
    })
}

fn tracking_validate_stloads_visibility_action(action: &str) -> Result<(), String> {
    match action {
        "retry" | "suppress" | "resolve" => Ok(()),
        _ => Err("invalid_stloads_visibility_action".to_string()),
    }
}

fn tracking_integration_failure_action_plan(
    load: &TrackingLoadRecord,
    draft: &TrackingIntegrationFailureActionDraft,
    permissions: TrackingCommandPermissions,
) -> Result<TrackingIntegrationFailureActionPlan, String> {
    if !permissions.can_update_tracking {
        return Err("tracking_update_not_permitted".to_string());
    }

    let failure_id = tracking_required_draft_value(&draft.failure_id, "failure_id")?;
    let action = tracking_required_draft_value(&draft.action, "action")?.to_ascii_lowercase();
    tracking_validate_integration_failure_action(&action)?;
    let requested_at = tracking_required_draft_timestamp(&draft.requested_at, "requested_at")?;
    let reason = tracking_required_draft_value(&draft.reason, "reason")?;
    let idempotency_key =
        tracking_required_draft_value(&draft.idempotency_key, "tracking_idempotency_key")?;
    let failure = tracking_integration_failure_action_item(load, &failure_id)
        .ok_or_else(|| "integration_failure_not_found".to_string())?;

    if action == "retry" && !failure.retry_eligible {
        return Err("integration_failure_retry_not_eligible".to_string());
    }

    let fields = vec![
        format!("\"failure_id\":\"{}\"", tracking_json_string(&failure_id)),
        format!(
            "\"failure_type\":\"{}\"",
            tracking_json_string(&failure.failure_type)
        ),
        format!(
            "\"failure_label\":\"{}\"",
            tracking_json_string(&failure.label)
        ),
        format!("\"action\":\"{}\"", tracking_json_string(&action)),
        format!(
            "\"requested_at\":\"{}\"",
            tracking_json_string(&requested_at)
        ),
        format!("\"reason\":\"{}\"", tracking_json_string(&reason)),
        format!(
            "\"retry_count\":{}",
            tracking_json_string(&failure.retry_count.to_string())
        ),
    ];

    Ok(TrackingIntegrationFailureActionPlan {
        route: format!(
            "POST /api/loadboard/loads/{}/tracking/integration-failures/{}/{}",
            urlencoding::encode(&load.id),
            urlencoding::encode(&failure_id),
            urlencoding::encode(&action)
        ),
        csrf_header: TRACKING_CSRF_HEADER,
        idempotency_header: (TRACKING_IDEMPOTENCY_HEADER.to_string(), idempotency_key),
        body: format!("{{{}}}", fields.join(",")),
        retry_effect: "integration retry records retry state and next retry time",
        suppression_effect: "integration suppression records suppression reason",
        audit_effect: "integration failure retry and suppression actions require audit events",
    })
}

fn tracking_integration_failure_action_item(
    load: &TrackingLoadRecord,
    failure_id: &str,
) -> Option<TrackingIntegrationFailureQueueItem> {
    load.integration_failures
        .iter()
        .find(|failure| failure.failure_id.eq_ignore_ascii_case(failure_id))
        .and_then(|failure| TrackingIntegrationFailureQueueItem::from_failure(load, failure))
        .or_else(|| {
            load.stloads_visibility_issues
                .iter()
                .find(|issue| issue.issue_id.eq_ignore_ascii_case(failure_id))
                .and_then(|issue| {
                    TrackingIntegrationFailureQueueItem::from_stloads_issue(load, issue)
                })
        })
}

fn tracking_validate_integration_failure_action(action: &str) -> Result<(), String> {
    match action {
        "retry" | "suppress" => Ok(()),
        _ => Err("invalid_integration_failure_action".to_string()),
    }
}

fn tracking_notification_failure_action_plan(
    load: &TrackingLoadRecord,
    draft: &TrackingNotificationFailureActionDraft,
    permissions: TrackingCommandPermissions,
) -> Result<TrackingNotificationFailureActionPlan, String> {
    if !tracking_can_handle_notification_failure(permissions) {
        return Err("tracking_notification_failure_action_not_permitted".to_string());
    }

    let failure_id = tracking_required_draft_value(&draft.failure_id, "failure_id")?;
    let action = tracking_required_draft_value(&draft.action, "action")?.to_ascii_lowercase();
    tracking_validate_notification_failure_action(&action)?;
    let requested_at = tracking_required_draft_timestamp(&draft.requested_at, "requested_at")?;
    let reason = tracking_required_draft_value(&draft.reason, "reason")?;
    let actor = tracking_required_draft_value(&draft.actor, "actor")?;
    let idempotency_key =
        tracking_required_draft_value(&draft.idempotency_key, "tracking_idempotency_key")?;
    let failure = load
        .notification_failures
        .iter()
        .find(|failure| failure.failure_id.eq_ignore_ascii_case(&failure_id))
        .filter(|failure| tracking_notification_failure_label(&failure.failure_type).is_some())
        .ok_or_else(|| "notification_failure_not_found".to_string())?;

    match action.as_str() {
        "retry" if !failure.retry_eligible => {
            return Err("notification_failure_retry_not_available".to_string())
        }
        "suppress" if !failure.suppress_eligible => {
            return Err("notification_failure_suppress_not_available".to_string())
        }
        "escalate" if !failure.escalate_eligible => {
            return Err("notification_failure_escalation_not_available".to_string())
        }
        _ => {}
    }

    let fields = vec![
        format!("\"failure_id\":\"{}\"", tracking_json_string(&failure_id)),
        format!(
            "\"failure_type\":\"{}\"",
            tracking_json_string(&failure.failure_type)
        ),
        format!("\"action\":\"{}\"", tracking_json_string(&action)),
        format!(
            "\"requested_at\":\"{}\"",
            tracking_json_string(&requested_at)
        ),
        format!("\"reason\":\"{}\"", tracking_json_string(&reason)),
        format!("\"actor\":\"{}\"", tracking_json_string(&actor)),
        format!(
            "\"retry_count\":{}",
            tracking_json_string(&failure.retry_count.to_string())
        ),
    ];

    Ok(TrackingNotificationFailureActionPlan {
        route: format!(
            "POST /api/loadboard/loads/{}/tracking/notification-failures/{}/{}",
            urlencoding::encode(&load.id),
            urlencoding::encode(&failure_id),
            urlencoding::encode(&action)
        ),
        csrf_header: TRACKING_CSRF_HEADER,
        idempotency_header: (TRACKING_IDEMPOTENCY_HEADER.to_string(), idempotency_key),
        body: format!("{{{}}}", fields.join(",")),
        delivery_effect:
            "notification failure actions queue only permitted retry suppress or escalation work",
        audit_effect:
            "notification failure handling writes route-owned retry suppress or escalation audit events",
    })
}

fn tracking_validate_notification_failure_action(action: &str) -> Result<(), String> {
    match action {
        "retry" | "suppress" | "escalate" => Ok(()),
        _ => Err("invalid_notification_failure_action".to_string()),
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

fn tracking_reason_code_catalog(load: &TrackingLoadRecord) -> Vec<TrackingReasonCode> {
    let mut catalog = TRACKING_STANDARD_REASON_CODES
        .iter()
        .map(|(code, label, category)| TrackingReasonCode {
            code: (*code).to_string(),
            label: (*label).to_string(),
            category: Some((*category).to_string()),
            required_actions: Vec::new(),
            company_specific: false,
            active: Some(true),
        })
        .collect::<Vec<_>>();

    for configured in &load.tracking_reason_codes {
        let code = tracking_policy_token(&configured.code);
        if code.is_empty() || configured.active == Some(false) {
            catalog.retain(|existing| tracking_policy_token(&existing.code) != code);
            continue;
        }

        let mut code_config = configured.clone();
        code_config.code = code.clone();
        code_config.label = normalized_timeline_detail(Some(&configured.label))
            .unwrap_or_else(|| tracking_operator_label(&code));
        code_config.required_actions = configured
            .required_actions
            .iter()
            .map(|action| tracking_policy_token(action))
            .filter(|action| !action.is_empty())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();

        if let Some(existing) = catalog
            .iter_mut()
            .find(|existing| tracking_policy_token(&existing.code) == code)
        {
            *existing = code_config;
        } else {
            catalog.push(code_config);
        }
    }

    catalog
}

fn tracking_reason_code_rows(load: &TrackingLoadRecord) -> Vec<TrackingReasonCodeRow> {
    tracking_reason_code_catalog(load)
        .into_iter()
        .map(|code| {
            let actions = if code.required_actions.is_empty() {
                "available for operator selection".to_string()
            } else {
                format!(
                    "required for {}",
                    code.required_actions
                        .iter()
                        .map(|action| tracking_operator_label(action))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            };
            let category = code
                .category
                .as_deref()
                .map(tracking_operator_label)
                .unwrap_or_else(|| "General".to_string());
            let scope = if code.company_specific {
                "company-specific"
            } else {
                "standard"
            };

            TrackingReasonCodeRow {
                code: code.code,
                label: code.label,
                detail: format!("{category} | {scope} | {actions}"),
            }
        })
        .collect()
}

fn tracking_reason_code_label(load: &TrackingLoadRecord, reason_code: &str) -> String {
    let reason_code = tracking_policy_token(reason_code);
    tracking_reason_code_catalog(load)
        .into_iter()
        .find(|code| tracking_policy_token(&code.code) == reason_code)
        .map(|code| code.label)
        .unwrap_or_else(|| tracking_operator_label(&reason_code))
}

fn tracking_action_requires_reason_code(load: &TrackingLoadRecord, action: &str) -> bool {
    let action = tracking_policy_token(action);
    tracking_reason_code_catalog(load).iter().any(|code| {
        code.required_actions
            .iter()
            .any(|required| required == &action)
    })
}

fn tracking_validate_action_reason_code(
    load: &TrackingLoadRecord,
    action: &str,
    reason_code: &str,
) -> Result<(), String> {
    let action = tracking_policy_token(action);
    let Some(reason_code) = normalized_timeline_detail(Some(reason_code))
        .map(|value| tracking_policy_token(&value))
        .filter(|value| !value.is_empty())
    else {
        return if tracking_action_requires_reason_code(load, &action) {
            Err("reason_code_required".to_string())
        } else {
            Ok(())
        };
    };

    let Some(code) = tracking_reason_code_catalog(load)
        .into_iter()
        .find(|code| tracking_policy_token(&code.code) == reason_code)
    else {
        return if tracking_action_requires_reason_code(load, &action) {
            Err("invalid_reason_code".to_string())
        } else {
            Ok(())
        };
    };

    if !code.required_actions.is_empty()
        && !code
            .required_actions
            .iter()
            .any(|required| required == &action)
    {
        return Err("reason_code_not_allowed_for_action".to_string());
    }

    Ok(())
}

fn tracking_reason_code_body_field(
    load: &TrackingLoadRecord,
    action: &str,
    reason: &str,
) -> Result<Option<String>, String> {
    tracking_validate_action_reason_code(load, action, reason)?;
    let reason_code = tracking_policy_token(reason);
    if reason_code.is_empty() {
        return Ok(None);
    }
    let matches_catalog = tracking_reason_code_catalog(load)
        .iter()
        .any(|code| tracking_policy_token(&code.code) == reason_code);
    if matches_catalog {
        Ok(Some(format!(
            "\"reason_code\":\"{}\"",
            tracking_json_string(&reason_code)
        )))
    } else {
        Ok(None)
    }
}

fn tracking_ownership_state(load: &TrackingLoadRecord) -> TrackingOwnershipState {
    let policy = &load.tracking_owner_policy;
    let current_owner = normalized_timeline_detail(load.owner.as_deref());

    let (owner, source, source_token, reason) =
        if let Some(owner) = normalized_timeline_detail(policy.company_rule_owner.as_deref()) {
            (
                owner,
                "Company rule",
                "company_rule",
                "Company ownership rule is active".to_string(),
            )
        } else if tracking_has_customer_escalation(load) {
            let owner = normalized_timeline_detail(policy.account_owner.as_deref())
                .or_else(|| normalized_timeline_detail(policy.tracking_team_owner.as_deref()))
                .or_else(|| current_owner.clone())
                .unwrap_or_else(|| "Unassigned".to_string());
            (
                owner,
                "Customer escalation",
                "customer_escalation",
                "Customer escalation requires account owner ownership".to_string(),
            )
        } else if tracking_has_open_exception(load) {
            let owner = normalized_timeline_detail(policy.exception_queue_owner.as_deref())
                .or_else(|| normalized_timeline_detail(policy.tracking_team_owner.as_deref()))
                .or_else(|| current_owner.clone())
                .unwrap_or_else(|| "Unassigned".to_string());
            (
                owner,
                "Exception queue",
                "exception_queue",
                "Open tracking exception requires exception queue ownership".to_string(),
            )
        } else if policy
            .current_shift
            .as_deref()
            .map(tracking_policy_token)
            .as_deref()
            == Some("night")
        {
            let owner = normalized_timeline_detail(policy.night_shift_owner.as_deref())
                .or_else(|| normalized_timeline_detail(policy.tracking_team_owner.as_deref()))
                .or_else(|| current_owner.clone())
                .unwrap_or_else(|| "Unassigned".to_string());
            (
                owner,
                "Night shift",
                "night_shift",
                "Night shift ownership rule is active".to_string(),
            )
        } else if tracking_status_prefers_dispatcher(&load.status) {
            let owner = normalized_timeline_detail(policy.dispatcher_owner.as_deref())
                .or_else(|| current_owner.clone())
                .or_else(|| normalized_timeline_detail(policy.tracking_team_owner.as_deref()))
                .unwrap_or_else(|| "Unassigned".to_string());
            (
                owner,
                "Dispatcher",
                "dispatcher",
                "Dispatch-owned load status is active".to_string(),
            )
        } else {
            let owner = normalized_timeline_detail(policy.tracking_team_owner.as_deref())
                .or_else(|| normalized_timeline_detail(policy.account_owner.as_deref()))
                .or_else(|| current_owner.clone())
                .unwrap_or_else(|| "Unassigned".to_string());
            (
                owner,
                "Tracking team",
                "tracking_team",
                "Default tracking team ownership applies".to_string(),
            )
        };

    let previous_owner = current_owner.filter(|current| current != &owner);
    let reassignment_required = load
        .owner
        .as_deref()
        .and_then(|owner| normalized_timeline_detail(Some(owner)))
        .is_some_and(|current| current != owner);

    TrackingOwnershipState {
        owner_token: tracking_policy_token(&owner),
        owner,
        source,
        source_token,
        previous_owner,
        reassignment_required,
        reason,
        changed_at: format_optional_timestamp(load.tracking_owner_changed_at.as_deref()),
        changed_by: operator_text(load.tracking_owner_changed_by.as_deref()),
    }
}

fn tracking_has_customer_escalation(load: &TrackingLoadRecord) -> bool {
    load.tracking
        .as_deref()
        .map(tracking_policy_token)
        .as_deref()
        == Some("customer_escalation")
        || !load.customer_escalations.is_empty()
}

fn tracking_has_open_exception(load: &TrackingLoadRecord) -> bool {
    load.exception_state
        .as_deref()
        .map(tracking_policy_token)
        .is_some_and(|state| {
            !state.is_empty()
                && !matches!(
                    state.as_str(),
                    "none" | "clear" | "cleared" | "resolved" | "closed"
                )
        })
}

fn tracking_status_prefers_dispatcher(status: &str) -> bool {
    matches!(
        tracking_policy_token(status).as_str(),
        "booked" | "covered" | "assigned" | "dispatched" | "in_transit" | "at_pickup"
    )
}

fn tracking_owner_table_label(load: &TrackingLoadRecord) -> String {
    let state = tracking_ownership_state(load);
    if state.owner == "Unassigned" {
        "Unassigned".to_string()
    } else {
        format!("{} | {}", state.owner, state.source)
    }
}

fn tracking_owner_reassignment_plan(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
    actor: &str,
) -> Result<TrackingOwnerReassignmentPlan, String> {
    if !permissions.can_update_tracking && !permissions.can_admin_tracking {
        return Err("tracking_update_not_permitted".to_string());
    }

    let state = tracking_ownership_state(load);
    if !state.reassignment_required {
        return Err("tracking_owner_already_current".to_string());
    }
    if state.owner == "Unassigned" || state.owner_token.is_empty() {
        return Err("tracking_owner_required".to_string());
    }

    let route = format!(
        "PATCH /api/loadboard/loads/{}/tracking/owner",
        urlencoding::encode(&load.id)
    );
    let idempotency_key = format!(
        "tracking-owner-{}-{}",
        tracking_idempotency_token(&load.id),
        tracking_idempotency_token(&state.owner)
    );
    let previous_owner = state.previous_owner.clone().unwrap_or_default();
    let body = format!(
        "{{\"owner\":\"{}\",\"owner_source\":\"{}\",\"previous_owner\":\"{}\",\"reason\":\"{}\",\"actor\":\"{}\"}}",
        tracking_json_string(&state.owner),
        state.source_token,
        tracking_json_string(&previous_owner),
        tracking_json_string(&state.reason),
        tracking_json_string(actor),
    );

    Ok(TrackingOwnerReassignmentPlan {
        route,
        csrf_header: TRACKING_CSRF_HEADER,
        idempotency_header: (TRACKING_IDEMPOTENCY_HEADER.to_string(), idempotency_key),
        body,
        audit_effect: "tracking ownership assignment writes actor, previous owner, next owner, source, reason, and correlation id",
    })
}

fn tracking_inspector_summary_rows(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Vec<(String, String)> {
    let owner_state = tracking_ownership_state(load);
    let owner_change = owner_state
        .previous_owner
        .as_ref()
        .map(|previous| format!("Needs reassignment from {previous}"))
        .unwrap_or_else(|| "Current".to_string());
    let customer_requirement_count = load.tracking_customer_requirements.len();
    let customer_requirement_blockers = load
        .tracking_customer_requirements
        .iter()
        .filter(|requirement| requirement.closeout_blocking)
        .count();
    let carrier_requirement_rows = tracking_carrier_requirement_rows(load);
    let carrier_requirement_alert = carrier_requirement_rows.iter().any(|row| row.alert);
    let duplicate_summary = tracking_duplicate_conflict_summary(load);
    let sequence_summary = tracking_out_of_sequence_summary(load);
    let external_context_summary = tracking_external_context_summary(load);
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
        ("Owner".to_string(), owner_state.owner.clone()),
        ("Owner Source".to_string(), owner_state.source.to_string()),
        ("Owner Change".to_string(), owner_change),
        ("Owner Changed".to_string(), owner_state.changed_at),
        ("Owner Changed By".to_string(), owner_state.changed_by),
        (
            "Customer Requirements".to_string(),
            if customer_requirement_count == 0 {
                "None returned".to_string()
            } else {
                format!(
                    "{} active | {} closeout blockers",
                    customer_requirement_count, customer_requirement_blockers
                )
            },
        ),
        (
            "Carrier Requirements".to_string(),
            if carrier_requirement_rows.is_empty() {
                "None returned".to_string()
            } else if carrier_requirement_alert {
                format!(
                    "{} active | Expected source missing",
                    carrier_requirement_rows.len()
                )
            } else {
                format!("{} active | Current", carrier_requirement_rows.len())
            },
        ),
        ("Duplicate Tracking".to_string(), duplicate_summary),
        ("Sequence Issues".to_string(), sequence_summary),
        ("External Context".to_string(), external_context_summary),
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

fn tracking_enabled_action(label: &str, route: &str) -> TrackingInspectorActionLink {
    TrackingInspectorActionLink {
        label: label.to_string(),
        route: Some(route.to_string()),
        enabled: true,
        reason: None,
    }
}

fn tracking_restricted_action(label: &str, reason: &'static str) -> TrackingInspectorActionLink {
    TrackingInspectorActionLink {
        label: label.to_string(),
        route: None,
        enabled: false,
        reason: Some(reason),
    }
}

fn tracking_permission_action(
    enabled: bool,
    label: &str,
    route: String,
    reason: &'static str,
) -> TrackingInspectorActionLink {
    if enabled {
        tracking_enabled_action(label, &route)
    } else {
        tracking_restricted_action(label, reason)
    }
}

fn tracking_inspector_action_links(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Vec<TrackingInspectorActionLink> {
    let encoded_id = urlencoding::encode(&load.id);
    let mut actions = vec![
        tracking_permission_action(
            permissions.can_create,
            "Create task",
            format!("/tasks?type=tracking_check&related_type=load&related={encoded_id}"),
            "Task create permission required",
        ),
        tracking_enabled_action(
            "Open timeline",
            &format!("/loads/{encoded_id}?section=events&category=tracking"),
        ),
        tracking_permission_action(
            permissions.can_create_check_call,
            "Check call",
            format!("/loads/{encoded_id}?section=tracking&action=check_call"),
            "Check call permission required",
        ),
        tracking_permission_action(
            permissions.can_update_tracking,
            "Request carrier update",
            format!("/loads/{encoded_id}?section=tracking&action=carrier_update_request"),
            "Tracking update permission required",
        ),
        tracking_permission_action(
            permissions.can_update_eta,
            "Update ETA",
            format!("/loads/{encoded_id}?section=tracking&action=eta"),
            "ETA update permission required",
        ),
        tracking_permission_action(
            permissions.can_update_location,
            "Update location",
            format!("/loads/{encoded_id}?section=tracking&action=location"),
            "Location update permission required",
        ),
        tracking_permission_action(
            permissions.can_update_milestone,
            "Mark pickup arrived",
            format!("/loads/{encoded_id}?section=tracking&action=pickup_arrival"),
            "Milestone permission required",
        ),
        tracking_permission_action(
            permissions.can_update_milestone,
            "Mark pickup departed",
            format!("/loads/{encoded_id}?section=tracking&action=pickup_departure"),
            "Milestone permission required",
        ),
        tracking_permission_action(
            permissions.can_update_milestone,
            "Mark delivery arrived",
            format!("/loads/{encoded_id}?section=tracking&action=delivery_arrival"),
            "Milestone permission required",
        ),
        tracking_permission_action(
            permissions.can_update_milestone,
            "Mark delivery departed",
            format!("/loads/{encoded_id}?section=tracking&action=delivery_departure"),
            "Milestone permission required",
        ),
        tracking_permission_action(
            permissions.can_send_customer_update,
            "Customer update",
            format!("/loads/{encoded_id}?section=events&category=customer_update"),
            "Customer update permission required",
        ),
        tracking_permission_action(
            permissions.can_manage_exception,
            "Escalate exception",
            format!("/loads/{encoded_id}?section=tracking&action=exception_escalation"),
            "Exception permission required",
        ),
        tracking_permission_action(
            permissions.can_manage_exception,
            "Resolve exception",
            format!("/loads/{encoded_id}?section=tracking&action=exception_resolution"),
            "Exception permission required",
        ),
        tracking_permission_action(
            permissions.can_retry_integration,
            "Retry integration",
            format!("/loads/{encoded_id}?section=tracking&action=retry"),
            "Retry permission required",
        ),
        tracking_permission_action(
            permissions.can_view_sensitive_audit,
            "Audit trail",
            format!("/loads/{encoded_id}?section=events&category=audit"),
            "Audit permission required",
        ),
    ];

    if permissions.can_admin_tracking {
        actions.push(tracking_enabled_action(
            "Admin",
            &format!("/loads/{encoded_id}?section=tracking&action=admin"),
        ));
    }

    actions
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
    if tracking_sla_alert_summary(load).is_some() {
        return "sla";
    }

    if tracking_has_active_notification_failure(load) {
        return "notification";
    }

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
    } else if let Ok(status) = tracking_appointment_eta_status_for_load(load) {
        status.row_severity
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

fn tracking_idempotency_token(value: &str) -> String {
    let token = tracking_policy_token(value).replace('_', "-");
    if token.is_empty() {
        "record".to_string()
    } else {
        token
    }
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

    if let Some(context) = tracking_external_context_impact_from_input(input) {
        return Ok(tracking_late_delivery_result(
            "watch",
            context.reason,
            context.row_severity,
            context.saved_view_id,
            context.task_condition.as_deref(),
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

fn tracking_late_delivery_input_for_load(
    load: &TrackingLoadRecord,
    create_or_update_task: bool,
) -> TrackingLateDeliveryRiskInput {
    let weather_risk_state = tracking_context_state_for(&load.tracking_context, "weather");
    let traffic_risk_state = tracking_context_state_for(&load.tracking_context, "traffic");
    let road_closure_state = tracking_context_state_for(&load.tracking_context, "road_closure");
    let provider_signal_state = tracking_provider_context_state(&load.tracking_context)
        .or_else(|| load.location_service_state.clone());

    TrackingLateDeliveryRiskInput {
        now: load.updated_at.clone(),
        status: load.status.clone(),
        delivery_at: load
            .delivery_window_end
            .clone()
            .or_else(|| load.delivery_at.clone()),
        delivery_arrival_status: load.delivery_arrival_status.clone(),
        eta: load.eta.clone(),
        current_location_at: load.current_location_at.clone(),
        current_location_freshness: load.current_location_freshness.clone(),
        last_check_call_at: tracking_latest_check_call_timestamp(load),
        route_progress_state: load.route_progress_state.clone(),
        route_progress_percent: load.route_progress_percent,
        weather_risk_state,
        traffic_risk_state,
        road_closure_state,
        provider_signal_state,
        external_context: load.tracking_context.clone(),
        carrier_response_state: load.carrier_response_state.clone(),
        create_or_update_task,
    }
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

fn tracking_eta_confidence_for_load(
    load: &TrackingLoadRecord,
) -> Result<TrackingEtaConfidenceResult, String> {
    let appointment_timezone = load.appointment_timezone.as_deref();
    let eta = tracking_normalized_load_timestamp(
        load.eta.as_deref(),
        appointment_timezone,
        "invalid_eta",
    );
    let pickup_at = tracking_normalized_load_timestamp(
        load.pickup_window_end
            .as_deref()
            .or(load.pickup_at.as_deref()),
        appointment_timezone,
        "invalid_pickup_at",
    );
    let delivery_at = tracking_normalized_load_timestamp(
        load.delivery_window_end
            .as_deref()
            .or(load.delivery_at.as_deref()),
        appointment_timezone,
        "invalid_delivery_at",
    );

    tracking_eta_confidence_score(&TrackingEtaConfidenceInput {
        now: load.updated_at.clone(),
        eta,
        current_location_at: load.current_location_at.clone(),
        current_location_freshness: load.current_location_freshness.clone(),
        gps_status: load.gps_status.clone(),
        current_location_source: load.current_location_source.clone(),
        last_check_call_at: tracking_latest_check_call_timestamp(load),
        route_progress_state: load.route_progress_state.clone(),
        route_progress_percent: load.route_progress_percent,
        pickup_at,
        delivery_at,
        carrier_response_state: load.carrier_response_state.clone(),
        manual_override_state: load.eta_manual_override_state.clone(),
    })
}

fn tracking_normalized_load_timestamp(
    value: Option<&str>,
    timezone: Option<&str>,
    error: &'static str,
) -> Option<String> {
    value
        .and_then(|value| tracking_parse_local_or_rfc3339(value, timezone, error).ok())
        .map(|value| value.to_rfc3339())
}

fn tracking_eta_confidence_display(load: &TrackingLoadRecord) -> String {
    tracking_eta_confidence_for_load(load)
        .map(|result| format!("{} {}", result.label, result.score))
        .unwrap_or_else(|_| operator_text(load.eta_confidence.as_deref()))
}

fn tracking_eta_confidence_detail(load: &TrackingLoadRecord) -> String {
    tracking_eta_confidence_for_load(load)
        .map(|result| {
            let explanations = tracking_eta_confidence_explanation_rows(load)
                .into_iter()
                .map(|row| row.label)
                .collect::<Vec<_>>();
            if explanations.is_empty() {
                format!("{} {}", result.label, result.score)
            } else {
                format!(
                    "{} {} | {}",
                    result.label,
                    result.score,
                    explanations.join(" | ")
                )
            }
        })
        .unwrap_or_else(|_| operator_text(load.eta_confidence.as_deref()))
}

fn tracking_eta_confidence_explanation_rows(
    load: &TrackingLoadRecord,
) -> Vec<TrackingEtaConfidenceExplanationRow> {
    let mut rows = Vec::new();
    let push_unique = |rows: &mut Vec<TrackingEtaConfidenceExplanationRow>,
                       code: &'static str,
                       label: &'static str,
                       customer_visible: bool| {
        if !rows.iter().any(|row| row.code == code) {
            rows.push(TrackingEtaConfidenceExplanationRow {
                code,
                label: label.to_string(),
                customer_visible,
            });
        }
    };

    if tracking_token_matches(
        load.gps_status.as_deref(),
        &["stale", "missing", "failed", "offline", "no_gps"],
    ) || tracking_token_matches(
        load.current_location_freshness.as_deref(),
        &["stale", "missing", "offline"],
    ) {
        push_unique(&mut rows, "stale_gps", "GPS signal is stale", true);
    }

    if tracking_token_matches(
        load.current_location_source.as_deref(),
        &["manual", "manual_update", "manual_tracking"],
    ) || tracking_token_matches(
        load.eta_manual_override_state.as_deref(),
        &["manual", "override", "operator_override"],
    ) {
        push_unique(
            &mut rows,
            "manual_update",
            "ETA came from a manual update",
            false,
        );
    }

    if tracking_dependency_unavailable(load.location_service_state.as_deref())
        || tracking_token_matches(
            load.location_service_state.as_deref(),
            &["provider_outage", "provider_unavailable", "outage"],
        )
    {
        push_unique(
            &mut rows,
            "provider_outage",
            "Tracking provider is unavailable",
            true,
        );
    }

    if load.tracking_audit_events.iter().any(|event| {
        tracking_token_matches(
            event.operation.as_deref().or(event.reason.as_deref()),
            &[
                "tracking_source_conflict",
                "source_conflict",
                "eta_source_conflict",
                "conflicting_sources",
            ],
        )
    }) {
        push_unique(
            &mut rows,
            "conflicting_sources",
            "Tracking sources disagree",
            false,
        );
    }

    if load
        .delivery_at
        .as_deref()
        .and_then(|value| normalized_timeline_detail(Some(value)))
        .is_none()
        && load
            .delivery_window_start
            .as_deref()
            .and_then(|value| normalized_timeline_detail(Some(value)))
            .is_none()
        && load
            .delivery_window_end
            .as_deref()
            .and_then(|value| normalized_timeline_detail(Some(value)))
            .is_none()
    {
        push_unique(
            &mut rows,
            "missing_appointment",
            "Appointment window is missing",
            true,
        );
    }

    if tracking_token_matches(
        load.route_progress_state.as_deref(),
        &[
            "bad_geofence",
            "geofence_mismatch",
            "off_route",
            "route_deviation",
        ],
    ) {
        push_unique(
            &mut rows,
            "bad_geofence",
            "Geofence does not match the route",
            false,
        );
    }

    if load.check_calls.is_empty()
        && load.gps_pings.is_empty()
        && load.eta_history.is_empty()
        && load.route_timeline.is_empty()
    {
        push_unique(
            &mut rows,
            "insufficient_event_history",
            "Not enough recent tracking history",
            false,
        );
    }

    if tracking_token_matches(
        load.carrier_response_state.as_deref(),
        &["unresponsive", "no_response", "carrier_non_responsive"],
    ) {
        push_unique(
            &mut rows,
            "carrier_unresponsive",
            "Carrier has not responded",
            true,
        );
    }

    if tracking_token_matches(
        load.eta_manual_override_state.as_deref(),
        &["manual", "override", "operator_override"],
    ) {
        push_unique(
            &mut rows,
            "operator_override",
            "Operator override is active",
            false,
        );
    }

    rows
}

fn tracking_customer_visible_eta_confidence_reasons(load: &TrackingLoadRecord) -> Vec<String> {
    tracking_eta_confidence_explanation_rows(load)
        .into_iter()
        .filter(|row| row.customer_visible)
        .map(|row| row.label)
        .collect()
}

fn tracking_duplicate_detection_rows(
    load: &TrackingLoadRecord,
) -> Vec<TrackingDuplicateDetectionRow> {
    let mut seen = BTreeMap::<String, TrackingDuplicateDetectionRow>::new();
    let mut duplicates = Vec::new();

    for ping in &load.gps_pings {
        let key = tracking_duplicate_key(
            load,
            "gps_provider",
            ping.audit_id
                .as_deref()
                .or(Some(&ping.timestamp))
                .unwrap_or("gps"),
        );
        tracking_register_duplicate_event(
            &mut seen,
            &mut duplicates,
            key,
            "GPS provider event",
            format!(
                "{} | {}",
                format_optional_timestamp(Some(&ping.timestamp)),
                tracking_source_label(ping.source.as_deref())
            ),
        );
    }

    for call in &load.check_calls {
        let source = call.source.as_deref().unwrap_or("driver_update");
        let label = if tracking_token_matches(Some(source), &["driver_update", "driver_phone"]) {
            "Driver update"
        } else {
            "Check call"
        };
        let key = tracking_duplicate_key(
            load,
            "driver_update",
            call.audit_id
                .as_deref()
                .or(Some(&call.timestamp))
                .unwrap_or("driver"),
        );
        tracking_register_duplicate_event(
            &mut seen,
            &mut duplicates,
            key,
            label,
            format!(
                "{} | {}",
                format_optional_timestamp(Some(&call.timestamp)),
                operator_text(call.contact_result.as_deref())
            ),
        );
    }

    for update in &load.customer_updates {
        let key = tracking_duplicate_key(
            load,
            "carrier_event",
            update
                .tracking_event_id
                .as_deref()
                .or(Some(&update.timestamp))
                .unwrap_or("carrier"),
        );
        tracking_register_duplicate_event(
            &mut seen,
            &mut duplicates,
            key,
            "Carrier event",
            format!(
                "{} | {}",
                format_optional_timestamp(Some(&update.timestamp)),
                operator_text(update.channel.as_deref())
            ),
        );
    }

    for event in &load.route_timeline {
        let source = tracking_policy_token(event.source.as_deref().unwrap_or(""));
        let (kind, label) = if matches!(source.as_str(), "edi" | "edi_214") {
            ("edi_214", "EDI 214 event")
        } else if matches!(source.as_str(), "webhook" | "provider_webhook" | "api") {
            ("webhook", "Webhook event")
        } else {
            ("route_timeline", "Route event")
        };
        let key = tracking_duplicate_key(
            load,
            kind,
            &format!(
                "{}:{}:{}:{}",
                event.timestamp,
                event.label,
                event.stop_sequence.unwrap_or_default(),
                event.location.as_deref().unwrap_or("")
            ),
        );
        tracking_register_duplicate_event(
            &mut seen,
            &mut duplicates,
            key,
            label,
            format!(
                "{} | {}",
                format_optional_timestamp(Some(&event.timestamp)),
                event.label
            ),
        );
    }

    for issue in &load.stloads_visibility_issues {
        let key = tracking_duplicate_key(
            load,
            "stloads",
            issue
                .loadboard_record_id
                .as_deref()
                .unwrap_or(&issue.issue_id),
        );
        tracking_register_duplicate_event(
            &mut seen,
            &mut duplicates,
            key,
            "STLoads event",
            format!(
                "{} | {}",
                format_optional_timestamp(Some(&issue.last_seen_at)),
                tracking_stloads_visibility_issue_label(&issue.issue_type).unwrap_or("STLoads")
            ),
        );
    }

    for failure in &load.integration_failures {
        let key = tracking_duplicate_key(
            load,
            &format!(
                "integration_{}",
                tracking_policy_token(&failure.failure_type)
            ),
            failure
                .source_route
                .as_deref()
                .unwrap_or(&failure.failure_id),
        );
        tracking_register_duplicate_event(
            &mut seen,
            &mut duplicates,
            key,
            "Integration event",
            format!(
                "{} | {}",
                format_optional_timestamp(Some(&failure.last_seen_at)),
                tracking_operator_label(&failure.failure_type)
            ),
        );
    }

    for event in &load.tracking_audit_events {
        let Some(correlation_id) = normalized_timeline_detail(event.correlation_id.as_deref())
        else {
            continue;
        };
        let key = tracking_duplicate_key(load, "audit", &correlation_id);
        tracking_register_duplicate_event(
            &mut seen,
            &mut duplicates,
            key,
            "Audit event",
            format!(
                "{} | {}",
                format_optional_timestamp(Some(&event.timestamp)),
                operator_text(event.operation.as_deref())
            ),
        );
    }

    duplicates
}

fn tracking_register_duplicate_event(
    seen: &mut BTreeMap<String, TrackingDuplicateDetectionRow>,
    duplicates: &mut Vec<TrackingDuplicateDetectionRow>,
    key: String,
    label: &str,
    detail: String,
) {
    let row = TrackingDuplicateDetectionRow {
        key: key.clone(),
        label: label.to_string(),
        detail,
        suppressed: true,
    };
    if seen.insert(key, row.clone()).is_some() {
        duplicates.push(row);
    }
}

fn tracking_duplicate_key(load: &TrackingLoadRecord, source: &str, external_id: &str) -> String {
    format!(
        "{}:{}:{}",
        tracking_policy_token(&load.id),
        tracking_policy_token(source),
        tracking_policy_token(external_id)
    )
}

fn tracking_event_idempotency_key(load_id: &str, source: &str, external_id: &str) -> String {
    format!(
        "tracking-event-{}-{}-{}",
        tracking_idempotency_token(load_id),
        tracking_idempotency_token(source),
        tracking_idempotency_token(external_id)
    )
}

fn tracking_duplicate_conflict_summary(load: &TrackingLoadRecord) -> String {
    let count = tracking_duplicate_detection_rows(load).len();
    if count == 0 {
        "No duplicate tracking events detected".to_string()
    } else if count == 1 {
        "1 duplicate suppressed".to_string()
    } else {
        format!("{count} duplicates suppressed")
    }
}

fn tracking_duplicate_active_state_plan(
    load: &TrackingLoadRecord,
) -> TrackingDuplicateActiveStatePlan {
    let total_event_count = load.gps_pings.len()
        + load.check_calls.len()
        + load.customer_updates.len()
        + load.route_timeline.len()
        + load.stloads_visibility_issues.len()
        + load.integration_failures.len()
        + load.tracking_audit_events.len();
    let duplicate_count = tracking_duplicate_detection_rows(load).len();
    TrackingDuplicateActiveStatePlan {
        total_event_count,
        duplicate_count,
        active_state_event_count: total_event_count.saturating_sub(duplicate_count),
        audit_effect: "tracking_duplicate_event_suppressed audit evidence preserves the repeated event without applying active state twice",
    }
}

fn tracking_external_context_rows(load: &TrackingLoadRecord) -> Vec<TrackingExternalContextRow> {
    load.tracking_context
        .iter()
        .filter_map(tracking_external_context_row)
        .collect()
}

fn tracking_external_context_row(
    signal: &TrackingExternalContextSignal,
) -> Option<TrackingExternalContextRow> {
    let context_token = tracking_policy_token(&signal.context_type);
    let state_token = tracking_policy_token(&signal.state);
    let provider_state = signal
        .provider_state
        .as_deref()
        .map(tracking_policy_token)
        .unwrap_or_default();
    let degraded_provider = tracking_external_context_provider_degraded(Some(&provider_state))
        || tracking_external_context_provider_degraded(Some(&state_token));
    let eta_relevant = tracking_external_context_eta_relevant(&context_token, &state_token, signal);

    if !eta_relevant && !degraded_provider {
        return None;
    }

    let label = if degraded_provider && !eta_relevant {
        format!(
            "{} unavailable",
            tracking_external_context_label(&context_token)
        )
    } else {
        tracking_external_context_label(&context_token)
    };
    let mut parts = Vec::new();

    if !state_token.is_empty() {
        parts.push(tracking_operator_label(&state_token));
    }
    if let Some(summary) = normalized_timeline_detail(signal.summary.as_deref()) {
        parts.push(summary);
    }
    if let Some(provider) = normalized_timeline_detail(signal.provider.as_deref()) {
        let provider_status = if degraded_provider {
            signal
                .provider_state
                .as_deref()
                .map(tracking_operator_label)
                .unwrap_or_else(|| "Unavailable".to_string())
        } else {
            "Available".to_string()
        };
        parts.push(format!("{provider} {provider_status}"));
    }
    if let Some(segment) = normalized_timeline_detail(signal.route_segment.as_deref()) {
        parts.push(segment);
    }
    if let Some(delay) = signal.eta_delay_minutes.filter(|delay| *delay > 0) {
        parts.push(format!("{delay} min delay"));
    }
    if let Some(observed_at) = normalized_timeline_detail(signal.observed_at.as_deref()) {
        parts.push(format!(
            "Observed {}",
            format_optional_timestamp(Some(&observed_at))
        ));
    }

    Some(TrackingExternalContextRow {
        label,
        detail: if parts.is_empty() {
            "Context returned without details".to_string()
        } else {
            parts.join(" | ")
        },
        severity: if eta_relevant || degraded_provider {
            "alert"
        } else {
            ""
        },
        relevant_to_eta: eta_relevant,
        active_state_effect: "context_only",
    })
}

fn tracking_external_context_summary(load: &TrackingLoadRecord) -> String {
    let rows = tracking_external_context_rows(load);
    if rows.is_empty() {
        return "None returned".to_string();
    }

    let eta_count = rows.iter().filter(|row| row.relevant_to_eta).count();
    let degraded_count = load
        .tracking_context
        .iter()
        .filter(|signal| {
            tracking_external_context_provider_degraded(signal.provider_state.as_deref())
                || tracking_external_context_provider_degraded(Some(&signal.state))
        })
        .count();

    match (eta_count, degraded_count) {
        (0, 0) => format!("{} context signals", rows.len()),
        (_, 0) => format!("{eta_count} ETA context signals"),
        (0, _) => format!("{degraded_count} providers degraded"),
        _ => format!("{eta_count} ETA context signals | {degraded_count} providers degraded"),
    }
}

fn tracking_external_context_impact_from_input(
    input: &TrackingLateDeliveryRiskInput,
) -> Option<TrackingExternalContextImpact> {
    let mut rows = input
        .external_context
        .iter()
        .filter_map(tracking_external_context_row)
        .collect::<Vec<_>>();

    for (context_type, state) in [
        ("weather", input.weather_risk_state.as_deref()),
        ("traffic", input.traffic_risk_state.as_deref()),
        ("road_closure", input.road_closure_state.as_deref()),
        ("provider", input.provider_signal_state.as_deref()),
    ] {
        if let Some(state) = state {
            let signal = TrackingExternalContextSignal {
                context_type: context_type.to_string(),
                state: state.to_string(),
                ..TrackingExternalContextSignal::default()
            };
            if let Some(row) = tracking_external_context_row(&signal) {
                rows.push(row);
            }
        }
    }

    let eta_context_count = rows.iter().filter(|row| row.relevant_to_eta).count();
    if eta_context_count == 0 {
        return None;
    }

    let has_closure = rows.iter().any(|row| row.label == "Road closure");
    let has_weather = rows.iter().any(|row| row.label == "Weather");
    let has_traffic = rows.iter().any(|row| row.label == "Traffic");
    let reason = match (has_closure, has_weather, has_traffic) {
        (true, true, true) => "Road closure, weather, or traffic may delay delivery",
        (true, false, true) => "Road closure or traffic may delay delivery",
        (true, true, false) => "Road closure or weather may delay delivery",
        (false, true, true) => "Weather or traffic may delay delivery",
        (true, false, false) => "Road closure may delay delivery",
        (false, true, false) => "Weather may delay delivery",
        (false, false, true) => "Traffic may delay delivery",
        _ => "External route context may delay delivery",
    };

    Some(TrackingExternalContextImpact {
        reason: reason.to_string(),
        eta_context_count,
        degraded_provider_count: rows
            .iter()
            .filter(|row| row.label.to_ascii_lowercase().contains("unavailable"))
            .count(),
        row_severity: "late-risk",
        saved_view_id: Some("late_delivery"),
        task_condition: Some("late_risk".to_string()),
        active_state_effect: "context_only",
    })
}

fn tracking_external_context_eta_relevant(
    context_token: &str,
    state_token: &str,
    signal: &TrackingExternalContextSignal,
) -> bool {
    matches!(
        context_token,
        "weather" | "traffic" | "road_closure" | "road_closures"
    ) && (tracking_token_matches(
        Some(state_token),
        &[
            "risk",
            "warning",
            "severe",
            "delay",
            "delayed",
            "closed",
            "closure",
            "blocked",
            "detour",
            "incident",
            "congestion",
        ],
    ) || signal.eta_delay_minutes.unwrap_or_default() > 0)
}

fn tracking_external_context_provider_degraded(value: Option<&str>) -> bool {
    tracking_token_matches(
        value,
        &[
            "degraded",
            "unavailable",
            "offline",
            "timeout",
            "provider_down",
            "provider_unavailable",
            "outage",
        ],
    )
}

fn tracking_external_context_label(context_token: &str) -> String {
    match context_token {
        "weather" => "Weather".to_string(),
        "traffic" => "Traffic".to_string(),
        "road_closure" | "road_closures" => "Road closure".to_string(),
        "provider" => "Provider".to_string(),
        other => tracking_operator_label(other),
    }
}

fn tracking_context_state_for(
    signals: &[TrackingExternalContextSignal],
    context_type: &str,
) -> Option<String> {
    signals
        .iter()
        .find(|signal| {
            let token = tracking_policy_token(&signal.context_type);
            token == context_type
                && tracking_external_context_eta_relevant(
                    &token,
                    &tracking_policy_token(&signal.state),
                    signal,
                )
        })
        .map(|signal| signal.state.clone())
}

fn tracking_provider_context_state(signals: &[TrackingExternalContextSignal]) -> Option<String> {
    signals
        .iter()
        .filter_map(|signal| signal.provider_state.clone())
        .find(|state| tracking_external_context_provider_degraded(Some(state)))
}

fn tracking_out_of_sequence_event_rows(
    load: &TrackingLoadRecord,
) -> Vec<TrackingOutOfSequenceEventRow> {
    let mut rows = Vec::new();
    let correction_route = format!(
        "/loads/{}?section=events&correction=tracking_sequence",
        urlencoding::encode(&load.id)
    );

    let timeline = load
        .route_timeline
        .iter()
        .filter_map(|event| tracking_sequence_timeline_point(event).ok())
        .collect::<Vec<_>>();

    let pickup_departure_at = timeline
        .iter()
        .filter(|point| point.kind == "pickup_departure")
        .map(|point| point.timestamp)
        .min();
    let delivery_arrival_at = timeline
        .iter()
        .filter(|point| point.kind == "delivery_arrival")
        .map(|point| point.timestamp)
        .min();
    let delivery_departure_at = timeline
        .iter()
        .filter(|point| point.kind == "delivery_departure")
        .map(|point| point.timestamp)
        .min();

    if let Some(delivery_at) = delivery_arrival_at.or(delivery_departure_at) {
        if pickup_departure_at
            .map(|pickup_at| delivery_at < pickup_at)
            .unwrap_or(true)
        {
            tracking_push_sequence_issue(
                &mut rows,
                "delivery_before_pickup_departure",
                "Delivery before pickup",
                "Delivery was recorded before pickup departure was valid",
                &correction_route,
            );
        }
    }
    let valid_delivery_at = delivery_departure_at
        .or(delivery_arrival_at)
        .filter(|delivery_at| {
            pickup_departure_at
                .map(|pickup_at| *delivery_at >= pickup_at)
                .unwrap_or(false)
        });

    let mut departure_by_stop = BTreeMap::<u32, chrono::DateTime<chrono::FixedOffset>>::new();
    for point in &timeline {
        if matches!(point.kind, "pickup_departure" | "delivery_departure") {
            if let Some(sequence) = point.stop_sequence {
                departure_by_stop
                    .entry(sequence)
                    .and_modify(|existing| {
                        if point.timestamp < *existing {
                            *existing = point.timestamp;
                        }
                    })
                    .or_insert(point.timestamp);
            }
        }
    }
    for point in &timeline {
        if matches!(point.kind, "pickup_arrival" | "delivery_arrival") {
            if let Some(sequence) = point.stop_sequence {
                if departure_by_stop
                    .get(&sequence)
                    .map(|departed_at| point.timestamp > *departed_at)
                    .unwrap_or(false)
                {
                    tracking_push_sequence_issue(
                        &mut rows,
                        "arrival_after_departure",
                        "Arrival after departure",
                        "Arrival was recorded after departure for the same stop",
                        &correction_route,
                    );
                    break;
                }
            }
        }
    }

    if load.related_documents.iter().any(|document| {
        tracking_policy_token(&document.document_type).contains("pod")
            && document
                .updated_at
                .as_deref()
                .and_then(|value| tracking_parse_policy_timestamp(value, "invalid_pod_at").ok())
                .map(|pod_at| {
                    valid_delivery_at
                        .map(|delivery_at| pod_at < delivery_at)
                        .unwrap_or(true)
                })
                .unwrap_or(false)
    }) {
        tracking_push_sequence_issue(
            &mut rows,
            "pod_before_delivery",
            "POD before delivery",
            "Proof of delivery was received before delivery was valid",
            &correction_route,
        );
    }

    let mut previous_gps_at: Option<chrono::DateTime<chrono::FixedOffset>> = None;
    for ping in &load.gps_pings {
        let Ok(timestamp) = tracking_parse_policy_timestamp(&ping.timestamp, "invalid_gps_at")
        else {
            continue;
        };
        if previous_gps_at
            .map(|previous| timestamp < previous)
            .unwrap_or(false)
        {
            tracking_push_sequence_issue(
                &mut rows,
                "gps_timestamp_went_backward",
                "GPS time went backward",
                "GPS provider sent an older position after a newer one",
                &correction_route,
            );
        }
        previous_gps_at = Some(timestamp);
    }

    if load
        .gps_pings
        .iter()
        .any(tracking_gps_ping_position_impossible)
    {
        tracking_push_sequence_issue(
            &mut rows,
            "impossible_gps_position",
            "Impossible GPS position",
            "GPS coordinates are outside valid latitude or longitude bounds",
            &correction_route,
        );
    }

    let mut prior_stop: Option<u32> = None;
    for point in timeline
        .iter()
        .filter(|point| point.stop_sequence.is_some())
    {
        let stop_sequence = point.stop_sequence.unwrap_or_default();
        if prior_stop
            .map(|prior| stop_sequence < prior)
            .unwrap_or(false)
        {
            tracking_push_sequence_issue(
                &mut rows,
                "stop_sequence_mismatch",
                "Stop sequence mismatch",
                "A later stop was recorded before an earlier stop was complete",
                &correction_route,
            );
            break;
        }
        prior_stop = Some(stop_sequence);
    }

    rows
}

fn tracking_push_sequence_issue(
    rows: &mut Vec<TrackingOutOfSequenceEventRow>,
    key: &'static str,
    label: &'static str,
    detail: &str,
    correction_route: &str,
) {
    if rows.iter().any(|row| row.key == key) {
        return;
    }
    rows.push(TrackingOutOfSequenceEventRow {
        key,
        label,
        detail: detail.to_string(),
        correction_route: correction_route.to_string(),
        active_state_effect: "preserve_history_only",
    });
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct TrackingSequenceTimelinePoint {
    kind: &'static str,
    timestamp: chrono::DateTime<chrono::FixedOffset>,
    stop_sequence: Option<u32>,
}

fn tracking_sequence_timeline_point(
    event: &TrackingTimelineEvent,
) -> Result<TrackingSequenceTimelinePoint, String> {
    Ok(TrackingSequenceTimelinePoint {
        kind: tracking_sequence_event_kind(&event.label)?,
        timestamp: tracking_parse_policy_timestamp(
            &event.timestamp,
            "invalid_route_milestone_timestamp",
        )?,
        stop_sequence: event.stop_sequence,
    })
}

fn tracking_sequence_event_kind(value: &str) -> Result<&'static str, String> {
    if let Ok(kind) = tracking_route_milestone_key(value) {
        return Ok(kind);
    }
    let token = tracking_policy_token(value);
    if token.contains("pickup") && token.contains("arrival") {
        Ok("pickup_arrival")
    } else if token.contains("pickup") && token.contains("departure") {
        Ok("pickup_departure")
    } else if token.contains("delivery") && token.contains("arrival") {
        Ok("delivery_arrival")
    } else if token.contains("delivery") && token.contains("departure") {
        Ok("delivery_departure")
    } else if token.contains("arrived") || token.contains("arrival") {
        Ok("pickup_arrival")
    } else if token.contains("departed") || token.contains("departure") {
        Ok("pickup_departure")
    } else {
        Err("invalid_route_milestone".to_string())
    }
}

fn tracking_gps_ping_position_impossible(ping: &TrackingGpsPing) -> bool {
    let Some(latitude) = ping
        .latitude
        .as_deref()
        .and_then(|value| value.trim().parse::<f64>().ok())
    else {
        return false;
    };
    let Some(longitude) = ping
        .longitude
        .as_deref()
        .and_then(|value| value.trim().parse::<f64>().ok())
    else {
        return false;
    };
    !(-90.0..=90.0).contains(&latitude) || !(-180.0..=180.0).contains(&longitude)
}

fn tracking_out_of_sequence_summary(load: &TrackingLoadRecord) -> String {
    let count = tracking_out_of_sequence_event_rows(load).len();
    if count == 0 {
        "No sequence issues detected".to_string()
    } else if count == 1 {
        "1 sequence issue preserved".to_string()
    } else {
        format!("{count} sequence issues preserved")
    }
}

fn tracking_out_of_sequence_active_state_plan(
    load: &TrackingLoadRecord,
) -> TrackingOutOfSequenceActiveStatePlan {
    let total_event_count =
        load.route_timeline.len() + load.gps_pings.len() + load.related_documents.len();
    let invalid_event_count = tracking_out_of_sequence_event_rows(load).len();
    TrackingOutOfSequenceActiveStatePlan {
        total_event_count,
        invalid_event_count,
        active_state_event_count: total_event_count.saturating_sub(invalid_event_count),
        audit_effect: "tracking_out_of_sequence_event_preserved audit evidence keeps invalid or conflicting events in history without applying active state",
    }
}

fn tracking_eta_status_detail(load: &TrackingLoadRecord) -> String {
    tracking_appointment_eta_status_for_load(load)
        .map(|status| {
            format!(
                "{} | {} | {} | {}",
                status.label, status.reason, status.confidence, status.timezone_summary
            )
        })
        .unwrap_or_else(|_| "Status unavailable".to_string())
}

fn tracking_appointment_eta_status_for_load(
    load: &TrackingLoadRecord,
) -> Result<TrackingAppointmentEtaStatus, String> {
    let facility_timezone = normalized_timeline_detail(load.appointment_timezone.as_deref())
        .unwrap_or_else(|| "UTC".to_string());
    let customer_timezone =
        normalized_timeline_detail(load.customer_update_sla_timezone.as_deref())
            .unwrap_or_else(|| facility_timezone.clone());
    let carrier_timezone = normalized_timeline_detail(load.carrier_timezone.as_deref())
        .unwrap_or_else(|| facility_timezone.clone());
    let system_timezone = normalized_timeline_detail(load.system_timezone.as_deref())
        .unwrap_or_else(|| "UTC".to_string());

    for timezone in [
        facility_timezone.as_str(),
        customer_timezone.as_str(),
        carrier_timezone.as_str(),
        system_timezone.as_str(),
    ] {
        tracking_parse_timezone(timezone)?;
    }

    let timezone_summary = format!(
        "facility {facility_timezone} | customer {customer_timezone} | carrier {carrier_timezone} | system {system_timezone}"
    );
    let confidence = tracking_eta_confidence_display(load);
    let now = tracking_parse_local_or_rfc3339(
        &load.updated_at,
        Some(&system_timezone),
        "invalid_tracking_now",
    )?;

    if tracking_terminal_status(&load.status)
        || tracking_token_matches(
            load.delivery_arrival_status.as_deref(),
            &["arrived", "departed", "delivered", "complete", "completed"],
        )
    {
        return Ok(tracking_appointment_eta_status(
            "complete",
            "Complete",
            "Delivery is complete or load is closed",
            "",
            None,
            None,
            confidence,
            timezone_summary,
        ));
    }

    let eta = match normalized_timeline_detail(load.eta.as_deref()) {
        Some(eta) => {
            tracking_parse_local_or_rfc3339(&eta, Some(&facility_timezone), "invalid_eta")?
        }
        None => {
            return Ok(tracking_appointment_eta_status(
                "stale_data_risk",
                "ETA missing",
                "ETA is missing",
                "stale",
                Some("needs_update"),
                Some("stale_tracking"),
                confidence,
                timezone_summary,
            ));
        }
    };

    let pickup_start = tracking_optional_local_or_rfc3339(
        load.pickup_window_start
            .as_deref()
            .or(load.pickup_at.as_deref()),
        Some(&facility_timezone),
        "invalid_pickup_window",
    )?;
    let pickup_end = tracking_optional_local_or_rfc3339(
        load.pickup_window_end
            .as_deref()
            .or(load.pickup_at.as_deref()),
        Some(&facility_timezone),
        "invalid_pickup_window",
    )?
    .or(pickup_start);
    let delivery_start = tracking_optional_local_or_rfc3339(
        load.delivery_window_start
            .as_deref()
            .or(load.delivery_at.as_deref()),
        Some(&facility_timezone),
        "invalid_delivery_window",
    )?;
    let delivery_end = tracking_optional_local_or_rfc3339(
        load.delivery_window_end
            .as_deref()
            .or(load.delivery_at.as_deref()),
        Some(&facility_timezone),
        "invalid_delivery_window",
    )?
    .or(delivery_start);

    if pickup_start.is_none() && delivery_start.is_none() {
        return Ok(tracking_appointment_eta_status(
            "stale_data_risk",
            "Appointment missing",
            "Pickup and delivery appointment windows are missing",
            "stale",
            Some("needs_update"),
            Some("stale_tracking"),
            confidence,
            timezone_summary,
        ));
    }

    if let Some(impact) = tracking_facility_rule_impacts(load)?
        .into_iter()
        .find(|impact| impact.eta_risk_state == "risk")
    {
        return Ok(tracking_appointment_eta_status(
            "facility_rule_risk",
            "Facility rule risk",
            format!(
                "{}: {} | {}",
                impact.facility, impact.eta_impact, impact.appointment_impact
            ),
            "late-risk",
            impact.saved_view_id,
            Some("late_risk"),
            confidence,
            timezone_summary,
        ));
    }

    let pickup_complete = tracking_token_matches(
        load.pickup_arrival_status.as_deref(),
        &["arrived", "departed", "complete", "completed"],
    );
    if !pickup_complete {
        if let Some(pickup_deadline) = pickup_end.or(pickup_start) {
            if now > pickup_deadline {
                return Ok(tracking_appointment_eta_status(
                    "late_pickup",
                    "Late pickup",
                    "Pickup appointment is past due",
                    "late-risk",
                    Some("late_pickup"),
                    Some("late_risk"),
                    confidence,
                    timezone_summary,
                ));
            }
            if eta > pickup_deadline {
                return Ok(tracking_appointment_eta_status(
                    "late_pickup_risk",
                    "Late pickup risk",
                    "ETA is after the pickup appointment",
                    "late-risk",
                    Some("late_pickup"),
                    Some("late_risk"),
                    confidence,
                    timezone_summary,
                ));
            }
        }
    }

    if let Some(delivery_deadline) = delivery_end.or(delivery_start) {
        if now > delivery_deadline {
            return Ok(tracking_appointment_eta_status(
                "late_delivery",
                "Late delivery",
                "Delivery appointment is past due",
                "late-risk",
                Some("late_delivery"),
                Some("late_risk"),
                confidence,
                timezone_summary,
            ));
        }
        if eta > delivery_deadline {
            return Ok(tracking_appointment_eta_status(
                "late_delivery_risk",
                "Late delivery risk",
                "ETA is after the delivery appointment",
                "late-risk",
                Some("late_delivery"),
                Some("late_risk"),
                confidence,
                timezone_summary,
            ));
        }
    }

    if tracking_token_matches(
        load.current_location_freshness.as_deref(),
        &["missing", "stale", "offline"],
    ) || tracking_optional_timestamp_age_minutes(load.current_location_at.as_deref(), now)?
        > Some(240)
    {
        return Ok(tracking_appointment_eta_status(
            "stale_data_risk",
            "Stale data risk",
            "Current location or tracking signal is stale",
            "stale",
            Some("needs_update"),
            Some("stale_tracking"),
            confidence,
            timezone_summary,
        ));
    }

    Ok(tracking_appointment_eta_status(
        "on_time",
        "On time",
        "ETA is inside the appointment window",
        "",
        None,
        None,
        confidence,
        timezone_summary,
    ))
}

fn tracking_appointment_eta_status(
    state: &'static str,
    label: &'static str,
    reason: impl Into<String>,
    row_severity: &'static str,
    saved_view_id: Option<&'static str>,
    task_condition: Option<&str>,
    confidence: String,
    timezone_summary: String,
) -> TrackingAppointmentEtaStatus {
    TrackingAppointmentEtaStatus {
        state,
        label,
        reason: reason.into(),
        row_severity,
        saved_view_id,
        task_condition: task_condition.map(str::to_string),
        confidence,
        timezone_summary,
    }
}

fn tracking_optional_local_or_rfc3339(
    value: Option<&str>,
    timezone: Option<&str>,
    error: &'static str,
) -> Result<Option<chrono::DateTime<chrono::FixedOffset>>, String> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    tracking_parse_local_or_rfc3339(value, timezone, error).map(Some)
}

fn tracking_parse_local_or_rfc3339(
    value: &str,
    timezone: Option<&str>,
    error: &'static str,
) -> Result<chrono::DateTime<chrono::FixedOffset>, String> {
    let value = value.trim();
    if let Ok(parsed) = chrono::DateTime::parse_from_rfc3339(value) {
        return Ok(parsed);
    }

    let naive = NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S")
        .or_else(|_| NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M"))
        .map_err(|_| error.to_string())?;
    let timezone = tracking_parse_timezone(timezone.unwrap_or("UTC"))?;
    match timezone.from_local_datetime(&naive) {
        chrono::LocalResult::Single(value) => Ok(value.fixed_offset()),
        chrono::LocalResult::Ambiguous(_, _) => Err("ambiguous_local_time".to_string()),
        chrono::LocalResult::None => Err("invalid_local_time".to_string()),
    }
}

fn tracking_parse_timezone(value: &str) -> Result<Tz, String> {
    match value.trim() {
        "UTC" | "Etc/UTC" | "GMT" => Ok(chrono_tz::UTC),
        value => value
            .parse::<Tz>()
            .map_err(|_| "invalid_timezone".to_string()),
    }
}

fn tracking_eta_confidence_score(
    input: &TrackingEtaConfidenceInput,
) -> Result<TrackingEtaConfidenceResult, String> {
    let now = tracking_parse_policy_timestamp(&input.now, "invalid_tracking_timestamp")?;
    let mut score: i32 = 50;
    let mut cap: i32 = 100;
    let mut reasons = Vec::<String>::new();

    let Some(eta) = input
        .eta
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return Ok(tracking_eta_confidence_result(
            15,
            vec!["ETA missing".to_string()],
        ));
    };
    let eta = tracking_parse_policy_timestamp(eta, "invalid_eta")?;

    match tracking_optional_timestamp_age_minutes(input.current_location_at.as_deref(), now)? {
        Some(age) if age <= 60 => {
            score += 15;
            reasons.push("Fresh location".to_string());
        }
        Some(age) if age <= 180 => {
            score += 5;
            reasons.push("Location aging".to_string());
        }
        Some(_) => {
            score -= 20;
            cap = cap.min(65);
            reasons.push("Location stale".to_string());
        }
        None => {
            score -= 20;
            cap = cap.min(55);
            reasons.push("Location missing".to_string());
        }
    }

    if tracking_token_matches(
        input.current_location_freshness.as_deref(),
        &["stale", "missing", "offline"],
    ) {
        score -= 15;
        cap = cap.min(60);
        reasons.push("Location signal weak".to_string());
    }

    if tracking_token_matches(
        input.gps_status.as_deref(),
        &["current", "active", "healthy"],
    ) {
        score += 10;
        reasons.push("GPS healthy".to_string());
    } else if tracking_token_matches(
        input.gps_status.as_deref(),
        &["stale", "missing", "failed", "offline", "no_gps"],
    ) {
        score -= 15;
        cap = cap.min(60);
        reasons.push("GPS unavailable".to_string());
    } else {
        cap = cap.min(80);
        reasons.push("GPS state unknown".to_string());
    }

    if tracking_token_matches(
        input.current_location_source.as_deref(),
        &["gps", "eld", "provider", "visibility_provider"],
    ) {
        score += 8;
    } else {
        cap = cap.min(75);
        reasons.push("Location source weak".to_string());
    }

    match tracking_optional_timestamp_age_minutes(input.last_check_call_at.as_deref(), now)? {
        Some(age) if age <= 120 => {
            score += 10;
            reasons.push("Recent check call".to_string());
        }
        Some(_) => {
            score -= 10;
            cap = cap.min(70);
            reasons.push("Check call stale".to_string());
        }
        None => {
            score -= 12;
            cap = cap.min(65);
            reasons.push("Check call missing".to_string());
        }
    }

    if tracking_token_matches(
        input.route_progress_state.as_deref(),
        &["on_track", "ahead", "current"],
    ) {
        score += 10;
        reasons.push("Route on track".to_string());
    } else if tracking_token_matches(
        input.route_progress_state.as_deref(),
        &["behind", "deviation", "off_route", "delayed"],
    ) {
        score -= 18;
        cap = cap.min(65);
        reasons.push("Route progress behind".to_string());
    } else {
        cap = cap.min(80);
        reasons.push("Route progress unknown".to_string());
    }

    if let Some(percent) = input.route_progress_percent {
        if !(0..=100).contains(&percent) {
            return Err("invalid_route_progress_percent".to_string());
        }
        if percent >= 75 {
            score += 4;
        }
    }

    if let Some(delivery_at) = input
        .delivery_at
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        let delivery_at = tracking_parse_policy_timestamp(delivery_at, "invalid_delivery_at")?;
        if eta <= delivery_at {
            score += 8;
            reasons.push("ETA inside appointment".to_string());
        } else {
            score -= 20;
            cap = cap.min(60);
            reasons.push("ETA misses appointment".to_string());
        }
    } else if let Some(pickup_at) = input
        .pickup_at
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        let pickup_at = tracking_parse_policy_timestamp(pickup_at, "invalid_pickup_at")?;
        if eta < pickup_at {
            score -= 12;
            cap = cap.min(70);
            reasons.push("ETA before pickup window".to_string());
        }
    } else {
        cap = cap.min(75);
        reasons.push("Appointment window missing".to_string());
    }

    if tracking_token_matches(
        input.carrier_response_state.as_deref(),
        &["responsive", "confirmed", "answered"],
    ) {
        score += 8;
    } else if tracking_token_matches(
        input.carrier_response_state.as_deref(),
        &["unresponsive", "no_response", "carrier_non_responsive"],
    ) {
        score -= 15;
        cap = cap.min(60);
        reasons.push("Carrier not responding".to_string());
    } else {
        cap = cap.min(85);
    }

    if tracking_token_matches(
        input.manual_override_state.as_deref(),
        &["manual", "override", "operator_override"],
    ) {
        score -= 10;
        cap = cap.min(70);
        reasons.push("Manual override".to_string());
    }

    Ok(tracking_eta_confidence_result(
        score.min(cap).clamp(0, 100) as u8,
        reasons,
    ))
}

fn tracking_eta_confidence_result(score: u8, reasons: Vec<String>) -> TrackingEtaConfidenceResult {
    let (label, row_state) = if score >= 80 {
        ("High", "high")
    } else if score >= 55 {
        ("Medium", "medium")
    } else {
        ("Low", "low")
    };
    TrackingEtaConfidenceResult {
        score,
        label,
        row_state,
        reasons,
    }
}

fn tracking_latest_check_call_timestamp(load: &TrackingLoadRecord) -> Option<String> {
    load.check_calls
        .iter()
        .filter_map(|call| normalized_timeline_detail(Some(&call.timestamp)))
        .max()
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
        let source = include_str!("tracking.rs");
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");
        let expected_headers = [
            "Load",
            "Status",
            "Customer",
            "Carrier",
            "Driver",
            "Lane",
            "Origin",
            "Destination",
            "Source",
            "Pickup",
            "Delivery",
            "Location",
            "Last Update",
            "ETA",
            "Confidence",
            "Next Call",
            "GPS",
            "Exception",
            "Owner",
        ];

        assert_eq!(TRACKING_COLUMNS, TRACKING_ACTIVE_TABLE_HEADERS.len());
        for expected in expected_headers {
            assert!(
                TRACKING_ACTIVE_TABLE_HEADERS.contains(&expected),
                "missing Tracking table header {expected}"
            );
            assert!(
                source.contains(&format!("data-label=\"{expected}\"")),
                "missing Tracking table cell label {expected}"
            );
        }
        assert!(
            source.contains("tracking_lane(load.origin.as_deref(), load.destination.as_deref())")
        );
        assert!(source.contains("tracking_location_display_for_permissions(&load, permissions)"));
        assert!(styles.contains(".tracking-table-scroll"));
        assert!(styles.contains("overflow-x: auto"));
        assert!(styles.contains("min-width: 3000px"));
        assert!(routes.contains("Tracking active operations table"));
        assert!(routes.contains("backend tracking records only"));
    }

    #[test]
    fn tracking_responsive_layout_keeps_dense_table_sheet_and_documented_routes() {
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");

        for expected in [
            ".tracking-layout",
            "grid-template-columns: minmax(0, 1fr) minmax(300px, 360px)",
            ".tracking-table-scroll",
            "overflow-x: auto",
            "min-width: 3000px",
            "@media (max-width: 1100px)",
            ".tracking-command-bar > *",
            "@media (max-width: 760px)",
            "min-height: calc(100dvh - 96px)",
            "max-height: none",
            "overscroll-behavior: contain",
        ] {
            assert!(
                styles.contains(expected),
                "missing responsive Tracking CSS contract {expected}"
            );
        }

        for expected in [
            "Tracking responsive layout:",
            "/tracking",
            "No new backend route is required",
            "horizontal scroll",
            "full-height inspector sheet",
        ] {
            assert!(
                routes.contains(expected),
                "missing responsive Tracking route documentation {expected}"
            );
        }
    }

    #[test]
    fn tracking_accessibility_contract_covers_table_controls_focus_and_docs() {
        let source = include_str!("tracking.rs");
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");

        for expected in [
            "aria-label=\"Tracking table horizontal scroll\"",
            "tabindex=\"0\"",
            "<caption class=\"sr-only\">\"Tracking records\"</caption>",
            "scope=\"col\"",
            "aria-label=tracking_row_aria_label(&load)",
            "aria-pressed=move || selected_view.get() == pressed_view_id",
            "aria-label=format!(\"Clear tracking filter {chip_label}: {chip_value}\")",
            "aria-label=\"Export tracking results\"",
            "aria-label=\"Create tracking task\"",
        ] {
            assert!(
                source.contains(expected),
                "missing Tracking accessibility source contract {expected}"
            );
        }

        for expected in [
            ".tracking-page button:focus-visible",
            ".tracking-table-scroll:focus-visible",
            ".tracking-row:focus-visible td",
            "outline: 2px solid #72c7ee",
            "color: #a9bdca",
        ] {
            assert!(
                styles.contains(expected),
                "missing Tracking accessibility style contract {expected}"
            );
        }

        for expected in [
            "Tracking accessibility coverage:",
            "/tracking",
            "native table semantics",
            "focus-visible",
            "WCAG 2.2 AA",
            "No new backend route is required",
        ] {
            assert!(
                routes.contains(expected),
                "missing Tracking accessibility route documentation {expected}"
            );
        }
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
            traffic_risk_state: Some("clear".to_string()),
            road_closure_state: Some("clear".to_string()),
            provider_signal_state: Some("healthy".to_string()),
            external_context: Vec::new(),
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
        assert_eq!(weather_result.reason, "Weather may delay delivery");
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
    fn tracking_external_context_keeps_weather_traffic_and_closures_separate_from_events() {
        let mut load = tracking_test_load_with_id("context-load");
        load.status = "in_transit".to_string();
        load.delivery_at = Some("2026-05-28T02:00:00Z".to_string());
        load.eta = Some("2026-05-28T01:30:00Z".to_string());
        load.current_location_freshness = Some("current".to_string());
        load.current_location_at = Some("2026-05-27T19:15:00Z".to_string());
        load.tracking_context = vec![
            TrackingExternalContextSignal {
                context_type: "weather".to_string(),
                provider: Some("NOAA".to_string()),
                state: "severe".to_string(),
                severity: Some("warning".to_string()),
                summary: Some("Severe storms near delivery market".to_string()),
                observed_at: Some("2026-05-27T19:30:00Z".to_string()),
                route_segment: Some("Memphis approach".to_string()),
                eta_delay_minutes: Some(45),
                provider_state: Some("available".to_string()),
            },
            TrackingExternalContextSignal {
                context_type: "traffic".to_string(),
                provider: Some("Map provider".to_string()),
                state: "delay".to_string(),
                severity: Some("moderate".to_string()),
                summary: Some("Congestion on I-40".to_string()),
                observed_at: Some("2026-05-27T19:35:00Z".to_string()),
                route_segment: Some("I-40 eastbound".to_string()),
                eta_delay_minutes: Some(25),
                provider_state: Some("degraded".to_string()),
            },
            TrackingExternalContextSignal {
                context_type: "road_closure".to_string(),
                provider: Some("DOT".to_string()),
                state: "closed".to_string(),
                severity: Some("critical".to_string()),
                summary: Some("Bridge closed, detour required".to_string()),
                observed_at: Some("2026-05-27T19:40:00Z".to_string()),
                route_segment: Some("Exit 12".to_string()),
                eta_delay_minutes: Some(90),
                provider_state: Some("available".to_string()),
            },
            TrackingExternalContextSignal {
                context_type: "weather".to_string(),
                provider: Some("Backup weather".to_string()),
                state: "clear".to_string(),
                severity: Some("info".to_string()),
                summary: Some("Clear near origin".to_string()),
                observed_at: Some("2026-05-27T19:00:00Z".to_string()),
                route_segment: Some("Origin".to_string()),
                eta_delay_minutes: Some(0),
                provider_state: Some("available".to_string()),
            },
            TrackingExternalContextSignal {
                context_type: "traffic".to_string(),
                provider: Some("Secondary traffic".to_string()),
                state: "unavailable".to_string(),
                severity: Some("warning".to_string()),
                summary: Some("Provider timeout".to_string()),
                observed_at: None,
                route_segment: None,
                eta_delay_minutes: None,
                provider_state: Some("unavailable".to_string()),
            },
        ];

        let rows = tracking_external_context_rows(&load);
        assert_eq!(rows.len(), 4);
        assert!(rows.iter().any(|row| {
            row.label == "Road closure"
                && row.detail.contains("Bridge closed")
                && row.relevant_to_eta
        }));
        assert!(rows.iter().any(|row| {
            row.label == "Traffic"
                && row.detail.contains("Degraded")
                && row.detail.contains("25 min delay")
        }));
        assert!(rows
            .iter()
            .any(|row| { row.label == "Traffic unavailable" && !row.relevant_to_eta }));
        assert!(rows
            .iter()
            .all(|row| row.active_state_effect == "context_only"));

        let summary = tracking_external_context_summary(&load);
        assert_eq!(summary, "3 ETA context signals | 2 providers degraded");
        let summary_rows =
            tracking_inspector_summary_rows(&load, TrackingCommandPermissions::default());
        assert!(summary_rows
            .iter()
            .any(|row| row.0 == "External Context" && row.1 == summary));

        let risk_input = tracking_late_delivery_input_for_load(&load, true);
        let risk =
            tracking_late_delivery_risk_detection(&risk_input).expect("external context risk");
        assert_eq!(risk.state, "watch");
        assert_eq!(
            risk.reason,
            "Road closure, weather, or traffic may delay delivery"
        );
        assert_eq!(risk.saved_view_id, Some("late_delivery"));
        assert_eq!(risk.task_action, "create_or_update");

        let map_model = tracking_map_panel_model(
            Some(&load),
            TrackingCommandPermissions {
                can_view_precise_location: true,
                ..TrackingCommandPermissions::default()
            },
            false,
        )
        .expect("map model");
        assert!(map_model
            .context_rows
            .iter()
            .any(|row| row.0 == "External Context" && row.1.contains("3 ETA context signals")));

        let routes = include_str!("../../../apiroutes.md");
        for expected in [
            "Weather, traffic, and road-closure context:",
            "tracking_external_context_rows",
            "context_only",
            "GET /api/loadboard/loads/tracking",
        ] {
            assert!(routes.contains(expected), "missing route docs {expected}");
        }
    }

    #[test]
    fn tracking_eta_confidence_scoring_uses_operational_signals_and_stays_conservative() {
        let high = TrackingEtaConfidenceInput {
            now: "2026-05-27T12:00:00Z".to_string(),
            eta: Some("2026-05-27T18:00:00Z".to_string()),
            current_location_at: Some("2026-05-27T11:30:00Z".to_string()),
            current_location_freshness: Some("fresh".to_string()),
            gps_status: Some("current".to_string()),
            current_location_source: Some("gps".to_string()),
            last_check_call_at: Some("2026-05-27T11:15:00Z".to_string()),
            route_progress_state: Some("on_track".to_string()),
            route_progress_percent: Some(82),
            pickup_at: Some("2026-05-27T09:00:00Z".to_string()),
            delivery_at: Some("2026-05-27T20:00:00Z".to_string()),
            carrier_response_state: Some("responsive".to_string()),
            manual_override_state: None,
        };
        let high_result = tracking_eta_confidence_score(&high).expect("high confidence ETA");
        assert_eq!(high_result.label, "High");
        assert!(high_result.score >= 80);
        assert!(high_result.reasons.contains(&"Fresh location".to_string()));
        assert!(high_result
            .reasons
            .contains(&"Recent check call".to_string()));

        let weak = TrackingEtaConfidenceInput {
            current_location_at: None,
            current_location_freshness: Some("missing".to_string()),
            gps_status: Some("missing".to_string()),
            current_location_source: None,
            last_check_call_at: None,
            route_progress_state: None,
            route_progress_percent: None,
            carrier_response_state: Some("carrier_non_responsive".to_string()),
            manual_override_state: Some("operator_override".to_string()),
            eta: Some("2026-05-27T21:30:00Z".to_string()),
            ..high.clone()
        };
        let weak_result = tracking_eta_confidence_score(&weak).expect("weak confidence ETA");
        assert_eq!(weak_result.label, "Low");
        assert!(weak_result.score <= 45);
        assert!(weak_result
            .reasons
            .contains(&"Location missing".to_string()));
        assert!(weak_result.reasons.contains(&"GPS unavailable".to_string()));
        assert!(weak_result.reasons.contains(&"Manual override".to_string()));

        let missing_eta = TrackingEtaConfidenceInput {
            eta: None,
            ..high.clone()
        };
        let missing_result =
            tracking_eta_confidence_score(&missing_eta).expect("missing ETA confidence");
        assert_eq!(missing_result.label, "Low");
        assert_eq!(missing_result.score, 15);
        assert!(missing_result.reasons.contains(&"ETA missing".to_string()));

        let invalid_progress = TrackingEtaConfidenceInput {
            route_progress_percent: Some(140),
            ..high
        };
        assert_eq!(
            tracking_eta_confidence_score(&invalid_progress).unwrap_err(),
            "invalid_route_progress_percent"
        );
    }

    #[test]
    fn tracking_eta_confidence_explanations_map_signals_and_filter_customer_visibility() {
        let mut load = tracking_test_load_with_id("eta-explain");
        load.updated_at = "2026-05-27T12:00:00Z".to_string();
        load.eta = Some("2026-05-27T21:30:00Z".to_string());
        load.current_location_at = Some("2026-05-27T07:00:00Z".to_string());
        load.current_location_freshness = Some("stale".to_string());
        load.gps_status = Some("stale".to_string());
        load.current_location_source = Some("manual_update".to_string());
        load.location_service_state = Some("provider_outage".to_string());
        load.delivery_at = None;
        load.delivery_window_start = None;
        load.delivery_window_end = None;
        load.route_progress_state = Some("bad_geofence".to_string());
        load.carrier_response_state = Some("carrier_non_responsive".to_string());
        load.eta_manual_override_state = Some("operator_override".to_string());
        load.tracking_audit_events = vec![TrackingAuditEvent {
            timestamp: "2026-05-27T11:45:00Z".to_string(),
            operation: Some("tracking_source_conflict".to_string()),
            route: Some("/api/loadboard/loads/eta-explain/tracking/events".to_string()),
            actor: Some("visibility@saber.example".to_string()),
            source: Some("tracking".to_string()),
            correlation_id: Some("corr-source-conflict".to_string()),
            summary: Some("GPS and manual ETA disagree".to_string()),
            sensitive_value: None,
            field_name: Some("eta".to_string()),
            reason: Some("source_conflict".to_string()),
            original_value: None,
            corrected_value: None,
            corrected_event_id: None,
            correction_event_id: None,
        }];

        let rows = tracking_eta_confidence_explanation_rows(&load);
        let labels = rows
            .iter()
            .map(|row| row.label.as_str())
            .collect::<Vec<_>>();
        for expected in [
            "GPS signal is stale",
            "ETA came from a manual update",
            "Tracking provider is unavailable",
            "Tracking sources disagree",
            "Appointment window is missing",
            "Geofence does not match the route",
            "Not enough recent tracking history",
            "Carrier has not responded",
            "Operator override is active",
        ] {
            assert!(labels.contains(&expected), "missing ETA reason {expected}");
        }
        assert!(rows
            .iter()
            .any(|row| row.code == "conflicting_sources" && !row.customer_visible));

        let operator_detail = tracking_eta_confidence_detail(&load);
        assert!(operator_detail.contains("GPS signal is stale"));
        assert!(operator_detail.contains("Tracking sources disagree"));

        let customer_reasons = tracking_customer_visible_eta_confidence_reasons(&load);
        assert!(customer_reasons.contains(&"GPS signal is stale".to_string()));
        assert!(customer_reasons.contains(&"Appointment window is missing".to_string()));
        assert!(!customer_reasons.contains(&"Tracking sources disagree".to_string()));
        assert!(!customer_reasons.contains(&"Operator override is active".to_string()));

        let routes = include_str!("../../../apiroutes.md");
        for expected in [
            "ETA confidence explanation:",
            "tracking_eta_confidence_explanation_rows",
            "GET /api/loadboard/loads/tracking",
            "POST /api/loadboard/loads/:id/tracking/eta",
        ] {
            assert!(
                routes.contains(expected),
                "missing ETA confidence explanation documentation {expected}"
            );
        }
    }

    #[test]
    fn tracking_duplicate_detection_suppresses_repeated_events_and_surfaces_conflicts() {
        let mut load = tracking_test_load_with_id("duplicate-load");
        load.gps_pings = vec![
            TrackingGpsPing {
                timestamp: "2026-05-27T12:00:00Z".to_string(),
                source: Some("gps_provider".to_string()),
                latitude: Some("35.10".to_string()),
                longitude: Some("-90.20".to_string()),
                freshness: Some("fresh".to_string()),
                status: Some("accepted".to_string()),
                movement_state: Some("moving".to_string()),
                audit_id: Some("gps-event-1".to_string()),
            },
            TrackingGpsPing {
                timestamp: "2026-05-27T12:00:00Z".to_string(),
                source: Some("gps_provider".to_string()),
                latitude: Some("35.10".to_string()),
                longitude: Some("-90.20".to_string()),
                freshness: Some("fresh".to_string()),
                status: Some("accepted".to_string()),
                movement_state: Some("moving".to_string()),
                audit_id: Some("gps-event-1".to_string()),
            },
        ];
        load.check_calls = vec![
            TrackingCheckCall {
                timestamp: "2026-05-27T12:05:00Z".to_string(),
                caller: Some("Ops".to_string()),
                contact_method: Some("driver_phone".to_string()),
                contact_result: Some("answered".to_string()),
                location: Some("Memphis, TN".to_string()),
                eta: Some("2026-05-27T18:00:00Z".to_string()),
                notes: Some("Driver confirmed ETA".to_string()),
                source: Some("driver_update".to_string()),
                audit_id: Some("driver-update-1".to_string()),
            },
            TrackingCheckCall {
                timestamp: "2026-05-27T12:05:00Z".to_string(),
                caller: Some("Ops".to_string()),
                contact_method: Some("driver_phone".to_string()),
                contact_result: Some("answered".to_string()),
                location: Some("Memphis, TN".to_string()),
                eta: Some("2026-05-27T18:00:00Z".to_string()),
                notes: Some("Driver confirmed ETA".to_string()),
                source: Some("driver_update".to_string()),
                audit_id: Some("driver-update-1".to_string()),
            },
        ];
        load.customer_updates = vec![
            TrackingCustomerUpdate {
                timestamp: "2026-05-27T12:10:00Z".to_string(),
                recipient: Some("carrier".to_string()),
                channel: Some("edi".to_string()),
                message_summary: Some("Carrier update accepted".to_string()),
                actor: Some("system".to_string()),
                delivery_state: Some("sent".to_string()),
                tracking_event_id: Some("carrier-event-1".to_string()),
            },
            TrackingCustomerUpdate {
                timestamp: "2026-05-27T12:10:00Z".to_string(),
                recipient: Some("carrier".to_string()),
                channel: Some("edi".to_string()),
                message_summary: Some("Carrier update accepted".to_string()),
                actor: Some("system".to_string()),
                delivery_state: Some("sent".to_string()),
                tracking_event_id: Some("carrier-event-1".to_string()),
            },
        ];
        load.route_timeline = vec![
            TrackingTimelineEvent {
                label: "EDI 214 in transit".to_string(),
                timestamp: "2026-05-27T12:15:00Z".to_string(),
                actor: Some("edi".to_string()),
                source: Some("edi_214".to_string()),
                stop_sequence: Some(1),
                location: Some("Memphis, TN".to_string()),
            },
            TrackingTimelineEvent {
                label: "EDI 214 in transit".to_string(),
                timestamp: "2026-05-27T12:15:00Z".to_string(),
                actor: Some("edi".to_string()),
                source: Some("edi_214".to_string()),
                stop_sequence: Some(1),
                location: Some("Memphis, TN".to_string()),
            },
            TrackingTimelineEvent {
                label: "Webhook arrival".to_string(),
                timestamp: "2026-05-27T12:20:00Z".to_string(),
                actor: Some("provider".to_string()),
                source: Some("provider_webhook".to_string()),
                stop_sequence: Some(1),
                location: Some("West Memphis, AR".to_string()),
            },
            TrackingTimelineEvent {
                label: "Webhook arrival".to_string(),
                timestamp: "2026-05-27T12:20:00Z".to_string(),
                actor: Some("provider".to_string()),
                source: Some("provider_webhook".to_string()),
                stop_sequence: Some(1),
                location: Some("West Memphis, AR".to_string()),
            },
        ];
        load.stloads_visibility_issues = vec![
            TrackingStloadsVisibilityIssue {
                issue_id: "stloads-1".to_string(),
                issue_type: "sync_mismatch".to_string(),
                loadboard_record_id: Some("STL-77".to_string()),
                portal_route: None,
                status: "open".to_string(),
                failure_reason: "Remote state replayed".to_string(),
                retry_eligible: false,
                retry_count: 0,
                next_retry_at: None,
                last_seen_at: "2026-05-27T12:25:00Z".to_string(),
                action_route: None,
                audit_route: None,
            },
            TrackingStloadsVisibilityIssue {
                issue_id: "stloads-2".to_string(),
                issue_type: "sync_mismatch".to_string(),
                loadboard_record_id: Some("STL-77".to_string()),
                portal_route: None,
                status: "open".to_string(),
                failure_reason: "Remote state replayed".to_string(),
                retry_eligible: false,
                retry_count: 0,
                next_retry_at: None,
                last_seen_at: "2026-05-27T12:25:00Z".to_string(),
                action_route: None,
                audit_route: None,
            },
        ];
        load.tracking_audit_events = vec![
            TrackingAuditEvent {
                timestamp: "2026-05-27T12:30:00Z".to_string(),
                operation: Some("tracking_event_write".to_string()),
                route: Some("/api/loadboard/loads/duplicate-load/tracking/events".to_string()),
                actor: Some("system".to_string()),
                source: Some("webhook".to_string()),
                correlation_id: Some("corr-dup-1".to_string()),
                summary: Some("Webhook wrote arrival".to_string()),
                sensitive_value: None,
                field_name: Some("tracking".to_string()),
                reason: Some("provider_webhook".to_string()),
                original_value: None,
                corrected_value: Some("arrived".to_string()),
                corrected_event_id: None,
                correction_event_id: None,
            },
            TrackingAuditEvent {
                timestamp: "2026-05-27T12:30:00Z".to_string(),
                operation: Some("tracking_event_write".to_string()),
                route: Some("/api/loadboard/loads/duplicate-load/tracking/events".to_string()),
                actor: Some("system".to_string()),
                source: Some("webhook".to_string()),
                correlation_id: Some("corr-dup-1".to_string()),
                summary: Some("Webhook wrote arrival".to_string()),
                sensitive_value: None,
                field_name: Some("tracking".to_string()),
                reason: Some("provider_webhook".to_string()),
                original_value: None,
                corrected_value: Some("arrived".to_string()),
                corrected_event_id: None,
                correction_event_id: None,
            },
        ];

        let rows = tracking_duplicate_detection_rows(&load);
        assert_eq!(rows.len(), 7);
        for expected in [
            "GPS provider event",
            "Driver update",
            "Carrier event",
            "EDI 214 event",
            "Webhook event",
            "STLoads event",
            "Audit event",
        ] {
            assert!(
                rows.iter()
                    .any(|row| row.label == expected && row.suppressed),
                "missing duplicate row for {expected}"
            );
        }
        assert!(tracking_duplicate_conflict_summary(&load).contains("7 duplicates suppressed"));

        let active = tracking_duplicate_active_state_plan(&load);
        assert_eq!(active.duplicate_count, 7);
        assert!(active.active_state_event_count < active.total_event_count);
        assert_eq!(
            tracking_event_idempotency_key(&load.id, "gps_provider", "gps-event-1"),
            "tracking-event-duplicate-load-gps-provider-gps-event-1"
        );

        let summary = tracking_inspector_summary_rows(&load, TrackingCommandPermissions::default());
        assert!(summary
            .iter()
            .any(|row| row.0 == "Duplicate Tracking" && row.1.contains("7 duplicates suppressed")));

        let routes = include_str!("../../../apiroutes.md");
        for expected in [
            "Duplicate tracking detection:",
            "tracking_duplicate_detection_rows",
            "POST /api/loadboard/loads/:id/tracking/events",
            "tracking_duplicate_event_suppressed",
        ] {
            assert!(
                routes.contains(expected),
                "missing duplicate tracking documentation {expected}"
            );
        }
    }

    #[test]
    fn tracking_out_of_sequence_events_are_preserved_without_corrupting_active_state() {
        let mut load = tracking_test_load_with_id("sequence-load");
        load.status = "in_transit".to_string();
        load.current_location = Some("Memphis, TN".to_string());
        load.current_location_at = Some("2026-05-27T12:00:00Z".to_string());
        load.pickup_arrival_status = Some("arrived".to_string());
        load.pickup_departure_status = Some("departed".to_string());
        load.delivery_arrival_status = None;
        load.delivery_departure_status = None;
        load.tracking_stops = vec![
            TrackingStop {
                stop_sequence: 1,
                stop_type: Some("pickup".to_string()),
                location: Some("Dallas, TX".to_string()),
                appointment_start: Some("2026-05-27T08:00:00Z".to_string()),
                appointment_end: Some("2026-05-27T09:00:00Z".to_string()),
                eta: None,
                arrival_status: Some("arrived".to_string()),
                departure_status: Some("departed".to_string()),
                current_location: None,
                exception_state: None,
            },
            TrackingStop {
                stop_sequence: 2,
                stop_type: Some("delivery".to_string()),
                location: Some("Memphis, TN".to_string()),
                appointment_start: Some("2026-05-27T18:00:00Z".to_string()),
                appointment_end: Some("2026-05-27T19:00:00Z".to_string()),
                eta: None,
                arrival_status: None,
                departure_status: None,
                current_location: None,
                exception_state: None,
            },
        ];
        load.route_timeline = vec![
            TrackingTimelineEvent {
                label: "Delivery departed".to_string(),
                timestamp: "2026-05-27T10:00:00Z".to_string(),
                actor: Some("provider".to_string()),
                source: Some("webhook".to_string()),
                stop_sequence: Some(2),
                location: Some("Memphis, TN".to_string()),
            },
            TrackingTimelineEvent {
                label: "Pickup departed".to_string(),
                timestamp: "2026-05-27T11:00:00Z".to_string(),
                actor: Some("driver".to_string()),
                source: Some("manual".to_string()),
                stop_sequence: Some(1),
                location: Some("Dallas, TX".to_string()),
            },
            TrackingTimelineEvent {
                label: "POD uploaded".to_string(),
                timestamp: "2026-05-27T11:30:00Z".to_string(),
                actor: Some("carrier".to_string()),
                source: Some("document".to_string()),
                stop_sequence: Some(2),
                location: None,
            },
            TrackingTimelineEvent {
                label: "Arrived after departure".to_string(),
                timestamp: "2026-05-27T12:30:00Z".to_string(),
                actor: Some("provider".to_string()),
                source: Some("api".to_string()),
                stop_sequence: Some(1),
                location: Some("Dallas, TX".to_string()),
            },
        ];
        load.gps_pings = vec![
            TrackingGpsPing {
                timestamp: "2026-05-27T12:05:00Z".to_string(),
                source: Some("gps".to_string()),
                latitude: Some("35.1495".to_string()),
                longitude: Some("-90.0490".to_string()),
                freshness: Some("fresh".to_string()),
                status: Some("accepted".to_string()),
                movement_state: Some("moving".to_string()),
                audit_id: Some("gps-newer".to_string()),
            },
            TrackingGpsPing {
                timestamp: "2026-05-27T12:01:00Z".to_string(),
                source: Some("gps".to_string()),
                latitude: Some("35.1495".to_string()),
                longitude: Some("-90.0490".to_string()),
                freshness: Some("fresh".to_string()),
                status: Some("accepted".to_string()),
                movement_state: Some("moving".to_string()),
                audit_id: Some("gps-older".to_string()),
            },
            TrackingGpsPing {
                timestamp: "2026-05-27T12:10:00Z".to_string(),
                source: Some("gps".to_string()),
                latitude: Some("95.0000".to_string()),
                longitude: Some("-190.0000".to_string()),
                freshness: Some("fresh".to_string()),
                status: Some("accepted".to_string()),
                movement_state: Some("moving".to_string()),
                audit_id: Some("gps-impossible".to_string()),
            },
        ];
        load.related_documents = vec![TrackingRelatedDocument {
            document_id: Some("pod-1".to_string()),
            document_type: "POD".to_string(),
            file_name: Some("pod.pdf".to_string()),
            status: Some("received".to_string()),
            updated_at: Some("2026-05-27T11:30:00Z".to_string()),
            tracking_event_id: Some("pod-event".to_string()),
            sensitive: false,
        }];

        let rows = tracking_out_of_sequence_event_rows(&load);
        let keys = rows.iter().map(|row| row.key).collect::<Vec<_>>();
        for expected in [
            "delivery_before_pickup_departure",
            "arrival_after_departure",
            "pod_before_delivery",
            "gps_timestamp_went_backward",
            "impossible_gps_position",
            "stop_sequence_mismatch",
        ] {
            assert!(
                keys.contains(&expected),
                "missing sequence issue {expected}"
            );
        }
        assert!(rows
            .iter()
            .all(|row| row.active_state_effect == "preserve_history_only"));

        let plan = tracking_out_of_sequence_active_state_plan(&load);
        assert_eq!(plan.invalid_event_count, 6);
        assert!(plan.active_state_event_count < plan.total_event_count);
        assert!(plan
            .audit_effect
            .contains("tracking_out_of_sequence_event_preserved"));

        let summary = tracking_out_of_sequence_summary(&load);
        assert_eq!(summary, "6 sequence issues preserved");
        let inspector_summary =
            tracking_inspector_summary_rows(&load, TrackingCommandPermissions::default());
        assert!(inspector_summary
            .iter()
            .any(|row| row.0 == "Sequence Issues" && row.1 == summary));

        let data_quality = tracking_data_quality_issues(&load, "2026-05-27T12:00:00Z");
        assert!(data_quality
            .iter()
            .any(|issue| issue.key == "out_of_sequence_tracking_events"));

        let routes = include_str!("../../../apiroutes.md");
        for expected in [
            "Out-of-sequence tracking events:",
            "tracking_out_of_sequence_event_rows",
            "tracking_out_of_sequence_event_preserved",
            "preserve invalid or conflicting events in history without applying active state",
        ] {
            assert!(
                routes.contains(expected),
                "missing out-of-sequence route docs {expected}"
            );
        }
    }

    #[test]
    fn tracking_appointment_eta_status_is_timezone_aware_and_operator_visible() {
        let source = include_str!("tracking.rs");
        let routes = include_str!("../../../apiroutes.md");
        let mut load = tracking_test_load_with_id("load-eta-status");
        load.updated_at = "2026-05-27T12:00:00Z".to_string();
        load.pickup_window_start = Some("2026-05-27T08:00:00".to_string());
        load.pickup_window_end = Some("2026-05-27T09:00:00".to_string());
        load.delivery_window_start = Some("2026-05-27T17:00:00".to_string());
        load.delivery_window_end = Some("2026-05-27T18:00:00".to_string());
        load.pickup_at = Some("2026-05-27T09:00:00-05:00".to_string());
        load.delivery_at = Some("2026-05-27T18:00:00-05:00".to_string());
        load.appointment_timezone = Some("America/Chicago".to_string());
        load.customer_update_sla_timezone = Some("America/New_York".to_string());
        load.carrier_timezone = Some("America/Denver".to_string());
        load.system_timezone = Some("UTC".to_string());
        load.pickup_arrival_status = Some("arrived".to_string());
        load.current_location_at = Some("2026-05-27T11:30:00Z".to_string());
        load.current_location_freshness = Some("fresh".to_string());
        load.gps_status = Some("current".to_string());
        load.current_location_source = Some("gps".to_string());
        load.route_progress_state = Some("on_track".to_string());
        load.route_progress_percent = Some(80);
        load.carrier_response_state = Some("responsive".to_string());
        load.check_calls = vec![TrackingCheckCall {
            timestamp: "2026-05-27T11:45:00Z".to_string(),
            caller: Some("ops".to_string()),
            contact_method: Some("phone".to_string()),
            contact_result: Some("answered".to_string()),
            location: Some("Joplin, MO".to_string()),
            eta: Some("2026-05-27T17:30:00".to_string()),
            notes: None,
            source: Some("manual".to_string()),
            audit_id: None,
        }];
        load.eta = Some("2026-05-27T17:30:00".to_string());

        let on_time = tracking_appointment_eta_status_for_load(&load).expect("on-time ETA");
        assert_eq!(on_time.state, "on_time");
        assert_eq!(on_time.row_severity, "");
        assert_eq!(on_time.saved_view_id, None);
        assert_eq!(on_time.task_condition, None);
        assert!(on_time.confidence.starts_with("High "));
        assert!(on_time
            .timezone_summary
            .contains("facility America/Chicago"));
        assert!(on_time
            .timezone_summary
            .contains("customer America/New_York"));
        assert!(on_time.timezone_summary.contains("carrier America/Denver"));
        assert!(on_time.timezone_summary.contains("system UTC"));

        let mut late_delivery = load.clone();
        late_delivery.eta = Some("2026-05-27T18:30:00".to_string());
        let delivery_risk =
            tracking_appointment_eta_status_for_load(&late_delivery).expect("late delivery ETA");
        assert_eq!(delivery_risk.state, "late_delivery_risk");
        assert_eq!(delivery_risk.row_severity, "late-risk");
        assert_eq!(delivery_risk.saved_view_id, Some("late_delivery"));
        assert_eq!(delivery_risk.task_condition, Some("late_risk".to_string()));

        let mut stale = load.clone();
        stale.current_location_freshness = Some("stale".to_string());
        stale.current_location_at = Some("2026-05-27T07:00:00Z".to_string());
        let stale_status =
            tracking_appointment_eta_status_for_load(&stale).expect("stale data ETA");
        assert_eq!(stale_status.state, "stale_data_risk");
        assert_eq!(stale_status.row_severity, "stale");
        assert_eq!(stale_status.saved_view_id, Some("needs_update"));
        assert_eq!(
            stale_status.task_condition,
            Some("stale_tracking".to_string())
        );

        let mut late_pickup = load;
        late_pickup.pickup_arrival_status = None;
        late_pickup.eta = Some("2026-05-27T09:30:00".to_string());
        let pickup_risk =
            tracking_appointment_eta_status_for_load(&late_pickup).expect("late pickup ETA");
        assert_eq!(pickup_risk.state, "late_pickup_risk");
        assert_eq!(pickup_risk.saved_view_id, Some("late_pickup"));

        assert!(source.contains("tracking_eta_status_detail(&load)"));
        assert!(source.contains("tracking_appointment_eta_status_for_load(load)"));
        assert!(routes.contains("Appointment-aware ETA status"));
        assert!(routes.contains("customer, carrier, facility, and system time zones"));
    }

    #[test]
    fn tracking_source_visibility_shows_freshness_trust_conflicts_and_priority_contract() {
        let source = include_str!("tracking.rs");
        let routes = include_str!("../../../apiroutes.md");
        let backend = include_str!("../../../backend/src/api/loadboard.rs");

        let mut load = tracking_test_load_with_id("source-visible");
        load.current_location_source = Some("gps".to_string());
        load.current_location_freshness = Some("fresh".to_string());
        load.current_location_confidence = Some("high".to_string());
        load.current_location_at = Some("2026-05-27T12:00:00Z".to_string());
        load.gps_pings = vec![TrackingGpsPing {
            timestamp: "2026-05-27T12:00:00Z".to_string(),
            source: Some("eld".to_string()),
            latitude: Some("35.10".to_string()),
            longitude: Some("-90.20".to_string()),
            freshness: Some("fresh".to_string()),
            status: Some("accepted".to_string()),
            movement_state: Some("moving".to_string()),
            audit_id: Some("audit-gps".to_string()),
        }];
        load.check_calls = vec![TrackingCheckCall {
            timestamp: "2026-05-27T11:45:00Z".to_string(),
            caller: Some("Ops".to_string()),
            contact_method: Some("phone".to_string()),
            contact_result: Some("answered".to_string()),
            location: Some("Memphis, TN".to_string()),
            eta: Some("2026-05-27T18:00:00Z".to_string()),
            notes: None,
            source: Some("manual_check_call".to_string()),
            audit_id: Some("audit-manual".to_string()),
        }];
        load.route_timeline = vec![TrackingTimelineEvent {
            label: "Webhook update".to_string(),
            timestamp: "2026-05-27T11:55:00Z".to_string(),
            actor: Some("STLoads".to_string()),
            source: Some("provider_webhook".to_string()),
            stop_sequence: None,
            location: Some("West Memphis, AR".to_string()),
        }];
        load.tracking_audit_events = vec![TrackingAuditEvent {
            timestamp: "2026-05-27T11:58:00Z".to_string(),
            operation: Some("tracking_source_conflict".to_string()),
            route: Some("/api/loadboard/loads/source-visible/tracking/events".to_string()),
            actor: Some("system".to_string()),
            source: Some("manual_check_call".to_string()),
            correlation_id: Some("corr-source".to_string()),
            summary: Some("Manual check call preserved; GPS provider kept active.".to_string()),
            sensitive_value: None,
            field_name: Some("current_location".to_string()),
            reason: Some("incoming_source_lower_priority".to_string()),
            original_value: Some("gps_provider".to_string()),
            corrected_value: Some("manual_check_call".to_string()),
            corrected_event_id: Some("event-manual".to_string()),
            correction_event_id: Some("event-gps".to_string()),
        }];

        let visibility = tracking_source_visibility(&load);
        assert_eq!(visibility.label, "GPS / ELD");
        assert_eq!(visibility.freshness, "Fresh");
        assert_eq!(visibility.trust_level, "High trust");
        assert!(visibility.detail.contains("updated 2026-05-27 12:00"));
        assert_eq!(visibility.history.len(), 4);
        assert!(visibility
            .history
            .iter()
            .any(|row| row.detail.contains("Conflict preserved")));
        assert!(tracking_source_history_rows(&load)
            .iter()
            .any(|row| row.detail.contains("Manual check call")));

        assert!(source.contains("data-label=\"Source\""));
        assert!(source.contains("tracking_source_visibility(&load)"));
        assert!(source.contains("\"Source Visibility\""));
        assert!(routes.contains("Tracking source visibility:"));
        assert!(routes.contains("source freshness and trust level"));
        assert!(routes.contains("conflicting lower-priority updates remain in history"));
        assert!(backend.contains("tracking_source_priority_rules_are_applied_to_event_writes"));
        assert!(backend.contains("conflicting_source_preserved"));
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
    fn tracking_carrier_score_rows_use_tracking_signals_audit_and_permissions() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-carrier-score",
            "load_number": "SAB-SCORE-1",
            "status": "in_transit",
            "carrier": "Blue Line Logistics",
            "updated_at": "2026-05-28T16:00:00Z",
            "tracking": "missing",
            "gps_status": "stale",
            "next_check_call_due": "2026-05-28T14:30:00Z",
            "eta": "2026-05-28T19:30:00Z",
            "eta_confidence": "Low",
            "delivery_window_end": "2026-05-28T18:00:00Z",
            "delivery_arrival_status": "Missed",
            "missed_appointment_reason": "Carrier arrived late",
            "carrier_response_state": "carrier_non_responsive",
            "carrier_score_events": [
                {
                    "event_key": "stale_gps",
                    "reason": "GPS stale from provider",
                    "impact": -8,
                    "source": "visibility_provider",
                    "audit_id": "audit-gps-1",
                    "created_at": "2026-05-28T15:55:00Z",
                    "restricted": true
                },
                {
                    "event_key": "stale_gps",
                    "reason": "duplicate GPS stale from provider",
                    "impact": -8,
                    "source": "visibility_provider",
                    "audit_id": "audit-gps-duplicate",
                    "created_at": "2026-05-28T15:56:00Z",
                    "restricted": true
                }
            ]
        }))
        .expect("carrier score load");

        let restricted = tracking_carrier_score_rows(&load, TrackingCommandPermissions::default())
            .expect("restricted carrier score rows");
        assert_eq!(restricted.total_impact, -47);
        assert_eq!(restricted.rows.len(), 6);
        assert!(
            restricted
                .rows
                .iter()
                .any(|row| row.label == "GPS stale"
                    && row.detail == "Restricted carrier score detail")
        );
        assert!(restricted
            .rows
            .iter()
            .all(|row| !row.detail.contains("Blue Line Logistics")));
        assert_eq!(
            restricted
                .rows
                .iter()
                .filter(|row| row.event_key == "stale_gps")
                .count(),
            1
        );

        let allowed = tracking_carrier_score_rows(
            &load,
            TrackingCommandPermissions {
                can_view_carrier_score: true,
                ..TrackingCommandPermissions::default()
            },
        )
        .expect("allowed carrier score rows");
        assert_eq!(allowed.score_state, "risk");
        assert!(allowed
            .summary
            .contains("Blue Line Logistics tracking score impact -47"));
        assert!(allowed
            .rows
            .iter()
            .any(|row| row.detail.contains("Missed update")));
        assert!(allowed
            .rows
            .iter()
            .any(|row| row.detail.contains("Late check call")));
        assert!(allowed
            .rows
            .iter()
            .any(|row| row.detail.contains("Missed appointment")));
        assert!(allowed
            .rows
            .iter()
            .any(|row| row.detail.contains("Bad ETA")));
        assert!(allowed
            .rows
            .iter()
            .any(|row| row.detail.contains("Carrier non-response")));
        assert!(allowed.rows.iter().any(|row| {
            row.audit_route.as_deref()
                == Some("/loads/load-carrier-score?section=audit&carrier_score_event=stale_gps")
        }));
        assert!(tracking_carrier_score_duplicate_suppression_keys(&load)
            .contains(&"stale_gps".to_string()));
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
    fn tracking_audit_rows_show_correction_evidence_to_authorized_users() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-correction",
            "load_number": "SAB-CORRECT",
            "status": "in_transit",
            "tracking": "in_transit",
            "updated_at": "2026-05-28T13:00:00Z",
            "tracking_audit_events": [
                {
                    "timestamp": "2026-05-28T12:30:00Z",
                    "operation": "tracking_event_corrected",
                    "route": "POST /api/loadboard/loads/:id/tracking/events/:event_id/corrections",
                    "actor": "supervisor@saber.test",
                    "source": "manual correction",
                    "correlation_id": "corr-123",
                    "summary": "ETA corrected after carrier call",
                    "field_name": "eta",
                    "reason": "Carrier confirmed updated appointment",
                    "original_value": "2026-05-28T18:00:00Z",
                    "corrected_value": "2026-05-28T20:00:00Z",
                    "corrected_event_id": "event-123",
                    "correction_event_id": "event-456"
                }
            ]
        }))
        .expect("tracking correction load");

        let restricted = tracking_audit_rows(&load, TrackingCommandPermissions::default());
        assert_eq!(restricted.len(), 1);
        assert!(restricted[0].detail.contains("tracking_event_corrected"));
        assert!(restricted[0].detail.contains("eta"));
        assert!(restricted[0]
            .detail
            .contains("Carrier confirmed updated appointment"));
        assert!(restricted[0].detail.contains("Original value redacted"));
        assert!(restricted[0].detail.contains("Corrected value redacted"));

        let authorized = tracking_audit_rows(
            &load,
            TrackingCommandPermissions {
                can_view_sensitive_audit: true,
                ..TrackingCommandPermissions::default()
            },
        );
        assert!(authorized[0]
            .detail
            .contains("Original: 2026-05-28T18:00:00Z"));
        assert!(authorized[0]
            .detail
            .contains("Corrected: 2026-05-28T20:00:00Z"));
        assert!(authorized[0].detail.contains("Corrected event event-123"));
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
    fn tracking_multi_stop_rows_show_stop_state_timeline_and_next_stop_risk() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-99-ms",
            "load_number": "SAB-99-MS",
            "status": "in_transit",
            "updated_at": "2026-05-27T12:00:00Z",
            "tracking_stops": [
                {
                    "stop_sequence": 2,
                    "stop_type": "delivery",
                    "location": "Tulsa, OK",
                    "appointment_start": "2026-05-27T18:00:00Z",
                    "appointment_end": "2026-05-27T19:00:00Z",
                    "eta": "2026-05-27T19:30:00Z",
                    "arrival_status": "pending",
                    "departure_status": "pending",
                    "current_location": "Muskogee, OK",
                    "exception_state": "late_delivery_risk"
                },
                {
                    "stop_sequence": 1,
                    "stop_type": "pickup",
                    "location": "Dallas, TX",
                    "appointment_start": "2026-05-27T08:00:00Z",
                    "appointment_end": "2026-05-27T10:00:00Z",
                    "eta": "2026-05-27T08:30:00Z",
                    "arrival_status": "arrived",
                    "departure_status": "departed",
                    "current_location": "Dallas, TX",
                    "exception_state": "clear"
                }
            ],
            "route_timeline": [
                {
                    "label": "Delivery ETA updated",
                    "timestamp": "2026-05-27T16:00:00Z",
                    "stop_sequence": 2,
                    "location": "Muskogee, OK",
                    "source": "provider"
                }
            ]
        }))
        .expect("multi-stop tracking load");

        let rows = tracking_multi_stop_rows(&load);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].label, "Stop 1 - Pickup");
        assert!(rows[0].detail.contains("Dallas, TX"));
        assert!(rows[0].detail.contains("Arrived"));
        assert!(rows[0].detail.contains("Departed"));
        assert_eq!(rows[0].risk_state, "clear");
        assert_eq!(rows[1].label, "Stop 2 - Delivery");
        assert!(rows[1].detail.contains("Tulsa, OK"));
        assert!(rows[1]
            .detail
            .contains("Appt 2026-05-27 18:00 - 2026-05-27 19:00"));
        assert!(rows[1].detail.contains("ETA 2026-05-27 19:30"));
        assert!(rows[1].detail.contains("Late delivery risk"));
        assert_eq!(rows[1].risk_state, "risk");

        let timeline = tracking_stop_timeline_rows(&load, 2);
        assert_eq!(
            timeline,
            vec![(
                "Stop 2 - Delivery ETA updated".to_string(),
                "2026-05-27 16:00 | Muskogee, OK | provider".to_string()
            )]
        );

        let next = tracking_next_stop_risk_filter(&load).expect("next stop risk");
        assert_eq!(next.stop_sequence, 2);
        assert_eq!(next.filter_value, "next_stop_risk");
        assert_eq!(next.reason, "Late delivery risk");
        assert_eq!(
            tracking_stop_summary(&load),
            "2 stops | Stop 2 Late delivery risk"
        );
    }

    #[test]
    fn tracking_milestone_status_is_visible_for_multistop_geofence_and_sequence_state() {
        let source = include_str!("tracking.rs");
        let routes = include_str!("../../../apiroutes.md");
        let backend = include_str!("../../../backend/src/api/loadboard.rs");

        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-ms-visible",
            "load_number": "SAB-MS-1",
            "status": "in_transit",
            "updated_at": "2026-05-27T12:00:00Z",
            "pickup_arrival_status": "arrived",
            "pickup_departure_status": "departed",
            "delivery_arrival_status": "pending",
            "delivery_departure_status": "pending",
            "tracking_stops": [
                {
                    "stop_sequence": 1,
                    "stop_type": "pickup",
                    "location": "Dallas, TX",
                    "arrival_status": "arrived",
                    "departure_status": "departed",
                    "exception_state": "clear"
                },
                {
                    "stop_sequence": 2,
                    "stop_type": "delivery",
                    "location": "Tulsa, OK",
                    "arrival_status": "pending",
                    "departure_status": "pending",
                    "exception_state": "stop_sequence_mismatch"
                }
            ],
            "route_timeline": [
                {
                    "label": "Pickup arrived",
                    "timestamp": "2026-05-27T08:00:00Z",
                    "source": "geofence",
                    "stop_sequence": 1,
                    "location": "Dallas, TX"
                },
                {
                    "label": "Pickup departed",
                    "timestamp": "2026-05-27T09:00:00Z",
                    "source": "geofence",
                    "stop_sequence": 1,
                    "location": "Dallas, TX"
                }
            ]
        }))
        .expect("tracking milestone load");

        let milestone = tracking_milestone_status(&load);
        assert_eq!(milestone.state, "next_stop_risk");
        assert_eq!(milestone.label, "Stop 2 needs review");
        assert!(milestone.detail.contains("Pickup departed"));
        assert!(milestone.detail.contains("Stop 2 Stop sequence mismatch"));
        assert_eq!(milestone.saved_view_id, Some("next_stop_risk"));

        assert!(source.contains("data-label=\"Milestone\""));
        assert!(source.contains("tracking_milestone_status(&load)"));
        assert!(source.contains("<dt>\"Milestone Status\"</dt>"));
        assert!(routes.contains("Tracking geofence and milestone visibility:"));
        assert!(routes.contains("Milestone column"));
        assert!(backend.contains(
            "tracking_geofence_event_detection_is_idempotent_ordered_and_milestone_linked"
        ));
        assert!(backend.contains("tracking_geofence_event_duplicate"));
    }

    #[test]
    fn tracking_next_stop_risk_filter_maps_to_backend_tracking_state() {
        let filters = TrackingCommandFilters {
            exception: "next_stop_risk".to_string(),
            ..TrackingCommandFilters::default()
        };

        assert_eq!(
            tracking_state_filter(&filters),
            Some("next_stop_risk".to_string())
        );
    }

    #[test]
    fn tracking_optional_map_panel_uses_only_permitted_real_location_data() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-map-100",
            "load_number": "SAB-MAP-100",
            "status": "in_transit",
            "origin": "Dallas, TX",
            "destination": "Tulsa, OK",
            "updated_at": "2026-05-27T12:00:00Z",
            "current_location": "Muskogee, OK",
            "current_location_latitude": "35.7479",
            "current_location_longitude": "-95.3697",
            "current_location_source": "gps",
            "current_location_at": "2026-05-27T11:45:00Z",
            "current_location_freshness": "fresh",
            "location_service_state": "available",
            "tracking_stops": [
                {
                    "stop_sequence": 1,
                    "stop_type": "pickup",
                    "location": "Dallas, TX",
                    "arrival_status": "arrived",
                    "departure_status": "departed"
                },
                {
                    "stop_sequence": 2,
                    "stop_type": "delivery",
                    "location": "Tulsa, OK",
                    "arrival_status": "pending",
                    "departure_status": "pending",
                    "exception_state": "late_delivery_risk"
                }
            ]
        }))
        .expect("tracking load with map data");

        assert!(
            tracking_map_panel_model(Some(&load), TrackingCommandPermissions::default(), true)
                .is_none()
        );

        let restricted =
            tracking_map_panel_model(Some(&load), TrackingCommandPermissions::default(), false)
                .expect("restricted map model");
        assert_eq!(restricted.status, "Precise location restricted");
        assert!(restricted.current_point.is_none());
        assert!(restricted
            .context_rows
            .iter()
            .any(|row| row.0 == "Current" && row.1 == "Muskogee, OK"));

        let permissions = TrackingCommandPermissions {
            can_view_precise_location: true,
            ..TrackingCommandPermissions::default()
        };
        let model = tracking_map_panel_model(Some(&load), permissions, false).expect("map model");
        assert_eq!(model.status, "Map ready");
        assert_eq!(
            model.current_point,
            Some(TrackingMapPoint {
                label: "Current".to_string(),
                latitude: "35.7479".to_string(),
                longitude: "-95.3697".to_string(),
                detail: "Muskogee, OK | gps | 2026-05-27 11:45".to_string(),
            })
        );
        assert!(model
            .context_rows
            .iter()
            .any(|row| row.0 == "Next Stop" && row.1.contains("Stop 2")));
        assert!(model
            .route_context
            .contains(&"Dallas, TX -> Muskogee, OK -> Tulsa, OK".to_string()));

        let mut unavailable = load.clone();
        unavailable.location_service_state = Some("provider_unavailable".to_string());
        let service_down = tracking_map_panel_model(Some(&unavailable), permissions, false)
            .expect("service down model");
        assert_eq!(service_down.status, "Map unavailable");
        assert_eq!(service_down.current_point, model.current_point);

        let mut invalid = load;
        invalid.current_location_latitude = Some("north".to_string());
        invalid.current_location_longitude = Some("-95.3697".to_string());
        let invalid_model = tracking_map_panel_model(Some(&invalid), permissions, false)
            .expect("invalid coordinate model");
        assert_eq!(invalid_model.status, "No map data returned");
        assert!(invalid_model.current_point.is_none());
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
    fn tracking_facility_rules_apply_eta_detention_and_appointment_risk_across_timezones() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-facility-rules",
            "load_number": "SAB-FAC-1",
            "status": "in_transit",
            "updated_at": "2026-07-03T19:00:00Z",
            "eta": "2026-07-03T15:45:00-07:00",
            "appointment_timezone": "America/Los_Angeles",
            "delivery_window_start": "2026-07-03T15:00:00",
            "delivery_window_end": "2026-07-03T16:00:00",
            "delivery_arrival_status": "Pending",
            "tracking_stops": [
                {
                    "stop_sequence": 2,
                    "stop_type": "delivery",
                    "location": "Fresno DC",
                    "appointment_start": "2026-07-03T15:00:00",
                    "appointment_end": "2026-07-03T16:00:00",
                    "eta": "2026-07-03T15:45:00-07:00"
                }
            ],
            "facility_appointment_rules": [
                {
                    "facility_id": "fac-fresno",
                    "facility_name": "Fresno DC",
                    "stop_type": "delivery",
                    "timezone": "America/Los_Angeles",
                    "appointment_grace_minutes": 15,
                    "cutoff_time_local": "15:30",
                    "check_in_minutes_before": 45,
                    "detention_free_minutes": 90,
                    "detention_grace_minutes": 15,
                    "holiday_dates": ["2026-07-04"],
                    "weekend_behavior": "closed",
                    "yard_procedure": "Driver must check in at gate B before staging"
                }
            ]
        }))
        .expect("tracking load with facility appointment rules");

        let impacts = tracking_facility_rule_impacts(&load).expect("facility rule impacts");
        assert_eq!(impacts.len(), 1);
        assert_eq!(impacts[0].facility, "Fresno DC");
        assert_eq!(impacts[0].timezone, "America/Los_Angeles");
        assert_eq!(impacts[0].eta_risk_state, "risk");
        assert!(impacts[0]
            .eta_impact
            .contains("ETA is after the facility cutoff"));
        assert!(impacts[0]
            .appointment_impact
            .contains("Check-in is due before appointment"));
        assert!(impacts[0]
            .detention_impact
            .contains("Free time 90m, grace 15m"));
        assert!(impacts[0].yard_procedure.contains("gate B"));

        let eta_status =
            tracking_appointment_eta_status_for_load(&load).expect("appointment eta status");
        assert_eq!(eta_status.state, "facility_rule_risk");
        assert_eq!(eta_status.saved_view_id, Some("late_delivery"));
        assert!(eta_status.reason.contains("facility cutoff"));
        assert!(eta_status.timezone_summary.contains("America/Los_Angeles"));

        let holiday_load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-facility-holiday",
            "load_number": "SAB-FAC-2",
            "status": "in_transit",
            "updated_at": "2026-07-04T15:00:00Z",
            "eta": "2026-07-04T10:00:00-04:00",
            "appointment_timezone": "America/New_York",
            "delivery_window_start": "2026-07-04T10:00:00",
            "delivery_window_end": "2026-07-04T11:00:00",
            "facility_appointment_rules": [
                {
                    "facility_name": "Albany DC",
                    "stop_type": "delivery",
                    "timezone": "America/New_York",
                    "appointment_grace_minutes": 30,
                    "cutoff_time_local": "16:30",
                    "check_in_minutes_before": 30,
                    "detention_free_minutes": 120,
                    "detention_grace_minutes": 30,
                    "holiday_dates": ["2026-07-04"],
                    "weekend_behavior": "closed",
                    "yard_procedure": "Call receiving before arrival"
                }
            ]
        }))
        .expect("holiday facility rule load");

        let holiday_status =
            tracking_appointment_eta_status_for_load(&holiday_load).expect("holiday status");
        assert_eq!(holiday_status.state, "facility_rule_risk");
        assert!(holiday_status.reason.contains("holiday"));

        let rows = tracking_appointment_detail_rows(&load);
        assert!(rows.contains(&(
            "Facility rule".to_string(),
            "Fresno DC | Risk | ETA is after the facility cutoff 15:30 | Check-in is due before appointment | Free time 90m, grace 15m | Driver must check in at gate B before staging".to_string()
        )));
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
    fn tracking_map_privacy_mode_hides_precise_location_strings_for_restricted_users() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-private-map",
            "load_number": "SAB-PRIVATE",
            "status": "in_transit",
            "updated_at": "2026-05-27T12:00:00Z",
            "origin": "Dallas, TX",
            "destination": "Tulsa, OK",
            "current_location": "32.7767,-96.7970 dock door 4",
            "current_location_city": "Dallas",
            "current_location_state": "TX",
            "current_location_latitude": "32.7767",
            "current_location_longitude": "-96.7970",
            "current_location_source": "gps",
            "current_location_at": "2026-05-27T11:45:00Z",
            "current_location_freshness": "fresh",
            "location_service_state": "available"
        }))
        .expect("tracking load with precise location text");

        let restricted_rows =
            tracking_current_location_rows(&load, TrackingCommandPermissions::default());
        assert!(restricted_rows.contains(&("Location".to_string(), "Dallas, TX".to_string())));
        assert!(!restricted_rows
            .iter()
            .any(|(_, value)| value.contains("32.7767") || value.contains("-96.7970")));

        let restricted_map =
            tracking_map_panel_model(Some(&load), TrackingCommandPermissions::default(), false)
                .expect("restricted map model");
        assert_eq!(restricted_map.status, "Precise location restricted");
        assert!(restricted_map.current_point.is_none());
        assert!(!restricted_map
            .context_rows
            .iter()
            .any(|(_, value)| value.contains("32.7767") || value.contains("-96.7970")));
        assert!(!restricted_map
            .route_context
            .iter()
            .any(|value| value.contains("32.7767") || value.contains("-96.7970")));

        let permitted_map = tracking_map_panel_model(
            Some(&load),
            TrackingCommandPermissions {
                can_view_precise_location: true,
                ..TrackingCommandPermissions::default()
            },
            false,
        )
        .expect("permitted map model");
        assert!(permitted_map
            .current_point
            .as_ref()
            .is_some_and(|point| point.latitude == "32.7767" && point.longitude == "-96.7970"));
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
    fn tracking_customer_update_sla_uses_business_calendar_boundaries() {
        let policy = TrackingCustomerUpdateSlaPolicy {
            timezone: "America/Chicago".to_string(),
            business_days: vec![
                "monday".to_string(),
                "tuesday".to_string(),
                "wednesday".to_string(),
                "thursday".to_string(),
                "friday".to_string(),
            ],
            business_start: "08:00".to_string(),
            business_end: "17:00".to_string(),
            holiday_dates: vec!["2026-05-25".to_string()],
            interval_business_minutes: 480,
            due_soon_minutes: 30,
        };

        let friday_after_hours = tracking_customer_update_sla(&TrackingCustomerUpdateSlaInput {
            now: "2026-05-26T15:05:00-05:00".to_string(),
            last_customer_update_at: Some("2026-05-22T16:30:00-05:00".to_string()),
            policy: policy.clone(),
            customer_override: None,
        })
        .expect("weekend and holiday SLA");
        assert_eq!(friday_after_hours.state, "due_soon");
        assert_eq!(friday_after_hours.deadline, "2026-05-26T15:30:00-05:00");
        assert!(friday_after_hours
            .reason
            .contains("Business deadline is approaching"));

        let overdue = tracking_customer_update_sla(&TrackingCustomerUpdateSlaInput {
            now: "2026-05-26T15:45:00-05:00".to_string(),
            last_customer_update_at: Some("2026-05-22T16:30:00-05:00".to_string()),
            policy: policy.clone(),
            customer_override: None,
        })
        .expect("overdue SLA");
        assert_eq!(overdue.state, "overdue");
        assert_eq!(overdue.minutes_until_due, -15);

        let after_hours_start = tracking_customer_update_sla(&TrackingCustomerUpdateSlaInput {
            now: "2026-05-27T07:30:00-05:00".to_string(),
            last_customer_update_at: None,
            policy: policy.clone(),
            customer_override: Some(TrackingCustomerUpdateSlaOverride {
                business_days: vec![
                    "monday".to_string(),
                    "tuesday".to_string(),
                    "wednesday".to_string(),
                    "thursday".to_string(),
                    "friday".to_string(),
                ],
                business_start: "09:00".to_string(),
                business_end: "16:00".to_string(),
                interval_business_minutes: 60,
            }),
        })
        .expect("customer override SLA");
        assert_eq!(after_hours_start.state, "current");
        assert_eq!(after_hours_start.deadline, "2026-05-27T10:00:00-05:00");

        assert_eq!(
            tracking_customer_update_sla(&TrackingCustomerUpdateSlaInput {
                now: "2026-05-27T07:30:00-05:00".to_string(),
                last_customer_update_at: None,
                policy: TrackingCustomerUpdateSlaPolicy {
                    business_end: "08:00".to_string(),
                    ..policy
                },
                customer_override: None,
            })
            .unwrap_err(),
            "invalid_customer_update_business_hours"
        );
    }

    #[test]
    fn tracking_sla_timers_cover_overdue_due_soon_current_and_alert_states() {
        let mut load = tracking_test_load_with_id("tracking-sla");
        load.updated_at = "2026-05-28T15:10:00Z".to_string();
        load.exception_state = Some("late_delivery_risk".to_string());
        load.owner = None;
        load.tracking = Some("stale".to_string());
        load.carrier_response_state = Some("carrier_non_responsive".to_string());
        load.customer_updates = vec![TrackingCustomerUpdate {
            timestamp: "2026-05-28T13:55:00Z".to_string(),
            channel: Some("email".to_string()),
            recipient: Some("ops@example.com".to_string()),
            message_summary: Some("ETA update sent".to_string()),
            actor: Some("operator@saber.test".to_string()),
            delivery_state: Some("delivered".to_string()),
            tracking_event_id: Some("event-customer-update".to_string()),
        }];
        load.customer_update_sla_interval_minutes = Some(60);
        load.customer_update_sla_due_soon_minutes = Some(15);
        load.tracking_sla_timers = vec![
            TrackingSlaTimer {
                timer_key: "exception_unowned".to_string(),
                label: "Exception unowned".to_string(),
                started_at: "2026-05-28T14:00:00Z".to_string(),
                threshold_minutes: Some(30),
                due_soon_minutes: Some(10),
                owner: None,
                resolved_at: None,
            },
            TrackingSlaTimer {
                timer_key: "exception_unresolved".to_string(),
                label: "Exception unresolved".to_string(),
                started_at: "2026-05-28T13:20:00Z".to_string(),
                threshold_minutes: Some(120),
                due_soon_minutes: Some(15),
                owner: Some("Tracking".to_string()),
                resolved_at: None,
            },
            TrackingSlaTimer {
                timer_key: "carrier_unanswered".to_string(),
                label: "Carrier unanswered".to_string(),
                started_at: "2026-05-28T14:30:00Z".to_string(),
                threshold_minutes: Some(45),
                due_soon_minutes: Some(10),
                owner: Some("Carrier team".to_string()),
                resolved_at: None,
            },
            TrackingSlaTimer {
                timer_key: "tracking_stale".to_string(),
                label: "Tracking stale".to_string(),
                started_at: "2026-05-28T14:45:00Z".to_string(),
                threshold_minutes: Some(240),
                due_soon_minutes: Some(30),
                owner: Some("Visibility".to_string()),
                resolved_at: None,
            },
        ];

        let rows = tracking_sla_timer_rows(&load).expect("SLA timer rows");
        assert!(rows.iter().any(|row| {
            row.key == "exception_unowned"
                && row.state == "overdue"
                && row.elapsed_label == "1h 10m elapsed"
                && row.alert
        }));
        assert!(rows
            .iter()
            .any(|row| row.key == "exception_unresolved" && row.state == "due_soon"));
        assert!(rows
            .iter()
            .any(|row| row.key == "customer_unupdated" && row.state == "overdue" && row.alert));
        assert!(rows
            .iter()
            .any(|row| row.key == "tracking_stale" && row.state == "current"));

        assert_eq!(
            tracking_sla_alert_summary(&load).expect("SLA alert"),
            "2 tracking SLA timers overdue"
        );
        assert!(tracking_state_label_with_escalation(&load).contains("SLA overdue"));
        assert_eq!(tracking_row_class(&load), "tracking-row tracking-row-sla");
        assert_eq!(
            tracking_view_route("sla_breaches", &[]),
            "/api/loadboard/loads?tracking_state=sla_overdue&archive_scope=active&sort=updated_desc&limit=50"
        );

        let routes = include_str!("../../../apiroutes.md");
        assert!(routes.contains("Tracking SLA timers"));
        assert!(routes.contains("tracking_sla_timers[]"));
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
    fn tracking_claim_dispute_rows_link_evidence_and_gate_visibility() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-claim-1",
            "load_number": "SAB-CLAIM-1",
            "status": "delivered",
            "updated_at": "2026-05-27T12:00:00Z",
            "related_claims": [
                {
                    "claim_id": "claim-late",
                    "claim_type": "late_arrival",
                    "status": "open",
                    "reason": "Missed delivery appointment",
                    "evidence_kinds": ["late_arrival", "missed_appointment", "pod_timing", "customer_update_history"],
                    "linked_event_ids": ["evt-late", "evt-pod", "evt-customer-update"],
                    "route_target": "/loads/load-claim-1/claims/claim-late",
                    "updated_at": "2026-05-27T13:00:00Z",
                    "sensitive": true
                },
                {
                    "claim_id": "dispute-temp",
                    "claim_type": "customer_dispute",
                    "status": "under_review",
                    "reason": "Temperature exception disputed",
                    "evidence_kinds": ["temperature_exception", "detention_event"],
                    "linked_event_ids": ["evt-temp", "evt-detention"],
                    "route_target": "/loads/load-claim-1/claims/dispute-temp",
                    "updated_at": "2026-05-27T12:30:00Z",
                    "sensitive": false
                }
            ]
        }))
        .expect("tracking load with claims and disputes");

        let restricted = tracking_claim_dispute_rows(&load, TrackingCommandPermissions::default());
        assert_eq!(restricted.len(), 2);
        assert_eq!(restricted[0].label, "Late arrival claim");
        assert_eq!(restricted[0].detail, "Restricted claim or dispute");
        assert_eq!(restricted[0].route, None);
        assert_eq!(restricted[0].evidence_route, None);
        assert_eq!(restricted[1].label, "Customer dispute");
        assert!(restricted[1].detail.contains("Under review"));
        assert!(restricted[1]
            .detail
            .contains("Temperature exception disputed"));

        let allowed = tracking_claim_dispute_rows(
            &load,
            TrackingCommandPermissions {
                can_view_claims: true,
                ..TrackingCommandPermissions::default()
            },
        );
        assert!(allowed[0].detail.contains("Open"));
        assert!(allowed[0].detail.contains("Missed delivery appointment"));
        assert!(allowed[0].detail.contains("Late arrival"));
        assert!(allowed[0].detail.contains("Missed appointment"));
        assert!(allowed[0].detail.contains("POD timing"));
        assert!(allowed[0].detail.contains("Customer update history"));
        assert_eq!(
            allowed[0].route.as_deref(),
            Some("/loads/load-claim-1/claims/claim-late")
        );
        assert_eq!(
            allowed[0].evidence_route.as_deref(),
            Some("/loads/load-claim-1?section=events&category=tracking&claim_id=claim-late")
        );
        assert!(tracking_claim_or_dispute_preserves_evidence(&load));

        let source = include_str!("tracking.rs");
        assert!(source.contains("<h3>\"Claims And Disputes\"</h3>"));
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
    fn tracking_audit_export_package_contains_evidence_and_redacts_restricted_fields() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-evidence-1",
            "load_number": "SAB-9001",
            "status": "in_transit",
            "customer": "Acme Foods",
            "origin": "Dallas, TX",
            "destination": "Atlanta, GA",
            "updated_at": "2026-05-27T12:00:00Z",
            "current_location": "Precise yard location",
            "current_location_latitude": "32.7767",
            "current_location_longitude": "-96.7970",
            "route_timeline": [
                {
                    "label": "Pickup arrived",
                    "timestamp": "2026-05-27T08:00:00Z",
                    "source": "geofence",
                    "location": "Dallas, TX",
                    "actor": "provider"
                }
            ],
            "gps_pings": [
                {
                    "timestamp": "2026-05-27T09:00:00Z",
                    "source": "gps",
                    "latitude": "32.7767",
                    "longitude": "-96.7970",
                    "freshness": "fresh",
                    "status": "moving",
                    "audit_id": "gps-audit-1"
                }
            ],
            "check_calls": [
                {
                    "timestamp": "2026-05-27T10:00:00Z",
                    "caller": "ops@saber.test",
                    "contact_method": "phone",
                    "contact_result": "driver answered",
                    "location": "Dallas, TX",
                    "eta": "2026-05-28T10:00:00Z",
                    "notes": "Driver phone 555-0100 internal note",
                    "source": "manual",
                    "audit_id": "call-audit-1"
                }
            ],
            "customer_updates": [
                {
                    "timestamp": "2026-05-27T10:15:00Z",
                    "recipient": "shipper@example.com",
                    "channel": "email",
                    "message_summary": "ETA confirmed for tomorrow",
                    "actor": "ops@saber.test",
                    "delivery_state": "sent",
                    "tracking_event_id": "evt-customer-1"
                }
            ],
            "exception_state": "late_delivery_risk",
            "related_documents": [
                {
                    "document_id": "doc-1",
                    "document_type": "pod",
                    "file_name": "pod.pdf",
                    "status": "uploaded",
                    "updated_at": "2026-05-27T11:00:00Z",
                    "tracking_event_id": "evt-doc-1"
                },
                {
                    "document_id": "doc-2",
                    "document_type": "rate_confirmation",
                    "file_name": "rate.pdf",
                    "status": "uploaded",
                    "updated_at": "2026-05-27T11:05:00Z",
                    "sensitive": true
                }
            ],
            "tracking_audit_events": [
                {
                    "timestamp": "2026-05-27T11:30:00Z",
                    "operation": "tracking_eta_updated",
                    "route": "POST /api/loadboard/loads/load-evidence-1/tracking/eta",
                    "actor": "ops@saber.test",
                    "source": "saber_tms",
                    "correlation_id": "corr-1",
                    "summary": "ETA updated",
                    "sensitive_value": "driver phone 555-0100"
                }
            ]
        }))
        .expect("tracking load with export evidence");

        let restricted_permissions = TrackingCommandPermissions {
            can_export: true,
            ..TrackingCommandPermissions::default()
        };
        let restricted_package = tracking_audit_export_package(&load, restricted_permissions)
            .expect("restricted evidence package");
        assert_eq!(
            restricted_package.route,
            "GET /api/loadboard/loads/load-evidence-1/tracking/audit-export?redaction=standard"
        );
        assert_eq!(restricted_package.load_id, "load-evidence-1");
        assert!(restricted_package
            .redacted_fields
            .contains(&"precise_location"));
        assert!(restricted_package
            .redacted_fields
            .contains(&"internal_check_call_notes"));
        assert!(restricted_package
            .redacted_fields
            .contains(&"sensitive_audit_values"));
        assert!(restricted_package
            .redacted_fields
            .contains(&"sensitive_documents"));
        assert!(restricted_package
            .sections
            .iter()
            .any(|section| section.name == "Tracking timeline" && section.rows == 1));
        assert!(restricted_package
            .sections
            .iter()
            .any(|section| section.name == "GPS pings" && section.redacted));
        assert!(restricted_package
            .sections
            .iter()
            .any(|section| section.name == "Check calls" && section.redacted));
        assert!(restricted_package
            .sections
            .iter()
            .any(|section| section.name == "Customer updates" && section.rows == 1));
        assert!(restricted_package
            .sections
            .iter()
            .any(|section| section.name == "Exception history" && section.rows == 1));
        assert!(restricted_package
            .sections
            .iter()
            .any(|section| section.name == "Documents" && section.redacted));
        assert!(restricted_package
            .sections
            .iter()
            .any(|section| section.name == "Audit trail" && section.redacted));
        assert_eq!(
            restricted_package.audit_effect,
            "tracking audit export writes route-owned evidence before package delivery"
        );

        let full_permissions = TrackingCommandPermissions {
            can_export: true,
            can_view_precise_location: true,
            can_view_customer_notes: true,
            can_view_documents: true,
            can_view_sensitive_audit: true,
            ..TrackingCommandPermissions::default()
        };
        let full_package =
            tracking_audit_export_package(&load, full_permissions).expect("full evidence package");
        assert_eq!(
            full_package.route,
            "GET /api/loadboard/loads/load-evidence-1/tracking/audit-export?redaction=full"
        );
        assert!(full_package.redacted_fields.is_empty());
        assert!(full_package
            .sections
            .iter()
            .all(|section| !section.redacted));

        assert_eq!(
            tracking_audit_export_package(&load, TrackingCommandPermissions::default())
                .unwrap_err(),
            "tracking_export_not_permitted"
        );

        let routes = include_str!("../../../apiroutes.md");
        for expected in [
            "Tracking audit export package:",
            "GET /api/loadboard/loads/:id/tracking/audit-export",
            "tracking_audit_export_package_created",
        ] {
            assert!(
                routes.contains(expected),
                "missing tracking audit export route documentation {expected}"
            );
        }
    }

    #[test]
    fn tracking_operator_sop_documentation_covers_required_actions_and_signoff() {
        let sop = include_str!("../../../docs/tracking-operator-sops.md");
        let runbook = include_str!("../../../docs/tracking-runbook.md");
        let readiness_script =
            include_str!("../../../scripts/tracking-production-readiness-check.ps1");
        let routes = include_str!("../../../apiroutes.md");

        for expected in [
            "# Tracking Operator SOPs",
            "Stale Tracking",
            "No GPS",
            "Late Delivery Risk",
            "Missed Appointment",
            "Detention Risk",
            "Customer Escalation",
            "Route Deviation",
            "Notification Failure",
            "GET /api/loadboard/loads/tracking",
            "POST /api/loadboard/loads/:id/tracking/check-calls",
            "POST /api/loadboard/loads/:id/tracking/eta",
            "POST /api/loadboard/loads/:id/tracking/customer-updates",
            "POST /api/loadboard/loads/:id/tracking/notification-failures/:failure_id/retry",
            "Do not create demo tracking data",
            "SOP review signoff is required before Tracking production readiness signoff",
        ] {
            assert!(
                sop.contains(expected),
                "missing tracking SOP content {expected}"
            );
        }

        for section in [
            "Stale Tracking",
            "No GPS",
            "Late Delivery Risk",
            "Missed Appointment",
            "Detention Risk",
            "Customer Escalation",
            "Route Deviation",
            "Notification Failure",
        ] {
            let marker = format!("## {section}");
            let start = sop.find(&marker).expect("SOP section marker");
            let next = sop[start + marker.len()..]
                .find("\n## ")
                .map(|offset| start + marker.len() + offset)
                .unwrap_or(sop.len());
            let section_body = &sop[start..next];
            assert!(
                section_body.contains("Steps:"),
                "missing steps for {section}"
            );
            assert!(
                section_body.contains("Evidence:"),
                "missing evidence for {section}"
            );
            assert!(
                section_body.contains("Blockers:"),
                "missing blockers for {section}"
            );
        }

        assert!(runbook.contains("docs/tracking-operator-sops.md"));
        assert!(readiness_script.contains("docs/tracking-operator-sops.md"));
        assert!(routes.contains("Tracking operator SOP documentation:"));
        assert!(routes.contains("docs/tracking-operator-sops.md"));
    }

    #[test]
    fn tracking_ownership_rules_resolve_sources_reassignment_and_audit_contract() {
        let mut load = tracking_test_load_with_id("load-owner-1");
        load.load_number = "SAB-OWN".to_string();
        load.status = "in_transit".to_string();
        load.owner = Some("day-dispatch".to_string());
        load.tracking = Some("customer_escalation".to_string());
        load.exception_state = Some("late_delivery_risk".to_string());
        load.tracking_owner_source = Some("dispatcher".to_string());
        load.tracking_owner_changed_at = Some("2026-05-27T08:00:00Z".to_string());
        load.tracking_owner_changed_by = Some("lead@saber.test".to_string());
        load.tracking_owner_policy = TrackingOwnershipPolicy {
            dispatcher_owner: Some("day-dispatch".to_string()),
            tracking_team_owner: Some("tracking-team".to_string()),
            account_owner: Some("account-owner".to_string()),
            night_shift_owner: Some("night-shift".to_string()),
            exception_queue_owner: Some("exception-desk".to_string()),
            company_rule_owner: None,
            current_shift: Some("day".to_string()),
        };

        let state = tracking_ownership_state(&load);
        assert_eq!(state.owner, "account-owner");
        assert_eq!(state.source, "Customer escalation");
        assert_eq!(state.previous_owner.as_deref(), Some("day-dispatch"));
        assert!(state.reassignment_required);
        assert_eq!(
            state.reason,
            "Customer escalation requires account owner ownership"
        );
        assert_eq!(
            tracking_owner_table_label(&load),
            "account-owner | Customer escalation"
        );

        let summary = tracking_inspector_summary_rows(
            &load,
            TrackingCommandPermissions {
                can_update_tracking: true,
                ..TrackingCommandPermissions::default()
            },
        );
        assert!(summary
            .iter()
            .any(|row| row.0 == "Owner" && row.1 == "account-owner"));
        assert!(summary
            .iter()
            .any(|row| row.0 == "Owner Source" && row.1 == "Customer escalation"));
        assert!(summary
            .iter()
            .any(|row| row.0 == "Owner Change" && row.1 == "Needs reassignment from day-dispatch"));

        let plan = tracking_owner_reassignment_plan(
            &load,
            TrackingCommandPermissions {
                can_update_tracking: true,
                ..TrackingCommandPermissions::default()
            },
            "ops@saber.test",
        )
        .expect("ownership reassignment plan");
        assert_eq!(
            plan.route,
            "PATCH /api/loadboard/loads/load-owner-1/tracking/owner"
        );
        assert_eq!(plan.csrf_header, TRACKING_CSRF_HEADER);
        assert_eq!(
            plan.idempotency_header,
            (
                TRACKING_IDEMPOTENCY_HEADER.to_string(),
                "tracking-owner-load-owner-1-account-owner".to_string()
            )
        );
        assert!(plan.body.contains("\"owner\":\"account-owner\""));
        assert!(plan
            .body
            .contains("\"owner_source\":\"customer_escalation\""));
        assert!(plan.body.contains("\"previous_owner\":\"day-dispatch\""));
        assert_eq!(
            plan.audit_effect,
            "tracking ownership assignment writes actor, previous owner, next owner, source, reason, and correlation id"
        );

        let mut night = load.clone();
        night.tracking = Some("current".to_string());
        night.exception_state = None;
        night.tracking_owner_policy.current_shift = Some("night".to_string());
        assert_eq!(tracking_ownership_state(&night).source, "Night shift");

        let mut company_rule = night.clone();
        company_rule.tracking_owner_policy.company_rule_owner = Some("special-team".to_string());
        let company_state = tracking_ownership_state(&company_rule);
        assert_eq!(company_state.owner, "special-team");
        assert_eq!(company_state.source, "Company rule");

        assert_eq!(
            tracking_owner_reassignment_plan(&load, TrackingCommandPermissions::default(), "ops")
                .unwrap_err(),
            "tracking_update_not_permitted"
        );

        let routes = include_str!("../../../apiroutes.md");
        for expected in [
            "Tracking ownership rules:",
            "PATCH /api/loadboard/loads/:id/tracking/owner",
            "tracking_owner_assigned",
            "tracking_owner_reassigned",
        ] {
            assert!(
                routes.contains(expected),
                "missing tracking ownership route documentation {expected}"
            );
        }
    }

    #[test]
    fn tracking_customer_requirements_apply_to_views_sla_inspector_and_closeout() {
        let mut load = tracking_test_load_with_id("load-customer-rules");
        load.load_number = "SAB-CUST".to_string();
        load.customer = Some("Priority Foods".to_string());
        load.updated_at = "2026-05-27T12:00:00Z".to_string();
        load.status = "in_transit".to_string();
        load.customer_update_state = Some("not_sent".to_string());
        load.tracking_customer_requirements = vec![
            TrackingCustomerTrackingRequirement {
                requirement_key: "check_call_frequency".to_string(),
                label: Some("Check call every 60 minutes".to_string()),
                required: true,
                interval_minutes: Some(60),
                due_soon_minutes: Some(15),
                last_completed_at: Some("2026-05-27T10:30:00Z".to_string()),
                due_at: Some("2026-05-27T11:30:00Z".to_string()),
                state: None,
                applies_to: vec!["check_call".to_string(), "saved_view".to_string()],
                escalation_owner: Some("tracking-lead".to_string()),
                customer_visible: Some(false),
                closeout_blocking: false,
            },
            TrackingCustomerTrackingRequirement {
                requirement_key: "temperature_logs".to_string(),
                label: Some("Temperature log required".to_string()),
                required: true,
                interval_minutes: Some(120),
                due_soon_minutes: Some(30),
                last_completed_at: None,
                due_at: Some("2026-05-27T12:15:00Z".to_string()),
                state: None,
                applies_to: vec!["temperature".to_string(), "sla".to_string()],
                escalation_owner: Some("reefer-desk".to_string()),
                customer_visible: Some(true),
                closeout_blocking: true,
            },
            TrackingCustomerTrackingRequirement {
                requirement_key: "pod_timing".to_string(),
                label: Some("POD within 2 hours".to_string()),
                required: true,
                interval_minutes: Some(120),
                due_soon_minutes: Some(30),
                last_completed_at: None,
                due_at: Some("2026-05-27T13:00:00Z".to_string()),
                state: Some("required".to_string()),
                applies_to: vec!["pod".to_string(), "closeout".to_string()],
                escalation_owner: Some("docs-team".to_string()),
                customer_visible: Some(true),
                closeout_blocking: true,
            },
            TrackingCustomerTrackingRequirement {
                requirement_key: "milestone_updates".to_string(),
                label: Some("Milestones required".to_string()),
                required: true,
                interval_minutes: None,
                due_soon_minutes: None,
                last_completed_at: Some("2026-05-27T09:00:00Z".to_string()),
                due_at: None,
                state: Some("current".to_string()),
                applies_to: vec!["milestone".to_string()],
                escalation_owner: None,
                customer_visible: Some(false),
                closeout_blocking: false,
            },
            TrackingCustomerTrackingRequirement {
                requirement_key: "customer_notification_timing".to_string(),
                label: Some("Customer update every 90 minutes".to_string()),
                required: true,
                interval_minutes: Some(90),
                due_soon_minutes: Some(20),
                last_completed_at: Some("2026-05-27T11:00:00Z".to_string()),
                due_at: Some("2026-05-27T12:30:00Z".to_string()),
                state: None,
                applies_to: vec!["customer_update".to_string(), "escalation".to_string()],
                escalation_owner: Some("account-owner".to_string()),
                customer_visible: Some(true),
                closeout_blocking: false,
            },
        ];

        let rows = tracking_customer_requirement_rows(&load);
        assert_eq!(rows.len(), 5);
        assert!(rows
            .iter()
            .any(|row| row.label == "Check call every 60 minutes"
                && row.state == "overdue"
                && row.alert));
        assert!(rows
            .iter()
            .any(|row| row.label == "Temperature log required"
                && row.state == "due_soon"
                && row.detail.contains("Blocks closeout")));
        assert!(rows
            .iter()
            .any(|row| row.label == "POD within 2 hours"
                && row.detail.contains("Applies POD, Closeout")));
        assert!(tracking_customer_requirements_saved_view_route()
            .contains("tracking_state=customer_requirements"));

        let sla_rows = tracking_sla_timer_rows(&load).expect("customer requirement SLA rows");
        assert!(sla_rows
            .iter()
            .any(|row| row.key == "customer_requirement:check_call_frequency"
                && row.state == "overdue"));
        assert!(sla_rows.iter().any(
            |row| row.key == "customer_requirement:temperature_logs" && row.state == "due_soon"
        ));

        let summary = tracking_inspector_summary_rows(&load, TrackingCommandPermissions::default());
        assert!(summary.iter().any(|row| {
            row.0 == "Customer Requirements"
                && row.1.contains("5 active")
                && row.1.contains("2 closeout blockers")
        }));

        let blockers = tracking_closeout_blockers(&load, "2026-05-27T14:00:00Z", "sent");
        assert!(blockers
            .iter()
            .any(|blocker| blocker.code == "customer_requirement_temperature_logs"));
        assert!(blockers
            .iter()
            .any(|blocker| blocker.code == "customer_requirement_pod_timing"));

        let routes = include_str!("../../../apiroutes.md");
        for expected in [
            "Customer-specific tracking requirements:",
            "tracking_customer_requirements[]",
            "GET /api/loadboard/loads/tracking/customer-requirements",
            "PUT /api/loadboard/loads/tracking/customer-requirements/:customer_id",
        ] {
            assert!(
                routes.contains(expected),
                "missing customer tracking requirements documentation {expected}"
            );
        }
    }

    #[test]
    fn tracking_carrier_requirements_apply_methods_sources_inspector_and_rejections() {
        let mut load = tracking_test_load_with_id("load-carrier-rules");
        load.carrier = Some("Northline Express".to_string());
        load.current_location_source = Some("manual_update".to_string());
        load.tracking_carrier_requirements = vec![TrackingCarrierTrackingRequirement {
            carrier: Some("Northline Express".to_string()),
            preferred_methods: vec!["eld".to_string(), "carrier_portal".to_string()],
            allowed_methods: vec![
                "manual_update".to_string(),
                "carrier_portal".to_string(),
                "eld".to_string(),
                "gps_provider".to_string(),
                "driver_phone".to_string(),
                "email".to_string(),
            ],
            restricted_methods: vec!["webhook".to_string()],
            expected_sources: vec!["eld".to_string(), "gps_provider".to_string()],
            requires_reason_for_manual: true,
            escalation_owner: Some("carrier-compliance".to_string()),
            active: Some(true),
        }];

        let rows = tracking_carrier_requirement_rows(&load);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].carrier, "Northline Express");
        assert!(rows[0].detail.contains("Preferred ELD, Carrier portal"));
        assert!(rows[0].detail.contains(
            "Allowed Manual update, Carrier portal, ELD, GPS provider, Driver phone, Email"
        ));
        assert!(rows[0].detail.contains("Expected source missing"));

        let summary = tracking_inspector_summary_rows(&load, TrackingCommandPermissions::default());
        assert!(summary.iter().any(|row| {
            row.0 == "Carrier Requirements" && row.1 == "1 active | Expected source missing"
        }));

        let draft = TrackingCarrierUpdateRequestDraft {
            channel: "driver_phone".to_string(),
            recipient: "555-0100".to_string(),
            requested_at: "2026-05-27T12:05:00Z".to_string(),
            requested_by: "ops@saber.example".to_string(),
            reason: "Carrier-specific rule allows driver phone escalation".to_string(),
            response_state: "pending".to_string(),
            rate_limit_state: "available".to_string(),
            idempotency_key: "carrier-requirement-1".to_string(),
        };
        let plan = tracking_carrier_update_request_submission_plan(
            &load,
            &draft,
            TrackingCommandPermissions {
                can_update_tracking: true,
                ..TrackingCommandPermissions::default()
            },
        )
        .expect("allowed carrier update method");
        assert!(plan.body.contains("\"channel\":\"driver_phone\""));

        let restricted = TrackingCarrierUpdateRequestDraft {
            channel: "webhook".to_string(),
            ..draft.clone()
        };
        assert_eq!(
            tracking_carrier_update_request_submission_plan(
                &load,
                &restricted,
                TrackingCommandPermissions {
                    can_update_tracking: true,
                    ..TrackingCommandPermissions::default()
                },
            ),
            Err("carrier_tracking_method_restricted".to_string())
        );

        let manual_without_reason = TrackingCarrierUpdateRequestDraft {
            channel: "manual_update".to_string(),
            reason: " ".to_string(),
            ..draft
        };
        assert_eq!(
            tracking_carrier_update_request_submission_plan(
                &load,
                &manual_without_reason,
                TrackingCommandPermissions {
                    can_update_tracking: true,
                    ..TrackingCommandPermissions::default()
                },
            ),
            Err("carrier_tracking_manual_reason_required".to_string())
        );

        let routes = include_str!("../../../apiroutes.md");
        for expected in [
            "Carrier-specific tracking requirements:",
            "tracking_carrier_requirements[]",
            "GET /api/loadboard/loads/tracking/carrier-requirements",
            "PUT /api/loadboard/loads/tracking/carrier-requirements/:carrier_id",
        ] {
            assert!(
                routes.contains(expected),
                "missing carrier tracking requirements documentation {expected}"
            );
        }
    }

    #[test]
    fn tracking_handoff_rows_and_submission_require_notes_for_high_risk_work() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-handoff",
            "load_number": "SAB-HAND",
            "status": "in_transit",
            "tracking": "customer_escalation",
            "exception_state": "late_delivery_risk",
            "updated_at": "2026-05-27T12:00:00Z",
            "tracking_handoffs": [
                {
                    "handoff_id": "handoff-2",
                    "from_owner": "day-shift",
                    "to_owner": "night-shift",
                    "handoff_type": "shift",
                    "note": "Customer wants update before 19:00.",
                    "reason": "Shift change",
                    "created_by": "lead@saber.test",
                    "created_at": "2026-05-27T18:00:00Z",
                    "audit_id": "audit-handoff-2"
                },
                {
                    "handoff_id": "handoff-1",
                    "from_owner": "ops@saber.test",
                    "to_owner": "day-shift",
                    "handoff_type": "team",
                    "reason": "Escalated load",
                    "created_at": "2026-05-27T16:00:00Z"
                }
            ]
        }))
        .expect("tracking handoff load");

        let restricted = tracking_handoff_rows(&load, TrackingCommandPermissions::default());
        assert_eq!(restricted.len(), 2);
        assert_eq!(restricted[0].label, "2026-05-27 18:00");
        assert!(restricted[0].detail.contains("day-shift to night-shift"));
        assert!(restricted[0].detail.contains("Handoff note restricted"));
        assert_eq!(
            restricted[0].audit_route.as_deref(),
            Some("/loads/load-handoff?section=events&category=audit&event_id=audit-handoff-2")
        );

        let allowed = tracking_handoff_rows(
            &load,
            TrackingCommandPermissions {
                can_update_tracking: true,
                ..TrackingCommandPermissions::default()
            },
        );
        assert!(allowed[0]
            .detail
            .contains("Customer wants update before 19:00."));

        let missing_note = TrackingHandoffDraft {
            handoff_type: "shift".to_string(),
            to_owner: "night-shift".to_string(),
            note: String::new(),
            reason: "Shift change".to_string(),
            created_at: "2026-05-27T18:00:00Z".to_string(),
            idempotency_key: "handoff-key-1".to_string(),
        };
        assert_eq!(
            tracking_handoff_submission_plan(
                &load,
                &missing_note,
                TrackingCommandPermissions {
                    can_update_tracking: true,
                    ..TrackingCommandPermissions::default()
                },
            )
            .unwrap_err(),
            "handoff_note_required"
        );

        let draft = TrackingHandoffDraft {
            note: "Reviewed late delivery risk and customer update obligation.".to_string(),
            ..missing_note
        };
        let plan = tracking_handoff_submission_plan(
            &load,
            &draft,
            TrackingCommandPermissions {
                can_update_tracking: true,
                ..TrackingCommandPermissions::default()
            },
        )
        .expect("handoff plan");

        assert_eq!(
            plan.route,
            "POST /api/loadboard/loads/load-handoff/tracking/handoffs"
        );
        assert_eq!(plan.csrf_header, TRACKING_CSRF_HEADER);
        assert_eq!(
            plan.idempotency_header,
            (
                TRACKING_IDEMPOTENCY_HEADER.to_string(),
                "handoff-key-1".to_string()
            )
        );
        assert!(plan.body.contains("\"handoff_type\":\"shift\""));
        assert!(plan.body.contains("\"to_owner\":\"night-shift\""));
        assert!(plan
            .body
            .contains("\"note\":\"Reviewed late delivery risk and customer update obligation.\""));
        assert_eq!(
            plan.audit_effect,
            "handoff writes tracking audit event with from owner, to owner, note, and actor"
        );
        assert_eq!(
            plan.owner_effect,
            "tracking owner changes after the handoff succeeds"
        );

        let denied =
            tracking_handoff_submission_plan(&load, &draft, TrackingCommandPermissions::default())
                .unwrap_err();
        assert_eq!(denied, "tracking_update_not_permitted");
    }

    #[test]
    fn tracking_billing_handoff_packages_accessorial_evidence_and_gates_accounting() {
        let mut load = tracking_test_load_with_id("billing-load");
        load.load_number = "SAB-BILL".to_string();
        load.status = "in_transit".to_string();
        load.customer = Some("Acme Foods".to_string());
        load.carrier = Some("Blue Line".to_string());
        load.tracking = Some("detention_risk".to_string());
        load.exception_state = Some("missed_appointment".to_string());
        load.missed_appointment_reason = Some("Facility delay".to_string());
        load.tracking_reason_codes = vec![TrackingReasonCode {
            code: "facility_delay".to_string(),
            label: "Facility delay".to_string(),
            category: Some("accessorial".to_string()),
            required_actions: vec!["billing_handoff".to_string()],
            company_specific: false,
            active: Some(true),
        }];
        load.route_timeline = vec![
            TrackingTimelineEvent {
                label: "Arrived at receiver".to_string(),
                timestamp: "2026-05-27T14:00:00Z".to_string(),
                actor: Some("driver".to_string()),
                source: Some("mobile".to_string()),
                stop_sequence: Some(2),
                location: Some("Memphis, TN".to_string()),
            },
            TrackingTimelineEvent {
                label: "Detention started".to_string(),
                timestamp: "2026-05-27T17:00:00Z".to_string(),
                actor: Some("system".to_string()),
                source: Some("tracking".to_string()),
                stop_sequence: Some(2),
                location: Some("Memphis, TN".to_string()),
            },
            TrackingTimelineEvent {
                label: "Lumper delay reported".to_string(),
                timestamp: "2026-05-27T17:45:00Z".to_string(),
                actor: Some("carrier".to_string()),
                source: Some("check_call".to_string()),
                stop_sequence: Some(2),
                location: Some("Memphis, TN".to_string()),
            },
        ];
        load.related_documents = vec![
            TrackingRelatedDocument {
                document_id: Some("doc-pod".to_string()),
                document_type: "pod".to_string(),
                file_name: Some("pod.pdf".to_string()),
                status: Some("approved".to_string()),
                updated_at: Some("2026-05-27T18:00:00Z".to_string()),
                tracking_event_id: Some("evt-pod".to_string()),
                sensitive: false,
            },
            TrackingRelatedDocument {
                document_id: Some("doc-lumper".to_string()),
                document_type: "lumper_receipt".to_string(),
                file_name: Some("lumper.pdf".to_string()),
                status: Some("ready".to_string()),
                updated_at: Some("2026-05-27T18:10:00Z".to_string()),
                tracking_event_id: Some("evt-lumper".to_string()),
                sensitive: false,
            },
            TrackingRelatedDocument {
                document_id: Some("doc-rate".to_string()),
                document_type: "rate_confirmation".to_string(),
                file_name: Some("rate.pdf".to_string()),
                status: Some("approved".to_string()),
                updated_at: Some("2026-05-27T12:00:00Z".to_string()),
                tracking_event_id: None,
                sensitive: false,
            },
        ];
        load.tracking_audit_events = vec![TrackingAuditEvent {
            timestamp: "2026-05-27T18:15:00Z".to_string(),
            operation: Some("tracking_detention_evidence_reviewed".to_string()),
            route: Some("/api/loadboard/loads/billing-load/tracking/events".to_string()),
            actor: Some("ops@saber.test".to_string()),
            source: Some("tracking".to_string()),
            correlation_id: Some("corr-billing".to_string()),
            summary: Some("Detention and lumper evidence verified".to_string()),
            sensitive_value: None,
            field_name: None,
            reason: Some("facility_delay".to_string()),
            original_value: None,
            corrected_value: None,
            corrected_event_id: None,
            correction_event_id: None,
        }];

        let permissions = tracking_command_permissions(&[
            "loads.tracking.read".to_string(),
            "search.documents".to_string(),
            "search.accounting".to_string(),
        ]);
        let package =
            tracking_billing_handoff_evidence_package(&load, permissions).expect("package");
        assert_eq!(package.route, "POST /api/documents/billing/handoff");
        assert_eq!(
            package.accessorial_kinds,
            vec![
                "detention",
                "missed_appointment",
                "facility_delay",
                "lumper_delay"
            ]
        );
        assert_eq!(
            package.document_ids,
            vec!["doc-pod", "doc-lumper", "doc-rate"]
        );
        assert_eq!(package.timeline_event_count, 3);
        assert_eq!(package.audit_event_count, 1);
        assert!(package.reason.contains("Facility delay"));
        assert_eq!(package.audit_effect, "tracking billing handoff writes route-owned accessorial evidence package before accounting receives it");

        let rows = tracking_billing_handoff_rows(&load, permissions);
        assert!(rows
            .iter()
            .any(|row| row.0 == "Billing Handoff" && row.1.contains("4 accessorial signals")));
        assert!(rows
            .iter()
            .any(|row| row.0 == "Evidence Package" && row.1.contains("3 documents")));

        let plan =
            tracking_billing_handoff_submission_plan(&load, permissions, "billing-handoff-key-1")
                .expect("handoff plan");
        assert_eq!(plan.route, "POST /api/documents/billing/handoff");
        assert_eq!(plan.csrf_header, TRACKING_CSRF_HEADER);
        assert_eq!(
            plan.idempotency_header,
            (
                TRACKING_IDEMPOTENCY_HEADER.to_string(),
                "billing-handoff-key-1".to_string()
            )
        );
        assert!(plan.body.contains("\"load_id\":\"billing-load\""));
        assert!(plan
            .body
            .contains("\"document_ids\":[\"doc-pod\",\"doc-lumper\",\"doc-rate\"]"));
        assert!(plan.body.contains("\"accessorial_evidence\":[\"detention\",\"missed_appointment\",\"facility_delay\",\"lumper_delay\"]"));
        assert!(plan.body.contains("\"timeline_event_count\":3"));
        assert!(plan.body.contains("\"audit_event_count\":1"));

        assert_eq!(
            tracking_billing_handoff_submission_plan(
                &load,
                TrackingCommandPermissions::default(),
                "billing-handoff-key-1",
            )
            .unwrap_err(),
            "tracking_billing_handoff_not_permitted"
        );

        let routes = include_str!("../../../apiroutes.md");
        for expected in [
            "Tracking billing handoff:",
            "tracking_billing_handoff_evidence_package",
            "POST /api/documents/billing/handoff",
            "detention, layover, TONU, missed appointment, lumper, and facility delay evidence",
        ] {
            assert!(
                routes.contains(expected),
                "missing billing handoff route docs {expected}"
            );
        }
    }

    #[test]
    fn tracking_historical_analytics_aggregates_redacted_metrics_and_filters_by_scope() {
        let mut late = tracking_test_load_with_id("analytics-late");
        late.customer = Some("Acme Foods".to_string());
        late.carrier = Some("Blue Line".to_string());
        late.owner = Some("night-team".to_string());
        late.origin = Some("Dallas, TX".to_string());
        late.destination = Some("Memphis, TN".to_string());
        late.status = "in_transit".to_string();
        late.tracking = Some("late_delivery".to_string());
        late.exception_state = Some("detention_risk".to_string());
        late.updated_at = "2026-05-27T20:00:00Z".to_string();
        late.pickup_at = Some("2026-05-27T10:00:00Z".to_string());
        late.delivery_at = Some("2026-05-27T18:00:00Z".to_string());
        late.current_location_latitude = Some("35.1495".to_string());
        late.current_location_longitude = Some("-90.0490".to_string());
        late.missed_appointment_reason = Some("Facility delay".to_string());
        late.tracking_reason_codes = vec![TrackingReasonCode {
            code: "facility_delay".to_string(),
            label: "Facility delay".to_string(),
            category: Some("late_reason".to_string()),
            required_actions: vec!["analytics".to_string()],
            company_specific: true,
            active: Some(true),
        }];
        late.tracking_stops = vec![TrackingStop {
            stop_sequence: 1,
            stop_type: Some("delivery".to_string()),
            location: Some("Memphis DC".to_string()),
            appointment_start: Some("2026-05-27T17:00:00Z".to_string()),
            appointment_end: Some("2026-05-27T18:00:00Z".to_string()),
            eta: Some("2026-05-27T20:00:00Z".to_string()),
            arrival_status: Some("arrived".to_string()),
            departure_status: Some("waiting".to_string()),
            current_location: Some("Memphis DC".to_string()),
            exception_state: Some("detention".to_string()),
        }];
        late.tracking_context = vec![TrackingExternalContextSignal {
            context_type: "traffic".to_string(),
            provider: Some("RoadWatch".to_string()),
            state: "degraded".to_string(),
            severity: Some("warning".to_string()),
            summary: Some("Crash on I-40".to_string()),
            observed_at: Some("2026-05-27T19:30:00Z".to_string()),
            route_segment: Some("Memphis".to_string()),
            eta_delay_minutes: Some(45),
            provider_state: Some("degraded".to_string()),
        }];
        late.customer_escalations = vec![TrackingCustomerEscalation {
            escalation_id: "esc-1".to_string(),
            severity: "high".to_string(),
            owner: "night-team".to_string(),
            state: "open".to_string(),
            reason: "late delivery".to_string(),
            next_action: "send update".to_string(),
            created_at: "2026-05-27T19:00:00Z".to_string(),
            updated_at: Some("2026-05-27T20:00:00Z".to_string()),
            resolved_at: None,
            route_target: Some("/tracking?selected_id=analytics-late".to_string()),
            audit_route: Some("/loads/analytics-late?section=events&category=audit".to_string()),
        }];

        let mut responsive = tracking_test_load_with_id("analytics-current");
        responsive.customer = Some("Acme Foods".to_string());
        responsive.carrier = Some("Blue Line".to_string());
        responsive.owner = Some("day-team".to_string());
        responsive.origin = Some("Dallas, TX".to_string());
        responsive.destination = Some("Memphis, TN".to_string());
        responsive.status = "delivered".to_string();
        responsive.tracking = Some("current".to_string());
        responsive.updated_at = "2026-05-26T20:00:00Z".to_string();
        responsive.check_calls = vec![TrackingCheckCall {
            timestamp: "2026-05-26T18:00:00Z".to_string(),
            source: Some("carrier".to_string()),
            caller: Some("dispatch".to_string()),
            contact_method: Some("phone".to_string()),
            contact_result: Some("reached".to_string()),
            location: None,
            eta: None,
            notes: Some("On time".to_string()),
            audit_id: Some("audit-call".to_string()),
        }];
        responsive.route_timeline = vec![TrackingTimelineEvent {
            label: "POD uploaded".to_string(),
            timestamp: "2026-05-26T22:00:00Z".to_string(),
            actor: Some("carrier".to_string()),
            source: Some("document".to_string()),
            stop_sequence: Some(2),
            location: Some("Memphis, TN".to_string()),
        }];

        let mut other_lane = tracking_test_load_with_id("analytics-other");
        other_lane.customer = Some("Other Customer".to_string());
        other_lane.carrier = Some("Other Carrier".to_string());
        other_lane.owner = Some("night-team".to_string());
        other_lane.origin = Some("Atlanta, GA".to_string());
        other_lane.destination = Some("Chicago, IL".to_string());
        other_lane.status = "in_transit".to_string();
        other_lane.tracking = Some("stale".to_string());
        other_lane.updated_at = "2026-05-20T20:00:00Z".to_string();

        let filters = TrackingHistoricalAnalyticsFilters {
            customer: Some("Acme Foods".to_string()),
            carrier: Some("Blue Line".to_string()),
            lane: Some("Dallas, TX -> Memphis, TN".to_string()),
            facility: Some("Memphis DC".to_string()),
            provider: Some("RoadWatch".to_string()),
            team: Some("night-team".to_string()),
            date_from: Some("2026-05-27".to_string()),
            date_to: Some("2026-05-28".to_string()),
        };
        let permissions = TrackingCommandPermissions {
            can_view_tracking: true,
            can_export: true,
            ..TrackingCommandPermissions::default()
        };
        let report = tracking_historical_analytics_report(
            &[late, responsive, other_lane],
            &filters,
            permissions,
            "Company scope",
        )
        .expect("historical analytics report");

        assert_eq!(report.route, "GET /api/loadboard/loads/tracking/dashboard");
        assert_eq!(
            report.export_route,
            "GET /api/loadboard/loads/tracking/export"
        );
        assert_eq!(report.filtered_load_count, 1);
        assert_eq!(report.late_reason_count, 1);
        assert_eq!(report.stale_update_count, 0);
        assert_eq!(report.customer_escalation_count, 1);
        assert_eq!(report.detention_frequency, 1);
        assert_eq!(report.provider_uptime_label, "1 degraded provider signal");
        assert_eq!(report.carrier_responsiveness_label, "0 of 1 reached");
        assert_eq!(report.facility_dwell_label, "1 dwell risk at Memphis DC");
        assert!(report.metrics.iter().any(|metric| {
            metric.label == "Late Reasons" && metric.value == "Facility delay: 1"
        }));
        assert!(report.metrics.iter().any(|metric| {
            metric.label == "Closeout Quality" && metric.value == "0 of 1 complete"
        }));
        assert!(report.redacted_fields.contains(&"driver_contact"));
        assert!(report.redacted_fields.contains(&"precise_coordinates"));
        assert!(!report.serialized_summary.contains("35.1495"));
        assert!(!report.serialized_summary.contains("dispatch"));
        assert_eq!(report.tenant_scope, "Company scope");

        assert_eq!(
            tracking_historical_analytics_report(
                &[],
                &TrackingHistoricalAnalyticsFilters::default(),
                TrackingCommandPermissions::default(),
                "Company scope",
            )
            .unwrap_err(),
            "tracking_analytics_not_permitted"
        );

        let routes = include_str!("../../../apiroutes.md");
        for expected in [
            "Tracking historical analytics:",
            "GET /api/loadboard/loads/tracking/dashboard",
            "late reasons, stale update frequency, carrier responsiveness",
            "customer, carrier, lane, facility, provider, team, and date range",
            "driver contact, precise coordinates, cost data, audit sensitive values",
        ] {
            assert!(
                routes.contains(expected),
                "missing historical analytics route docs {expected}"
            );
        }
    }

    #[test]
    fn tracking_shift_handoff_board_prioritizes_next_shift_work_and_audits_handoffs() {
        let mut high_risk = tracking_test_load_with_id("handoff-high-risk");
        high_risk.load_number = "SAB-HIGH".to_string();
        high_risk.updated_at = "2026-05-28T15:30:00Z".to_string();
        high_risk.owner = Some("day-shift".to_string());
        high_risk.tracking = Some("customer_escalation".to_string());
        high_risk.exception_state = Some("late_delivery_risk".to_string());
        high_risk.next_check_call_due = Some("2026-05-28T15:00:00Z".to_string());
        high_risk.customer_updates = vec![TrackingCustomerUpdate {
            timestamp: "2026-05-28T10:00:00Z".to_string(),
            recipient: Some("ops@example.test".to_string()),
            channel: Some("email".to_string()),
            message_summary: Some("Morning update sent".to_string()),
            actor: Some("ops@saber.test".to_string()),
            delivery_state: Some("delivered".to_string()),
            tracking_event_id: Some("event-customer".to_string()),
        }];
        high_risk.customer_update_sla_interval_minutes = Some(120);
        high_risk.tracking_escalation_events = vec![TrackingEscalationEvent {
            event_id: "esc-1".to_string(),
            condition_key: "late_delivery_risk".to_string(),
            level: 2,
            owner: "lead".to_string(),
            state: "active".to_string(),
            created_at: "2026-05-28T14:15:00Z".to_string(),
            updated_at: None,
            resolved_at: None,
            audit_id: Some("audit-esc-1".to_string()),
        }];

        let mut due_call = tracking_test_load_with_id("handoff-call");
        due_call.load_number = "SAB-CALL".to_string();
        due_call.updated_at = "2026-05-28T15:30:00Z".to_string();
        due_call.owner = Some("tracking-team".to_string());
        due_call.next_check_call_due = Some("2026-05-28T15:20:00Z".to_string());
        due_call.tracking = Some("current".to_string());

        let mut clear = tracking_test_load_with_id("handoff-clear");
        clear.updated_at = "2026-05-28T15:30:00Z".to_string();
        clear.tracking = Some("current".to_string());
        clear.next_check_call_due = Some("2026-05-28T18:00:00Z".to_string());

        let board = tracking_shift_handoff_board(&[clear, due_call, high_risk])
            .expect("shift handoff board");
        assert_eq!(board.route, "/tracking?view=shift_handoff");
        assert_eq!(board.rows.len(), 2);
        assert_eq!(board.rows[0].load_number, "SAB-HIGH");
        assert!(board.rows[0].detail.contains("High risk"));
        assert!(board.rows[0].detail.contains("Open exception"));
        assert!(board.rows[0].detail.contains("Customer update overdue"));
        assert!(board.rows[0].detail.contains("Check call due"));
        assert!(board.rows[0].detail.contains("Escalation L2"));
        assert!(board.rows[0].requires_note);
        assert_eq!(board.rows[0].previous_owner, "day-shift");
        assert_eq!(board.rows[0].next_owner, "Next shift");
        assert_eq!(board.rows[0].handoff_at, "2026-05-28 15:30");
        assert_eq!(board.rows[1].load_number, "SAB-CALL");
        assert!(!board.rows[1].requires_note);

        assert_eq!(
            tracking_view_route("shift_handoff", &[]),
            "/api/loadboard/loads?tracking_state=shift_handoff&archive_scope=active&sort=updated_desc&limit=50"
        );

        let routes = include_str!("../../../apiroutes.md");
        assert!(routes.contains("Tracking shift handoff board"));
        assert!(routes.contains("POST /api/loadboard/loads/:id/tracking/handoffs"));
        let styles = include_str!("../../styles.css");
        assert!(styles.contains(".tracking-board-action"));
        assert!(styles.contains("text-decoration: none;"));
    }

    #[test]
    fn tracking_notes_separate_internal_and_customer_visible_content() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-notes-1",
            "load_number": "SAB-NOTE-1",
            "status": "in_transit",
            "updated_at": "2026-05-28T16:00:00Z",
            "tracking_notes": [
                {
                    "note_id": "note-internal",
                    "visibility": "internal",
                    "body": "Driver phone is 555-0199. Customer is angry about rate.",
                    "author": "ops@saber.test",
                    "created_at": "2026-05-28T15:00:00Z",
                    "audit_id": "audit-note-internal"
                },
                {
                    "note_id": "note-customer",
                    "visibility": "customer",
                    "body": "Carrier confirmed delivery is still moving.",
                    "author": "ops@saber.test",
                    "created_at": "2026-05-28T15:10:00Z",
                    "audit_id": "audit-note-customer"
                }
            ]
        }))
        .expect("tracking notes load");

        let restricted = tracking_note_rows(&load, TrackingCommandPermissions::default());
        assert_eq!(restricted.len(), 2);
        assert!(restricted.iter().any(|row| {
            row.label == "Internal note" && row.detail == "Internal note restricted"
        }));
        assert!(restricted.iter().any(|row| {
            row.label == "Customer-visible note"
                && row
                    .detail
                    .contains("Carrier confirmed delivery is still moving")
        }));

        let allowed = tracking_note_rows(
            &load,
            TrackingCommandPermissions {
                can_view_customer_notes: true,
                ..TrackingCommandPermissions::default()
            },
        );
        assert!(allowed.iter().any(|row| {
            row.label == "Internal note"
                && row.detail.contains("Driver phone is 555-0199")
                && row.visibility == "internal"
        }));

        let customer_view = tracking_customer_visible_note_rows(&load);
        assert_eq!(
            customer_view,
            vec!["Carrier confirmed delivery is still moving.".to_string()]
        );
        assert!(!customer_view.join(" ").contains("555-0199"));
        assert!(!customer_view.join(" ").contains("rate"));

        let export = tracking_export_note_rows(&load, TrackingCommandPermissions::default());
        assert_eq!(export.len(), 1);
        assert_eq!(export[0].visibility, "customer");
        assert!(!tracking_customer_update_log_safe_text(&load).contains("555-0199"));
        assert!(tracking_customer_update_log_safe_text(&load)
            .contains("Carrier confirmed delivery is still moving"));
    }

    #[test]
    fn tracking_customer_escalation_workflow_requires_owner_reason_severity_next_action_and_audit()
    {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-109-customer",
            "load_number": "SAB-109-C",
            "status": "in_transit",
            "customer": "Saber Foods",
            "eta": "2026-05-27T18:30:00Z",
            "exception_state": "customer_escalation",
            "tracking": "customer",
            "updated_at": "2026-05-27T12:00:00Z",
            "customer_escalations": [
                {
                    "escalation_id": "esc-1",
                    "owner": "lead@saber.test",
                    "reason": "Customer requested revised delivery ETA",
                    "severity": "high",
                    "next_action": "Send customer update after carrier confirms",
                    "state": "open",
                    "created_at": "2026-05-27T12:10:00Z",
                    "updated_at": "2026-05-27T12:15:00Z",
                    "route_target": "/tracking/escalations/esc-1",
                    "audit_route": "/api/loadboard/loads/load-109-customer/tracking/customer-escalations/esc-1/audit"
                },
                {
                    "escalation_id": "esc-0",
                    "owner": "ops@saber.test",
                    "reason": "Prior ETA concern",
                    "severity": "medium",
                    "next_action": "Monitor",
                    "state": "resolved",
                    "created_at": "2026-05-27T10:00:00Z",
                    "resolved_at": "2026-05-27T11:00:00Z"
                }
            ]
        }))
        .expect("tracking load with customer escalations");

        assert_eq!(
            tracking_view_base_id("customer_escalations", &[]),
            "customer_escalations"
        );
        assert_eq!(
            tracking_view_route("customer_escalations", &[]),
            "/api/loadboard/loads?tracking_state=customer&archive_scope=active&sort=updated_desc&limit=50"
        );

        let rows = tracking_customer_escalation_rows(&load);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].label, "High escalation");
        assert!(rows[0].detail.contains("lead@saber.test"));
        assert!(rows[0]
            .detail
            .contains("Customer requested revised delivery ETA"));
        assert!(rows[0]
            .detail
            .contains("Send customer update after carrier confirms"));
        assert_eq!(
            rows[0].route_target.as_deref(),
            Some("/tracking/escalations/esc-1")
        );
        assert_eq!(
            rows[0].audit_route.as_deref(),
            Some(
                "/api/loadboard/loads/load-109-customer/tracking/customer-escalations/esc-1/audit"
            )
        );

        let draft = TrackingCustomerEscalationDraft {
            owner: "lead@saber.test".to_string(),
            reason: "Customer requested revised delivery ETA".to_string(),
            severity: "high".to_string(),
            next_action: "Send customer update after carrier confirms".to_string(),
            eta_context: "2026-05-27T18:30:00Z".to_string(),
            idempotency_key: "customer-escalation-load-109-customer".to_string(),
        };
        assert_eq!(
            tracking_customer_escalation_submission_plan(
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
        let plan = tracking_customer_escalation_submission_plan(&load, &draft, permissions)
            .expect("customer escalation plan");
        assert_eq!(
            plan.route,
            "POST /api/loadboard/loads/load-109-customer/tracking/customer-escalations"
        );
        assert_eq!(plan.csrf_header, TRACKING_CSRF_HEADER);
        assert_eq!(
            plan.idempotency_header,
            (
                TRACKING_IDEMPOTENCY_HEADER.to_string(),
                "customer-escalation-load-109-customer".to_string()
            )
        );
        assert!(plan.body.contains("\"owner\":\"lead@saber.test\""));
        assert!(plan.body.contains("\"severity\":\"high\""));
        assert!(plan
            .body
            .contains("\"next_action\":\"Send customer update after carrier confirms\""));
        assert_eq!(
            plan.saved_view_effect,
            "customer escalation appears in the Customer Escalations saved view"
        );
        assert_eq!(
            plan.audit_effect,
            "customer escalation create update and resolution require audit events"
        );

        let missing_next_action = TrackingCustomerEscalationDraft {
            next_action: String::new(),
            ..draft.clone()
        };
        assert_eq!(
            tracking_customer_escalation_submission_plan(&load, &missing_next_action, permissions)
                .unwrap_err(),
            "next_action_required"
        );

        let bad_severity = TrackingCustomerEscalationDraft {
            severity: "urgent".to_string(),
            ..draft
        };
        assert_eq!(
            tracking_customer_escalation_submission_plan(&load, &bad_severity, permissions)
                .unwrap_err(),
            "invalid_customer_escalation_severity"
        );
    }

    #[test]
    fn tracking_escalation_ladder_assigns_levels_owners_and_audit_for_active_conditions() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-ladder-1",
            "load_number": "SAB-LADDER-1",
            "status": "in_transit",
            "updated_at": "2026-05-28T16:00:00Z",
            "tracking": "missing",
            "gps_status": "missing",
            "pickup_at": "2026-05-28T14:30:00Z",
            "delivery_at": "2026-05-28T20:00:00Z",
            "exception_state": "late_pickup_risk",
            "customer_update_state": "due",
            "tracking_escalation_rules": [
                {
                    "condition_key": "no_update",
                    "owner": "tracking",
                    "level_1_minutes": 30,
                    "level_2_minutes": 60,
                    "level_3_minutes": 120
                },
                {
                    "condition_key": "no_gps",
                    "owner": "visibility",
                    "level_1_minutes": 30,
                    "level_2_minutes": 60,
                    "level_3_minutes": 120
                },
                {
                    "condition_key": "late_pickup_risk",
                    "owner": "dispatch_lead",
                    "level_1_minutes": 30,
                    "level_2_minutes": 60,
                    "level_3_minutes": 120
                },
                {
                    "condition_key": "customer_escalation",
                    "owner": "account_owner",
                    "level_1_minutes": 30,
                    "level_2_minutes": 60,
                    "level_3_minutes": 120
                }
            ],
            "tracking_escalation_events": [
                {
                    "event_id": "esc-existing",
                    "condition_key": "no_update",
                    "level": 2,
                    "owner": "tracking",
                    "state": "active",
                    "created_at": "2026-05-28T15:10:00Z",
                    "updated_at": "2026-05-28T15:20:00Z",
                    "audit_id": "audit-escalation-create"
                },
                {
                    "event_id": "esc-reassigned",
                    "condition_key": "late_pickup_risk",
                    "level": 3,
                    "owner": "dispatch_lead",
                    "state": "reassigned",
                    "created_at": "2026-05-28T14:45:00Z",
                    "updated_at": "2026-05-28T15:50:00Z",
                    "audit_id": "audit-escalation-reassign"
                },
                {
                    "event_id": "esc-resolved",
                    "condition_key": "customer_escalation",
                    "level": 1,
                    "owner": "account_owner",
                    "state": "resolved",
                    "created_at": "2026-05-28T15:00:00Z",
                    "resolved_at": "2026-05-28T15:40:00Z",
                    "audit_id": "audit-escalation-resolve"
                }
            ]
        }))
        .expect("tracking escalation ladder load");

        let ladder = tracking_escalation_ladder(&load).expect("tracking escalation ladder");
        assert_eq!(ladder.current_level, 3);
        assert_eq!(ladder.current_owner, "dispatch_lead");
        assert!(ladder.table_label.contains("L3 dispatch_lead"));
        assert_eq!(ladder.rows.len(), 4);
        assert!(ladder.rows.iter().any(|row| {
            row.condition_key == "no_update"
                && row.level == 2
                && row.detail.contains("Existing active escalation")
        }));
        assert!(ladder.rows.iter().any(|row| {
            row.condition_key == "no_gps"
                && row.level == 3
                && row.detail.contains("Create escalation")
                && row.owner == "visibility"
        }));
        assert!(ladder.rows.iter().any(|row| {
            row.condition_key == "late_pickup_risk"
                && row.level == 3
                && row.detail.contains("Reassigned")
                && row.audit_route.as_deref()
                    == Some("/loads/load-ladder-1?section=audit&tracking_escalation=esc-reassigned")
        }));
        assert!(ladder.rows.iter().any(|row| {
            row.condition_key == "customer_escalation"
                && row.level == 0
                && row.detail.contains("Resolved")
        }));
        assert!(tracking_state_label_with_escalation(&load).contains("Escalation L3"));
    }

    #[test]
    fn tracking_stloads_visibility_issue_workflow_links_records_safe_retry_and_audit() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-stloads-122",
            "load_number": "SAB-122",
            "status": "covered",
            "stloads_state": "failed",
            "exception_state": "stloads_sync_failure",
            "updated_at": "2026-05-27T12:00:00Z",
            "stloads_visibility_issues": [
                {
                    "issue_id": "vis-1",
                    "issue_type": "sync_mismatch",
                    "loadboard_record_id": "STL-900",
                    "portal_route": "https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/loads/STL-900",
                    "status": "open",
                    "failure_reason": "Saber shows posted but STLoads rejected latest update",
                    "retry_eligible": true,
                    "retry_count": 2,
                    "next_retry_at": "2026-05-27T12:30:00Z",
                    "last_seen_at": "2026-05-27T12:05:00Z",
                    "action_route": "/api/loadboard/loads/load-stloads-122/tracking/stloads-visibility/vis-1/retry",
                    "audit_route": "/api/loadboard/loads/load-stloads-122/tracking/stloads-visibility/vis-1/audit"
                },
                {
                    "issue_id": "vis-2",
                    "issue_type": "portal_update_failure",
                    "loadboard_record_id": "STL-901",
                    "status": "blocked",
                    "failure_reason": "Credentials expired",
                    "retry_eligible": false,
                    "retry_count": 1,
                    "last_seen_at": "2026-05-27T11:45:00Z"
                }
            ]
        }))
        .expect("tracking load with STLoads visibility issues");

        assert_eq!(
            tracking_view_route("stloads_visibility", &[]),
            "/api/loadboard/loads?stloads_state=failed&archive_scope=active&sort=updated_desc&limit=50"
        );

        let rows = tracking_stloads_visibility_issue_rows(&load);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].label, "Sync mismatch");
        assert!(rows[0].detail.contains("STL-900"));
        assert!(rows[0].detail.contains("Retry ready"));
        assert!(rows[0]
            .detail
            .contains("Saber shows posted but STLoads rejected latest update"));
        assert_eq!(
            rows[0].portal_route.as_deref(),
            Some("https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/loads/STL-900")
        );
        assert_eq!(
            rows[0].action_route.as_deref(),
            Some("/api/loadboard/loads/load-stloads-122/tracking/stloads-visibility/vis-1/retry")
        );
        assert_eq!(
            rows[0].audit_route.as_deref(),
            Some("/api/loadboard/loads/load-stloads-122/tracking/stloads-visibility/vis-1/audit")
        );
        assert_eq!(rows[1].label, "Portal update failure");
        assert!(rows[1].detail.contains("Fix required"));

        for issue_type in [
            "failed_publish",
            "sync_mismatch",
            "stale_visibility",
            "rejected_update",
            "portal_update_failure",
        ] {
            assert!(tracking_stloads_visibility_issue_label(issue_type).is_some());
        }

        let draft = TrackingStloadsVisibilityRetryDraft {
            issue_id: "vis-1".to_string(),
            action: "retry".to_string(),
            requested_at: "2026-05-27T12:15:00Z".to_string(),
            reason: "Operator confirmed retry is safe".to_string(),
            idempotency_key: "stloads-visibility-retry-load-stloads-122-vis-1".to_string(),
        };
        assert_eq!(
            tracking_stloads_visibility_retry_plan(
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
        let plan = tracking_stloads_visibility_retry_plan(&load, &draft, permissions)
            .expect("STLoads visibility retry plan");
        assert_eq!(
            plan.route,
            "POST /api/loadboard/loads/load-stloads-122/tracking/stloads-visibility/vis-1/retry"
        );
        assert_eq!(plan.csrf_header, TRACKING_CSRF_HEADER);
        assert_eq!(
            plan.idempotency_header,
            (
                TRACKING_IDEMPOTENCY_HEADER.to_string(),
                "stloads-visibility-retry-load-stloads-122-vis-1".to_string()
            )
        );
        assert!(plan.body.contains("\"issue_id\":\"vis-1\""));
        assert!(plan.body.contains("\"loadboard_record_id\":\"STL-900\""));
        assert_eq!(
            plan.audit_effect,
            "STLoads visibility retry suppress and resolution actions require audit events"
        );

        let blocked = TrackingStloadsVisibilityRetryDraft {
            issue_id: "vis-2".to_string(),
            ..draft.clone()
        };
        assert_eq!(
            tracking_stloads_visibility_retry_plan(&load, &blocked, permissions).unwrap_err(),
            "stloads_visibility_retry_not_eligible"
        );

        let invalid_action = TrackingStloadsVisibilityRetryDraft {
            action: "publish".to_string(),
            ..draft
        };
        assert_eq!(
            tracking_stloads_visibility_retry_plan(&load, &invalid_action, permissions)
                .unwrap_err(),
            "invalid_stloads_visibility_action"
        );
    }

    #[test]
    fn tracking_integration_failure_queue_surfaces_retry_suppress_and_audit() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-integrations-123",
            "load_number": "SAB-123",
            "status": "in_transit",
            "updated_at": "2026-05-27T12:00:00Z",
            "integration_failures": [
                {
                    "failure_id": "gps-1",
                    "failure_type": "gps_provider_sync",
                    "status": "failed",
                    "failure_reason": "Provider timeout",
                    "retry_eligible": true,
                    "retry_count": 3,
                    "next_retry_at": "2026-05-27T13:00:00Z",
                    "last_seen_at": "2026-05-27T12:20:00Z",
                    "audit_route": "/api/loadboard/loads/load-integrations-123/tracking/integration-failures/gps-1/audit"
                },
                {
                    "failure_id": "cust-1",
                    "failure_type": "customer_update_delivery",
                    "status": "blocked",
                    "failure_reason": "Email bounced",
                    "retry_eligible": false,
                    "retry_count": 1,
                    "last_seen_at": "2026-05-27T12:10:00Z"
                },
                {
                    "failure_id": "carrier-1",
                    "failure_type": "carrier_update",
                    "status": "failed",
                    "failure_reason": "Carrier portal rejected status",
                    "retry_eligible": true,
                    "retry_count": 1,
                    "last_seen_at": "2026-05-27T12:15:00Z"
                },
                {
                    "failure_id": "webhook-1",
                    "failure_type": "webhook",
                    "status": "failed",
                    "failure_reason": "Webhook endpoint returned 500",
                    "retry_eligible": true,
                    "retry_count": 4,
                    "last_seen_at": "2026-05-27T12:05:00Z"
                }
            ],
            "stloads_visibility_issues": [
                {
                    "issue_id": "stloads-1",
                    "issue_type": "failed_publish",
                    "loadboard_record_id": "STL-100",
                    "status": "failed",
                    "failure_reason": "STLoads publish rejected",
                    "retry_eligible": true,
                    "retry_count": 2,
                    "last_seen_at": "2026-05-27T12:30:00Z",
                    "audit_route": "/api/loadboard/loads/load-integrations-123/tracking/stloads-visibility/stloads-1/audit"
                }
            ]
        }))
        .expect("tracking load with integration failures");

        let permissions = TrackingCommandPermissions {
            can_update_tracking: true,
            ..TrackingCommandPermissions::default()
        };
        let rows = tracking_integration_failure_rows(&load, permissions);
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[0].label, "STLoads sync failure");
        assert!(rows[0].detail.contains("STLoads publish rejected"));
        assert!(rows[0].detail.contains("Retry ready"));
        assert!(rows[0].detail.contains("Retries 2"));
        assert_eq!(
            rows[0].retry_route.as_deref(),
            Some("/api/loadboard/loads/load-integrations-123/tracking/stloads-visibility/stloads-1/retry")
        );
        assert_eq!(
            rows[0].suppress_route.as_deref(),
            Some("/api/loadboard/loads/load-integrations-123/tracking/stloads-visibility/stloads-1/suppress")
        );
        assert_eq!(
            rows[0].audit_route.as_deref(),
            Some("/api/loadboard/loads/load-integrations-123/tracking/stloads-visibility/stloads-1/audit")
        );

        let labels = rows
            .iter()
            .map(|row| row.label.as_str())
            .collect::<Vec<_>>();
        assert!(labels.contains(&"GPS provider sync"));
        assert!(labels.contains(&"Customer update delivery"));
        assert!(labels.contains(&"Carrier update"));
        assert!(labels.contains(&"Webhook delivery"));

        let restricted_rows =
            tracking_integration_failure_rows(&load, TrackingCommandPermissions::default());
        assert!(restricted_rows.iter().all(|row| row.retry_route.is_none()));
        assert!(restricted_rows
            .iter()
            .all(|row| row.suppress_route.is_none()));

        let draft = TrackingIntegrationFailureActionDraft {
            failure_id: "gps-1".to_string(),
            action: "retry".to_string(),
            requested_at: "2026-05-27T12:25:00Z".to_string(),
            reason: "Provider recovered".to_string(),
            idempotency_key: "integration-retry-gps-1".to_string(),
        };
        assert_eq!(
            tracking_integration_failure_action_plan(
                &load,
                &draft,
                TrackingCommandPermissions::default()
            )
            .unwrap_err(),
            "tracking_update_not_permitted"
        );

        let plan = tracking_integration_failure_action_plan(&load, &draft, permissions)
            .expect("integration failure retry plan");
        assert_eq!(
            plan.route,
            "POST /api/loadboard/loads/load-integrations-123/tracking/integration-failures/gps-1/retry"
        );
        assert_eq!(plan.csrf_header, TRACKING_CSRF_HEADER);
        assert_eq!(
            plan.idempotency_header,
            (
                TRACKING_IDEMPOTENCY_HEADER.to_string(),
                "integration-retry-gps-1".to_string()
            )
        );
        assert!(plan.body.contains("\"failure_id\":\"gps-1\""));
        assert!(plan.body.contains("\"failure_type\":\"gps_provider_sync\""));
        assert_eq!(
            plan.audit_effect,
            "integration failure retry and suppression actions require audit events"
        );

        let suppress = TrackingIntegrationFailureActionDraft {
            failure_id: "cust-1".to_string(),
            action: "suppress".to_string(),
            requested_at: "2026-05-27T12:26:00Z".to_string(),
            reason: "Customer contact disabled updates".to_string(),
            idempotency_key: "integration-suppress-cust-1".to_string(),
        };
        let suppress_plan = tracking_integration_failure_action_plan(&load, &suppress, permissions)
            .expect("integration failure suppress plan");
        assert_eq!(
            suppress_plan.route,
            "POST /api/loadboard/loads/load-integrations-123/tracking/integration-failures/cust-1/suppress"
        );

        let retry_blocked = TrackingIntegrationFailureActionDraft {
            action: "retry".to_string(),
            ..suppress.clone()
        };
        assert_eq!(
            tracking_integration_failure_action_plan(&load, &retry_blocked, permissions)
                .unwrap_err(),
            "integration_failure_retry_not_eligible"
        );

        let invalid_action = TrackingIntegrationFailureActionDraft {
            action: "resolve".to_string(),
            ..draft
        };
        assert_eq!(
            tracking_integration_failure_action_plan(&load, &invalid_action, permissions)
                .unwrap_err(),
            "invalid_integration_failure_action"
        );
    }

    #[test]
    fn tracking_notification_failure_handling_tracks_actions_state_and_audit() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-notify-123",
            "load_number": "SAB-904",
            "status": "in_transit",
            "tracking": "in_transit",
            "updated_at": "2026-05-27T12:00:00Z",
            "notification_failures": [
                {
                    "failure_id": "cust-1",
                    "failure_type": "customer_update",
                    "channel": "email",
                    "status": "failed",
                    "failure_reason": "Customer email bounced",
                    "retry_eligible": true,
                    "suppress_eligible": true,
                    "escalate_eligible": true,
                    "retry_count": 2,
                    "next_retry_at": "2026-05-27T13:00:00Z",
                    "last_failed_at": "2026-05-27T12:05:00Z",
                    "audit_id": "audit-cust-1"
                },
                {
                    "failure_id": "carrier-1",
                    "failure_type": "carrier_update_request",
                    "channel": "portal",
                    "status": "blocked",
                    "failure_reason": "Carrier portal rejected the request",
                    "retry_eligible": false,
                    "suppress_eligible": true,
                    "escalate_eligible": true,
                    "retry_count": 1,
                    "last_failed_at": "2026-05-27T12:04:00Z"
                },
                {
                    "failure_id": "email-1",
                    "failure_type": "email_send",
                    "channel": "email",
                    "status": "failed",
                    "failure_reason": "SMTP provider timeout",
                    "retry_eligible": true,
                    "suppress_eligible": true,
                    "escalate_eligible": true,
                    "retry_count": 3,
                    "last_failed_at": "2026-05-27T12:03:00Z"
                },
                {
                    "failure_id": "sms-1",
                    "failure_type": "sms_send",
                    "channel": "sms",
                    "status": "failed",
                    "failure_reason": "Phone number rejected",
                    "retry_eligible": false,
                    "suppress_eligible": true,
                    "escalate_eligible": true,
                    "retry_count": 1,
                    "last_failed_at": "2026-05-27T12:02:00Z"
                },
                {
                    "failure_id": "webhook-1",
                    "failure_type": "webhook_send",
                    "channel": "webhook",
                    "status": "failed",
                    "failure_reason": "Webhook endpoint returned 500",
                    "retry_eligible": true,
                    "suppress_eligible": true,
                    "escalate_eligible": false,
                    "retry_count": 4,
                    "last_failed_at": "2026-05-27T12:01:00Z"
                },
                {
                    "failure_id": "provider-1",
                    "failure_type": "provider_notification",
                    "channel": "provider",
                    "status": "failed",
                    "failure_reason": "Provider notification queue rejected",
                    "retry_eligible": true,
                    "suppress_eligible": false,
                    "escalate_eligible": true,
                    "retry_count": 5,
                    "last_failed_at": "2026-05-27T12:00:00Z"
                }
            ]
        }))
        .expect("tracking load with notification failures");

        let permissions = TrackingCommandPermissions {
            can_update_tracking: true,
            ..TrackingCommandPermissions::default()
        };
        let rows = tracking_notification_failure_rows(&load, permissions);
        assert_eq!(rows.len(), 6);
        let labels = rows
            .iter()
            .map(|row| row.label.as_str())
            .collect::<Vec<_>>();
        assert!(labels.contains(&"Customer update failed"));
        assert!(labels.contains(&"Carrier update request failed"));
        assert!(labels.contains(&"Email send failed"));
        assert!(labels.contains(&"SMS send failed"));
        assert!(labels.contains(&"Webhook send failed"));
        assert!(labels.contains(&"Provider notification failed"));
        assert!(rows[0].detail.contains("Customer email bounced"));
        assert_eq!(
            rows[0].retry_route.as_deref(),
            Some(
                "/api/loadboard/loads/load-notify-123/tracking/notification-failures/cust-1/retry"
            )
        );
        assert_eq!(
            rows[0].suppress_route.as_deref(),
            Some("/api/loadboard/loads/load-notify-123/tracking/notification-failures/cust-1/suppress")
        );
        assert_eq!(
            rows[0].escalate_route.as_deref(),
            Some("/api/loadboard/loads/load-notify-123/tracking/notification-failures/cust-1/escalate")
        );
        assert_eq!(
            rows[0].audit_route.as_deref(),
            Some("/loads/load-notify-123?section=events&category=audit&event_id=audit-cust-1")
        );
        assert!(tracking_state_label_with_escalation(&load).contains("Notification failure"));
        assert_eq!(
            tracking_row_class(&load),
            "tracking-row tracking-row-notification"
        );

        let restricted_rows =
            tracking_notification_failure_rows(&load, TrackingCommandPermissions::default());
        assert!(restricted_rows.iter().all(|row| row.retry_route.is_none()));
        assert!(restricted_rows
            .iter()
            .all(|row| row.suppress_route.is_none()));
        assert!(restricted_rows
            .iter()
            .all(|row| row.escalate_route.is_none()));

        let draft = TrackingNotificationFailureActionDraft {
            failure_id: "cust-1".to_string(),
            action: "retry".to_string(),
            requested_at: "2026-05-27T12:10:00Z".to_string(),
            reason: "Customer email was corrected".to_string(),
            actor: "ops@example.com".to_string(),
            idempotency_key: "notification-retry-cust-1".to_string(),
        };
        assert_eq!(
            tracking_notification_failure_action_plan(
                &load,
                &draft,
                TrackingCommandPermissions::default()
            )
            .unwrap_err(),
            "tracking_notification_failure_action_not_permitted"
        );

        let plan = tracking_notification_failure_action_plan(&load, &draft, permissions)
            .expect("notification failure retry plan");
        assert_eq!(
            plan.route,
            "POST /api/loadboard/loads/load-notify-123/tracking/notification-failures/cust-1/retry"
        );
        assert_eq!(plan.csrf_header, TRACKING_CSRF_HEADER);
        assert_eq!(
            plan.idempotency_header,
            (
                TRACKING_IDEMPOTENCY_HEADER.to_string(),
                "notification-retry-cust-1".to_string()
            )
        );
        assert!(plan.body.contains("\"failure_id\":\"cust-1\""));
        assert!(plan.body.contains("\"failure_type\":\"customer_update\""));
        assert!(plan.body.contains("\"actor\":\"ops@example.com\""));
        assert_eq!(
            plan.delivery_effect,
            "notification failure actions queue only permitted retry suppress or escalation work"
        );
        assert_eq!(
            plan.audit_effect,
            "notification failure handling writes route-owned retry suppress or escalation audit events"
        );

        let missing_reason = TrackingNotificationFailureActionDraft {
            action: "suppress".to_string(),
            reason: " ".to_string(),
            ..draft.clone()
        };
        assert_eq!(
            tracking_notification_failure_action_plan(&load, &missing_reason, permissions)
                .unwrap_err(),
            "reason_required"
        );

        let retry_blocked = TrackingNotificationFailureActionDraft {
            failure_id: "carrier-1".to_string(),
            action: "retry".to_string(),
            ..draft.clone()
        };
        assert_eq!(
            tracking_notification_failure_action_plan(&load, &retry_blocked, permissions)
                .unwrap_err(),
            "notification_failure_retry_not_available"
        );

        let escalation_blocked = TrackingNotificationFailureActionDraft {
            failure_id: "webhook-1".to_string(),
            action: "escalate".to_string(),
            ..draft
        };
        assert_eq!(
            tracking_notification_failure_action_plan(&load, &escalation_blocked, permissions)
                .unwrap_err(),
            "notification_failure_escalation_not_available"
        );

        let routes = include_str!("../../../apiroutes.md");
        for expected in [
            "Tracking notification failure handling:",
            "POST /api/loadboard/loads/:id/tracking/notification-failures/:failure_id/retry",
            "POST /api/loadboard/loads/:id/tracking/notification-failures/:failure_id/suppress",
            "POST /api/loadboard/loads/:id/tracking/notification-failures/:failure_id/escalate",
        ] {
            assert!(
                routes.contains(expected),
                "missing notification failure route documentation {expected}"
            );
        }
    }

    #[test]
    fn tracking_bulk_exception_review_batches_eligible_records_with_audit_controls() {
        let mut stale = tracking_test_load_with_id("bulk-stale");
        stale.tracking = Some("stale".to_string());
        stale.owner = Some("tracking".to_string());
        let mut no_gps = tracking_test_load_with_id("bulk-gps");
        no_gps.exception_state = Some("no_gps".to_string());
        let mut late = tracking_test_load_with_id("bulk-late");
        late.exception_state = Some("late_delivery_risk".to_string());
        let mut customer = tracking_test_load_with_id("bulk-customer");
        customer.exception_state = Some("customer_escalation".to_string());
        let mut provider = tracking_test_load_with_id("bulk-provider");
        provider.integration_failures = vec![TrackingIntegrationFailure {
            failure_id: "provider-1".to_string(),
            failure_type: "gps_provider_sync".to_string(),
            status: "failed".to_string(),
            failure_reason: "Provider timeout".to_string(),
            retry_eligible: true,
            retry_count: 1,
            next_retry_at: None,
            last_seen_at: "2026-05-27T12:00:00Z".to_string(),
            source_route: None,
            audit_route: None,
        }];
        let mut clear = tracking_test_load_with_id("bulk-clear");
        clear.tracking = Some("current".to_string());
        clear.exception_state = Some("resolved".to_string());

        let loads = vec![
            stale.clone(),
            no_gps.clone(),
            late.clone(),
            customer.clone(),
            provider.clone(),
            clear,
        ];
        let permissions = TrackingCommandPermissions {
            can_manage_exception: true,
            ..TrackingCommandPermissions::default()
        };
        let rows = tracking_bulk_exception_review_rows(&loads, permissions);
        assert_eq!(rows.len(), 5);
        let labels = rows
            .iter()
            .map(|row| row.reason_label.as_str())
            .collect::<Vec<_>>();
        assert!(labels.contains(&"Stale tracking"));
        assert!(labels.contains(&"GPS offline"));
        assert!(labels.contains(&"Late delivery risk"));
        assert!(labels.contains(&"Customer escalation"));
        assert!(labels.contains(&"Provider failure"));
        assert!(rows
            .iter()
            .all(|row| row.review_route.starts_with("/tracking?selected_id=bulk-")));
        assert!(
            tracking_bulk_exception_review_rows(&loads, TrackingCommandPermissions::default())
                .is_empty()
        );

        let draft = TrackingBulkExceptionReviewDraft {
            load_ids: rows.iter().map(|row| row.load_id.clone()).collect(),
            action: "resolve".to_string(),
            reason: "Supervisor reviewed exception queue and confirmed next actions".to_string(),
            reviewer: "supervisor@saber.test".to_string(),
            idempotency_key: "bulk-review-20260527-001".to_string(),
        };
        assert_eq!(
            tracking_bulk_exception_review_plan(
                &loads,
                &draft,
                TrackingCommandPermissions::default()
            )
            .unwrap_err(),
            "tracking_bulk_review_not_permitted"
        );

        let plan = tracking_bulk_exception_review_plan(&loads, &draft, permissions)
            .expect("bulk exception review plan");
        assert_eq!(
            plan.route,
            "POST /api/loadboard/loads/tracking/bulk-exception-review"
        );
        assert_eq!(plan.csrf_header, TRACKING_CSRF_HEADER);
        assert_eq!(
            plan.idempotency_header,
            (
                TRACKING_IDEMPOTENCY_HEADER.to_string(),
                "bulk-review-20260527-001".to_string()
            )
        );
        assert_eq!(plan.reviewed_count, 5);
        assert_eq!(plan.max_batch_size, TRACKING_BULK_EXCEPTION_REVIEW_MAX);
        assert!(plan.body.contains("\"load_ids\":[\"bulk-stale\""));
        assert!(plan.body.contains("\"reviewer\":\"supervisor@saber.test\""));
        assert_eq!(
            plan.audit_effect,
            "bulk tracking exception review writes one audit event per reviewed load"
        );

        let too_many = TrackingBulkExceptionReviewDraft {
            load_ids: (0..=TRACKING_BULK_EXCEPTION_REVIEW_MAX)
                .map(|index| format!("bulk-{index}"))
                .collect(),
            ..draft.clone()
        };
        assert_eq!(
            tracking_bulk_exception_review_plan(&loads, &too_many, permissions).unwrap_err(),
            "tracking_bulk_review_batch_too_large"
        );

        let invalid_record = TrackingBulkExceptionReviewDraft {
            load_ids: vec![stale.id.clone(), "bulk-clear".to_string()],
            ..draft.clone()
        };
        assert_eq!(
            tracking_bulk_exception_review_plan(&loads, &invalid_record, permissions).unwrap_err(),
            "tracking_bulk_review_ineligible_load"
        );

        let missing_reason = TrackingBulkExceptionReviewDraft {
            reason: " ".to_string(),
            ..draft
        };
        assert_eq!(
            tracking_bulk_exception_review_plan(&loads, &missing_reason, permissions).unwrap_err(),
            "reason_required"
        );

        let routes = include_str!("../../../apiroutes.md");
        for expected in [
            "Tracking bulk exception review:",
            "POST /api/loadboard/loads/tracking/bulk-exception-review",
            "tracking_bulk_exception_reviewed",
        ] {
            assert!(
                routes.contains(expected),
                "missing bulk review route documentation {expected}"
            );
        }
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
    fn tracking_closeout_readiness_blocks_until_delivery_documents_updates_and_tasks_clear() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-closeout",
            "load_number": "SAB-CLOSE",
            "status": "delivered",
            "tracking": "delivered",
            "updated_at": "2026-05-27T21:00:00Z",
            "current_location": "Tulsa, OK",
            "delivery_at": "2026-05-27T20:45:00Z",
            "delivery_departure_status": "departed",
            "pod_required": true,
            "customer_update_state": "sent",
            "closeout_state": "ready",
            "related_documents": [
                {
                    "document_id": "doc-pod",
                    "document_type": "POD",
                    "status": "received",
                    "updated_at": "2026-05-27T20:55:00Z"
                }
            ],
            "related_tasks": [
                {
                    "task_id": "task-closed",
                    "title": "Delivery call complete",
                    "status": "closed"
                }
            ]
        }))
        .expect("tracking closeout load");

        let rows = tracking_closeout_rows(&load);
        assert_eq!(
            rows,
            vec![
                ("Status".to_string(), "Ready".to_string()),
                ("Delivered".to_string(), "2026-05-27 20:45".to_string()),
                ("Final Location".to_string(), "Tulsa, OK".to_string()),
                ("POD".to_string(), "Received".to_string()),
                ("Customer Update".to_string(), "Sent".to_string()),
                ("Open Exceptions".to_string(), "Clear".to_string()),
                ("Open Tasks".to_string(), "Clear".to_string()),
                ("Blockers".to_string(), "Clear".to_string()),
            ]
        );

        let permissions = TrackingCommandPermissions {
            can_update_tracking: true,
            ..TrackingCommandPermissions::default()
        };
        let draft = TrackingCloseoutDraft {
            delivered_at: "2026-05-27T20:45:00Z".to_string(),
            final_location: "Tulsa, OK".to_string(),
            customer_update_state: "sent".to_string(),
            pod_document_id: "doc-pod".to_string(),
            reason: "Delivery verified with POD and customer update.".to_string(),
            waiver_reason: String::new(),
            idempotency_key: "closeout-key-1".to_string(),
        };
        let plan =
            tracking_closeout_submission_plan(&load, &draft, permissions).expect("closeout plan");
        assert_eq!(
            plan.route,
            "POST /api/loadboard/loads/load-closeout/tracking/closeout"
        );
        assert_eq!(plan.csrf_header, TRACKING_CSRF_HEADER);
        assert_eq!(
            plan.idempotency_header,
            (
                TRACKING_IDEMPOTENCY_HEADER.to_string(),
                "closeout-key-1".to_string()
            )
        );
        assert!(plan
            .body
            .contains("\"delivered_at\":\"2026-05-27T20:45:00Z\""));
        assert!(plan.body.contains("\"final_location\":\"Tulsa, OK\""));
        assert_eq!(
            plan.status_effect,
            "load tracking closes after blockers clear"
        );
        assert_eq!(plan.document_effect, "POD evidence links to closeout");
        assert_eq!(plan.audit_effect, "closeout writes tracking audit event");

        let mut blocked = load.clone();
        blocked.exception_state = Some("late_delivery_risk".to_string());
        assert_eq!(
            tracking_closeout_submission_plan(&blocked, &draft, permissions).unwrap_err(),
            "tracking_closeout_blocked"
        );

        let mut missing_pod = load.clone();
        missing_pod.related_documents.clear();
        assert_eq!(
            tracking_closeout_submission_plan(&missing_pod, &draft, permissions).unwrap_err(),
            "pod_required"
        );
    }

    #[test]
    fn tracking_closeout_validation_lists_plain_english_blockers_and_requires_waiver_permission() {
        let mut load = tracking_test_load_with_id("closeout-waiver");
        load.load_number = "SAB-WAIVE".to_string();
        load.status = "in_transit".to_string();
        load.tracking = Some("late_delivery_risk".to_string());
        load.updated_at = "2026-05-28T20:30:00Z".to_string();
        load.delivery_at = Some("2026-05-28T20:00:00Z".to_string());
        load.delivery_departure_status = None;
        load.eta = Some("2026-05-28T21:15:00Z".to_string());
        load.pod_required = true;
        load.customer_update_state = Some("pending".to_string());
        load.exception_state = Some("late_delivery_risk".to_string());
        load.related_tasks = vec![TrackingRelatedTask {
            task_id: "task-closeout".to_string(),
            title: "Resolve customer ETA".to_string(),
            task_type: Some("tracking".to_string()),
            status: Some("open".to_string()),
            queue: Some("tracking".to_string()),
            owner: Some("ops@saber.test".to_string()),
            due_at: Some("2026-05-28T20:45:00Z".to_string()),
            source: Some("tracking".to_string()),
            condition_key: Some("customer_update_required".to_string()),
        }];

        let blockers = tracking_closeout_blockers(&load, "2026-05-28T20:00:00Z", "pending");
        let labels = blockers
            .iter()
            .map(|blocker| blocker.label.as_str())
            .collect::<Vec<_>>();
        assert_eq!(
            labels,
            vec![
                "Delivery milestone missing",
                "POD missing",
                "ETA conflicts with final delivery time",
                "Open tracking exception",
                "Customer update required",
                "Open tracking task",
            ]
        );
        assert!(tracking_closeout_rows(&load)
            .iter()
            .any(|row| row.0 == "Blockers" && row.1.contains("POD missing")));

        let draft = TrackingCloseoutDraft {
            delivered_at: "2026-05-28T20:00:00Z".to_string(),
            final_location: "Dallas, TX".to_string(),
            customer_update_state: "pending".to_string(),
            pod_document_id: String::new(),
            reason: "Supervisor closeout after phone confirmation.".to_string(),
            waiver_reason: String::new(),
            idempotency_key: "waiver-key-1".to_string(),
        };
        let permissions = TrackingCommandPermissions {
            can_update_tracking: true,
            ..TrackingCommandPermissions::default()
        };
        assert_eq!(
            tracking_closeout_submission_plan(&load, &draft, permissions).unwrap_err(),
            "delivery_required_before_closeout"
        );

        let waiver_without_reason = TrackingCloseoutDraft {
            waiver_reason: " ".to_string(),
            ..draft.clone()
        };
        let admin_permissions = TrackingCommandPermissions {
            can_update_tracking: true,
            can_admin_tracking: true,
            ..TrackingCommandPermissions::default()
        };
        assert_eq!(
            tracking_closeout_submission_plan(&load, &waiver_without_reason, admin_permissions)
                .unwrap_err(),
            "closeout_waiver_reason_required"
        );

        let waiver = TrackingCloseoutDraft {
            waiver_reason: "Customer confirmed delivery; POD requested from carrier.".to_string(),
            ..draft
        };
        assert_eq!(
            tracking_closeout_submission_plan(&load, &waiver, permissions).unwrap_err(),
            "closeout_waiver_not_permitted"
        );
        let plan = tracking_closeout_submission_plan(&load, &waiver, admin_permissions)
            .expect("admin closeout waiver");
        assert!(plan.body.contains(
            "\"waiver_reason\":\"Customer confirmed delivery; POD requested from carrier.\""
        ));
        assert!(plan.body.contains("\"waived_blockers\""));
        assert_eq!(
            plan.audit_effect,
            "closeout writes tracking audit event with blocker waiver evidence"
        );

        let routes = include_str!("../../../apiroutes.md");
        assert!(routes.contains("Tracking closeout validation"));
        assert!(routes.contains("waiver_reason"));
    }

    #[test]
    fn tracking_data_quality_checks_detect_report_and_route_corrections() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-quality",
            "load_number": "SAB-QUALITY",
            "status": "in_transit",
            "customer": "Acme Foods",
            "carrier": "Blue Line",
            "tracking": "in_transit",
            "owner": "ops@saber.test",
            "updated_at": "2026-05-27T10:00:00Z",
            "appointment_timezone": "Mars/Base",
            "eta": "not-a-date",
            "current_location": "Impossible jump",
            "current_location_freshness": "stale",
            "current_location_confidence": "low",
            "route_timeline": [
                {
                    "label": "Arrived",
                    "timestamp": "2026-05-27T12:00:00Z",
                    "stop_sequence": 9
                }
            ],
            "tracking_stops": [
                {
                    "stop_sequence": 1,
                    "stop_type": "pickup",
                    "location": "Dallas, TX"
                }
            ],
            "related_tasks": [
                {
                    "task_id": "task-quality",
                    "title": "Fix quality issue",
                    "status": "open",
                    "queue": "tracking"
                }
            ]
        }))
        .expect("tracking quality load");

        let issues = tracking_data_quality_issues(&load, "2026-05-27T20:00:00Z");
        let keys = issues.iter().map(|issue| issue.key).collect::<Vec<_>>();
        assert!(keys.contains(&"missing_pickup_window"));
        assert!(keys.contains(&"missing_delivery_window"));
        assert!(keys.contains(&"invalid_timezone"));
        assert!(keys.contains(&"orphaned_tracking_event"));
        assert!(keys.contains(&"impossible_location"));
        assert!(keys.contains(&"stale_active_load"));
        assert!(keys.contains(&"missing_carrier_contact"));
        assert!(keys.contains(&"invalid_eta"));
        assert!(issues.iter().all(|issue| issue
            .correction_route
            .starts_with("/tracking?selected_id=load-quality")));

        let rows = tracking_data_quality_rows(&load, "2026-05-27T20:00:00Z");
        assert_eq!(rows[0].label, "8 issues");
        assert!(rows[0].detail.contains("Acme Foods"));
        assert!(rows[0].detail.contains("Blue Line"));
        assert!(rows[0].detail.contains("tracking"));

        let report = tracking_data_quality_report(&[load], "2026-05-27T20:00:00Z");
        assert_eq!(report.company, "Company scope");
        assert_eq!(report.customer, "Acme Foods");
        assert_eq!(report.carrier, "Blue Line");
        assert_eq!(report.queue, "tracking");
        assert_eq!(report.issue_count, 8);
        assert_eq!(report.blocker_count, 5);

        let plan = tracking_data_quality_scheduled_check_plan();
        assert_eq!(plan.route, "POST /api/loadboard/tracking/data-quality/run");
        assert_eq!(
            plan.audit_effect,
            "scheduled quality checks write audit evidence"
        );
        assert!(plan.rules.contains(&"invalid_eta"));
    }

    #[test]
    fn tracking_route_milestone_validation_rejects_invalid_sequences_and_routes_corrections() {
        let valid = vec![
            TrackingRouteMilestoneEvent {
                milestone: "pickup_arrival".to_string(),
                timestamp: "2026-05-27T14:00:00Z".to_string(),
                source: "driver".to_string(),
            },
            TrackingRouteMilestoneEvent {
                milestone: "pickup_departure".to_string(),
                timestamp: "2026-05-27T15:00:00Z".to_string(),
                source: "driver".to_string(),
            },
            TrackingRouteMilestoneEvent {
                milestone: "in_transit".to_string(),
                timestamp: "2026-05-27T15:30:00Z".to_string(),
                source: "provider".to_string(),
            },
            TrackingRouteMilestoneEvent {
                milestone: "delivery_arrival".to_string(),
                timestamp: "2026-05-27T20:00:00Z".to_string(),
                source: "driver".to_string(),
            },
            TrackingRouteMilestoneEvent {
                milestone: "delivery_departure".to_string(),
                timestamp: "2026-05-27T21:00:00Z".to_string(),
                source: "driver".to_string(),
            },
            TrackingRouteMilestoneEvent {
                milestone: "closeout".to_string(),
                timestamp: "2026-05-27T21:30:00Z".to_string(),
                source: "operator".to_string(),
            },
        ];

        let validated =
            tracking_validate_route_milestone_sequence("load 115", &valid).expect("valid route");
        assert_eq!(validated.state, "valid");
        assert_eq!(validated.next_expected, "route complete");
        assert_eq!(validated.correction_route, None);
        assert_eq!(
            validated.audit_effect,
            "route milestone validation and correction require audit evidence"
        );

        let invalid_order = vec![
            TrackingRouteMilestoneEvent {
                milestone: "delivery_arrival".to_string(),
                timestamp: "2026-05-27T18:00:00Z".to_string(),
                source: "provider".to_string(),
            },
            TrackingRouteMilestoneEvent {
                milestone: "pickup_departure".to_string(),
                timestamp: "2026-05-27T19:00:00Z".to_string(),
                source: "driver".to_string(),
            },
        ];
        let invalid = tracking_validate_route_milestone_sequence("load 115", &invalid_order)
            .expect("invalid route sequence result");
        assert_eq!(invalid.state, "invalid");
        assert_eq!(invalid.blocker, Some("pickup_arrival_required".to_string()));
        assert_eq!(
            invalid.correction_route,
            Some("/loads/load%20115?section=events&correction=route_milestone".to_string())
        );

        let impossible_time = vec![
            TrackingRouteMilestoneEvent {
                milestone: "pickup_arrival".to_string(),
                timestamp: "2026-05-27T14:00:00Z".to_string(),
                source: "driver".to_string(),
            },
            TrackingRouteMilestoneEvent {
                milestone: "pickup_departure".to_string(),
                timestamp: "2026-05-27T13:30:00Z".to_string(),
                source: "driver".to_string(),
            },
        ];
        let impossible = tracking_validate_route_milestone_sequence("load 115", &impossible_time)
            .expect("impossible timestamp result");
        assert_eq!(impossible.state, "invalid");
        assert_eq!(
            impossible.blocker,
            Some("milestone_timestamp_before_prior_event".to_string())
        );

        assert_eq!(
            tracking_validate_route_milestone_sequence(
                "load 115",
                &[TrackingRouteMilestoneEvent {
                    milestone: "custom_stop".to_string(),
                    timestamp: "2026-05-27T14:00:00Z".to_string(),
                    source: "driver".to_string(),
                }]
            )
            .unwrap_err(),
            "invalid_route_milestone"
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
            "customer_update_not_permitted"
        );

        let permissions = TrackingCommandPermissions {
            can_send_customer_update: true,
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
        assert_eq!(
            plan.audit_effect,
            "customer update template usage is audited"
        );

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
    fn tracking_customer_notification_templates_enforce_catalog_rules_and_audit_fields() {
        for category in [
            "late_risk",
            "eta_change",
            "delivered",
            "missed_appointment",
            "exception_update",
            "tracking_restored",
        ] {
            assert!(
                tracking_customer_notification_templates()
                    .iter()
                    .any(|template| template.category == category && template.approved),
                "missing approved customer notification template category {category}"
            );
        }

        let load = tracking_test_load_with_id("load-template");
        let permissions = TrackingCommandPermissions {
            can_send_customer_update: true,
            ..TrackingCommandPermissions::default()
        };
        let draft = TrackingCustomerUpdateDraft {
            recipient: "customer@example.com".to_string(),
            channel: "email".to_string(),
            message_mode: "template".to_string(),
            template_id: "eta_change_customer_notice".to_string(),
            message: "ETA updated to 18:00".to_string(),
            delivery_state: "queued".to_string(),
            customer_visible_eta: "2026-05-28T18:00:00Z".to_string(),
            requested_at: "2026-05-28T12:00:00Z".to_string(),
            redaction_state: "redacted".to_string(),
            idempotency_key: "customer-template-key-1".to_string(),
        };
        let plan = tracking_customer_update_submission_plan(&load, &draft, permissions)
            .expect("customer template plan");

        for required in [
            "\"message_mode\":\"template\"",
            "\"template_id\":\"eta_change_customer_notice\"",
            "\"template_category\":\"eta_change\"",
            "\"template_version\":\"v1\"",
            "\"customer_policy_id\"",
            "\"redaction_state\":\"redacted\"",
            "\"delivery_state\":\"queued\"",
        ] {
            assert!(
                plan.body.contains(required),
                "missing plan field {required}"
            );
        }
        assert_eq!(
            plan.audit_effect,
            "customer update template usage is audited"
        );

        let blocked = TrackingCustomerUpdateDraft {
            template_id: "private_driver_note".to_string(),
            ..draft
        };
        assert_eq!(
            tracking_customer_update_submission_plan(&load, &blocked, permissions).unwrap_err(),
            "customer_update_template_not_approved"
        );
    }

    #[test]
    fn tracking_customer_communication_workflow_uses_customer_permission_redaction_and_audit() {
        let source = include_str!("tracking.rs");
        let routes = include_str!("../../../apiroutes.md");
        let backend = include_str!("../../../backend/src/api/loadboard.rs");

        let mut load = tracking_test_load_with_id("load-customer-workflow");
        load.customer = Some("Acme Foods".to_string());
        load.eta = Some("2026-05-28T18:00:00Z".to_string());
        load.exception_state = Some("late_delivery_risk".to_string());
        load.current_location_freshness = Some("fresh".to_string());
        load.delivery_departure_status = Some("departed".to_string());

        let customer_permissions = TrackingCommandPermissions {
            can_send_customer_update: true,
            ..TrackingCommandPermissions::default()
        };
        let workflow = tracking_customer_communication_workflow(&load, customer_permissions);
        for (category, template_id) in [
            ("eta_change", "eta_change_customer_notice"),
            ("late_risk", "late_risk_customer_notice"),
            ("delivered", "delivered_customer_notice"),
            ("exception_update", "exception_update_customer_notice"),
            ("tracking_restored", "tracking_restored_customer_notice"),
        ] {
            let item = workflow
                .iter()
                .find(|item| item.category == category)
                .unwrap_or_else(|| panic!("missing workflow category {category}"));
            assert_eq!(item.template_id, template_id);
            assert!(item.enabled, "workflow item {category} should be enabled");
            assert!(item.redaction_required);
            assert_eq!(item.permission, "loads.tracking.customer_update");
            assert_eq!(item.audit_operation, "tracking_customer_update_logged");
        }

        let restricted = tracking_customer_communication_workflow(
            &load,
            TrackingCommandPermissions {
                can_update_tracking: true,
                ..TrackingCommandPermissions::default()
            },
        );
        assert!(restricted.iter().all(|item| !item.enabled));
        assert!(restricted
            .iter()
            .all(|item| item.reason == Some("Customer update permission required")));

        let draft = TrackingCustomerUpdateDraft {
            recipient: "customer.ops@example.com".to_string(),
            channel: "email".to_string(),
            message_mode: "template".to_string(),
            template_id: "late_risk_customer_notice".to_string(),
            message: "driver_phone 555-1212 internal note rate $500".to_string(),
            delivery_state: "queued".to_string(),
            customer_visible_eta: "2026-05-28T18:00:00Z".to_string(),
            requested_at: "2026-05-28T12:00:00Z".to_string(),
            redaction_state: "redacted".to_string(),
            idempotency_key: "customer-workflow-key-1".to_string(),
        };
        let plan = tracking_customer_update_submission_plan(&load, &draft, customer_permissions)
            .expect("customer workflow plan");
        assert!(plan
            .body
            .contains("\"template_id\":\"late_risk_customer_notice\""));
        assert!(plan.body.contains("\"template_category\":\"late_risk\""));
        assert!(plan
            .body
            .contains("\"customer_policy_id\":\"acme_foods_tracking_policy\""));
        assert!(plan.body.contains("\"message\":\"[redacted]\""));
        assert!(!plan.body.contains("driver_phone"));
        assert!(!plan.body.contains("555-1212"));
        assert!(!plan.body.contains("$500"));
        assert_eq!(
            plan.audit_effect,
            "customer update template usage is audited"
        );

        assert_eq!(
            tracking_customer_update_submission_plan(
                &load,
                &draft,
                TrackingCommandPermissions {
                    can_update_tracking: true,
                    ..TrackingCommandPermissions::default()
                }
            )
            .unwrap_err(),
            "customer_update_not_permitted"
        );

        assert!(source.contains("tracking_customer_communication_workflow("));
        assert!(source.contains("tracking_redact_customer_update_message("));
        assert!(routes.contains("Tracking customer communication workflow:"));
        assert!(routes.contains(
            "ETA changes, late risk, delivered status, exception updates, and tracking restored"
        ));
        assert!(backend.contains(
            "tracking_customer_notification_templates_are_approved_redacted_and_audited"
        ));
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
    fn tracking_check_call_reminders_use_rules_routes_duplicates_and_audit() {
        let mut load = tracking_test_load_with_id("load-reminder-1");
        load.status = "in_transit".to_string();
        load.customer = Some("High Touch Shipper".to_string());
        load.carrier = Some("Manual Carrier".to_string());
        load.pickup_at = Some("2026-05-27T16:00:00Z".to_string());
        load.delivery_at = Some("2026-05-27T23:00:00Z".to_string());
        load.exception_state = Some("late_delivery_risk".to_string());
        load.owner = Some("ops@saber.test".to_string());
        load.check_calls.push(TrackingCheckCall {
            timestamp: "2026-05-27T15:30:00Z".to_string(),
            caller: Some("ops@saber.test".to_string()),
            contact_method: Some("phone".to_string()),
            contact_result: Some("answered".to_string()),
            location: None,
            eta: None,
            notes: None,
            source: Some("manual".to_string()),
            audit_id: Some("audit-check-1".to_string()),
        });

        let policy = TrackingCheckCallReminderPolicy {
            now: "2026-05-27T20:00:00Z".to_string(),
            default_interval_minutes: 240,
            due_soon_minutes: 30,
            customer_rules: vec![TrackingCheckCallReminderRule {
                match_value: "High Touch Shipper".to_string(),
                interval_minutes: 120,
                queue: Some("customer_watch".to_string()),
                assign_to_owner: true,
                priority: "high".to_string(),
            }],
            carrier_rules: vec![TrackingCheckCallReminderRule {
                match_value: "Manual Carrier".to_string(),
                interval_minutes: 180,
                queue: Some("carrier_watch".to_string()),
                assign_to_owner: false,
                priority: "medium".to_string(),
            }],
            status_rules: vec![TrackingCheckCallReminderRule {
                match_value: "in_transit".to_string(),
                interval_minutes: 240,
                queue: Some("tracking".to_string()),
                assign_to_owner: false,
                priority: "normal".to_string(),
            }],
        };

        let reminders = tracking_check_call_reminders(&load, &policy).expect("check call reminder");
        assert_eq!(reminders.len(), 1);
        let reminder = &reminders[0];
        assert_eq!(reminder.condition_key, "check_call_due");
        assert_eq!(reminder.queue, "customer_watch");
        assert_eq!(reminder.owner.as_deref(), Some("ops@saber.test"));
        assert_eq!(reminder.priority, "high");
        assert_eq!(reminder.route, "POST /api/dashboard/actions/create-task");
        assert_eq!(reminder.due_at, "2026-05-27T17:30:00Z");
        assert!(reminder.reason.contains("customer rule"));
        assert!(reminder.reason.contains("open exception"));
        assert_eq!(
            reminder.audit_effect,
            "check-call reminder generation requires audit evidence"
        );

        load.related_tasks.push(TrackingRelatedTask {
            task_id: "task-check-call".to_string(),
            title: "Call carrier for tracking update".to_string(),
            task_type: Some("tracking_check".to_string()),
            status: Some("open".to_string()),
            queue: Some("tracking".to_string()),
            owner: Some("ops@saber.test".to_string()),
            due_at: Some("2026-05-27T17:30:00Z".to_string()),
            source: Some("tracking".to_string()),
            condition_key: Some("check_call_due".to_string()),
        });
        assert!(tracking_check_call_reminders(&load, &policy)
            .expect("duplicate suppressed")
            .is_empty());

        let mut terminal = tracking_test_load_with_id("load-reminder-closed");
        terminal.status = "delivered".to_string();
        assert!(tracking_check_call_reminders(&terminal, &policy)
            .expect("terminal load")
            .is_empty());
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
        let permissions = TrackingCommandPermissions {
            can_create: true,
            can_update_tracking: true,
            can_update_eta: true,
            can_update_location: true,
            can_create_check_call: true,
            can_update_milestone: true,
            can_manage_exception: true,
            can_send_customer_update: true,
            can_retry_integration: true,
            can_view_sensitive_audit: true,
            ..TrackingCommandPermissions::default()
        };
        let links = tracking_inspector_action_links(&load, permissions);

        assert_eq!(
            links,
            vec![
                tracking_enabled_action(
                    "Create task",
                    "/tasks?type=tracking_check&related_type=load&related=load%2077"
                ),
                tracking_enabled_action(
                    "Open timeline",
                    "/loads/load%2077?section=events&category=tracking"
                ),
                tracking_enabled_action(
                    "Check call",
                    "/loads/load%2077?section=tracking&action=check_call"
                ),
                tracking_enabled_action(
                    "Request carrier update",
                    "/loads/load%2077?section=tracking&action=carrier_update_request"
                ),
                tracking_enabled_action(
                    "Update ETA",
                    "/loads/load%2077?section=tracking&action=eta"
                ),
                tracking_enabled_action(
                    "Update location",
                    "/loads/load%2077?section=tracking&action=location"
                ),
                tracking_enabled_action(
                    "Mark pickup arrived",
                    "/loads/load%2077?section=tracking&action=pickup_arrival"
                ),
                tracking_enabled_action(
                    "Mark pickup departed",
                    "/loads/load%2077?section=tracking&action=pickup_departure"
                ),
                tracking_enabled_action(
                    "Mark delivery arrived",
                    "/loads/load%2077?section=tracking&action=delivery_arrival"
                ),
                tracking_enabled_action(
                    "Mark delivery departed",
                    "/loads/load%2077?section=tracking&action=delivery_departure"
                ),
                tracking_enabled_action(
                    "Customer update",
                    "/loads/load%2077?section=events&category=customer_update"
                ),
                tracking_enabled_action(
                    "Escalate exception",
                    "/loads/load%2077?section=tracking&action=exception_escalation"
                ),
                tracking_enabled_action(
                    "Resolve exception",
                    "/loads/load%2077?section=tracking&action=exception_resolution"
                ),
                tracking_enabled_action(
                    "Retry integration",
                    "/loads/load%2077?section=tracking&action=retry"
                ),
                tracking_enabled_action(
                    "Audit trail",
                    "/loads/load%2077?section=events&category=audit"
                ),
            ]
        );
    }

    #[test]
    fn tracking_core_operator_action_bundle_is_complete_audited_and_idempotent() {
        let source = include_str!("tracking.rs");
        let routes = include_str!("../../../apiroutes.md");
        let load = tracking_test_load_with_id("load-actions");
        let permissions = TrackingCommandPermissions {
            can_create: true,
            can_update_tracking: true,
            can_update_eta: true,
            can_update_location: true,
            can_create_check_call: true,
            can_update_milestone: true,
            can_manage_exception: true,
            can_send_customer_update: true,
            can_retry_integration: true,
            can_view_sensitive_audit: true,
            ..TrackingCommandPermissions::default()
        };
        let links = tracking_inspector_action_links(&load, permissions);
        let labels = links
            .iter()
            .map(|link| link.label.as_str())
            .collect::<Vec<_>>();

        for expected in [
            "Create task",
            "Check call",
            "Request carrier update",
            "Customer update",
            "Update ETA",
            "Update location",
            "Mark pickup arrived",
            "Mark pickup departed",
            "Mark delivery arrived",
            "Mark delivery departed",
            "Escalate exception",
            "Resolve exception",
        ] {
            assert!(
                labels.contains(&expected),
                "missing operator action {expected}"
            );
        }

        for plan_fn in [
            "tracking_manual_check_call_submission_plan",
            "tracking_carrier_update_request_submission_plan",
            "tracking_customer_update_submission_plan",
            "tracking_eta_update_submission_plan",
            "tracking_location_update_submission_plan",
            "tracking_pickup_milestone_submission_plan",
            "tracking_delivery_milestone_submission_plan",
            "tracking_task_creation_submission_plan",
            "tracking_exception_escalation_submission_plan",
            "tracking_exception_resolution_submission_plan",
        ] {
            assert!(source.contains(plan_fn), "missing plan function {plan_fn}");
        }

        for route in [
            "POST /api/loadboard/loads/:id/tracking/check-calls",
            "POST /api/loadboard/loads/:id/tracking/carrier-update-requests",
            "POST /api/loadboard/loads/:id/tracking/customer-updates",
            "POST /api/loadboard/loads/:id/tracking/eta",
            "POST /api/loadboard/loads/:id/tracking/location",
            "POST /api/loadboard/loads/:id/tracking/pickup-arrival",
            "POST /api/loadboard/loads/:id/tracking/pickup-departure",
            "POST /api/loadboard/loads/:id/tracking/delivery-arrival",
            "POST /api/loadboard/loads/:id/tracking/delivery-departure",
            "POST /api/loadboard/loads/:id/tracking/exceptions",
            "POST /api/loadboard/loads/:id/tracking/exceptions/:exception_id/resolve",
        ] {
            assert!(routes.contains(route), "missing route doc {route}");
        }

        assert!(routes.contains("Core tracking operator actions"));
        assert!(routes.contains("Every core tracking operator mutation requires"));
        assert!(routes.contains("reason"));
        assert!(routes.contains("idempotency-key"));
        assert!(routes.contains("audit"));
    }

    #[test]
    fn tracking_permission_ui_gates_required_controls() {
        let load = tracking_test_load_with_id("load 88");
        let restricted =
            tracking_inspector_action_links(&load, TrackingCommandPermissions::default());

        assert!(restricted
            .iter()
            .any(|link| link.label == "Open timeline" && link.enabled));
        assert!(restricted.iter().any(|link| {
            link.label == "Create task"
                && !link.enabled
                && link.route.is_none()
                && link.reason == Some("Task create permission required")
        }));
        assert!(restricted.iter().any(|link| {
            link.label == "Update ETA"
                && !link.enabled
                && link.reason == Some("ETA update permission required")
        }));
        assert!(restricted.iter().any(|link| {
            link.label == "Retry integration"
                && !link.enabled
                && link.reason == Some("Retry permission required")
        }));

        let granular = TrackingCommandPermissions {
            can_view_tracking: true,
            can_view_contact: true,
            can_update_eta: true,
            can_update_location: true,
            can_create_check_call: true,
            can_update_milestone: true,
            can_manage_exception: true,
            can_send_customer_update: true,
            can_retry_integration: true,
            can_view_map: true,
            can_admin_tracking: false,
            ..TrackingCommandPermissions::default()
        };
        let allowed = tracking_inspector_action_links(&load, granular);
        assert!(allowed
            .iter()
            .any(|link| link.label == "Check call" && link.enabled));
        assert!(allowed
            .iter()
            .any(|link| link.label == "Update location" && link.enabled));
        for expected in [
            "Mark pickup arrived",
            "Mark pickup departed",
            "Mark delivery arrived",
            "Mark delivery departed",
        ] {
            assert!(
                allowed
                    .iter()
                    .any(|link| link.label == expected && link.enabled),
                "missing enabled milestone action {expected}"
            );
        }
        assert!(allowed
            .iter()
            .any(|link| link.label == "Customer update" && link.enabled));
        assert!(allowed
            .iter()
            .any(|link| link.label == "Escalate exception" && link.enabled));
        assert!(allowed
            .iter()
            .any(|link| link.label == "Resolve exception" && link.enabled));
        assert!(!allowed.iter().any(|link| link.label == "Admin"));

        let admin = tracking_command_permissions(&["loads.tracking.admin".to_string()]);
        assert!(admin.can_view_tracking);
        assert!(admin.can_admin_tracking);
        assert!(admin.can_view_map);
        assert!(admin.can_retry_integration);
        assert!(admin.can_send_customer_update);
    }

    #[test]
    fn tracking_frontend_interaction_tests_cover_operator_workflow_surface() {
        let routes = include_str!("../../../apiroutes.md");
        let styles = include_str!("../../styles.css");
        let loads = vec![
            tracking_test_load_with_id("load-1"),
            tracking_test_load_with_id("load-2"),
            tracking_test_load_with_id("load-3"),
        ];
        let filters = TrackingCommandFilters {
            query: "SBR".to_string(),
            status: "covered".to_string(),
            sort: "eta_desc".to_string(),
            selected_id: "load-2".to_string(),
            ..TrackingCommandFilters::default()
        };

        assert_eq!(
            tracking_view_data_route("late_delivery", &[], &filters),
            "/api/loadboard/loads?tracking_state=late_delivery&archive_scope=active&sort=eta_desc&limit=50&q=SBR&status=covered"
        );
        assert_eq!(
            tracking_export_route("late_delivery", &[], &filters),
            "/api/loadboard/loads/export?tracking_state=late_delivery&archive_scope=active&sort=eta_desc&limit=50&q=SBR&status=covered"
        );
        assert_eq!(
            tracking_selected_load(&loads, "load-2").map(|load| load.id),
            Some("load-2".to_string())
        );
        assert_eq!(
            tracking_adjacent_selection_id(&loads, "load-2", 1),
            Some("load-3".to_string())
        );

        let permissions = TrackingCommandPermissions {
            can_create: true,
            can_update_tracking: true,
            can_update_eta: true,
            can_update_location: true,
            can_create_check_call: true,
            can_update_milestone: true,
            can_manage_exception: true,
            can_send_customer_update: true,
            can_retry_integration: true,
            can_view_sensitive_audit: true,
            can_view_precise_location: true,
            ..TrackingCommandPermissions::default()
        };
        let selected = tracking_selected_load(&loads, "load-2").expect("selected row");
        let action_labels = tracking_inspector_action_links(&selected, permissions)
            .into_iter()
            .filter(|link| link.enabled)
            .map(|link| link.label)
            .collect::<Vec<_>>();
        for expected in [
            "Create task",
            "Check call",
            "Update ETA",
            "Escalate exception",
            "Retry integration",
            "Customer update",
        ] {
            assert!(
                action_labels.iter().any(|label| label == expected),
                "missing tracking interaction action {expected}"
            );
        }

        let mut map_load = selected.clone();
        map_load.current_location = Some("Dallas, TX".to_string());
        map_load.current_location_latitude = Some("32.7767".to_string());
        map_load.current_location_longitude = Some("-96.7970".to_string());
        assert!(tracking_map_panel_model(Some(&map_load), permissions, false).is_some());
        assert!(tracking_map_panel_model(Some(&map_load), permissions, true).is_none());

        assert_eq!(
            tracking_empty_state_model("active", &TrackingCommandFilters::default()).title,
            "No tracking records"
        );
        assert_eq!(
            tracking_loading_state_model(TrackingLoadingScope::Initial).preserves_columns,
            TRACKING_COLUMNS
        );
        assert!(tracking_error_state_model("partial failure", true).preserve_existing_rows);
        assert!(
            tracking_inspector_action_links(&selected, TrackingCommandPermissions::default())
                .iter()
                .any(|link| !link.enabled && link.reason.is_some())
        );
        assert!(tracking_keyboard_shortcut_allowed("ArrowDown", false));
        assert!(!tracking_keyboard_shortcut_allowed("ArrowDown", true));

        assert!(styles.contains("@media (max-width: 760px)"));
        assert!(styles.contains(".tracking-table-scroll"));
        assert!(routes.contains("Tracking frontend interaction test coverage"));
        assert!(routes.contains("saved views, filters, sorting, selection, inspector actions"));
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
    fn tracking_right_inspector_covers_required_sections_permissions_scroll_and_stale_selection() {
        let source = include_str!("tracking.rs");
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");

        for required in [
            "\"Summary\"",
            "\"Route Timeline\"",
            "\"GPS Pings\"",
            "\"Check Calls\"",
            "\"Customer Updates\"",
            "\"Documents\"",
            "\"Tasks\"",
            "\"Audit Trail\"",
            "\"Actions\"",
        ] {
            assert!(
                source.contains(required),
                "missing inspector section {required}"
            );
        }

        assert!(source.contains("tracking_inspector_action_links(&load, permissions)"));
        assert!(source.contains("tracking_selected_load(&state.loads, &filters.selected_id)"));
        assert!(styles.contains(".tracking-inspector"));
        assert!(styles.contains("max-height: calc(100vh - 140px)"));
        assert!(styles.contains("overflow: auto"));
        assert!(styles.contains("overscroll-behavior: contain"));
        assert!(routes.contains("Tracking right inspector"));
        assert!(routes.contains("clears stale selected_id values"));

        let loads = vec![tracking_test_load_with_id("load-present")];
        let mut filters = TrackingCommandFilters {
            selected_id: "load-missing".to_string(),
            ..TrackingCommandFilters::default()
        };
        let recovery =
            tracking_selection_recovery_url(&loads, &filters, "active").expect("stale selection");
        assert_eq!(recovery, "/tracking");

        filters.selected_id = "load-present".to_string();
        assert!(tracking_selection_recovery_url(&loads, &filters, "active").is_none());
    }

    #[test]
    fn tracking_route_uses_real_load_backend() {
        assert_eq!(
            TRACKING_LOADS_ROUTE,
            "/api/loadboard/loads?archive_scope=active&sort=updated_desc&limit=50"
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
            "/api/loadboard/loads?tracking_state=no_gps&archive_scope=active&sort=updated_desc&limit=50"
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
            "/api/loadboard/loads?archive_scope=active&sort=updated_desc&limit=100&cursor=5000"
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
                tracking_owner_source: None,
                tracking_owner_changed_at: None,
                tracking_owner_changed_by: None,
                tracking_owner_policy: TrackingOwnershipPolicy::default(),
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
                eta_manual_override_state: None,
                route_progress_state: None,
                route_progress_percent: None,
                carrier_response_state: None,
                tracking_source_health: Vec::new(),
                carrier_score_events: Vec::new(),
                eta_history: Vec::new(),
                gps_pings: Vec::new(),
                check_calls: Vec::new(),
                customer_updates: Vec::new(),
                tracking_notes: Vec::new(),
                tracking_sla_timers: Vec::new(),
                customer_update_sla_timezone: None,
                customer_update_sla_business_days: Vec::new(),
                customer_update_sla_business_start: None,
                customer_update_sla_business_end: None,
                customer_update_sla_holiday_dates: Vec::new(),
                customer_update_sla_interval_minutes: None,
                customer_update_sla_due_soon_minutes: None,
                tracking_customer_requirements: Vec::new(),
                tracking_carrier_requirements: Vec::new(),
                carrier_timezone: None,
                system_timezone: None,
                customer_escalations: Vec::new(),
                tracking_escalation_rules: Vec::new(),
                tracking_escalation_events: Vec::new(),
                stloads_visibility_issues: Vec::new(),
                integration_failures: Vec::new(),
                notification_failures: Vec::new(),
                related_documents: Vec::new(),
                related_claims: Vec::new(),
                related_tasks: Vec::new(),
                tracking_audit_events: Vec::new(),
                tracking_handoffs: Vec::new(),
                closeout_state: None,
                pod_required: false,
                customer_update_state: None,
                next_check_call_due: None,
                gps_status: None,
                temperature_status: None,
                last_updated_by: None,
                mode: None,
                equipment_requirements: None,
                tracking_stops: Vec::new(),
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
                tracking_reason_codes: Vec::new(),
                facility_appointment_rules: Vec::new(),
                tracking_context: Vec::new(),
            }],
            next_cursor: Some(50),
        };

        assert_eq!(
            tracking_page_summary(&filters, Some(state)),
            "26-26 of more available | 25 rows"
        );
    }

    #[test]
    fn tracking_empty_and_no_results_states_do_not_create_placeholder_rows() {
        let empty = tracking_empty_state_model("active", &TrackingCommandFilters::default());
        assert_eq!(
            empty,
            TrackingEmptyStateModel {
                title: "No tracking records",
                detail: "No tracking records returned.",
                clear_route: None,
            }
        );

        let filtered = TrackingCommandFilters {
            query: "SBR".to_string(),
            status: "covered".to_string(),
            ..TrackingCommandFilters::default()
        };
        let no_results = tracking_empty_state_model("active", &filtered);
        assert_eq!(
            no_results,
            TrackingEmptyStateModel {
                title: "No matches",
                detail: "Clear filters to broaden results.",
                clear_route: Some("/tracking".to_string()),
            }
        );

        let saved_view_no_results =
            tracking_empty_state_model("late_delivery", &TrackingCommandFilters::default());
        assert_eq!(saved_view_no_results.title, "No matches");
        assert_eq!(
            saved_view_no_results.clear_route.as_deref(),
            Some("/tracking")
        );

        let paged_no_results = tracking_empty_state_model(
            "active",
            &TrackingCommandFilters {
                cursor: "50".to_string(),
                ..TrackingCommandFilters::default()
            },
        );
        assert_eq!(paged_no_results.title, "No matches");
    }

    #[test]
    fn tracking_loading_states_distinguish_scopes_without_resizing_table() {
        let initial = tracking_loading_state_model(TrackingLoadingScope::Initial);
        assert_eq!(initial.label, "Loading");
        assert_eq!(initial.detail, "Getting tracking records.");
        assert_eq!(initial.aria_label, "Tracking records loading");
        assert_eq!(initial.preserves_columns, TRACKING_COLUMNS);
        assert!(initial.blocks_table);

        let refresh = tracking_loading_state_model(TrackingLoadingScope::Refresh);
        assert_eq!(refresh.label, "Refreshing");
        assert_eq!(refresh.detail, "Keeping current rows.");
        assert!(!refresh.blocks_table);

        let pagination = tracking_loading_state_model(TrackingLoadingScope::Pagination);
        assert_eq!(pagination.label, "Loading page");
        assert_eq!(pagination.preserves_columns, TRACKING_COLUMNS);
        assert!(pagination.blocks_table);

        let inspector = tracking_loading_state_model(TrackingLoadingScope::Inspector);
        assert_eq!(inspector.label, "Loading details");
        assert_eq!(inspector.aria_label, "Tracking inspector loading");

        let gps = tracking_loading_state_model(TrackingLoadingScope::GpsRefresh);
        assert_eq!(gps.label, "Syncing GPS");

        let map = tracking_loading_state_model(TrackingLoadingScope::Map);
        assert_eq!(map.label, "Loading map");

        let mutation = tracking_loading_state_model(TrackingLoadingScope::Mutation);
        assert_eq!(mutation.label, "Saving");
        assert_eq!(mutation.aria_label, "Tracking change saving");

        assert_eq!(
            tracking_loading_scope_for_filters(&TrackingCommandFilters::default()),
            TrackingLoadingScope::Initial
        );
        assert_eq!(
            tracking_loading_scope_for_filters(&TrackingCommandFilters {
                cursor: "50".to_string(),
                ..TrackingCommandFilters::default()
            }),
            TrackingLoadingScope::Pagination
        );

        assert_eq!(
            tracking_panel_status(None, &TrackingCommandFilters::default(), true),
            "Loading"
        );
        assert_eq!(
            tracking_panel_status(
                Some(Ok(TrackingTableState {
                    loads: Vec::new(),
                    next_cursor: None,
                })),
                &TrackingCommandFilters::default(),
                true,
            ),
            "Refreshing"
        );
        assert_eq!(
            tracking_panel_status(
                Some(Ok(TrackingTableState {
                    loads: Vec::new(),
                    next_cursor: Some(50),
                })),
                &TrackingCommandFilters::default(),
                false,
            ),
            "More available"
        );
        assert_eq!(
            tracking_panel_status(
                Some(Err("Tracking unavailable".to_string())),
                &TrackingCommandFilters::default(),
                false,
            ),
            "Unavailable"
        );
    }

    #[test]
    fn tracking_error_states_are_operator_safe_scoped_and_stable() {
        let permission = tracking_error_state_model("Permission required", false);
        assert_eq!(permission.title, "Access required");
        assert_eq!(
            permission.detail,
            "You do not have permission to view tracking."
        );
        assert_eq!(permission.aria_label, "Tracking permission error");
        assert_eq!(permission.preserves_columns, TRACKING_COLUMNS);
        assert!(!permission.can_retry);
        assert!(permission.operator_safe);
        assert!(permission.blocks_table);

        let offline = tracking_error_state_model("network offline", true);
        assert_eq!(offline.title, "Connection lost");
        assert_eq!(offline.retry_label, Some("Retry"));
        assert!(offline.preserve_existing_rows);
        assert!(!offline.blocks_table);

        let backend = tracking_error_state_model("Database unavailable", false);
        assert_eq!(backend.title, "Tracking unavailable");
        assert_eq!(backend.retry_label, Some("Retry"));
        assert!(backend.blocks_table);

        let partial = tracking_error_state_model("partial failure", true);
        assert_eq!(partial.title, "Some tracking data unavailable");
        assert_eq!(partial.retry_label, Some("Retry failed"));
        assert!(partial.preserve_existing_rows);

        let rate_limited = tracking_error_state_model("rate limited", false);
        assert_eq!(rate_limited.title, "Too many requests");
        assert_eq!(rate_limited.retry_label, Some("Retry later"));

        let cost_limited =
            tracking_error_state_model("tracking_provider_cost_limit_exceeded", true);
        assert_eq!(cost_limited.title, "Provider budget reached");
        assert_eq!(
            cost_limited.detail,
            "Use manual tracking or contact a supervisor."
        );
        assert_eq!(cost_limited.aria_label, "Tracking provider cost control");
        assert_eq!(cost_limited.retry_label, None);
        assert!(cost_limited.operator_safe);
        assert!(cost_limited.preserve_existing_rows);

        let visibility = tracking_error_state_model("visibility provider unavailable", true);
        assert_eq!(visibility.title, "Visibility provider unavailable");
        assert_eq!(visibility.retry_label, Some("Retry provider"));

        let map = tracking_error_state_model("map unavailable", true);
        assert_eq!(map.title, "Map unavailable");
        assert_eq!(map.retry_label, Some("Retry map"));

        let related_load = tracking_error_state_model("related load unavailable", true);
        assert_eq!(related_load.title, "Load no longer available");
        assert_eq!(related_load.retry_label, Some("Clear selection"));

        let stale = tracking_error_state_model("stale data", true);
        assert_eq!(stale.title, "Data changed");
        assert_eq!(stale.detail, "Updated by another user. Refresh.");
        assert_eq!(stale.retry_label, Some("Refresh"));
        assert!(stale.preserve_existing_rows);

        let conflict = tracking_error_state_model("load_updated_by_another_user", true);
        assert_eq!(conflict.title, "Data changed");
        assert_eq!(conflict.detail, "Updated by another user. Refresh.");
        assert_eq!(conflict.retry_label, Some("Refresh"));
        assert!(conflict.preserve_existing_rows);
        assert!(!conflict.blocks_table);

        let unknown = tracking_error_state_model("sqlx stack trace secret", false);
        assert_eq!(unknown.title, "Tracking unavailable");
        assert_eq!(unknown.detail, "Try again or contact support.");
        assert!(!unknown.detail.contains("sqlx"));
        assert!(unknown.operator_safe);
    }

    #[test]
    fn tracking_feature_degradation_keeps_unaffected_workflows_usable() {
        let mut degraded = tracking_test_load();
        degraded.location_service_state = Some("provider unavailable".to_string());
        degraded.gps_status = Some("provider failed".to_string());
        degraded.current_location_freshness = Some("map unavailable".to_string());
        degraded.current_location_confidence = Some("unavailable".to_string());
        degraded.customer_update_state = Some("delivery failed".to_string());

        let states = tracking_feature_degradation_policy(&degraded);
        assert_eq!(
            states
                .iter()
                .map(|state| state.machine_state)
                .collect::<Vec<_>>(),
            vec![
                "gps_provider_unavailable",
                "map_service_unavailable",
                "customer_update_delivery_unavailable"
            ]
        );
        assert!(states.iter().all(|state| !state.keeps_usable.is_empty()));
        assert!(states
            .iter()
            .any(|state| state.keeps_usable.contains(&"check calls")));
        assert!(states
            .iter()
            .any(|state| state.keeps_usable.contains(&"export")));

        let rows = tracking_degradation_rows(&degraded);
        for expected in [
            "GPS provider unavailable",
            "Map unavailable",
            "Customer update delivery unavailable",
        ] {
            assert!(
                rows.iter().any(|row| row.1.contains(expected)),
                "missing degradation row {expected}"
            );
        }

        let healthy = tracking_test_load();
        assert!(tracking_feature_degradation_policy(&healthy).is_empty());
        assert_eq!(
            tracking_degradation_rows(&healthy),
            vec![("State".to_string(), "Normal".to_string())]
        );
    }

    #[test]
    fn tracking_data_freshness_banner_summarizes_degraded_sources_and_hides_recovered() {
        let mut degraded = tracking_test_load_with_id("freshness-load");
        degraded.tracking_source_health = vec![
            TrackingSourceFreshness {
                source: "gps".to_string(),
                state: "degraded".to_string(),
                last_success_at: Some("2026-05-27T11:00:00Z".to_string()),
                detail: Some("Provider is delayed".to_string()),
            },
            TrackingSourceFreshness {
                source: "webhook".to_string(),
                state: "failed".to_string(),
                last_success_at: Some("2026-05-27T10:55:00Z".to_string()),
                detail: Some("Inbound events are failing".to_string()),
            },
            TrackingSourceFreshness {
                source: "edi".to_string(),
                state: "stale".to_string(),
                last_success_at: Some("2026-05-27T10:50:00Z".to_string()),
                detail: Some("EDI 214 feed is stale".to_string()),
            },
            TrackingSourceFreshness {
                source: "stloads".to_string(),
                state: "out_of_sync".to_string(),
                last_success_at: Some("2026-05-27T10:45:00Z".to_string()),
                detail: Some("STLoads sync is behind".to_string()),
            },
            TrackingSourceFreshness {
                source: "carrier_portal".to_string(),
                state: "offline".to_string(),
                last_success_at: Some("2026-05-27T10:40:00Z".to_string()),
                detail: Some("Carrier portal is offline".to_string()),
            },
            TrackingSourceFreshness {
                source: "database_sync".to_string(),
                state: "delayed".to_string(),
                last_success_at: Some("2026-05-27T10:35:00Z".to_string()),
                detail: Some("Database replica is delayed".to_string()),
            },
        ];

        let banner =
            tracking_data_freshness_banner(&[degraded]).expect("degraded freshness banner");
        assert_eq!(banner.title, "Tracking data delayed");
        assert_eq!(banner.severity_class, "tracking-freshness-banner-warning");
        assert!(banner.detail.contains("6 sources need attention"));
        assert_eq!(
            banner
                .rows
                .iter()
                .map(|row| row.source_label.as_str())
                .collect::<Vec<_>>(),
            vec![
                "GPS",
                "Webhook",
                "EDI",
                "STLoads",
                "Carrier portal",
                "Database sync"
            ]
        );
        assert!(banner.rows.iter().all(|row| row.last_success != "-"));
        assert!(banner
            .rows
            .iter()
            .any(|row| row.detail == "Provider is delayed"));

        let mut recovered = tracking_test_load_with_id("freshness-recovered");
        recovered.tracking_source_health = vec![
            TrackingSourceFreshness {
                source: "gps".to_string(),
                state: "healthy".to_string(),
                last_success_at: Some("2026-05-27T12:00:00Z".to_string()),
                detail: None,
            },
            TrackingSourceFreshness {
                source: "webhook".to_string(),
                state: "current".to_string(),
                last_success_at: Some("2026-05-27T12:00:00Z".to_string()),
                detail: None,
            },
        ];
        assert!(tracking_data_freshness_banner(&[recovered]).is_none());

        let routes = include_str!("../../../apiroutes.md");
        for expected in [
            "Tracking data freshness banner:",
            "tracking_source_health[]",
            "GET /api/loadboard/loads/tracking/provider-health",
        ] {
            assert!(
                routes.contains(expected),
                "missing tracking data freshness route documentation {expected}"
            );
        }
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
            "/api/loadboard/loads?archive_scope=active&sort=next_check_call_asc&limit=50&q=SBR&customer=Acme&carrier=Blue%20Line&owner=ops%40saber.test&stloads_state=failed&tracking_state=no_gps"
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
            "/api/loadboard/loads?archive_scope=active&sort=updated_desc&limit=50&q=SB"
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

        let tracking = tracking_command_permissions(&[
            "loads.tracking.read".to_string(),
            "loads.tracking.export".to_string(),
            "loads.tracking.contact".to_string(),
            "loads.tracking.map".to_string(),
            "loads.tracking.audit".to_string(),
            "loads.tracking.eta".to_string(),
            "loads.tracking.location".to_string(),
            "loads.tracking.check_call".to_string(),
            "loads.tracking.milestone".to_string(),
            "loads.tracking.exception".to_string(),
            "loads.tracking.customer_update".to_string(),
            "loads.tracking.retry".to_string(),
        ]);
        assert!(tracking.can_view_tracking);
        assert!(tracking.can_filter);
        assert!(tracking.can_export);
        assert!(tracking.can_view_contact);
        assert!(tracking.can_view_precise_location);
        assert!(tracking.can_view_sensitive_audit);
        assert!(tracking.can_view_map);
        assert!(tracking.can_update_eta);
        assert!(tracking.can_update_location);
        assert!(tracking.can_create_check_call);
        assert!(tracking.can_update_milestone);
        assert!(tracking.can_manage_exception);
        assert!(tracking.can_send_customer_update);
        assert!(tracking.can_retry_integration);

        let tracking_admin = tracking_command_permissions(&["loads.tracking.admin".to_string()]);
        assert!(tracking_admin.can_view_tracking);
        assert!(tracking_admin.can_export);
        assert!(tracking_admin.can_update_tracking);
        assert!(tracking_admin.can_admin_tracking);
    }

    #[test]
    fn tracking_role_matrix_permissions_align_with_ui_controls() {
        let cases = [
            (
                "dispatcher",
                vec![
                    "loads.tracking.read",
                    "loads.tracking.contact",
                    "loads.tracking.check_call",
                    "loads.tracking.eta",
                    "loads.tracking.location",
                    "loads.tracking.milestone",
                    "loads.tracking.exception",
                    "loads.tracking.customer_update",
                    "loads.tracking.export",
                ],
                TrackingCommandPermissions {
                    can_view_tracking: true,
                    can_filter: true,
                    can_export: true,
                    can_create: false,
                    can_view_contact: true,
                    can_view_precise_location: false,
                    can_view_customer_notes: false,
                    can_view_documents: false,
                    can_view_claims: false,
                    can_view_carrier_score: false,
                    can_view_sensitive_audit: false,
                    can_create_billing_handoff: false,
                    can_update_tracking: false,
                    can_update_eta: true,
                    can_update_location: true,
                    can_create_check_call: true,
                    can_update_milestone: true,
                    can_manage_exception: true,
                    can_send_customer_update: true,
                    can_retry_integration: false,
                    can_view_map: false,
                    can_admin_tracking: false,
                },
            ),
            (
                "tracking_specialist",
                vec![
                    "loads.tracking.read",
                    "loads.tracking.contact",
                    "loads.tracking.map",
                    "loads.tracking.check_call",
                    "loads.tracking.eta",
                    "loads.tracking.location",
                    "loads.tracking.milestone",
                    "loads.tracking.exception",
                    "loads.tracking.customer_update",
                    "loads.tracking.retry",
                    "loads.tracking.export",
                ],
                TrackingCommandPermissions {
                    can_view_tracking: true,
                    can_filter: true,
                    can_export: true,
                    can_create: false,
                    can_view_contact: true,
                    can_view_precise_location: true,
                    can_view_customer_notes: false,
                    can_view_documents: false,
                    can_view_claims: false,
                    can_view_carrier_score: false,
                    can_view_sensitive_audit: false,
                    can_create_billing_handoff: false,
                    can_update_tracking: false,
                    can_update_eta: true,
                    can_update_location: true,
                    can_create_check_call: true,
                    can_update_milestone: true,
                    can_manage_exception: true,
                    can_send_customer_update: true,
                    can_retry_integration: true,
                    can_view_map: true,
                    can_admin_tracking: false,
                },
            ),
            (
                "supervisor",
                vec!["loads.tracking.admin"],
                TrackingCommandPermissions {
                    can_view_tracking: true,
                    can_filter: true,
                    can_export: true,
                    can_create: true,
                    can_view_contact: true,
                    can_view_precise_location: true,
                    can_view_customer_notes: false,
                    can_view_documents: false,
                    can_view_claims: true,
                    can_view_carrier_score: true,
                    can_view_sensitive_audit: true,
                    can_create_billing_handoff: true,
                    can_update_tracking: true,
                    can_update_eta: true,
                    can_update_location: true,
                    can_create_check_call: true,
                    can_update_milestone: true,
                    can_manage_exception: true,
                    can_send_customer_update: true,
                    can_retry_integration: true,
                    can_view_map: true,
                    can_admin_tracking: true,
                },
            ),
            (
                "read_only",
                vec!["loads.tracking.read"],
                TrackingCommandPermissions {
                    can_view_tracking: true,
                    can_filter: true,
                    can_export: false,
                    can_create: false,
                    can_view_contact: false,
                    can_view_precise_location: false,
                    can_view_customer_notes: false,
                    can_view_documents: false,
                    can_view_claims: false,
                    can_view_carrier_score: false,
                    can_view_sensitive_audit: false,
                    can_create_billing_handoff: false,
                    can_update_tracking: false,
                    can_update_eta: false,
                    can_update_location: false,
                    can_create_check_call: false,
                    can_update_milestone: false,
                    can_manage_exception: false,
                    can_send_customer_update: false,
                    can_retry_integration: false,
                    can_view_map: false,
                    can_admin_tracking: false,
                },
            ),
        ];

        for (role, permissions, expected) in cases {
            let actual = tracking_command_permissions(
                &permissions
                    .iter()
                    .map(|permission| permission.to_string())
                    .collect::<Vec<_>>(),
            );
            assert_eq!(actual, expected, "{role} UI permission drift");
        }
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
            "/api/loadboard/loads?tracking_state=late_delivery&archive_scope=active&sort=updated_desc&limit=50"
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
        assert_eq!(
            tracking_preferences_storage_key(Some("Ops@Saber.Test")),
            "sabertms.tracking.preferences.ops@saber.test"
        );
    }

    #[test]
    fn tracking_user_preferences_restore_fallback_reset_and_routes_are_documented() {
        let mut filters = TrackingCommandFilters {
            query: "SBR".to_string(),
            customer: "Acme".to_string(),
            sort: "eta_desc".to_string(),
            limit: "75".to_string(),
            cursor: "200".to_string(),
            selected_id: "load-1".to_string(),
            ..TrackingCommandFilters::default()
        };
        let custom =
            tracking_custom_view_from_label("Night Shift", "late_delivery").expect("custom view");
        let preferences =
            tracking_preferences_from_state("late_delivery", &[custom.clone()], &filters, true);

        assert_eq!(preferences.column_visibility.len(), TRACKING_COLUMNS);
        assert_eq!(preferences.density, "compact");
        assert_eq!(preferences.selected_view, "late_delivery");
        assert_eq!(preferences.filters.sort, "eta_desc");
        assert_eq!(preferences.filters.limit, "75");
        assert!(preferences.filters.cursor.is_empty());
        assert!(preferences.filters.selected_id.is_empty());
        assert!(preferences.map_panel_collapsed);
        assert_eq!(preferences.inspector_width_px, 360);

        let restored =
            tracking_apply_user_preferences(Some(&preferences), "", Vec::new(), None, Vec::new());
        assert_eq!(restored.selected_view, "late_delivery");
        assert_eq!(restored.custom_views, vec![custom]);
        assert_eq!(restored.filters.query, "SBR");
        assert_eq!(restored.filters.customer, "Acme");
        assert!(restored.map_panel_collapsed);

        filters.sort = "updated_asc".to_string();
        let linked = tracking_apply_user_preferences(
            Some(&preferences),
            "view=no_gps&q=linked&sort=updated_asc",
            Vec::new(),
            None,
            Vec::new(),
        );
        assert_eq!(linked.selected_view, "no_gps");
        assert_eq!(linked.filters.query, "linked");
        assert_eq!(linked.filters.sort, "updated_asc");

        let defaults = tracking_default_user_preferences();
        assert_eq!(defaults.selected_view, TRACKING_DEFAULT_VIEW);
        assert_eq!(defaults.filters.sort, "updated_desc");
        assert_eq!(defaults.filters.limit, "50");
        assert!(!defaults.map_panel_collapsed);

        let source = include_str!("tracking.rs");
        let routes = include_str!("../../../apiroutes.md");
        for expected in [
            "const TRACKING_PREFERENCES_ROUTE: &str = \"/api/loadboard/loads/preferences\"",
            "load_tracking_user_preferences().await",
            "save_tracking_user_preferences(&preferences).await",
            "remove_tracking_user_preferences(&preferences_key.get_untracked())",
            "aria-label=\"Reset tracking preferences\"",
        ] {
            assert!(
                source.contains(expected),
                "missing Tracking preference source contract {expected}"
            );
        }
        for expected in [
            "Tracking user preferences:",
            "GET /api/loadboard/loads/preferences",
            "PUT /api/loadboard/loads/preferences",
            "backend/migrations/0082_load_user_preferences.sql",
            "falls back to user-scoped local storage",
        ] {
            assert!(
                routes.contains(expected),
                "missing Tracking preference route documentation {expected}"
            );
        }
    }

    #[test]
    fn tracking_reason_code_library_requires_configured_actions_and_custom_codes() {
        let mut load = tracking_test_load_with_id("reason code load");
        load.pickup_at = Some("2026-05-27T10:00:00Z".to_string());
        load.delivery_at = Some("2026-05-28T10:00:00Z".to_string());
        load.eta = Some("2026-05-28T09:00:00Z".to_string());
        load.exception_state = Some("late_delivery".to_string());
        load.tracking_reason_codes = vec![
            TrackingReasonCode {
                code: "late_pickup".to_string(),
                label: "Late pickup".to_string(),
                category: Some("appointment".to_string()),
                required_actions: vec![
                    "eta".to_string(),
                    "milestone".to_string(),
                    "exception".to_string(),
                ],
                company_specific: false,
                active: None,
            },
            TrackingReasonCode {
                code: "manual_correction".to_string(),
                label: "Manual correction".to_string(),
                category: Some("audit".to_string()),
                required_actions: vec!["correction".to_string()],
                company_specific: false,
                active: None,
            },
            TrackingReasonCode {
                code: "port_congestion".to_string(),
                label: "Port congestion".to_string(),
                category: Some("company".to_string()),
                required_actions: vec!["eta".to_string()],
                company_specific: true,
                active: None,
            },
        ];

        let rows = tracking_reason_code_rows(&load);
        assert!(rows.iter().any(|row| row.code == "no_gps"));
        assert!(rows.iter().any(|row| row.label == "Port congestion"));
        assert_eq!(
            tracking_reason_code_label(&load, "manual_correction"),
            "Manual correction"
        );
        assert_eq!(
            tracking_validate_action_reason_code(&load, "eta", ""),
            Err("reason_code_required".to_string())
        );
        assert_eq!(
            tracking_validate_action_reason_code(&load, "eta", "not-real"),
            Err("invalid_reason_code".to_string())
        );
        assert_eq!(
            tracking_validate_action_reason_code(&load, "correction", "late_pickup"),
            Err("reason_code_not_allowed_for_action".to_string())
        );
        assert!(tracking_validate_action_reason_code(&load, "eta", "port_congestion").is_ok());
        assert!(
            tracking_validate_action_reason_code(&load, "correction", "manual_correction").is_ok()
        );

        let permissions = TrackingCommandPermissions {
            can_update_tracking: true,
            ..TrackingCommandPermissions::default()
        };
        let draft = TrackingEtaUpdateDraft {
            eta: "2026-05-28T09:30:00Z".to_string(),
            source: "manual".to_string(),
            confidence: "confirmed".to_string(),
            reason: "port_congestion".to_string(),
            timezone: "UTC".to_string(),
            idempotency_key: "idem-reason-code".to_string(),
        };
        let plan = tracking_eta_update_submission_plan(&load, &draft, permissions)
            .expect("reason-coded ETA update");
        assert!(plan.body.contains("\"reason_code\":\"port_congestion\""));

        let routes = include_str!("../../../apiroutes.md");
        assert!(routes.contains("Tracking reason-code library"));
        assert!(routes.contains("tracking_reason_codes[]"));
        assert!(routes.contains("POST /api/loadboard/loads/:id/tracking/eta"));

        let mut invalid_draft = draft.clone();
        invalid_draft.reason = "Carrier called with an update".to_string();
        assert_eq!(
            tracking_eta_update_submission_plan(&load, &invalid_draft, permissions).unwrap_err(),
            "invalid_reason_code"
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
            tracking_owner_source: None,
            tracking_owner_changed_at: None,
            tracking_owner_changed_by: None,
            tracking_owner_policy: TrackingOwnershipPolicy::default(),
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
            eta_manual_override_state: None,
            route_progress_state: None,
            route_progress_percent: None,
            carrier_response_state: None,
            tracking_source_health: Vec::new(),
            carrier_score_events: Vec::new(),
            eta_history: Vec::new(),
            gps_pings: Vec::new(),
            check_calls: Vec::new(),
            customer_updates: Vec::new(),
            tracking_notes: Vec::new(),
            tracking_sla_timers: Vec::new(),
            customer_update_sla_timezone: None,
            carrier_timezone: None,
            system_timezone: None,
            customer_update_sla_business_days: Vec::new(),
            customer_update_sla_business_start: None,
            customer_update_sla_business_end: None,
            customer_update_sla_holiday_dates: Vec::new(),
            customer_update_sla_interval_minutes: None,
            customer_update_sla_due_soon_minutes: None,
            tracking_customer_requirements: Vec::new(),
            tracking_carrier_requirements: Vec::new(),
            customer_escalations: Vec::new(),
            tracking_escalation_rules: Vec::new(),
            tracking_escalation_events: Vec::new(),
            stloads_visibility_issues: Vec::new(),
            integration_failures: Vec::new(),
            notification_failures: Vec::new(),
            related_documents: Vec::new(),
            related_claims: Vec::new(),
            related_tasks: Vec::new(),
            tracking_audit_events: Vec::new(),
            tracking_handoffs: Vec::new(),
            closeout_state: None,
            pod_required: false,
            customer_update_state: None,
            next_check_call_due: None,
            gps_status: None,
            temperature_status: None,
            last_updated_by: None,
            mode: None,
            equipment_requirements: None,
            tracking_stops: Vec::new(),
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
            tracking_reason_codes: Vec::new(),
            facility_appointment_rules: Vec::new(),
            tracking_context: Vec::new(),
        }
    }
}
