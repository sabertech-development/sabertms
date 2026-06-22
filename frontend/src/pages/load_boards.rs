use crate::browser_time::browser_utc_now;
use chrono::{DateTime, Utc};
use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_params_map};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::spawn_local;
use web_sys::KeyboardEvent;

const LOAD_BOARDS_ROUTE: &str = "/api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc";
const LOAD_BOARD_EXPORT_ROUTE: &str = "/api/loadboard/loads/export";
const STLOADS_WEBHOOK_EVENTS_ROUTE: &str = "/api/loadboard/stloads/events?limit=75";
const STLOADS_OPERATIONAL_HEALTH_ROUTE: &str = "/api/loadboard/stloads/health";
const LOAD_BOARDS_SESSION_ROUTE: &str = "/api/auth/session";
const LOAD_BOARD_CREATE_TASK_ROUTE: &str = "/api/dashboard/actions/create-task";
const LOAD_BOARD_BULK_EXPORT_MAX_ROWS: usize = 100;
const LOAD_BOARD_QUEUE_DEPTH_WARNING_THRESHOLD: usize = 10;
const LOAD_BOARD_QUEUE_DEPTH_CRITICAL_THRESHOLD: usize = 25;
const LOAD_BOARD_LATENCY_WARNING_MINUTES: i64 = 30;
const LOAD_BOARD_LATENCY_CRITICAL_MINUTES: i64 = 60;
const LOAD_BOARD_FRESHNESS_STALE_MINUTES: i64 = 60;
const LOAD_BOARD_FRESHNESS_CRITICAL_MINUTES: i64 = 120;
const LOAD_BOARD_INSPECTOR_WIDTH_DEFAULT: u16 = 380;
const LOAD_BOARD_INSPECTOR_WIDTH_MIN: u16 = 320;
const LOAD_BOARD_INSPECTOR_WIDTH_MAX: u16 = 520;

fn load_board_loads_page_route(cursor: Option<usize>) -> String {
    let mut route = LOAD_BOARDS_ROUTE.to_string();
    if let Some(cursor) = cursor {
        route.push_str(&format!("&cursor={cursor}"));
    }
    route
}

fn load_board_webhook_events_page_route(cursor: Option<usize>) -> String {
    let mut route = STLOADS_WEBHOOK_EVENTS_ROUTE.to_string();
    if let Some(cursor) = cursor {
        route.push_str(&format!("&cursor={cursor}"));
    }
    route
}

#[derive(Clone, Debug, Deserialize)]
struct LoadBoardListResponse {
    loads: Vec<LoadBoardLoad>,
    next_cursor: Option<usize>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LoadBoardSessionResponse {
    user: Option<LoadBoardSessionUser>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LoadBoardSessionUser {
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    company_name: Option<String>,
    #[serde(default)]
    permissions: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct StloadsWebhookEventsResponse {
    events: Vec<StloadsWebhookEvent>,
    next_cursor: Option<usize>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct StloadsOperationalHealthResponse {
    #[serde(default)]
    emergency_stop_enabled: bool,
    #[serde(default)]
    emergency_stop_message: Option<String>,
    #[serde(default)]
    route: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct StloadsWebhookEvent {
    id: String,
    #[serde(default)]
    company_name: Option<String>,
    load_id: String,
    load_number: String,
    status: String,
    result: String,
    message: String,
    remote_record_id: Option<String>,
    actor_email: Option<String>,
    received_at: String,
}

#[derive(Clone, Debug, Deserialize)]
struct LoadEventsResponse {
    events: Vec<LoadBoardEvent>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct LoadBoardEvent {
    id: String,
    #[serde(default)]
    company_name: Option<String>,
    event_type: String,
    category: String,
    actor_email: Option<String>,
    event_data: serde_json::Value,
    backend_timestamp: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct LoadBoardLoad {
    id: String,
    #[serde(default)]
    company_name: Option<String>,
    load_number: String,
    status: String,
    customer: Option<String>,
    origin: Option<String>,
    destination: Option<String>,
    pickup_at: Option<String>,
    delivery_at: Option<String>,
    carrier: Option<String>,
    customer_contact: Option<String>,
    carrier_contact: Option<String>,
    equipment_requirements: Option<String>,
    rate: Option<String>,
    margin: Option<String>,
    documents: Option<String>,
    tracking: Option<String>,
    stloads_state: Option<String>,
    owner: Option<String>,
    updated_at: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct LoadBoardFollowUpTaskPayload {
    title: String,
    source_record_kind: String,
    source_record_id: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LoadBoardFollowUpTaskAction {
    route: &'static str,
    csrf_header: (&'static str, &'static str),
    idempotency_header: (&'static str, String),
    payload: LoadBoardFollowUpTaskPayload,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LoadBoardReconciliationTaskKind {
    MissingRemoteRecord,
    MissingLocalRecord,
    StatusDrift,
    DuplicateRemoteRecord,
    FailedCloseWithdrawState,
}

impl LoadBoardReconciliationTaskKind {
    fn task_reason(self) -> &'static str {
        match self {
            Self::MissingRemoteRecord => "STLoads record missing",
            Self::MissingLocalRecord => "Saber load missing",
            Self::StatusDrift => "Saber and STLoads status differ",
            Self::DuplicateRemoteRecord => "Duplicate STLoads record",
            Self::FailedCloseWithdrawState => "Close or withdraw failed",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LoadBoardBulkRetryReview {
    selected: usize,
    retryable: Vec<StloadsWebhookEvent>,
    skipped: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LoadBoardBulkQueueReview {
    selected: usize,
    queueable: Vec<LoadBoardLoad>,
    skipped: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LoadBoardPostingReadinessBlocker {
    category: &'static str,
    message: &'static str,
    next_action: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LoadBoardBulkWithdrawReview {
    selected: usize,
    withdrawable: Vec<LoadBoardLoad>,
    skipped: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LoadBoardBulkCloseReview {
    selected: usize,
    closeable: Vec<LoadBoardLoad>,
    skipped: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LoadBoardBulkExport {
    enabled: bool,
    url: String,
    row_count: usize,
    capped_count: usize,
    reason: &'static str,
    loading: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
struct LoadBoardFilterFlags {
    needs_action: bool,
    booked: bool,
    not_synced: bool,
    rate_missing: bool,
    documents_missing: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
struct LoadBoardFilters {
    search: String,
    board_status: String,
    customer: String,
    lane: String,
    equipment: String,
    posted_by: String,
    failure_type: String,
    date_from: String,
    date_to: String,
    sort: String,
    flags: LoadBoardFilterFlags,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LoadBoardSavedView {
    id: &'static str,
    label: &'static str,
    view: LoadBoardView,
    filters: LoadBoardFilters,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadBoardView {
    All,
    NeedsAction,
    Reconciliation,
    PostingQueue,
    SyncErrors,
    WebhookEvents,
    Queued,
    Posted,
    Booked,
    Failed,
    Withdrawn,
    Closed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadBoardOperatorAction {
    Push,
    Withdraw,
    Close,
    Requeue,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadBoardOptimisticSnapshot {
    load_id: String,
    previous: LoadBoardLoad,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadBoardPostingLifecycleEvidence {
    route: String,
    audit_event: &'static str,
    idempotency_key: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadBoardDuplicatePostingCandidate {
    load_id: String,
    lane: String,
    customer_rule: String,
    provider_state: String,
    visibility_profile: String,
    approved_repost: bool,
    idempotency_key: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadBoardDuplicatePostingDecision {
    allowed: bool,
    reason: &'static str,
    audit_event: &'static str,
    idempotency_key: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadBoardBulkDuplicatePostingReview {
    checked: usize,
    allowed: usize,
    blocked: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadBoardCarrierResponseWorkflowRecord {
    response_id: String,
    load_id: String,
    carrier_id: String,
    contact_id: String,
    rate_id: String,
    lane_id: String,
    document_ids: Vec<String>,
    task_ids: Vec<String>,
    audit_event_ids: Vec<String>,
    state: String,
    row_version: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadBoardCarrierResponseAction {
    View,
    Accept,
    Reject,
    Counter,
    AskQuestion,
    Expire,
    AssignOwner,
    ConvertToLoadWork,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadBoardCarrierResponseDecision {
    route: &'static str,
    audit_event: &'static str,
    notification_event: Option<&'static str>,
    disabled_reason: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadBoardIcon {
    Refresh,
    Reset,
    NewLoad,
    Export,
    Retry,
    Open,
    Filter,
    Columns,
    Inspector,
    Task,
    Queue,
    Withdraw,
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum LoadBoardColumnId {
    Select,
    Load,
    Status,
    Customer,
    Lane,
    Schedule,
    Equipment,
    Carrier,
    Rate,
    BoardAction,
    TriggeredBy,
    Result,
    LastSync,
    Received,
    Event,
    StloadsRecord,
    Task,
    Retry,
    Message,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum LoadBoardDensity {
    Compact,
    #[default]
    Standard,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct LoadBoardColumnPreference {
    id: LoadBoardColumnId,
    label: String,
    required: bool,
    visible: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadBoardFilterChipId {
    Search,
    BoardStatus,
    Customer,
    Lane,
    Equipment,
    PostedBy,
    FailureType,
    DateFrom,
    DateTo,
    Sort,
    NeedsAction,
    Booked,
    NotSynced,
    RateMissing,
    DocumentsMissing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadBoardFilterChip {
    id: LoadBoardFilterChipId,
    label: String,
    value: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct LoadBoardPreferences {
    selected_saved_view: String,
    filters: LoadBoardFilters,
    density: LoadBoardDensity,
    handoff_columns: Vec<LoadBoardColumnPreference>,
    webhook_columns: Vec<LoadBoardColumnPreference>,
    inspector_width_px: u16,
    inspector_open: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadBoardUrlState {
    selected_saved_view: String,
    selected_id: Option<String>,
    filters: LoadBoardFilters,
    cursor: Option<usize>,
    webhook_cursor: Option<usize>,
    inspector_open: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadBoardReconciliationAction {
    AcceptStloadsState,
    ResendSaberState,
    MarkResolved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadBoardOutageBehavior {
    Queued,
    Blocked,
    Hidden,
    ReadOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadBoardOutageSurface {
    Rows,
    Inspector,
    Export,
    ProviderLinks,
    WebhookRetry,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadBoardProviderOutageMode {
    label: &'static str,
    message: &'static str,
    route: &'static str,
    audit_event: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadBoardProviderOutageRule {
    behavior: LoadBoardOutageBehavior,
    label: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadBoardOutageRecoveryStep {
    RecheckCredentials,
    DrainQueuedActions,
    RetrySafeFailures,
    MarkUnsafeFailuresForReview,
    RecordAuditEvents,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadBoardOutageRecoveryAction {
    DrainQueue,
    Retry,
    Review,
    None,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadBoardOutageRecoveryPlan {
    route: &'static str,
    credential_route: &'static str,
    steps: Vec<LoadBoardOutageRecoveryStep>,
    drain_routes: Vec<String>,
    safe_retry_routes: Vec<String>,
    review_routes: Vec<String>,
    audit_events: Vec<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadBoardPublicBoardAcceptanceArea {
    CustomerContracts,
    CarrierSafety,
    CompanyReputation,
    OperatorClarity,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadBoardPublicBoardAcceptanceCriterion {
    area: LoadBoardPublicBoardAcceptanceArea,
    label: &'static str,
    required: bool,
    blocks_public_board_action: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadBoardPublicBoardActionDecision {
    allowed: bool,
    operator_label: &'static str,
    blocked_reasons: Vec<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LoadBoardReconciliationActionPlan {
    label: &'static str,
    route: String,
    note: &'static str,
    idempotency_key: String,
    enabled: bool,
    disabled_reason: &'static str,
}

impl LoadBoardOperatorAction {
    fn all() -> [Self; 4] {
        [Self::Push, Self::Withdraw, Self::Close, Self::Requeue]
    }

    fn label(self) -> &'static str {
        match self {
            Self::Push => "Push to STLoads",
            Self::Withdraw => "Withdraw",
            Self::Close => "Close",
            Self::Requeue => "Requeue",
        }
    }

    fn route(self, load_id: &str) -> String {
        let action = match self {
            Self::Push => "push",
            Self::Withdraw => "withdraw",
            Self::Close => "close",
            Self::Requeue => "requeue",
        };
        format!("/api/loadboard/stloads/{action}?load_id={load_id}")
    }

    fn success_message(self) -> &'static str {
        match self {
            Self::Push => "STLoads push queued",
            Self::Withdraw => "STLoads withdrawal queued",
            Self::Close => "STLoads close queued",
            Self::Requeue => "STLoads handoff requeued",
        }
    }
}

fn load_board_operator_confirmation_message(
    action: LoadBoardOperatorAction,
    load: &LoadBoardLoad,
) -> Option<String> {
    match action {
        LoadBoardOperatorAction::Withdraw => {
            Some(format!("Withdraw {} from STLoads?", load.load_number))
        }
        LoadBoardOperatorAction::Close => Some(format!("Close {} on STLoads?", load.load_number)),
        LoadBoardOperatorAction::Push | LoadBoardOperatorAction::Requeue => None,
    }
}

fn load_board_provider_outage_mode(error: Option<&str>) -> Option<LoadBoardProviderOutageMode> {
    let error = error?.to_ascii_lowercase();
    if !(error.contains("stloads")
        || error.contains("provider")
        || error.contains("webhook")
        || error.contains("unavailable"))
    {
        return None;
    }

    Some(LoadBoardProviderOutageMode {
        label: "Provider outage mode",
        message: "STLoads is unavailable. Saber TMS is read-only except safe local queues.",
        route: "GET /api/loadboard/stloads/health",
        audit_event: "loadboard_provider_outage_mode_applied",
    })
}

fn load_board_provider_outage_action_rule(
    action: LoadBoardOperatorAction,
) -> LoadBoardProviderOutageRule {
    match action {
        LoadBoardOperatorAction::Push | LoadBoardOperatorAction::Requeue => {
            LoadBoardProviderOutageRule {
                behavior: LoadBoardOutageBehavior::Queued,
                label: "Queue locally",
            }
        }
        LoadBoardOperatorAction::Withdraw | LoadBoardOperatorAction::Close => {
            LoadBoardProviderOutageRule {
                behavior: LoadBoardOutageBehavior::Blocked,
                label: "Blocked until STLoads returns",
            }
        }
    }
}

fn load_board_provider_outage_surface_rule(
    surface: LoadBoardOutageSurface,
) -> LoadBoardProviderOutageRule {
    match surface {
        LoadBoardOutageSurface::Rows
        | LoadBoardOutageSurface::Inspector
        | LoadBoardOutageSurface::Export => LoadBoardProviderOutageRule {
            behavior: LoadBoardOutageBehavior::ReadOnly,
            label: "Read-only",
        },
        LoadBoardOutageSurface::ProviderLinks => LoadBoardProviderOutageRule {
            behavior: LoadBoardOutageBehavior::Hidden,
            label: "Hidden until STLoads returns",
        },
        LoadBoardOutageSurface::WebhookRetry => LoadBoardProviderOutageRule {
            behavior: LoadBoardOutageBehavior::Queued,
            label: "Queue locally",
        },
    }
}

fn load_board_outage_recovery_plan(
    loads: &[LoadBoardLoad],
    webhook_events: &[StloadsWebhookEvent],
    permissions: &[String],
) -> LoadBoardOutageRecoveryPlan {
    let drain_routes = loads
        .iter()
        .filter(|load| {
            load_board_outage_recovery_action_for_load(load)
                == LoadBoardOutageRecoveryAction::DrainQueue
        })
        .map(|load| format!("POST {}", LoadBoardOperatorAction::Requeue.route(&load.id)))
        .collect::<Vec<_>>();

    let safe_retry_routes = webhook_events
        .iter()
        .filter(|event| load_board_webhook_event_retry_allowed(event, permissions))
        .map(|event| format!("POST {}", load_board_bulk_retry_route(event)))
        .collect::<Vec<_>>();

    let review_routes = loads
        .iter()
        .filter(|load| {
            load_board_outage_recovery_action_for_load(load)
                == LoadBoardOutageRecoveryAction::Review
        })
        .map(|load| {
            format!(
                "POST /api/dashboard/actions/create-task?source=loadboards&load_id={}",
                load.id
            )
        })
        .collect::<Vec<_>>();

    LoadBoardOutageRecoveryPlan {
        route: "GET /api/loadboard/stloads/health",
        credential_route: "GET /api/loadboard/stloads/health",
        steps: vec![
            LoadBoardOutageRecoveryStep::RecheckCredentials,
            LoadBoardOutageRecoveryStep::DrainQueuedActions,
            LoadBoardOutageRecoveryStep::RetrySafeFailures,
            LoadBoardOutageRecoveryStep::MarkUnsafeFailuresForReview,
            LoadBoardOutageRecoveryStep::RecordAuditEvents,
        ],
        drain_routes,
        safe_retry_routes,
        review_routes,
        audit_events: vec![
            "loadboard_outage_recovery_started",
            "loadboard_outage_credentials_rechecked",
            "loadboard_outage_queue_drained",
            "loadboard_outage_safe_retry_requested",
            "loadboard_outage_unsafe_failure_marked_for_review",
            "loadboard_outage_recovery_completed",
        ],
    }
}

fn load_board_outage_recovery_action_for_load(
    load: &LoadBoardLoad,
) -> LoadBoardOutageRecoveryAction {
    let state_text = format!(
        "{} {}",
        load.stloads_state.as_deref().unwrap_or_default(),
        load.status
    )
    .to_ascii_lowercase();

    if state_text.contains("failed_close")
        || state_text.contains("failed close")
        || state_text.contains("failed_withdraw")
        || state_text.contains("failed withdraw")
        || state_text.contains("unsafe")
    {
        LoadBoardOutageRecoveryAction::Review
    } else if board_state_is(load, "queued") {
        LoadBoardOutageRecoveryAction::DrainQueue
    } else if board_state_is(load, "failed") && !load_board_has_credential_issue(load) {
        LoadBoardOutageRecoveryAction::Retry
    } else {
        LoadBoardOutageRecoveryAction::None
    }
}

fn load_board_outage_recovery_status_label(plan: &LoadBoardOutageRecoveryPlan) -> &'static str {
    if !plan.drain_routes.is_empty()
        || !plan.safe_retry_routes.is_empty()
        || !plan.review_routes.is_empty()
    {
        "Recovery ready"
    } else {
        "No recovery actions"
    }
}

fn load_board_public_board_acceptance_criteria() -> Vec<LoadBoardPublicBoardAcceptanceCriterion> {
    vec![
        LoadBoardPublicBoardAcceptanceCriterion {
            area: LoadBoardPublicBoardAcceptanceArea::CustomerContracts,
            label: "Customer contract allows public board exposure",
            required: true,
            blocks_public_board_action: true,
        },
        LoadBoardPublicBoardAcceptanceCriterion {
            area: LoadBoardPublicBoardAcceptanceArea::CarrierSafety,
            label: "Carrier safety is clear before accepting public board activity",
            required: true,
            blocks_public_board_action: true,
        },
        LoadBoardPublicBoardAcceptanceCriterion {
            area: LoadBoardPublicBoardAcceptanceArea::CompanyReputation,
            label: "Posting details protect company reputation",
            required: true,
            blocks_public_board_action: true,
        },
        LoadBoardPublicBoardAcceptanceCriterion {
            area: LoadBoardPublicBoardAcceptanceArea::OperatorClarity,
            label: "Operator has clear contacts, documents, and next action",
            required: true,
            blocks_public_board_action: true,
        },
    ]
}

fn load_board_public_board_action_decision(
    load: &LoadBoardLoad,
) -> LoadBoardPublicBoardActionDecision {
    let mut blocked_reasons = Vec::new();
    let state_text = format!(
        "{} {} {} {} {}",
        load.stloads_state.as_deref().unwrap_or_default(),
        load.status,
        load.customer.as_deref().unwrap_or_default(),
        load.carrier.as_deref().unwrap_or_default(),
        load.documents.as_deref().unwrap_or_default()
    )
    .to_ascii_lowercase();

    if load_board_text_contains_any(
        &state_text,
        &[
            "no_public_board",
            "no public board",
            "private tender",
            "contract_required",
            "contract required",
            "customer approval required",
        ],
    ) {
        blocked_reasons.push("Customer contract blocks public board posting");
    }

    if load_board_text_contains_any(
        &state_text,
        &[
            "do not use",
            "blocked carrier",
            "carrier blocked",
            "insurance expired",
            "authority inactive",
            "identity mismatch",
            "fraud review",
        ],
    ) {
        blocked_reasons.push("Carrier safety review required");
    }

    if load_board_appointment_window_invalid(load)
        || load.equipment_requirements.as_deref().is_none_or_blank()
        || load.origin.as_deref().is_none_or_blank()
        || load.destination.as_deref().is_none_or_blank()
    {
        blocked_reasons.push("Appointment window needs review");
    }

    if load.customer_contact.as_deref().is_none_or_blank()
        && load.carrier_contact.as_deref().is_none_or_blank()
    {
        blocked_reasons.push("Operator needs contact clarity");
    }
    if load.documents.as_deref().is_none_or_blank()
        || readiness_label(load.documents.as_deref()) == "Needs review"
    {
        blocked_reasons.push("Operator needs document clarity");
    }

    let allowed = blocked_reasons.is_empty();
    LoadBoardPublicBoardActionDecision {
        allowed,
        operator_label: if allowed {
            "Ready for public board"
        } else {
            "Review before public board"
        },
        blocked_reasons,
    }
}

fn load_board_appointment_window_invalid(load: &LoadBoardLoad) -> bool {
    let (Some(pickup), Some(delivery)) = (
        load.pickup_at
            .as_deref()
            .and_then(parse_load_board_timestamp),
        load.delivery_at
            .as_deref()
            .and_then(parse_load_board_timestamp),
    ) else {
        return false;
    };
    delivery < pickup
}

fn load_board_confirm_message(message: Option<String>) -> bool {
    let Some(message) = message else {
        return true;
    };
    web_sys::window()
        .and_then(|window| window.confirm_with_message(&message).ok())
        .unwrap_or(false)
}

impl LoadBoardView {
    fn all() -> [Self; 12] {
        [
            Self::All,
            Self::NeedsAction,
            Self::Reconciliation,
            Self::PostingQueue,
            Self::SyncErrors,
            Self::WebhookEvents,
            Self::Queued,
            Self::Posted,
            Self::Booked,
            Self::Failed,
            Self::Withdrawn,
            Self::Closed,
        ]
    }

    fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::NeedsAction => "Needs Action",
            Self::Reconciliation => "Reconciliation",
            Self::PostingQueue => "Posting Queue",
            Self::SyncErrors => "Sync Errors",
            Self::WebhookEvents => "Webhook Events",
            Self::Queued => "Queued",
            Self::Posted => "Posted",
            Self::Booked => "Booked",
            Self::Failed => "Failed",
            Self::Withdrawn => "Withdrawn",
            Self::Closed => "Closed",
        }
    }

    fn includes(self, load: &LoadBoardLoad) -> bool {
        let state = normalized_board_state(load.stloads_state.as_deref(), &load.status);
        match self {
            Self::All => true,
            Self::NeedsAction => load_board_needs_action(load),
            Self::Reconciliation => load_board_reconciliation_task_for_load(load, &[]).is_some(),
            Self::PostingQueue => load_board_in_posting_queue(load),
            Self::SyncErrors => load_board_has_sync_error(load),
            Self::WebhookEvents => false,
            Self::Queued => state == "queued",
            Self::Posted => state == "posted",
            Self::Booked => state == "booked",
            Self::Failed => state == "failed",
            Self::Withdrawn => state == "withdrawn",
            Self::Closed => state == "closed",
        }
    }
}

#[component]
pub fn LoadBoardsPage() -> impl IntoView {
    let navigate = use_navigate();
    let new_load_navigate = navigate.clone();
    let initial_url_state = load_board_read_url_state();
    let loads = create_rw_signal(Vec::<LoadBoardLoad>::new());
    let webhook_events = create_rw_signal(Vec::<StloadsWebhookEvent>::new());
    let selected_events = create_rw_signal(Vec::<LoadBoardEvent>::new());
    let permissions = create_rw_signal(Vec::<String>::new());
    let selected_id = create_rw_signal(None::<String>);
    let selected_view = create_rw_signal(LoadBoardView::All);
    let default_preferences = load_board_default_preferences();
    let filters = create_rw_signal(default_preferences.filters.clone());
    let selected_saved_view = create_rw_signal(default_preferences.selected_saved_view.clone());
    let loading = create_rw_signal(true);
    let refreshing = create_rw_signal(false);
    let webhook_loading = create_rw_signal(true);
    let webhook_refreshing = create_rw_signal(false);
    let error = create_rw_signal(None::<String>);
    let webhook_error = create_rw_signal(None::<String>);
    let selected_events_error = create_rw_signal(None::<String>);
    let selected_events_loading = create_rw_signal(false);
    let action_message = create_rw_signal(None::<String>);
    let next_cursor = create_rw_signal(None::<usize>);
    let loading_more = create_rw_signal(false);
    let webhook_next_cursor = create_rw_signal(None::<usize>);
    let webhook_loading_more = create_rw_signal(false);
    let stloads_health = create_rw_signal(None::<StloadsOperationalHealthResponse>);
    let stloads_health_error = create_rw_signal(None::<String>);
    let selected_load_ids = create_rw_signal(Vec::<String>::new());
    let bulk_queueing = create_rw_signal(false);
    let bulk_withdrawing = create_rw_signal(false);
    let bulk_closing = create_rw_signal(false);
    let selected_webhook_event_ids = create_rw_signal(Vec::<String>::new());
    let bulk_retrying = create_rw_signal(false);
    let handoff_columns = create_rw_signal(default_preferences.handoff_columns);
    let webhook_columns = create_rw_signal(default_preferences.webhook_columns);
    let density = create_rw_signal(default_preferences.density);
    let inspector_width = create_rw_signal(default_preferences.inspector_width_px);
    let inspector_open = create_rw_signal(default_preferences.inspector_open);
    let preferences_key = create_rw_signal(None::<String>);
    let preferences_loaded = create_rw_signal(false);
    let refresh_tick = create_rw_signal(0usize);
    let session_checked = create_rw_signal(false);
    let read_denied = create_rw_signal(false);
    let session_company = create_rw_signal(None::<String>);
    let auth_navigate = navigate.clone();
    let session_auth_navigate = navigate.clone();

    create_effect(move |_| {
        let session_auth_navigate = session_auth_navigate.clone();
        let route_state_for_session = initial_url_state.clone();
        spawn_local(async move {
            if let Ok(response) = Request::get(LOAD_BOARDS_SESSION_ROUTE).send().await {
                if response.ok() {
                    match response.json::<LoadBoardSessionResponse>().await {
                        Ok(session) => {
                            if let Some(user) = session.user {
                                session_company.set(user.company_name.clone());
                                let storage_key = load_board_preferences_storage_key(
                                    user.email.as_deref(),
                                    user.company_name.as_deref(),
                                );
                                if let Some(preferences) = load_board_read_preferences(&storage_key)
                                {
                                    let saved_view = load_board_saved_view_by_id(
                                        &preferences.selected_saved_view,
                                    );
                                    selected_view.set(saved_view.view);
                                    selected_saved_view.set(preferences.selected_saved_view);
                                    filters.set(preferences.filters);
                                    density.set(preferences.density);
                                    handoff_columns.set(preferences.handoff_columns);
                                    webhook_columns.set(preferences.webhook_columns);
                                    inspector_width.set(preferences.inspector_width_px);
                                    inspector_open.set(preferences.inspector_open);
                                }
                                if let Some(route_state) = route_state_for_session {
                                    let saved_view = load_board_saved_view_by_id(
                                        &route_state.selected_saved_view,
                                    );
                                    selected_view.set(saved_view.view);
                                    selected_saved_view.set(route_state.selected_saved_view);
                                    selected_id.set(route_state.selected_id);
                                    filters.set(route_state.filters);
                                    next_cursor.set(route_state.cursor);
                                    webhook_next_cursor.set(route_state.webhook_cursor);
                                    inspector_open.set(route_state.inspector_open);
                                }
                                preferences_key.set(Some(storage_key));
                                preferences_loaded.set(true);
                                let user_permissions = user.permissions;
                                read_denied
                                    .set(!load_board_can_read_board_state(&user_permissions));
                                permissions.set(user_permissions);
                                session_checked.set(true);
                            } else {
                                read_denied.set(true);
                                session_checked.set(true);
                            }
                        }
                        Err(_) => {
                            read_denied.set(true);
                            session_checked.set(true);
                        }
                    }
                } else if response.status() == 401 || response.status() == 403 {
                    session_auth_navigate("/login", Default::default());
                } else {
                    read_denied.set(true);
                    session_checked.set(true);
                }
            } else {
                read_denied.set(true);
                session_checked.set(true);
            }
        });
    });

    create_effect(move |_| {
        if !preferences_loaded.get() {
            return;
        }
        let Some(key) = preferences_key.get() else {
            return;
        };
        let preferences = LoadBoardPreferences {
            selected_saved_view: selected_saved_view.get(),
            filters: filters.get(),
            density: density.get(),
            handoff_columns: handoff_columns.get(),
            webhook_columns: webhook_columns.get(),
            inspector_width_px: load_board_normalize_inspector_width(inspector_width.get()),
            inspector_open: inspector_open.get(),
        };
        load_board_write_preferences(&key, &preferences);
    });

    create_effect(move |_| {
        if !preferences_loaded.get() {
            return;
        }
        let state = LoadBoardUrlState {
            selected_saved_view: selected_saved_view.get(),
            selected_id: selected_id.get(),
            filters: filters.get(),
            cursor: next_cursor.get(),
            webhook_cursor: webhook_next_cursor.get(),
            inspector_open: inspector_open.get(),
        };
        load_board_write_url_state(&state);
    });

    create_effect(move |_| {
        if !session_checked.get() {
            return;
        }
        refresh_tick.get();
        if read_denied.get() {
            loading.set(false);
            error.set(Some(
                load_board_error_state_for_status(403, LoadBoardErrorSurface::BoardRead)
                    .label
                    .to_string(),
            ));
            return;
        }
        let has_existing_loads = !loads.get_untracked().is_empty();
        let refresh_failure_policy = load_board_refresh_failure_policy(
            loads.get_untracked().len(),
            selected_id.get_untracked().is_some(),
            selected_events.get_untracked().len(),
        );
        loading.set(!has_existing_loads);
        refreshing.set(has_existing_loads);
        error.set(None);
        let auth_navigate = auth_navigate.clone();
        let company_name = session_company.get_untracked();
        spawn_local(async move {
            match Request::get(&load_board_loads_page_route(None))
                .send()
                .await
            {
                Ok(response) if response.ok() => {
                    match response.json::<LoadBoardListResponse>().await {
                        Ok(mut payload) => {
                            payload.loads = load_board_filter_loads_for_company(
                                payload.loads,
                                company_name.as_deref(),
                            );
                            selected_id.update(|current| {
                                if current.as_ref().is_some_and(|id| {
                                    payload.loads.iter().any(|load| &load.id == id)
                                }) {
                                    return;
                                }
                                *current = payload.loads.first().map(|load| load.id.clone());
                            });
                            next_cursor.set(payload.next_cursor);
                            loads.set(payload.loads);
                            selected_load_ids.set(Vec::new());
                        }
                        Err(_) => error.set(Some(refresh_failure_policy.banner_label.to_string())),
                    }
                }
                Ok(response) => {
                    if response.status() == 401 || response.status() == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        error.set(Some(load_board_error_message_for_status(
                            response.status(),
                            LoadBoardErrorSurface::BoardRead,
                        )));
                    }
                }
                Err(_) => error.set(Some(refresh_failure_policy.banner_label.to_string())),
            }
            loading.set(false);
            refreshing.set(false);
        });
    });

    let selected_events_auth_navigate = navigate.clone();
    create_effect(move |_| {
        if !session_checked.get() || read_denied.get() {
            return;
        }
        let selected = selected_id.get();
        selected_events.set(Vec::new());
        selected_events_error.set(None);
        selected_events_loading.set(false);
        let Some(load_id) = selected else {
            return;
        };
        selected_events_loading.set(true);
        let selected_events_auth_navigate = selected_events_auth_navigate.clone();
        let company_name = session_company.get_untracked();
        spawn_local(async move {
            let route = format!("/api/loadboard/loads/{load_id}/events?category=stloads");
            match Request::get(&route).send().await {
                Ok(response) if response.ok() => {
                    match response.json::<LoadEventsResponse>().await {
                        Ok(payload) => selected_events.set(load_board_filter_events_for_company(
                            payload.events,
                            company_name.as_deref(),
                        )),
                        Err(_) => {
                            selected_events_error.set(Some(load_board_error_message_for_status(
                                500,
                                LoadBoardErrorSurface::Inspector,
                            )))
                        }
                    }
                }
                Ok(response) => {
                    if response.status() == 401 || response.status() == 403 {
                        selected_events_auth_navigate("/login", Default::default());
                    } else {
                        selected_events_error.set(Some(load_board_error_message_for_status(
                            response.status(),
                            LoadBoardErrorSurface::Inspector,
                        )));
                    }
                }
                Err(_) => selected_events_error.set(Some(load_board_network_error_message(
                    LoadBoardErrorSurface::Inspector,
                ))),
            }
            selected_events_loading.set(false);
        });
    });

    let webhook_auth_navigate = navigate.clone();
    create_effect(move |_| {
        if !session_checked.get() {
            return;
        }
        refresh_tick.get();
        if read_denied.get() {
            webhook_loading.set(false);
            webhook_error.set(Some(
                load_board_error_state_for_status(403, LoadBoardErrorSurface::StloadsRead)
                    .label
                    .to_string(),
            ));
            return;
        }
        let has_existing_events = !webhook_events.get_untracked().is_empty();
        webhook_loading.set(!has_existing_events);
        webhook_refreshing.set(has_existing_events);
        webhook_error.set(None);
        let webhook_auth_navigate = webhook_auth_navigate.clone();
        let company_name = session_company.get_untracked();
        spawn_local(async move {
            match Request::get(&load_board_webhook_events_page_route(None))
                .send()
                .await
            {
                Ok(response) if response.ok() => {
                    match response.json::<StloadsWebhookEventsResponse>().await {
                        Ok(mut payload) => {
                            payload.events = load_board_filter_webhook_events_for_company(
                                payload.events,
                                company_name.as_deref(),
                            );
                            webhook_next_cursor.set(payload.next_cursor);
                            webhook_events.set(payload.events);
                            selected_webhook_event_ids.set(Vec::new());
                        }
                        Err(_) => webhook_error.set(Some("STLoads unavailable".to_string())),
                    }
                }
                Ok(response) => {
                    if response.status() == 401 || response.status() == 403 {
                        webhook_auth_navigate("/login", Default::default());
                    } else {
                        webhook_error.set(Some(load_board_error_message_for_status(
                            response.status(),
                            LoadBoardErrorSurface::StloadsRead,
                        )));
                    }
                }
                Err(_) => webhook_error.set(Some(load_board_network_error_message(
                    LoadBoardErrorSurface::StloadsRead,
                ))),
            }
            webhook_loading.set(false);
            webhook_refreshing.set(false);
        });
    });

    let health_auth_navigate = navigate.clone();
    create_effect(move |_| {
        if !session_checked.get() {
            return;
        }
        refresh_tick.get();
        if read_denied.get() {
            stloads_health.set(None);
            stloads_health_error.set(None);
            return;
        }
        stloads_health_error.set(None);
        let health_auth_navigate = health_auth_navigate.clone();
        spawn_local(async move {
            match Request::get(STLOADS_OPERATIONAL_HEALTH_ROUTE).send().await {
                Ok(response) if response.ok() => {
                    match response.json::<StloadsOperationalHealthResponse>().await {
                        Ok(payload) => stloads_health.set(Some(payload)),
                        Err(_) => stloads_health_error.set(Some("Health unavailable".to_string())),
                    }
                }
                Ok(response) => {
                    if response.status() == 401 || response.status() == 403 {
                        health_auth_navigate("/login", Default::default());
                    } else {
                        stloads_health_error.set(Some("Health unavailable".to_string()));
                    }
                }
                Err(_) => stloads_health_error.set(Some("Health unavailable".to_string())),
            }
        });
    });

    let visible_loads = create_memo(move |_| {
        let current = selected_view.get();
        let filters = filters.get();
        load_board_apply_filters(
            loads
                .get()
                .into_iter()
                .filter(|load| current.includes(load))
                .collect::<Vec<_>>(),
            &filters,
        )
    });
    let visible_webhook_events = create_memo(move |_| {
        let query = filters.get().search;
        webhook_events
            .get()
            .into_iter()
            .filter(|event| load_board_webhook_event_matches_search(event, &query))
            .collect::<Vec<_>>()
    });

    let selected_load = create_memo(move |_| {
        let selected = selected_id.get();
        loads
            .get()
            .into_iter()
            .find(|load| selected.as_ref().is_some_and(|id| id == &load.id))
    });

    view! {
        <section class="loadboards-page">
            <header class="loadboards-command-header">
                <div class="loadboards-command-title">
                    <p class="eyebrow">"Operations"</p>
                    <h1>"Load Boards"</h1>
                    <p class="loadboards-command-subtitle">
                        "STLoads handoffs, posting status, booking changes, and sync exceptions."
                    </p>
                </div>
                <div class="loadboards-command-state">
                    {move || {
                        let health = stloads_health.get();
                        let health_error = stloads_health_error.get();
                        let status = load_board_command_header_status(
                            health.as_ref(),
                            health_error.as_deref(),
                        );
                        let label = status.label;
                        let route = status.route;
                        let class_name = status.class_name;
                        view! {
                            <span
                                class=class_name
                                data-route=route
                                role="status"
                                aria-label=label
                            >
                                {label}
                            </span>
                        }
                    }}
                </div>
                <div class="loadboards-header-actions">
                    <button type="button" on:click=move |_| refresh_tick.update(|tick| *tick += 1)>
                        {load_board_icon_view(LoadBoardIcon::Refresh)}
                        <span>"Refresh"</span>
                    </button>
                    <button
                        class="primary-action"
                        type="button"
                        on:click=move |_| new_load_navigate("/loads/new", Default::default())
                    >
                        {load_board_icon_view(LoadBoardIcon::NewLoad)}
                        <span>"New Load"</span>
                    </button>
                </div>
            </header>

            <section class="loadboards-status-strip" aria-label="Load board status strip">
                {move || load_board_metrics(loads.get(), webhook_error.get()).into_iter().map(|metric| view! {
                    <div class=metric.class_name>
                        <span>{metric.label}</span>
                        <strong>{metric.value}</strong>
                    </div>
                }).collect_view()}
            </section>

            {move || {
                load_board_emergency_stop_banner(stloads_health.get().as_ref()).map(|banner| view! {
                    <div class=banner.class_name role="status" aria-live="polite">
                        <strong>{banner.label}</strong>
                        <span>{banner.message}</span>
                    </div>
                })
            }}

            {move || {
                load_board_provider_outage_mode(webhook_error.get().as_deref()).map(|mode| view! {
                    <div class="loadboards-alert loadboards-alert-stale" role="status" aria-live="polite" data-route=mode.route data-audit=mode.audit_event>
                        <strong>{mode.label}</strong>
                        <span>{mode.message}</span>
                    </div>
                })
            }}

            {move || load_board_degraded_state(
                loads.get().len(),
                error.get(),
                webhook_error.get(),
            ).map(|state| view! {
                <div class=state.alert_class>
                    <strong>{state.label}</strong>
                    <span>{state.message}</span>
                </div>
            })}
            {move || {
                if load_board_degraded_state(loads.get().len(), error.get(), webhook_error.get()).is_some() {
                    None
                } else {
                    error.get().map(|message| view! { <div class="loadboards-alert" role="alert">{message}</div> })
                }
            }}
            <div class="sr-only" role="status" aria-live="polite" aria-atomic="true">
                {move || {
                    let selected_label = selected_load.get().map(|load| load.load_number);
                    let action = action_message.get();
                    let count = if selected_view.get() == LoadBoardView::WebhookEvents {
                        visible_webhook_events.get().len()
                    } else {
                        visible_loads.get().len()
                    };
                    load_board_status_announcement(
                        selected_view.get().label(),
                        count,
                        selected_label.as_deref(),
                        action.as_deref(),
                    )
                }}
            </div>
            <div class="sr-only" role="alert" aria-live="assertive" aria-atomic="true">
                {move || {
                    let board = error.get();
                    let webhook = webhook_error.get();
                    let inspector = selected_events_error.get();
                    load_board_error_announcement(
                        board.as_deref(),
                        webhook.as_deref(),
                        inspector.as_deref(),
                    )
                }}
            </div>

            <section
                class=move || load_board_layout_class(inspector_open.get())
                style=move || load_board_layout_style(inspector_width.get())
            >
                <section class="loadboards-panel">
                    <nav class="loadboards-tabs" aria-label="Load board views">
                        {load_board_primary_queue_views().into_iter().map(|saved_view| {
                            let view_id = saved_view.view;
                            let saved_id = saved_view.id.to_string();
                            let saved_id_for_class = saved_id.clone();
                            let saved_id_for_pressed = saved_id.clone();
                            let saved_view_for_click = saved_view.clone();
                            let count = if view_id == LoadBoardView::WebhookEvents {
                                webhook_events.get().len()
                            } else {
                                loads.get().iter().filter(|load| view_id.includes(load)).count()
                            };
                            view! {
                                <button
                                    type="button"
                                    class:active=move || selected_saved_view.get() == saved_id_for_class
                                    aria-pressed=move || (selected_saved_view.get() == saved_id_for_pressed).to_string()
                                    on:click=move |_| {
                                        selected_view.set(saved_view_for_click.view);
                                        filters.set(saved_view_for_click.filters.clone());
                                        selected_saved_view.set(saved_id.clone());
                                    }
                                >
                                    <span>{saved_view.label}</span>
                                    <strong>{count}</strong>
                                </button>
                            }
                        }).collect_view()}
                    </nav>

                    <div class="loadboards-panel-header">
                        <h2>{move || selected_view.get().label()}</h2>
                        <div class="loadboards-panel-status">
                            <span>{move || if selected_view.get() == LoadBoardView::WebhookEvents {
                                load_board_webhook_page_state(webhook_loading.get(), webhook_refreshing.get(), visible_webhook_events.get().len(), webhook_next_cursor.get())
                            } else {
                                load_board_page_state(loading.get(), refreshing.get(), visible_loads.get().len(), next_cursor.get())
                            }}</span>
                            <details class="loadboards-secondary-tools">
                                <summary>"View options"</summary>
                                <div>
                                    <button
                                        type="button"
                                        class="loadboards-panel-toggle"
                                        aria-pressed=move || inspector_open.get().to_string()
                                        on:click=move |_| inspector_open.update(|open| *open = !*open)
                                    >
                                        {load_board_icon_view(LoadBoardIcon::Inspector)}
                                        <span>{move || if inspector_open.get() { "Hide Inspector" } else { "Show Inspector" }}</span>
                                    </button>
                                    <button
                                        type="button"
                                        class="loadboards-panel-toggle"
                                        on:click=move |_| {
                                            let reset = load_board_reset_preferences();
                                            selected_saved_view.set(reset.selected_saved_view);
                                            selected_view.set(LoadBoardView::All);
                                            filters.set(reset.filters);
                                            density.set(reset.density);
                                            handoff_columns.set(reset.handoff_columns);
                                            webhook_columns.set(reset.webhook_columns);
                                            inspector_width.set(reset.inspector_width_px);
                                            inspector_open.set(reset.inspector_open);
                                            action_message.set(Some("Preferences reset".to_string()));
                                        }
                                    >
                                        {load_board_icon_view(LoadBoardIcon::Reset)}
                                        <span>"Reset"</span>
                                    </button>
                                </div>
                            </details>
                        </div>
                    </div>
                    {load_board_search_bar(filters)}

                    {move || if selected_view.get() == LoadBoardView::WebhookEvents {
                        view! { <></> }.into_view()
                    } else {
                        load_board_filter_bar(filters, selected_saved_view, selected_view)
                    }}

                    {move || if selected_view.get() == LoadBoardView::WebhookEvents {
                        view! {
                            {load_board_density_controls(density)}
                            {load_board_column_controls(
                                "Webhook columns",
                                webhook_columns,
                            )}
                            {load_board_bulk_retry_controls(
                                visible_webhook_events.get(),
                                selected_webhook_event_ids,
                                bulk_retrying,
                                permissions.get(),
                                action_message,
                                refresh_tick,
                            )}
                            {load_board_webhook_events_table(
                                webhook_loading.get(),
                                visible_webhook_events.get(),
                                webhook_events.get().len(),
                                filters.get().search,
                                webhook_error.get(),
                                permissions.get(),
                                action_message,
                                refresh_tick,
                                selected_webhook_event_ids,
                                webhook_columns.get(),
                                density.get(),
                            )}
                            {load_board_webhook_load_more_controls(
                                webhook_loading_more,
                                webhook_next_cursor,
                                webhook_events,
                                session_company,
                            )}
                        }.into_view()
                    } else {
                        view! {
                            {load_board_density_controls(density)}
                            {load_board_column_controls(
                                if selected_view.get() == LoadBoardView::SyncErrors { "Sync error columns" } else { "Handoff columns" },
                                handoff_columns,
                            )}
                            {load_board_bulk_queue_controls(
                                visible_loads.get(),
                                selected_load_ids,
                                bulk_queueing,
                                permissions.get(),
                                action_message,
                                refresh_tick,
                            )}
                            {load_board_bulk_withdraw_controls(
                                visible_loads.get(),
                                selected_load_ids,
                                bulk_withdrawing,
                                permissions.get(),
                                action_message,
                                refresh_tick,
                            )}
                            {load_board_bulk_close_controls(
                                visible_loads.get(),
                                selected_load_ids,
                                bulk_closing,
                                permissions.get(),
                                action_message,
                                refresh_tick,
                            )}
                            <div class=move || load_board_table_shell_class(
                                loads.get().len(),
                                error.get(),
                                webhook_error.get(),
                            )>
                                <table class=move || load_board_table_class(false, density.get())>
                                    <caption class="sr-only">"Load board handoffs table"</caption>
                                    <thead>
                                        <tr>
                                            {load_board_header_cell(&handoff_columns.get(), LoadBoardColumnId::Select, "Select")}
                                            {load_board_header_cell(&handoff_columns.get(), LoadBoardColumnId::Load, "Load")}
                                            {load_board_header_cell(&handoff_columns.get(), LoadBoardColumnId::Status, "Status")}
                                            {load_board_header_cell(&handoff_columns.get(), LoadBoardColumnId::Customer, "Customer")}
                                            {load_board_header_cell(&handoff_columns.get(), LoadBoardColumnId::Lane, "Lane")}
                                            {load_board_header_cell(&handoff_columns.get(), LoadBoardColumnId::Schedule, "Schedule")}
                                            {load_board_header_cell(&handoff_columns.get(), LoadBoardColumnId::Equipment, "Equipment")}
                                            {load_board_header_cell(&handoff_columns.get(), LoadBoardColumnId::Carrier, "Carrier")}
                                            {load_board_header_cell(&handoff_columns.get(), LoadBoardColumnId::Rate, "Rate")}
                                            {load_board_header_cell(&handoff_columns.get(), LoadBoardColumnId::BoardAction, "Board Action")}
                                            {load_board_header_cell(&handoff_columns.get(), LoadBoardColumnId::TriggeredBy, "Triggered By")}
                                            {load_board_header_cell(&handoff_columns.get(), LoadBoardColumnId::Result, "Result")}
                                            {load_board_header_cell(&handoff_columns.get(), LoadBoardColumnId::LastSync, "Last Sync")}
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {move || load_board_rows(
                                            loading.get(),
                                            visible_loads.get(),
                                            selected_view.get(),
                                            loads.get().iter().filter(|load| selected_view.get().includes(load)).count(),
                                            filters.get(),
                                            selected_id.get(),
                                            selected_id,
                                            selected_load_ids,
                                            permissions.get(),
                                            handoff_columns.get(),
                                            refresh_tick,
                                        )}
                                    </tbody>
                                </table>
                            </div>
                            {load_board_load_more_controls(
                                loading_more,
                                next_cursor,
                                loads,
                                session_company,
                            )}
                            <div class="loadboards-table-secondary-actions">
                                {load_board_bulk_export_controls(
                                    visible_loads.get(),
                                    filters.get(),
                                    selected_view.get(),
                                    permissions.get(),
                                    loading.get() || refreshing.get(),
                                )}
                            </div>
                        }.into_view()
                    }}
                </section>

                <aside class="loadboards-inspector" aria-label="Load board inspector">
                    <details class="loadboards-inspector-secondary-tools">
                        <summary>"Inspector width"</summary>
                        <div class="loadboards-inspector-preferences" aria-label="Inspector width">
                            <button
                                type="button"
                                class:active=move || inspector_width.get() == LOAD_BOARD_INSPECTOR_WIDTH_MIN
                                on:click=move |_| inspector_width.set(LOAD_BOARD_INSPECTOR_WIDTH_MIN)
                            >"Narrow"</button>
                            <button
                                type="button"
                                class:active=move || inspector_width.get() == LOAD_BOARD_INSPECTOR_WIDTH_DEFAULT
                                on:click=move |_| inspector_width.set(LOAD_BOARD_INSPECTOR_WIDTH_DEFAULT)
                            >"Standard"</button>
                            <button
                                type="button"
                                class:active=move || inspector_width.get() == LOAD_BOARD_INSPECTOR_WIDTH_MAX
                                on:click=move |_| inspector_width.set(LOAD_BOARD_INSPECTOR_WIDTH_MAX)
                            >"Wide"</button>
                        </div>
                    </details>
                    {move || load_board_inspector(
                        selected_load.get(),
                        selected_view.get(),
                        if selected_view.get() == LoadBoardView::WebhookEvents {
                            visible_webhook_events.get().len()
                        } else {
                            visible_loads.get().len()
                        },
                        load_board_command_header_status(
                            stloads_health.get().as_ref(),
                            stloads_health_error.get().as_deref(),
                        )
                        .label
                        .to_string(),
                        selected_events.get(),
                        selected_events_loading.get(),
                        selected_events_error.get(),
                        permissions.get(),
                        action_message,
                        refresh_tick,
                        loads,
                    )}
                </aside>
            </section>

            <details id="loadboards-sync-details" class="loadboards-sync-details">
                <summary class="loadboards-sync-details-summary">
                    <span>"Sync details"</span>
                    <strong>"STLoads diagnostics"</strong>
                </summary>
                <div class="loadboards-sync-details-body">
                    <section class="loadboards-health-strip" aria-label="STLoads operational health">
                        {move || load_board_operational_health_indicators(
                            &loads.get(),
                            &webhook_events.get(),
                            webhook_error.get(),
                            error.get(),
                        ).into_iter().map(|indicator| view! {
                            <div class=indicator.class_name>
                                <span>{indicator.label}</span>
                                <strong>{indicator.value}</strong>
                            </div>
                        }).collect_view()}
                    </section>
                </div>
            </details>
        </section>
    }
}

#[component]
pub fn LoadBoardDetailPage() -> impl IntoView {
    let navigate = use_navigate();
    let params = use_params_map();
    let post_id = create_memo(move |_| {
        params
            .get()
            .get("post_id")
            .cloned()
            .unwrap_or_else(|| "Unknown".to_string())
    });

    view! {
        <section class="loadboards-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"STLoads"</p>
                    <h1>{move || format!("Load Board {}", post_id.get())}</h1>
                </div>
                <button type="button" on:click=move |_| navigate("/load-boards", Default::default())>"Back"</button>
            </header>
            <section class="loadboards-panel">
                <div class="loadboards-empty-state">
                    <strong>"Open from the Load Boards table"</strong>
                    <span>"The board inspector shows the current Saber and STLoads state for selected records."</span>
                </div>
            </section>
        </section>
    }
}

fn load_board_rows(
    loading: bool,
    rows: Vec<LoadBoardLoad>,
    view: LoadBoardView,
    source_count: usize,
    filters: LoadBoardFilters,
    selected_id: Option<String>,
    selected_id_signal: RwSignal<Option<String>>,
    selected_load_ids: RwSignal<Vec<String>>,
    permissions: Vec<String>,
    columns: Vec<LoadBoardColumnPreference>,
    refresh_tick: RwSignal<usize>,
) -> View {
    let colspan = load_board_visible_column_count(&columns).to_string();
    if loading {
        return view! {
            <tr>
                <td colspan=colspan class="loadboards-table-state">"Loading"</td>
            </tr>
        }
        .into_view();
    }

    if rows.is_empty() {
        let empty_state = load_board_empty_state(view, source_count, &filters);
        return view! {
            <tr>
                <td colspan=colspan class="loadboards-table-state">
                    <div class="loadboards-empty-state">
                        <strong>{empty_state.title}</strong>
                        <span>{empty_state.message}</span>
                        <div class="loadboards-empty-actions">
                            <button type="button" on:click=move |_| refresh_tick.update(|tick| *tick += 1)>
                                {load_board_icon_view(LoadBoardIcon::Refresh)}
                                <span>"Refresh"</span>
                            </button>
                            <a href="#loadboards-sync-details">"View sync details"</a>
                        </div>
                    </div>
                </td>
            </tr>
        }
        .into_view();
    }

    let keyboard_rows = rows.clone();
    let show_select = load_board_column_visible(&columns, LoadBoardColumnId::Select);
    let show_load = load_board_column_visible(&columns, LoadBoardColumnId::Load);
    let show_status = load_board_column_visible(&columns, LoadBoardColumnId::Status);
    let show_customer = load_board_column_visible(&columns, LoadBoardColumnId::Customer);
    let show_lane = load_board_column_visible(&columns, LoadBoardColumnId::Lane);
    let show_schedule = load_board_column_visible(&columns, LoadBoardColumnId::Schedule);
    let show_equipment = load_board_column_visible(&columns, LoadBoardColumnId::Equipment);
    let show_carrier = load_board_column_visible(&columns, LoadBoardColumnId::Carrier);
    let show_rate = load_board_column_visible(&columns, LoadBoardColumnId::Rate);
    let show_board_action = load_board_column_visible(&columns, LoadBoardColumnId::BoardAction);
    let show_triggered_by = load_board_column_visible(&columns, LoadBoardColumnId::TriggeredBy);
    let show_result = load_board_column_visible(&columns, LoadBoardColumnId::Result);
    let show_last_sync = load_board_column_visible(&columns, LoadBoardColumnId::LastSync);
    rows.into_iter()
        .map(|load| {
            let row_id = load.id.clone();
            let row_key_id = load.id.clone();
            let row_key_rows = keyboard_rows.clone();
            let row_key_selected_id_signal = selected_id_signal;
            let row_key_selected_load_ids = selected_load_ids;
            let selected = selected_id.as_ref().is_some_and(|id| id == &load.id);
            let can_select =
                load_board_can_push_to_stloads(&load, &permissions)
                    || load_board_can_withdraw_from_stloads(&load, &permissions);
            let can_key_select = can_select;
            let rate_label = rate_visibility_label_for_permissions(load.rate.as_deref(), &permissions);
            let checkbox_checked_id = load.id.clone();
            let checkbox_change_id = load.id.clone();
            view! {
                <tr
                    class=load_board_row_class(&load, selected)
                    tabindex="0"
                    aria-selected=load_board_row_aria_selected(selected)
                    on:click=move |_| selected_id_signal.set(Some(row_id.clone()))
                    on:keydown=move |event: KeyboardEvent| {
                        let key = event.key();
                        if load_board_keyboard_selects_row(&key) {
                            event.prevent_default();
                            row_key_selected_id_signal.set(load_board_keyboard_target_load_id(
                                &row_key_rows,
                                Some(&row_key_id),
                                &key,
                            ));
                        } else if key == " " && can_key_select {
                            event.prevent_default();
                            row_key_selected_load_ids.update(|ids| {
                                let selected = !ids.iter().any(|id| id == &row_key_id);
                                toggle_load_board_selected_id(ids, &row_key_id, selected);
                            });
                        }
                    }
                >
                    {if show_select { view! {
                        <td class="loadboards-select-cell" on:click=|event| event.stop_propagation()>
                            <input
                                type="checkbox"
                                aria-label=format!("Select {} for bulk action", load.load_number)
                                disabled=!can_select
                                prop:checked=move || selected_load_ids.get().iter().any(|id| id == &checkbox_checked_id)
                                on:change=move |change_event| {
                                    let checked = event_target_checked(&change_event);
                                    selected_load_ids.update(|ids| {
                                        toggle_load_board_selected_id(ids, &checkbox_change_id, checked);
                                    });
                                }
                            />
                        </td>
                    }.into_view() } else { view! {}.into_view() }}
                    {if show_load { view! { <td><a href=format!("/loads/{}", load.id.clone())>{load.load_number.clone()}</a></td> }.into_view() } else { view! {}.into_view() }}
                    {if show_status { view! { <td><span class=load_board_status_class(&load)>{load_board_status_label(&load)}</span></td> }.into_view() } else { view! {}.into_view() }}
                    {if show_customer { view! { <td>{display_value(load.customer.as_deref())}</td> }.into_view() } else { view! {}.into_view() }}
                    {if show_lane { view! { <td>{format!("{} -> {}", display_value(load.origin.as_deref()), display_value(load.destination.as_deref()))}</td> }.into_view() } else { view! {}.into_view() }}
                    {if show_schedule { view! { <td>{load_board_schedule(&load)}</td> }.into_view() } else { view! {}.into_view() }}
                    {if show_equipment { view! { <td>{display_value(load.equipment_requirements.as_deref())}</td> }.into_view() } else { view! {}.into_view() }}
                    {if show_carrier { view! { <td>{display_value(load.carrier.as_deref())}</td> }.into_view() } else { view! {}.into_view() }}
                    {if show_rate { view! { <td>{rate_label}</td> }.into_view() } else { view! {}.into_view() }}
                    {if show_board_action { view! { <td>{load_board_action_state(&load)}</td> }.into_view() } else { view! {}.into_view() }}
                    {if show_triggered_by { view! { <td>{display_value(load.owner.as_deref())}</td> }.into_view() } else { view! {}.into_view() }}
                    {if show_result { view! { <td>{load_board_result_message(&load)}</td> }.into_view() } else { view! {}.into_view() }}
                    {if show_last_sync { view! { <td class="loadboards-freshness-cell"><span class=load_board_freshness_badge_class(&load)>{load_board_freshness_display_label(&load)}</span><small>{compact_timestamp(&load.updated_at)}</small></td> }.into_view() } else { view! {}.into_view() }}
                </tr>
            }
        })
        .collect_view()
        .into_view()
}

fn load_board_load_more_controls(
    loading_more: RwSignal<bool>,
    next_cursor: RwSignal<Option<usize>>,
    loads: RwSignal<Vec<LoadBoardLoad>>,
    session_company: RwSignal<Option<String>>,
) -> View {
    view! {
        <div class="loadboards-pagination">
            <button
                type="button"
                disabled=move || loading_more.get() || next_cursor.get().is_none()
                on:click=move |_| {
                    let Some(cursor) = next_cursor.get_untracked() else {
                        return;
                    };
                    let company_name = session_company.get_untracked();
                    loading_more.set(true);
                    spawn_local(async move {
                        match Request::get(&load_board_loads_page_route(Some(cursor))).send().await {
                            Ok(response) if response.ok() => {
                                match response.json::<LoadBoardListResponse>().await {
                                    Ok(mut payload) => {
                                        payload.loads = load_board_filter_loads_for_company(
                                            payload.loads,
                                            company_name.as_deref(),
                                        );
                                        next_cursor.set(payload.next_cursor);
                                        loads.update(|current| {
                                            *current = merge_load_board_pages(
                                                std::mem::take(current),
                                                payload.loads,
                                            );
                                        });
                                    }
                                    Err(_) => {}
                                }
                            }
                            _ => {}
                        }
                        loading_more.set(false);
                    });
                }
            >{move || load_board_pagination_button_label(loading_more.get(), next_cursor.get())}</button>
        </div>
    }
    .into_view()
}

fn load_board_filter_bar(
    filters: RwSignal<LoadBoardFilters>,
    selected_saved_view: RwSignal<String>,
    selected_view: RwSignal<LoadBoardView>,
) -> View {
    view! {
        <section class="loadboards-filter-shell" aria-label="Load board filters">
            <div class="loadboards-filter-bar">
                <select
                    class="loadboards-secondary-view-filter"
                    aria-label="Secondary load board view"
                    prop:value=move || {
                        let current = selected_saved_view.get();
                        if load_board_secondary_saved_views()
                            .iter()
                            .any(|view| view.id == current)
                        {
                            current
                        } else {
                            String::new()
                        }
                    }
                    on:change=move |event| {
                        let saved_id = event_target_value(&event);
                        if saved_id.is_empty() {
                            return;
                        }
                        let saved_view = load_board_saved_view_by_id(&saved_id);
                        selected_view.set(saved_view.view);
                        filters.set(saved_view.filters);
                        selected_saved_view.set(saved_id);
                    }
                >
                    <option value="">"More views"</option>
                    {load_board_secondary_saved_views().into_iter().map(|saved_view| view! {
                        <option value=saved_view.id>{saved_view.label}</option>
                    }).collect_view()}
                </select>
                <select
                    aria-label="Board status"
                    prop:value=move || filters.get().board_status
                    on:change=move |event| filters.update(|next| next.board_status = event_target_value(&event))
                >
                    <option value="">"Any status"</option>
                    <option value="Ready to post">"Ready to post"</option>
                    <option value="Waiting for STLoads">"Waiting for STLoads"</option>
                    <option value="Posted">"Posted"</option>
                    <option value="Booked on STLoads">"Booked on STLoads"</option>
                    <option value="Push failed">"Push failed"</option>
                    <option value="Withdrawn">"Withdrawn"</option>
                    <option value="Closed">"Closed"</option>
                </select>
                <input
                    type="search"
                    aria-label="Customer"
                    placeholder="Customer"
                    prop:value=move || filters.get().customer
                    on:input=move |event| filters.update(|next| next.customer = event_target_value(&event))
                />
                <input
                    type="search"
                    aria-label="Lane"
                    placeholder="Lane"
                    prop:value=move || filters.get().lane
                    on:input=move |event| filters.update(|next| next.lane = event_target_value(&event))
                />
                <input
                    type="search"
                    aria-label="Equipment"
                    placeholder="Equipment"
                    prop:value=move || filters.get().equipment
                    on:input=move |event| filters.update(|next| next.equipment = event_target_value(&event))
                />
                <input
                    type="search"
                    aria-label="Posted by"
                    placeholder="Posted by"
                    prop:value=move || filters.get().posted_by
                    on:input=move |event| filters.update(|next| next.posted_by = event_target_value(&event))
                />
                <select
                    aria-label="Failure type"
                    prop:value=move || filters.get().failure_type
                    on:change=move |event| filters.update(|next| next.failure_type = event_target_value(&event))
                >
                    <option value="">"Any failure"</option>
                    <option value="webhook">"Webhook"</option>
                    <option value="reject">"Rejected"</option>
                    <option value="duplicate">"Duplicate"</option>
                    <option value="credential">"Credential"</option>
                    <option value="timeout">"Timeout"</option>
                    <option value="validation">"Validation"</option>
                </select>
                <input
                    type="date"
                    aria-label="Date from"
                    prop:value=move || filters.get().date_from
                    on:input=move |event| filters.update(|next| next.date_from = event_target_value(&event))
                />
                <input
                    type="date"
                    aria-label="Date to"
                    prop:value=move || filters.get().date_to
                    on:input=move |event| filters.update(|next| next.date_to = event_target_value(&event))
                />
                <select
                    aria-label="Sort load boards"
                    prop:value=move || filters.get().sort
                    on:change=move |event| filters.update(|next| next.sort = event_target_value(&event))
                >
                    <option value="">"Current order"</option>
                    <option value="updated_desc">"Updated newest"</option>
                    <option value="updated_asc">"Updated oldest"</option>
                    <option value="posted_desc">"Posted newest"</option>
                    <option value="status_asc">"Status A-Z"</option>
                    <option value="customer_asc">"Customer A-Z"</option>
                    <option value="origin_asc">"Origin A-Z"</option>
                    <option value="destination_asc">"Destination A-Z"</option>
                    <option value="equipment_asc">"Equipment A-Z"</option>
                    <option value="failures_desc">"Most failures"</option>
                    <option value="retries_desc">"Most retries"</option>
                </select>
                <div class="loadboards-filter-flags">
                    {load_board_filter_checkbox(filters, "Needs action", |flags| &mut flags.needs_action)}
                    {load_board_filter_checkbox(filters, "Booked", |flags| &mut flags.booked)}
                    {load_board_filter_checkbox(filters, "Not synced", |flags| &mut flags.not_synced)}
                    {load_board_filter_checkbox(filters, "Rate missing", |flags| &mut flags.rate_missing)}
                    {load_board_filter_checkbox(filters, "Docs missing", |flags| &mut flags.documents_missing)}
                </div>
                <button
                    type="button"
                    class="loadboards-clear-filters"
                    disabled=move || filters.get() == LoadBoardFilters::default()
                    on:click=move |_| {
                        let current_view = selected_saved_view.get_untracked();
                        let (next_filters, next_view) =
                            load_board_clear_all_filters_preserving_saved_view(
                                filters.get_untracked(),
                                current_view,
                            );
                        filters.set(next_filters);
                        selected_saved_view.set(next_view);
                    }
                >
                    {load_board_icon_view(LoadBoardIcon::Filter)}
                    <span>"Clear All"</span>
                </button>
            </div>
            {load_board_filter_chip_bar(filters)}
        </section>
    }
    .into_view()
}

fn load_board_search_bar(filters: RwSignal<LoadBoardFilters>) -> View {
    view! {
        <section class="loadboards-search-bar" aria-label="Load board search">
            <input
                type="search"
                aria-label="Search load boards"
                placeholder="Search load, customer, lane, equipment, STLoads record, operator, failure"
                prop:value=move || filters.get().search
                on:input=move |event| filters.update(|next| next.search = event_target_value(&event))
            />
        </section>
    }
    .into_view()
}

fn load_board_filter_chip_bar(filters: RwSignal<LoadBoardFilters>) -> View {
    view! {
        {move || {
            let chips = load_board_filter_chips(&filters.get());
            if chips.is_empty() {
                view! { <></> }.into_view()
            } else {
                view! {
                    <div class="loadboards-filter-chips" aria-label="Active filters">
                        {chips.into_iter().map(|chip| {
                            let chip_id = chip.id;
                            view! {
                                <button
                                    type="button"
                                    class="loadboards-filter-chip"
                                    aria-label=format!("Clear {} filter", chip.label)
                                    on:click=move |_| {
                                        filters.update(|next| {
                                            load_board_clear_filter_chip(next, chip_id);
                                        });
                                    }
                                >
                                    <span>{chip.label}</span>
                                    <strong>{chip.value}</strong>
                                    <em aria-hidden="true">"x"</em>
                                </button>
                            }
                        }).collect_view()}
                    </div>
                }.into_view()
            }
        }}
    }
    .into_view()
}

fn builtin_load_board_saved_views() -> Vec<LoadBoardSavedView> {
    vec![
        load_board_saved_view("all-handoffs", "All Handoffs", LoadBoardView::All, ""),
        load_board_saved_view(
            "needs-action",
            "Needs Action",
            LoadBoardView::NeedsAction,
            "",
        ),
        load_board_saved_view(
            "reconciliation",
            "Reconciliation",
            LoadBoardView::Reconciliation,
            "",
        ),
        load_board_saved_view("failed-sync", "Failed Sync", LoadBoardView::SyncErrors, ""),
        load_board_saved_view(
            "queued",
            "Queued",
            LoadBoardView::Queued,
            "Waiting for STLoads",
        ),
        load_board_saved_view("posted", "Posted", LoadBoardView::Posted, "Posted"),
        load_board_saved_view(
            "booked",
            "Booked",
            LoadBoardView::Booked,
            "Booked on STLoads",
        ),
        load_board_saved_view("failed", "Failed", LoadBoardView::Failed, "Push failed"),
        load_board_saved_view(
            "withdrawn",
            "Withdrawn",
            LoadBoardView::Withdrawn,
            "Withdrawn",
        ),
        load_board_saved_view("closed", "Closed", LoadBoardView::Closed, "Closed"),
        load_board_saved_view(
            "webhook-issues",
            "Webhook Issues",
            LoadBoardView::WebhookEvents,
            "",
        ),
    ]
}

fn load_board_primary_queue_views() -> Vec<LoadBoardSavedView> {
    builtin_load_board_saved_views()
        .into_iter()
        .filter(|view| {
            matches!(
                view.id,
                "all-handoffs" | "needs-action" | "failed-sync" | "queued" | "posted"
            )
        })
        .collect()
}

fn load_board_secondary_saved_views() -> Vec<LoadBoardSavedView> {
    builtin_load_board_saved_views()
        .into_iter()
        .filter(|view| {
            matches!(
                view.id,
                "reconciliation" | "booked" | "failed" | "withdrawn" | "closed" | "webhook-issues"
            )
        })
        .collect()
}

fn load_board_saved_view(
    id: &'static str,
    label: &'static str,
    view: LoadBoardView,
    board_status: &'static str,
) -> LoadBoardSavedView {
    LoadBoardSavedView {
        id,
        label,
        view,
        filters: LoadBoardFilters {
            board_status: board_status.to_string(),
            ..LoadBoardFilters::default()
        },
    }
}

fn load_board_saved_view_by_id(id: &str) -> LoadBoardSavedView {
    builtin_load_board_saved_views()
        .into_iter()
        .find(|view| view.id == id)
        .unwrap_or_else(|| builtin_load_board_saved_views().remove(0))
}

fn load_board_saved_view_route_contract(_view: &LoadBoardSavedView) -> &'static str {
    "GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc"
}

fn load_board_filter_checkbox(
    filters: RwSignal<LoadBoardFilters>,
    label: &'static str,
    field: fn(&mut LoadBoardFilterFlags) -> &mut bool,
) -> View {
    view! {
        <label class="loadboards-filter-check">
            <input
                type="checkbox"
                prop:checked=move || {
                    let mut flags = filters.get().flags;
                    *field(&mut flags)
                }
                on:change=move |event| {
                    let checked = event_target_checked(&event);
                    filters.update(|next| *field(&mut next.flags) = checked);
                }
            />
            <span>{label}</span>
        </label>
    }
    .into_view()
}

fn load_board_bulk_export_controls(
    rows: Vec<LoadBoardLoad>,
    filters: LoadBoardFilters,
    view: LoadBoardView,
    permissions: Vec<String>,
    loading: bool,
) -> View {
    let export = load_board_bulk_export(&rows, &filters, view, &permissions, loading);
    view! {
        <div class="loadboards-bulk-bar loadboards-export-secondary">
            <div>
                <strong>"Export"</strong>
                <span>{load_board_bulk_export_summary(&export)}</span>
            </div>
            <a
                class="loadboards-bulk-link"
                class:disabled-action=!export.enabled
                aria-disabled=(!export.enabled).to_string()
                href=if export.enabled { export.url.clone() } else { "#".to_string() }
                target="_blank"
                rel="noreferrer"
                title=export.reason
            >
                {load_board_icon_view(LoadBoardIcon::Export)}
                <span>"Export filtered"</span>
            </a>
        </div>
    }
    .into_view()
}

fn load_board_bulk_queue_controls(
    rows: Vec<LoadBoardLoad>,
    selected_ids: RwSignal<Vec<String>>,
    queueing: RwSignal<bool>,
    permissions: Vec<String>,
    action_message: RwSignal<Option<String>>,
    refresh_tick: RwSignal<usize>,
) -> View {
    let rows_for_click = rows.clone();
    let rows_for_summary = rows.clone();
    let rows_for_disabled = rows;
    let permissions_for_click = permissions.clone();
    let permissions_for_summary = permissions.clone();
    let permissions_for_disabled = permissions;
    view! {
        <div class="loadboards-bulk-bar">
            <div>
                <strong>"Bulk queue"</strong>
                <span>{move || {
                    let review = load_board_bulk_queue_review(
                        &rows_for_summary,
                        &selected_ids.get(),
                        &permissions_for_summary,
                    );
                    format!(
                        "{} selected, {} ready, {} skipped",
                        review.selected,
                        review.queueable.len(),
                        review.skipped
                    )
                }}</span>
            </div>
            <button
                type="button"
                disabled=move || {
                    queueing.get()
                        || load_board_bulk_queue_review(
                            &rows_for_disabled,
                            &selected_ids.get(),
                            &permissions_for_disabled,
                        )
                        .queueable
                        .is_empty()
                }
                on:click=move |_| {
                    let review = load_board_bulk_queue_review(
                        &rows_for_click,
                        &selected_ids.get_untracked(),
                        &permissions_for_click,
                    );
                    if queueing.get_untracked() || review.queueable.is_empty() {
                        action_message.set(Some("No loads ready to queue".to_string()));
                        return;
                    }
                    queueing.set(true);
                    action_message.set(Some("Queueing selected loads".to_string()));
                    spawn_local(async move {
                        let mut queued = 0usize;
                        let mut failed = 0usize;
                        for (index, load) in review.queueable.iter().enumerate() {
                            let route = load_board_bulk_queue_route(load);
                            let idempotency_key = load_board_bulk_queue_idempotency_key(load, index);
                            let request = Request::post(&route)
                                .header("x-sabertms-csrf", "loads.v1")
                                .header("idempotency-key", &idempotency_key)
                                .json(&serde_json::json!({
                                    "note": load_board_bulk_queue_audit_note(load)
                                }));
                            match request {
                                Ok(request) => match request.send().await {
                                    Ok(response) if response.ok() => queued += 1,
                                    _ => failed += 1,
                                },
                                Err(_) => failed += 1,
                            }
                        }
                        if queued > 0 {
                            selected_ids.set(Vec::new());
                            refresh_tick.update(|tick| *tick += 1);
                        }
                        action_message.set(Some(load_board_bulk_queue_result_message(
                            queued,
                            failed,
                            review.skipped,
                        )));
                        queueing.set(false);
                    });
                }
            >
                {load_board_icon_view(LoadBoardIcon::Queue)}
                <span>{move || load_board_bulk_queue_button_label(queueing.get())}</span>
            </button>
        </div>
    }
    .into_view()
}

fn load_board_bulk_withdraw_controls(
    rows: Vec<LoadBoardLoad>,
    selected_ids: RwSignal<Vec<String>>,
    withdrawing: RwSignal<bool>,
    permissions: Vec<String>,
    action_message: RwSignal<Option<String>>,
    refresh_tick: RwSignal<usize>,
) -> View {
    let rows_for_click = rows.clone();
    let rows_for_summary = rows.clone();
    let rows_for_disabled = rows;
    let permissions_for_click = permissions.clone();
    let permissions_for_summary = permissions.clone();
    let permissions_for_disabled = permissions;
    view! {
        <div class="loadboards-bulk-bar loadboards-bulk-bar-danger">
            <div>
                <strong>"Bulk withdraw"</strong>
                <span>{move || {
                    let review = load_board_bulk_withdraw_review(
                        &rows_for_summary,
                        &selected_ids.get(),
                        &permissions_for_summary,
                    );
                    format!(
                        "{} selected, {} eligible, {} skipped",
                        review.selected,
                        review.withdrawable.len(),
                        review.skipped
                    )
                }}</span>
            </div>
            <button
                type="button"
                disabled=move || {
                    withdrawing.get()
                        || load_board_bulk_withdraw_review(
                            &rows_for_disabled,
                            &selected_ids.get(),
                            &permissions_for_disabled,
                        )
                        .withdrawable
                        .is_empty()
                }
                on:click=move |_| {
                    let review = load_board_bulk_withdraw_review(
                        &rows_for_click,
                        &selected_ids.get_untracked(),
                        &permissions_for_click,
                    );
                    if withdrawing.get_untracked() || review.withdrawable.is_empty() {
                        action_message.set(Some("No loads ready to withdraw".to_string()));
                        return;
                    }
                    if !load_board_bulk_withdraw_confirm(review.withdrawable.len(), review.skipped) {
                        action_message.set(Some("Bulk withdraw cancelled".to_string()));
                        return;
                    }
                    withdrawing.set(true);
                    action_message.set(Some("Withdrawing selected loads".to_string()));
                    spawn_local(async move {
                        let mut withdrawn = 0usize;
                        let mut failed = 0usize;
                        for (index, load) in review.withdrawable.iter().enumerate() {
                            let route = load_board_bulk_withdraw_route(load);
                            let idempotency_key = load_board_bulk_withdraw_idempotency_key(load, index);
                            let request = Request::post(&route)
                                .header("x-sabertms-csrf", "loads.v1")
                                .header("idempotency-key", &idempotency_key)
                                .json(&serde_json::json!({
                                    "note": load_board_bulk_withdraw_audit_note(load)
                                }));
                            match request {
                                Ok(request) => match request.send().await {
                                    Ok(response) if response.ok() => withdrawn += 1,
                                    _ => failed += 1,
                                },
                                Err(_) => failed += 1,
                            }
                        }
                        if withdrawn > 0 {
                            selected_ids.set(Vec::new());
                            refresh_tick.update(|tick| *tick += 1);
                        }
                        action_message.set(Some(load_board_bulk_withdraw_result_message(
                            withdrawn,
                            failed,
                            review.skipped,
                        )));
                        withdrawing.set(false);
                    });
                }
            >
                {load_board_icon_view(LoadBoardIcon::Withdraw)}
                <span>{move || load_board_bulk_withdraw_button_label(withdrawing.get())}</span>
            </button>
        </div>
    }
    .into_view()
}

fn load_board_bulk_close_controls(
    rows: Vec<LoadBoardLoad>,
    selected_ids: RwSignal<Vec<String>>,
    closing: RwSignal<bool>,
    permissions: Vec<String>,
    action_message: RwSignal<Option<String>>,
    refresh_tick: RwSignal<usize>,
) -> View {
    let rows_for_click = rows.clone();
    let rows_for_summary = rows.clone();
    let rows_for_disabled = rows;
    let permissions_for_click = permissions.clone();
    let permissions_for_summary = permissions.clone();
    let permissions_for_disabled = permissions;
    view! {
        <div class="loadboards-bulk-bar loadboards-bulk-bar-danger">
            <div>
                <strong>"Bulk close"</strong>
                <span>{move || {
                    let review = load_board_bulk_close_review(
                        &rows_for_summary,
                        &selected_ids.get(),
                        &permissions_for_summary,
                    );
                    format!(
                        "{} selected, {} eligible, {} skipped",
                        review.selected,
                        review.closeable.len(),
                        review.skipped
                    )
                }}</span>
            </div>
            <button
                type="button"
                disabled=move || {
                    closing.get()
                        || load_board_bulk_close_review(
                            &rows_for_disabled,
                            &selected_ids.get(),
                            &permissions_for_disabled,
                        )
                        .closeable
                        .is_empty()
                }
                on:click=move |_| {
                    let review = load_board_bulk_close_review(
                        &rows_for_click,
                        &selected_ids.get_untracked(),
                        &permissions_for_click,
                    );
                    if closing.get_untracked() || review.closeable.is_empty() {
                        action_message.set(Some("No loads ready to close".to_string()));
                        return;
                    }
                    if !load_board_bulk_close_confirm(review.closeable.len(), review.skipped) {
                        action_message.set(Some("Bulk close cancelled".to_string()));
                        return;
                    }
                    closing.set(true);
                    action_message.set(Some("Closing selected loads".to_string()));
                    spawn_local(async move {
                        let mut closed = 0usize;
                        let mut failed = 0usize;
                        for (index, load) in review.closeable.iter().enumerate() {
                            let route = load_board_bulk_close_route(load);
                            let idempotency_key = load_board_bulk_close_idempotency_key(load, index);
                            let request = Request::post(&route)
                                .header("x-sabertms-csrf", "loads.v1")
                                .header("idempotency-key", &idempotency_key)
                                .json(&serde_json::json!({
                                    "note": load_board_bulk_close_audit_note(load)
                                }));
                            match request {
                                Ok(request) => match request.send().await {
                                    Ok(response) if response.ok() => closed += 1,
                                    _ => failed += 1,
                                },
                                Err(_) => failed += 1,
                            }
                        }
                        if closed > 0 {
                            selected_ids.set(Vec::new());
                            refresh_tick.update(|tick| *tick += 1);
                        }
                        action_message.set(Some(load_board_bulk_close_result_message(
                            closed,
                            failed,
                            review.skipped,
                        )));
                        closing.set(false);
                    });
                }
            >
                {load_board_icon_view(LoadBoardIcon::Close)}
                <span>{move || load_board_bulk_close_button_label(closing.get())}</span>
            </button>
        </div>
    }
    .into_view()
}

fn load_board_bulk_retry_controls(
    rows: Vec<StloadsWebhookEvent>,
    selected_ids: RwSignal<Vec<String>>,
    retrying: RwSignal<bool>,
    permissions: Vec<String>,
    action_message: RwSignal<Option<String>>,
    refresh_tick: RwSignal<usize>,
) -> View {
    let rows_for_click = rows.clone();
    let rows_for_summary = rows.clone();
    let rows_for_disabled = rows;
    let permissions_for_click = permissions.clone();
    let permissions_for_summary = permissions.clone();
    let permissions_for_disabled = permissions;
    view! {
        <div class="loadboards-bulk-bar">
            <div>
                <strong>"Bulk retry"</strong>
                <span>{move || {
                    let review = load_board_bulk_retry_review(
                        &rows_for_summary,
                        &selected_ids.get(),
                        &permissions_for_summary,
                    );
                    format!(
                        "{} selected, {} retryable, {} skipped",
                        review.selected,
                        review.retryable.len(),
                        review.skipped
                    )
                }}</span>
            </div>
            <button
                type="button"
                disabled=move || {
                    retrying.get()
                        || load_board_bulk_retry_review(
                            &rows_for_disabled,
                            &selected_ids.get(),
                            &permissions_for_disabled,
                        )
                            .retryable
                            .is_empty()
                }
                on:click=move |_| {
                    let review = load_board_bulk_retry_review(
                        &rows_for_click,
                        &selected_ids.get_untracked(),
                        &permissions_for_click,
                    );
                    if retrying.get_untracked() || review.retryable.is_empty() {
                        action_message.set(Some("No retryable failures selected".to_string()));
                        return;
                    }
                    retrying.set(true);
                    action_message.set(Some("Queueing selected retries".to_string()));
                    spawn_local(async move {
                        let mut queued = 0usize;
                        let mut failed = 0usize;
                        for (index, event) in review.retryable.iter().enumerate() {
                            let route = load_board_bulk_retry_route(event);
                            let idempotency_key = load_board_bulk_retry_idempotency_key(event, index);
                            let request = Request::post(&route)
                                .header("x-sabertms-csrf", "loads.v1")
                                .header("idempotency-key", &idempotency_key)
                                .json(&serde_json::json!({ "note": "bulk retry from load boards" }));
                            match request {
                                Ok(request) => match request.send().await {
                                    Ok(response) if response.ok() => queued += 1,
                                    _ => failed += 1,
                                },
                                Err(_) => failed += 1,
                            }
                        }
                        if queued > 0 {
                            selected_ids.set(Vec::new());
                            refresh_tick.update(|tick| *tick += 1);
                        }
                        action_message.set(Some(load_board_bulk_retry_result_message(
                            queued,
                            failed,
                            review.skipped,
                        )));
                        retrying.set(false);
                    });
                }
            >
                {load_board_icon_view(LoadBoardIcon::Retry)}
                <span>{move || load_board_bulk_retry_button_label(retrying.get())}</span>
            </button>
        </div>
    }
    .into_view()
}

fn load_board_webhook_events_table(
    loading: bool,
    rows: Vec<StloadsWebhookEvent>,
    source_count: usize,
    search_query: String,
    error: Option<String>,
    permissions: Vec<String>,
    action_message: RwSignal<Option<String>>,
    refresh_tick: RwSignal<usize>,
    selected_ids: RwSignal<Vec<String>>,
    columns: Vec<LoadBoardColumnPreference>,
    density: LoadBoardDensity,
) -> View {
    view! {
        <div class="loadboards-table-scroll">
            <table class=load_board_table_class(true, density)>
                <caption class="sr-only">"STLoads webhook events table"</caption>
                <thead>
                    <tr>
                        {load_board_header_cell(&columns, LoadBoardColumnId::Select, "Select")}
                        {load_board_header_cell(&columns, LoadBoardColumnId::Received, "Received")}
                        {load_board_header_cell(&columns, LoadBoardColumnId::Event, "Event")}
                        {load_board_header_cell(&columns, LoadBoardColumnId::Result, "Result")}
                        {load_board_header_cell(&columns, LoadBoardColumnId::Load, "Load")}
                        {load_board_header_cell(&columns, LoadBoardColumnId::StloadsRecord, "STLoads Record")}
                        {load_board_header_cell(&columns, LoadBoardColumnId::Task, "Task")}
                        {load_board_header_cell(&columns, LoadBoardColumnId::Retry, "Retry")}
                        {load_board_header_cell(&columns, LoadBoardColumnId::Message, "Message")}
                    </tr>
                </thead>
                <tbody>
                    {load_board_webhook_event_rows(
                        loading,
                        rows,
                        source_count,
                        search_query,
                        error,
                        permissions,
                        action_message,
                        refresh_tick,
                        selected_ids,
                        columns,
                    )}
                </tbody>
            </table>
        </div>
    }
    .into_view()
}

fn load_board_webhook_load_more_controls(
    loading_more: RwSignal<bool>,
    next_cursor: RwSignal<Option<usize>>,
    webhook_events: RwSignal<Vec<StloadsWebhookEvent>>,
    session_company: RwSignal<Option<String>>,
) -> View {
    view! {
        <div class="loadboards-pagination">
            <button
                type="button"
                disabled=move || loading_more.get() || next_cursor.get().is_none()
                on:click=move |_| {
                    let Some(cursor) = next_cursor.get_untracked() else {
                        return;
                    };
                    let company_name = session_company.get_untracked();
                    loading_more.set(true);
                    spawn_local(async move {
                        match Request::get(&load_board_webhook_events_page_route(Some(cursor))).send().await {
                            Ok(response) if response.ok() => {
                                match response.json::<StloadsWebhookEventsResponse>().await {
                                    Ok(mut payload) => {
                                        payload.events = load_board_filter_webhook_events_for_company(
                                            payload.events,
                                            company_name.as_deref(),
                                        );
                                        next_cursor.set(payload.next_cursor);
                                        webhook_events.update(|current| {
                                            *current = merge_load_board_webhook_event_pages(
                                                std::mem::take(current),
                                                payload.events,
                                            );
                                        });
                                    }
                                    Err(_) => {}
                                }
                            }
                            _ => {}
                        }
                        loading_more.set(false);
                    });
                }
            >{move || load_board_webhook_pagination_button_label(loading_more.get(), next_cursor.get())}</button>
        </div>
    }
    .into_view()
}

fn load_board_webhook_event_rows(
    loading: bool,
    rows: Vec<StloadsWebhookEvent>,
    source_count: usize,
    search_query: String,
    error: Option<String>,
    permissions: Vec<String>,
    action_message: RwSignal<Option<String>>,
    refresh_tick: RwSignal<usize>,
    selected_ids: RwSignal<Vec<String>>,
    columns: Vec<LoadBoardColumnPreference>,
) -> View {
    let colspan = load_board_visible_column_count(&columns).to_string();
    if loading {
        return view! {
            <tr>
                <td colspan=colspan class="loadboards-table-state">"Loading"</td>
            </tr>
        }
        .into_view();
    }

    if let Some(message) = error {
        return view! {
            <tr>
                <td colspan=colspan class="loadboards-table-state">{message}</td>
            </tr>
        }
        .into_view();
    }

    if rows.is_empty() {
        let empty_state = load_board_webhook_empty_state(source_count, &search_query);
        return view! {
            <tr>
                <td colspan=colspan class="loadboards-table-state">
                    <div class="loadboards-empty-state">
                        <strong>{empty_state.title}</strong>
                        <span>{empty_state.message}</span>
                    </div>
                </td>
            </tr>
        }
        .into_view();
    }

    let keyboard_rows = rows.clone();
    let show_select = load_board_column_visible(&columns, LoadBoardColumnId::Select);
    let show_received = load_board_column_visible(&columns, LoadBoardColumnId::Received);
    let show_event = load_board_column_visible(&columns, LoadBoardColumnId::Event);
    let show_result = load_board_column_visible(&columns, LoadBoardColumnId::Result);
    let show_load = load_board_column_visible(&columns, LoadBoardColumnId::Load);
    let show_stloads_record = load_board_column_visible(&columns, LoadBoardColumnId::StloadsRecord);
    let show_task = load_board_column_visible(&columns, LoadBoardColumnId::Task);
    let show_retry = load_board_column_visible(&columns, LoadBoardColumnId::Retry);
    let show_message = load_board_column_visible(&columns, LoadBoardColumnId::Message);
    rows.into_iter()
        .map(|event| {
            let can_retry = load_board_webhook_event_retry_allowed(&event, &permissions);
            let key_event = event.clone();
            let key_permissions = permissions.clone();
            let key_rows = keyboard_rows.clone();
            let key_event_id = event.id.clone();
            let selected_event_id = event.id.clone();
            let selected_event_aria_id = event.id.clone();
            let row_event = event.clone();
            let key_selected_ids = selected_ids;
            let task_enabled = load_board_can_create_follow_up_task(&permissions);
            let retry_disabled_reason =
                load_board_webhook_retry_disabled_reason(&event, &permissions);
            let retry_event = event.clone();
            let task_event = event.clone();
            let task_permissions = permissions.clone();
            let event_status = load_board_webhook_status_label(&event.status);
            let event_result = load_board_webhook_result_label(&event.result);
            let event_message = load_board_operator_message_label(
                &financial_text_visibility_label_for_permissions(&event.message, &permissions),
            );
            let checkbox_checked_id = event.id.clone();
            let checkbox_change_id = event.id.clone();
            view! {
                <tr
                    class=move || load_board_webhook_row_class(
                        &row_event,
                        selected_ids.get().iter().any(|id| id == &selected_event_id),
                    )
                    tabindex="0"
                    aria-selected=move || load_board_row_aria_selected(selected_ids.get().iter().any(|id| id == &selected_event_aria_id))
                    on:keydown=move |event: KeyboardEvent| {
                        let key = event.key();
                        if load_board_webhook_keyboard_can_toggle(&key_event, &key_permissions, &key) {
                            event.prevent_default();
                            key_selected_ids.update(|ids| {
                                let selected = !ids.iter().any(|id| id == &key_event_id);
                                toggle_load_board_selected_id(ids, &key_event_id, selected);
                            });
                        } else if matches!(key.as_str(), "ArrowDown" | "ArrowUp") {
                            event.prevent_default();
                            let _ = load_board_keyboard_target_webhook_event_id(
                                &key_rows,
                                Some(&key_event_id),
                                &key,
                            );
                        }
                    }
                >
                    {if show_select { view! { <td class="loadboards-select-cell">
                        <input
                            type="checkbox"
                            aria-label=format!("Select {} for retry", event.load_number)
                            disabled=!can_retry
                            title=retry_disabled_reason
                            prop:checked=move || selected_ids.get().iter().any(|id| id == &checkbox_checked_id)
                            on:change=move |change_event| {
                                let checked = event_target_checked(&change_event);
                                selected_ids.update(|ids| {
                                    toggle_load_board_selected_id(ids, &checkbox_change_id, checked);
                                });
                            }
                        />
                    </td> }.into_view() } else { view! {}.into_view() }}
                    {if show_received { view! { <td class="loadboards-freshness-cell"><span class=load_board_webhook_freshness_badge_class(&event)>{load_board_webhook_freshness_display_label_at(&event, browser_utc_now())}</span><small>{compact_timestamp(&event.received_at)}</small></td> }.into_view() } else { view! {}.into_view() }}
                    {if show_event { view! { <td><span class=load_board_webhook_status_class(&event_status)>{event_status}</span></td> }.into_view() } else { view! {}.into_view() }}
                    {if show_result { view! { <td><span class=load_board_webhook_freshness_badge_class(&event)>{event_result}</span></td> }.into_view() } else { view! {}.into_view() }}
                    {if show_load { view! { <td><a href=format!("/loads/{}", event.load_id.clone())>{event.load_number.clone()}</a></td> }.into_view() } else { view! {}.into_view() }}
                    {if show_stloads_record { view! { <td>{load_board_remote_record_link(event.remote_record_id.as_deref())}</td> }.into_view() } else { view! {}.into_view() }}
                    {if show_task { view! { <td>{load_board_webhook_follow_up_task_button(
                        task_event,
                        task_enabled,
                        task_permissions,
                        action_message,
                    )}</td> }.into_view() } else { view! {}.into_view() }}
                    {if show_retry { view! { <td>
                        <button
                            type="button"
                            class="loadboards-inline-action"
                            disabled=!can_retry
                            title=retry_disabled_reason
                            on:click=move |_| {
                                if !can_retry {
                                    return;
                                }
                                let event = retry_event.clone();
                                spawn_local(async move {
                                    action_message.set(Some("Retrying STLoads sync".to_string()));
                                    let route = load_board_bulk_retry_route(&event);
                                    let idempotency_key = load_board_sync_retry_idempotency_key(&event);
                                    let request = Request::post(&route)
                                        .header("x-sabertms-csrf", "loads.v1")
                                        .header("idempotency-key", &idempotency_key)
                                        .json(&serde_json::json!({ "note": "retry from load boards" }));
                                    match request {
                                        Ok(request) => match request.send().await {
                                            Ok(response) if response.ok() => {
                                                action_message.set(Some("STLoads sync retry queued".to_string()));
                                                refresh_tick.update(|tick| *tick += 1);
                                            }
                                            Ok(response) => action_message.set(Some(
                                                load_board_error_message_for_status(
                                                    response.status(),
                                                    LoadBoardErrorSurface::Mutation,
                                                ),
                                            )),
                                            Err(_) => action_message.set(Some("Backend unavailable".to_string())),
                                        },
                                        Err(_) => action_message.set(Some("Backend unavailable".to_string())),
                                    }
                                });
                            }
                        >
                            {load_board_icon_view(LoadBoardIcon::Retry)}
                            <span>{if can_retry { load_board_inline_retry_button_label(false) } else { retry_disabled_reason }}</span>
                        </button>
                    </td> }.into_view() } else { view! {}.into_view() }}
                    {if show_message { view! { <td>{event_message}</td> }.into_view() } else { view! {}.into_view() }}
                </tr>
            }
        })
        .collect_view()
        .into_view()
}

fn load_board_inspector(
    load: Option<LoadBoardLoad>,
    view: LoadBoardView,
    record_count: usize,
    stloads_api_status: String,
    events: Vec<LoadBoardEvent>,
    events_loading: bool,
    events_error: Option<String>,
    permissions: Vec<String>,
    action_message: RwSignal<Option<String>>,
    refresh_tick: RwSignal<usize>,
    loads: RwSignal<Vec<LoadBoardLoad>>,
) -> View {
    let Some(load) = load else {
        return load_board_empty_inspector(view, record_count, stloads_api_status);
    };

    let next_action = load_board_next_action(&load);
    let last_request = load_board_last_request(&events);
    let last_response = load_board_last_response(&events);
    let stloads_record_route = load_board_stloads_record_route(&events);
    let related_load_href = format!("/loads/{}", load.id.clone());
    view! {
        <div class="loadboards-inspector-shell">
            <div class="loadboards-inspector-header">
                <p class="eyebrow">"Inspector"</p>
                <h2>{load.load_number.clone()}</h2>
                <span class=load_board_status_class(&load)>{load_board_status_label(&load)}</span>
            </div>
            <dl class="loadboards-inspector-priority">
                <div><dt>"Related load"</dt><dd><a href=related_load_href>{load.load_number.clone()}</a></dd></div>
                <div><dt>"Posting status"</dt><dd>{load_board_status_label(&load)}</dd></div>
                <div><dt>"Booking state"</dt><dd>{load_board_booking_state(&load)}</dd></div>
                <div><dt>"Failure reason"</dt><dd>{sync_error_reason(&load)}</dd></div>
                <div><dt>"Retry eligibility"</dt><dd>{sync_error_retry_state(&load)}</dd></div>
                <div><dt>"Next safe step"</dt><dd>{next_action}</dd></div>
            </dl>
            <section class="loadboards-inspector-safe-actions">
                <h3>"Safe actions"</h3>
                <div class="loadboards-inspector-actions">
                    <a href=format!("/loads/{}", load.id)>
                        {load_board_icon_view(LoadBoardIcon::Open)}
                        <span>"Open Load"</span>
                    </a>
                    <a href=load_board_related_tasks_route(&load)>
                        {load_board_icon_view(LoadBoardIcon::Task)}
                        <span>"Related Tasks"</span>
                    </a>
                    <a href=stloads_record_route target="_blank" rel="noreferrer">
                        {load_board_icon_view(LoadBoardIcon::Open)}
                        <span>"Open STLoads"</span>
                    </a>
                    {[
                        LoadBoardReconciliationAction::AcceptStloadsState,
                        LoadBoardReconciliationAction::ResendSaberState,
                        LoadBoardReconciliationAction::MarkResolved,
                    ].into_iter().map(|action| {
                        load_board_reconciliation_action_button(
                            action,
                            &load,
                            &events,
                            &permissions,
                            action_message,
                            refresh_tick,
                        )
                    }).collect_view()}
                    {load_board_follow_up_task_button(
                        load.clone(),
                        events.clone(),
                        permissions.clone(),
                        action_message,
                    )}
                    {[
                        LoadBoardOperatorAction::Push,
                        LoadBoardOperatorAction::Withdraw,
                        LoadBoardOperatorAction::Close,
                        LoadBoardOperatorAction::Requeue,
                    ].into_iter().map(|action| {
                        load_board_operator_action_button(
                            action,
                            &load,
                            &permissions,
                            action_message,
                            refresh_tick,
                            loads,
                        )
                    }).collect_view()}
                </div>
            </section>
            {move || action_message.get().map(|message| view! {
                <p class="loadboards-inspector-note">{message}</p>
            })}
            <dl class="loadboards-inspector-list">
                <div><dt>"Customer"</dt><dd>{display_value(load.customer.as_deref())}</dd></div>
                <div><dt>"Lane"</dt><dd>{format!("{} -> {}", display_value(load.origin.as_deref()), display_value(load.destination.as_deref()))}</dd></div>
                <div><dt>"Pickup"</dt><dd>{load.pickup_at.as_deref().map(compact_timestamp).unwrap_or_else(empty_cell)}</dd></div>
                <div><dt>"Delivery"</dt><dd>{load.delivery_at.as_deref().map(compact_timestamp).unwrap_or_else(empty_cell)}</dd></div>
                <div><dt>"Equipment"</dt><dd>{display_value(load.equipment_requirements.as_deref())}</dd></div>
                <div><dt>"Carrier"</dt><dd>{display_value(load.carrier.as_deref())}</dd></div>
                <div><dt>"Rate"</dt><dd>{rate_visibility_label_for_permissions(load.rate.as_deref(), &permissions)}</dd></div>
                <div><dt>"Documents"</dt><dd>{readiness_label(load.documents.as_deref())}</dd></div>
                <div><dt>"Tracking"</dt><dd>{readiness_label(load.tracking.as_deref())}</dd></div>
                <div><dt>"Margin"</dt><dd>{margin_visibility_label_for_permissions(load.margin.as_deref(), &permissions)}</dd></div>
                <div><dt>"Owner"</dt><dd>{display_value(load.owner.as_deref())}</dd></div>
                <div><dt>"Credentials"</dt><dd>{load_board_credential_state_label(&load)}</dd></div>
                <div><dt>"Freshness"</dt><dd><span class=load_board_freshness_badge_class(&load)>{load_board_freshness_display_label(&load)}</span></dd></div>
                <div><dt>"Next"</dt><dd>{next_action}</dd></div>
                <div><dt>"Readiness"</dt><dd>{publish_readiness_summary(&load)}</dd></div>
                <div><dt>"Sync Error"</dt><dd>{sync_error_reason(&load)}</dd></div>
                <div><dt>"Last Request"</dt><dd>{last_request}</dd></div>
                <div><dt>"Last Response"</dt><dd>{last_response}</dd></div>
                <div><dt>"Retry"</dt><dd>{sync_error_retry_state(&load)}</dd></div>
                <div><dt>"Resolution"</dt><dd>{sync_error_resolution_state(&load)}</dd></div>
            </dl>
            <div class="loadboards-inspector-section">
                <h3>"Activity and audit"</h3>
                <h4>"STLoads Event Timeline"</h4>
                {load_board_event_timeline(events.clone(), events_loading, events_error.clone())}
                <h4>"Retry History"</h4>
                {load_board_retry_history(&events)}
                <h4>"Audit Trail"</h4>
                {load_board_audit_trail(&events)}
            </div>
            {if load_board_can_view_technical_details(&permissions) {
                view! {
                    <div class="loadboards-inspector-section">
                        <h3>"Technical Detail"</h3>
                        {load_board_technical_detail_panel(&events)}
                    </div>
                }.into_view()
            } else {
                view! { <></> }.into_view()
            }}
        </div>
    }
    .into_view()
}

fn load_board_empty_inspector(
    view: LoadBoardView,
    record_count: usize,
    stloads_api_status: String,
) -> View {
    view! {
        <div class="loadboards-inspector-empty">
            <p class="eyebrow">"Inspector"</p>
            <h2>"No handoffs need attention"</h2>
            <dl class="loadboards-inspector-kpis">
                <div>
                    <dt>"Current view"</dt>
                    <dd>{view.label()}</dd>
                </div>
                <div>
                    <dt>"Records"</dt>
                    <dd>{record_count.to_string()}</dd>
                </div>
                <div>
                    <dt>"STLoads API"</dt>
                    <dd>{stloads_api_status}</dd>
                </div>
            </dl>
            <span>"Select a handoff row to review posting status, booking state, failures, audit, and available actions."</span>
        </div>
    }
    .into_view()
}

fn load_board_event_timeline(
    events: Vec<LoadBoardEvent>,
    loading: bool,
    error: Option<String>,
) -> View {
    if loading {
        let state = load_board_event_timeline_state(true, false, events.len());
        return view! {
            <p class="loadboards-inspector-note">{state.title}</p>
            <p class="loadboards-inspector-note">{state.message}</p>
        }
        .into_view();
    }

    if let Some(message) = error {
        return view! { <p class="loadboards-inspector-note">{message}</p> }.into_view();
    }

    if events.is_empty() {
        return view! { <p class="loadboards-inspector-note">"No STLoads events"</p> }.into_view();
    }

    let rows = events
        .into_iter()
        .take(6)
        .map(|event| {
            view! {
                <div class="loadboards-event-row">
                    <span>{compact_timestamp(&event.backend_timestamp)}</span>
                    <strong>{load_board_event_label(&event)}</strong>
                    <em>{load_board_event_result(&event)}</em>
                </div>
            }
        })
        .collect_view();

    view! {
        <div class="loadboards-event-list">
            {rows}
        </div>
    }
    .into_view()
}

fn load_board_retry_history(events: &[LoadBoardEvent]) -> View {
    let retry_events = events
        .iter()
        .filter(|event| event.event_type.to_ascii_lowercase().contains("retry"))
        .cloned()
        .take(4)
        .collect::<Vec<_>>();

    if retry_events.is_empty() {
        return view! { <p class="loadboards-inspector-note">"No retry history"</p> }.into_view();
    }

    let retry_events = retry_events
        .into_iter()
        .map(|event| {
            view! {
                <div class="loadboards-event-row">
                    <span>{compact_timestamp(&event.backend_timestamp)}</span>
                    <strong>{load_board_event_label(&event)}</strong>
                    <em>{event.actor_email.unwrap_or_else(|| "System".to_string())}</em>
                </div>
            }
        })
        .collect_view();

    view! { <div class="loadboards-event-list">{retry_events}</div> }.into_view()
}

fn load_board_audit_trail(events: &[LoadBoardEvent]) -> View {
    if events.is_empty() {
        return view! { <p class="loadboards-inspector-note">"No audit events"</p> }.into_view();
    }

    let audit_rows = events
        .iter()
        .take(5)
        .map(|event| {
            view! {
                <div class="loadboards-event-row">
                    <span>{event.category.clone()}</span>
                    <strong>{load_board_event_label(event)}</strong>
                    <em>{event.actor_email.clone().unwrap_or_else(|| "System".to_string())}</em>
                </div>
            }
        })
        .collect_view();

    view! { <div class="loadboards-event-list">{audit_rows}</div> }.into_view()
}

fn load_board_related_tasks_route(load: &LoadBoardLoad) -> String {
    format!(
        "/tasks?source=stloads&related_type=load&related={}",
        load.id
    )
}

fn load_board_follow_up_task_button(
    load: LoadBoardLoad,
    events: Vec<LoadBoardEvent>,
    permissions: Vec<String>,
    action_message: RwSignal<Option<String>>,
) -> View {
    let enabled = load_board_can_create_follow_up_task(&permissions)
        && load_board_follow_up_task_available(&load, &events);
    let title = if enabled {
        "Create follow-up task".to_string()
    } else if !load_board_can_create_follow_up_task(&permissions) {
        "Task permission required".to_string()
    } else {
        "No follow-up needed".to_string()
    };
    let action = load_board_follow_up_task_action(&load, &events);

    view! {
        <button
            type="button"
            disabled=!enabled
            title=title
            on:click=move |_| {
                if !enabled {
                    return;
                }
                let action = action.clone();
                spawn_local(async move {
                    action_message.set(Some("Creating follow-up task".to_string()));
                    let request = Request::post(action.route)
                        .header(action.csrf_header.0, action.csrf_header.1)
                        .header(action.idempotency_header.0, &action.idempotency_header.1)
                        .json(&action.payload);
                    match request {
                        Ok(request) => match request.send().await {
                            Ok(response) if response.ok() => {
                                action_message.set(Some("Follow-up task created".to_string()));
                            }
                            _ => action_message.set(Some("Follow-up task failed".to_string())),
                        },
                        Err(_) => action_message.set(Some("Follow-up task failed".to_string())),
                    }
                });
            }
        >
            {load_board_icon_view(LoadBoardIcon::Task)}
            <span>"Create Task"</span>
        </button>
    }
    .into_view()
}

fn load_board_webhook_follow_up_task_button(
    event: StloadsWebhookEvent,
    enabled: bool,
    permissions: Vec<String>,
    action_message: RwSignal<Option<String>>,
) -> View {
    let enabled = enabled && load_board_webhook_follow_up_task_available(&event);
    let title = if enabled {
        "Create follow-up task".to_string()
    } else if !load_board_can_create_follow_up_task(&permissions) {
        "Task permission required".to_string()
    } else {
        "No follow-up needed".to_string()
    };
    let action = load_board_follow_up_task_action_for_event(&event);

    view! {
        <button
            type="button"
            class="loadboards-inline-action"
            disabled=!enabled
            title=title
            on:click=move |_| {
                if !enabled {
                    return;
                }
                let action = action.clone();
                spawn_local(async move {
                    action_message.set(Some("Creating follow-up task".to_string()));
                    let request = Request::post(action.route)
                        .header(action.csrf_header.0, action.csrf_header.1)
                        .header(action.idempotency_header.0, &action.idempotency_header.1)
                        .json(&action.payload);
                    match request {
                        Ok(request) => match request.send().await {
                            Ok(response) if response.ok() => {
                                action_message.set(Some("Follow-up task created".to_string()));
                            }
                            _ => action_message.set(Some("Follow-up task failed".to_string())),
                        },
                        Err(_) => action_message.set(Some("Follow-up task failed".to_string())),
                    }
                });
            }
        >
            {load_board_icon_view(LoadBoardIcon::Task)}
            <span>"Create"</span>
        </button>
    }
    .into_view()
}

fn load_board_follow_up_task_action(
    load: &LoadBoardLoad,
    events: &[LoadBoardEvent],
) -> LoadBoardFollowUpTaskAction {
    let reason = load_board_follow_up_reason_for_load(load, events);
    let payload = LoadBoardFollowUpTaskPayload {
        title: format!("Follow up {}: {reason}", load.load_number.trim()),
        source_record_kind: "load".to_string(),
        source_record_id: load.id.trim().to_string(),
    };
    LoadBoardFollowUpTaskAction {
        route: LOAD_BOARD_CREATE_TASK_ROUTE,
        csrf_header: ("x-sabertms-csrf", "dashboard.v1"),
        idempotency_header: (
            "idempotency-key",
            load_board_follow_up_idempotency_key("load", &load.id, &reason),
        ),
        payload,
    }
}

fn load_board_follow_up_task_action_for_event(
    event: &StloadsWebhookEvent,
) -> LoadBoardFollowUpTaskAction {
    let reason = load_board_follow_up_reason_for_event(event);
    let payload = LoadBoardFollowUpTaskPayload {
        title: format!("Follow up {}: {reason}", event.load_number.trim()),
        source_record_kind: "load".to_string(),
        source_record_id: event.load_id.trim().to_string(),
    };
    LoadBoardFollowUpTaskAction {
        route: LOAD_BOARD_CREATE_TASK_ROUTE,
        csrf_header: ("x-sabertms-csrf", "dashboard.v1"),
        idempotency_header: (
            "idempotency-key",
            load_board_follow_up_idempotency_key("webhook", &event.id, &reason),
        ),
        payload,
    }
}

fn load_board_follow_up_task_available(load: &LoadBoardLoad, events: &[LoadBoardEvent]) -> bool {
    load_board_has_sync_error(load)
        || !publish_readiness_issues(load).is_empty()
        || load_board_has_unresolved_sync(load)
        || load_board_reconciliation_task_for_load(load, events).is_some()
        || events.iter().any(load_board_event_is_carrier_response)
}

fn load_board_webhook_follow_up_task_available(event: &StloadsWebhookEvent) -> bool {
    let status = event.status.to_ascii_lowercase();
    let result = event.result.to_ascii_lowercase();
    status.contains("carrier")
        || result.contains("review")
        || result.contains("failed")
        || event.message.to_ascii_lowercase().contains("missing")
        || load_board_reconciliation_task_for_webhook_event(event).is_some()
}

fn load_board_follow_up_reason_for_load(
    load: &LoadBoardLoad,
    events: &[LoadBoardEvent],
) -> &'static str {
    if events.iter().any(load_board_event_is_carrier_response) {
        "Carrier response needs review"
    } else if let Some(kind) = load_board_reconciliation_task_for_load(load, events) {
        kind.task_reason()
    } else if load_board_has_sync_error(load) {
        "STLoads sync needs review"
    } else if !publish_readiness_issues(load).is_empty() {
        "Missing load board data"
    } else if load_board_has_unresolved_sync(load) {
        "Unresolved STLoads sync"
    } else {
        "Load board handoff needs review"
    }
}

fn load_board_follow_up_reason_for_event(event: &StloadsWebhookEvent) -> &'static str {
    let status = event.status.to_ascii_lowercase();
    let result = event.result.to_ascii_lowercase();
    let message = event.message.to_ascii_lowercase();
    if status.contains("carrier") || message.contains("carrier replied") {
        "Carrier response needs review"
    } else if let Some(kind) = load_board_reconciliation_task_for_webhook_event(event) {
        kind.task_reason()
    } else if message.contains("missing") || result.contains("validation") {
        "Missing load board data"
    } else if result.contains("review") || result.contains("failed") {
        "Unresolved STLoads sync"
    } else {
        "Load board handoff needs review"
    }
}

fn load_board_has_unresolved_sync(load: &LoadBoardLoad) -> bool {
    let state = load
        .stloads_state
        .as_deref()
        .unwrap_or(&load.status)
        .to_ascii_lowercase();
    state.contains("retry")
        || state.contains("pending")
        || state.contains("queued")
        || state.contains("sync")
}

fn load_board_reconciliation_task_for_load(
    load: &LoadBoardLoad,
    events: &[LoadBoardEvent],
) -> Option<LoadBoardReconciliationTaskKind> {
    let mut haystack = format!(
        "{} {}",
        load.status,
        load.stloads_state.as_deref().unwrap_or_default()
    );
    for event in events {
        haystack.push(' ');
        haystack.push_str(&event.event_type);
        haystack.push(' ');
        haystack.push_str(&event.category);
        haystack.push(' ');
        haystack.push_str(&event.event_data.to_string());
    }
    load_board_reconciliation_task_from_text(&haystack)
}

fn load_board_reconciliation_task_for_webhook_event(
    event: &StloadsWebhookEvent,
) -> Option<LoadBoardReconciliationTaskKind> {
    let haystack = format!(
        "{} {} {} {}",
        event.status,
        event.result,
        event.message,
        event.remote_record_id.as_deref().unwrap_or_default()
    );
    load_board_reconciliation_task_from_text(&haystack)
}

fn load_board_reconciliation_task_from_text(
    value: &str,
) -> Option<LoadBoardReconciliationTaskKind> {
    let normalized = value.to_ascii_lowercase().replace(['_', '-'], " ");
    if load_board_text_contains_any(
        &normalized,
        &[
            "duplicate remote",
            "duplicate stloads",
            "remote duplicate",
            "stloads duplicate",
            "duplicate provider",
        ],
    ) {
        return Some(LoadBoardReconciliationTaskKind::DuplicateRemoteRecord);
    }
    if load_board_text_contains_any(
        &normalized,
        &[
            "failed close",
            "close failed",
            "failed withdraw",
            "withdraw failed",
            "failed close withdraw",
            "close or withdraw failed",
        ],
    ) {
        return Some(LoadBoardReconciliationTaskKind::FailedCloseWithdrawState);
    }
    if load_board_text_contains_any(
        &normalized,
        &[
            "status drift",
            "state drift",
            "status mismatch",
            "state mismatch",
            "state differs",
            "status differs",
            "saber load board state differs",
        ],
    ) {
        return Some(LoadBoardReconciliationTaskKind::StatusDrift);
    }
    if load_board_text_contains_any(
        &normalized,
        &[
            "missing local",
            "local missing",
            "saber load missing",
            "missing saber load",
            "unknown local load",
            "local record not found",
        ],
    ) {
        return Some(LoadBoardReconciliationTaskKind::MissingLocalRecord);
    }
    if load_board_text_contains_any(
        &normalized,
        &[
            "missing remote",
            "remote missing",
            "missing stloads",
            "stloads missing",
            "stloads record missing",
            "remote record not found",
            "stloads record not found",
        ],
    ) {
        return Some(LoadBoardReconciliationTaskKind::MissingRemoteRecord);
    }
    None
}

fn load_board_text_contains_any(value: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| value.contains(needle))
}

fn load_board_event_is_carrier_response(event: &LoadBoardEvent) -> bool {
    let event_type = event.event_type.to_ascii_lowercase();
    let data = event.event_data.to_string().to_ascii_lowercase();
    event_type.contains("carrier")
        || data.contains("carrier message")
        || data.contains("carrier_response")
        || data.contains("carrier replied")
}

fn load_board_can_create_follow_up_task(permissions: &[String]) -> bool {
    load_board_has_permission(
        permissions,
        &["search.read", "search.admin", "tasks.create", "tasks.admin"],
    )
}

fn load_board_follow_up_idempotency_key(kind: &str, id: &str, reason: &str) -> String {
    format!(
        "loadboards-followup-{}-{}-{}",
        load_board_idempotency_token(kind),
        load_board_idempotency_token(id),
        load_board_idempotency_token(reason)
    )
}

fn load_board_idempotency_token(value: &str) -> String {
    let token = value
        .trim()
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if token.is_empty() {
        "record".to_string()
    } else {
        token
    }
}

fn load_board_stloads_record_route(events: &[LoadBoardEvent]) -> String {
    let remote_id = events.iter().find_map(|event| {
        load_board_event_metadata_value(
            event,
            &[
                "remote_record_id",
                "remote_load_id",
                "loadboard_post_id",
                "stloads_id",
            ],
        )
    });
    match remote_id {
        Some(remote_id) => format!(
            "https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/?record_id={remote_id}"
        ),
        None => "https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/".to_string(),
    }
}

impl LoadBoardReconciliationAction {
    fn plan(
        self,
        load: &LoadBoardLoad,
        events: &[LoadBoardEvent],
        permissions: &[String],
    ) -> LoadBoardReconciliationActionPlan {
        let has_permission = load_board_has_stloads_permission(permissions)
            || load_board_can_create_follow_up_task(permissions);
        let reconciliation_event_id = load_board_reconciliation_event_id(events);
        let has_reconciliation = load_board_reconciliation_task_for_load(load, events).is_some()
            || reconciliation_event_id.is_some();
        let label = self.label();
        let note = self.note();
        let route = match self {
            Self::AcceptStloadsState => reconciliation_event_id
                .as_ref()
                .map(|id| format!("/api/loadboard/stloads/errors/{id}/dismiss"))
                .unwrap_or_default(),
            Self::ResendSaberState => LoadBoardOperatorAction::Requeue.route(&load.id),
            Self::MarkResolved => reconciliation_event_id
                .as_ref()
                .map(|id| format!("/api/loadboard/stloads/errors/{id}/resolve"))
                .unwrap_or_default(),
        };
        let enabled = has_permission
            && has_reconciliation
            && match self {
                Self::AcceptStloadsState | Self::MarkResolved => reconciliation_event_id.is_some(),
                Self::ResendSaberState => {
                    load_board_action_enabled(LoadBoardOperatorAction::Requeue, load, permissions)
                        || load_board_reconciliation_task_for_load(load, events).is_some()
                }
            };
        LoadBoardReconciliationActionPlan {
            label,
            route,
            note,
            idempotency_key: load_board_reconciliation_action_idempotency_key(
                self,
                load,
                reconciliation_event_id.as_deref(),
            ),
            enabled,
            disabled_reason: if !has_permission {
                "Not permitted"
            } else if !has_reconciliation {
                "No reconciliation review"
            } else if matches!(self, Self::AcceptStloadsState | Self::MarkResolved)
                && reconciliation_event_id.is_none()
            {
                "No reconciliation event"
            } else {
                "Ready"
            },
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::AcceptStloadsState => "Accept STLoads State",
            Self::ResendSaberState => "Resend Saber State",
            Self::MarkResolved => "Mark Resolved",
        }
    }

    fn note(self) -> &'static str {
        match self {
            Self::AcceptStloadsState => "Operator accepted STLoads as the load board state.",
            Self::ResendSaberState => "Operator resent Saber state to STLoads for reconciliation.",
            Self::MarkResolved => "Operator marked the reconciliation review resolved.",
        }
    }

    fn id(self) -> &'static str {
        match self {
            Self::AcceptStloadsState => "accept-stloads-state",
            Self::ResendSaberState => "resend-saber-state",
            Self::MarkResolved => "mark-resolved",
        }
    }

    fn success_message(self) -> &'static str {
        match self {
            Self::AcceptStloadsState => "STLoads state accepted",
            Self::ResendSaberState => "Saber state queued",
            Self::MarkResolved => "Reconciliation marked resolved",
        }
    }

    fn confirmation_message(self, load_number: &str) -> Option<String> {
        match self {
            Self::AcceptStloadsState => {
                Some(format!("Accept STLoads as current for {load_number}?"))
            }
            Self::ResendSaberState => {
                Some(format!("Resend Saber state to STLoads for {load_number}?"))
            }
            Self::MarkResolved => Some(format!("Mark reconciliation resolved for {load_number}?")),
        }
    }
}

fn load_board_reconciliation_action_button(
    action: LoadBoardReconciliationAction,
    load: &LoadBoardLoad,
    events: &[LoadBoardEvent],
    permissions: &[String],
    action_message: RwSignal<Option<String>>,
    refresh_tick: RwSignal<usize>,
) -> View {
    let plan = action.plan(load, events, permissions);
    let button_label = plan.label;
    let disabled_reason = plan.disabled_reason;
    let load_number = load.load_number.clone();
    view! {
        <button
            type="button"
            disabled=!plan.enabled
            title=disabled_reason
            on:click=move |_| {
                if !plan.enabled {
                    return;
                }
                if !load_board_confirm_message(action.confirmation_message(&load_number)) {
                    action_message.set(Some("Action cancelled".to_string()));
                    return;
                }
                let plan = plan.clone();
                spawn_local(async move {
                    action_message.set(Some(format!("Submitting {}", plan.label)));
                    let request = Request::post(&plan.route)
                        .header("x-sabertms-csrf", "loads.v1")
                        .header("idempotency-key", &plan.idempotency_key)
                        .json(&serde_json::json!({ "note": plan.note }));
                    match request {
                        Ok(request) => match request.send().await {
                            Ok(response) if response.ok() => {
                                action_message.set(Some(action.success_message().to_string()));
                                refresh_tick.update(|tick| *tick += 1);
                            }
                            Ok(response) => {
                                action_message.set(Some(load_board_reconciliation_action_error_message(response.status())));
                            }
                            Err(_) => action_message.set(Some("Backend unavailable".to_string())),
                        },
                        Err(_) => action_message.set(Some("Backend unavailable".to_string())),
                    }
                });
            }
        >
            {load_board_icon_view(LoadBoardIcon::Inspector)}
            <span>{button_label}</span>
        </button>
    }
    .into_view()
}

fn load_board_reconciliation_action_error_message(status: u16) -> String {
    match status {
        401 | 403 => "Not permitted".to_string(),
        404 => "Reconciliation record not found".to_string(),
        409 => "Refresh before trying again".to_string(),
        429 => "Try again shortly".to_string(),
        500..=599 => "Backend unavailable".to_string(),
        _ => "Reconciliation action failed".to_string(),
    }
}

fn load_board_reconciliation_event_id(events: &[LoadBoardEvent]) -> Option<String> {
    events
        .iter()
        .find(|event| load_board_event_is_reconciliation_review(event))
        .map(|event| event.id.trim().to_string())
        .filter(|id| !id.is_empty())
}

fn load_board_event_is_reconciliation_review(event: &LoadBoardEvent) -> bool {
    let text = format!(
        "{} {} {}",
        event.event_type, event.category, event.event_data
    );
    event.event_type == "load_reconciliation_failed"
        || load_board_reconciliation_task_from_text(&text).is_some()
}

fn load_board_reconciliation_action_idempotency_key(
    action: LoadBoardReconciliationAction,
    load: &LoadBoardLoad,
    event_id: Option<&str>,
) -> String {
    format!(
        "loadboards-reconciliation-{}-{}-{}",
        action.id(),
        load_board_idempotency_token(&load.id),
        load_board_idempotency_token(event_id.unwrap_or("load"))
    )
}

fn load_board_operator_action_button(
    action: LoadBoardOperatorAction,
    load: &LoadBoardLoad,
    permissions: &[String],
    action_message: RwSignal<Option<String>>,
    refresh_tick: RwSignal<usize>,
    loads: RwSignal<Vec<LoadBoardLoad>>,
) -> View {
    let enabled = load_board_action_enabled(action, load, permissions);
    let reason = load_board_action_disabled_reason(action, load, permissions);
    let load = load.clone();
    view! {
        <button
            type="button"
            disabled=!enabled
            title=reason.clone()
            on:click=move |_| {
                if !enabled {
                    return;
                }
                let load = load.clone();
                if !load_board_confirm_message(load_board_operator_confirmation_message(action, &load)) {
                    action_message.set(Some(format!("{} cancelled", action.label())));
                    return;
                }
                spawn_local(async move {
                    action_message.set(Some(format!("Queueing {}", action.label())));
                    let mut optimistic_snapshot = None;
                    loads.update(|rows| {
                        optimistic_snapshot =
                            load_board_apply_safe_optimistic_action(rows, &load.id, action);
                    });
                    let route = action.route(&load.id);
                    let idempotency_key = load_board_action_idempotency_key(&load, action);
                    let payload = load_board_action_payload(&load, action);
                    let request = Request::post(&route)
                        .header("x-sabertms-csrf", "loads.v1")
                        .header("idempotency-key", &idempotency_key)
                        .json(&payload);
                    let request = match request {
                        Ok(request) => request.send().await,
                        Err(_) => {
                            load_board_rollback_optimistic_if_needed(
                                &mut optimistic_snapshot,
                                loads,
                                None,
                            );
                            action_message.set(Some("Backend unavailable".to_string()));
                            return;
                        }
                    };
                    match request {
                        Ok(response) if response.ok() => {
                            action_message.set(Some(action.success_message().to_string()));
                            refresh_tick.update(|tick| *tick += 1);
                        }
                        Ok(response) => {
                            let status = response.status();
                            load_board_rollback_optimistic_if_needed(
                                &mut optimistic_snapshot,
                                loads,
                                Some(status),
                            );
                            action_message.set(Some(load_board_action_error_message(status, action)));
                            if load_board_action_response_requires_refresh(status) {
                                refresh_tick.update(|tick| *tick += 1);
                            }
                        }
                        Err(_) => {
                            load_board_rollback_optimistic_if_needed(
                                &mut optimistic_snapshot,
                                loads,
                                None,
                            );
                            action_message.set(Some("Backend unavailable".to_string()));
                        }
                    }
                });
            }
        >
            {load_board_icon_view(match action {
                LoadBoardOperatorAction::Push => LoadBoardIcon::Queue,
                LoadBoardOperatorAction::Withdraw => LoadBoardIcon::Withdraw,
                LoadBoardOperatorAction::Close => LoadBoardIcon::Close,
                LoadBoardOperatorAction::Requeue => LoadBoardIcon::Retry,
            })}
            <span>{action.label()}</span>
            {if enabled {
                view! {}.into_view()
            } else {
                view! { <small>{reason}</small> }.into_view()
            }}
        </button>
    }
    .into_view()
}

fn load_board_apply_safe_optimistic_action(
    loads: &mut [LoadBoardLoad],
    load_id: &str,
    action: LoadBoardOperatorAction,
) -> Option<LoadBoardOptimisticSnapshot> {
    let load = loads.iter_mut().find(|load| load.id == load_id)?;
    let preview_state = load_board_safe_optimistic_state(load, action)?;
    let previous = load.clone();
    load.stloads_state = Some(preview_state.to_string());
    Some(LoadBoardOptimisticSnapshot {
        load_id: previous.id.clone(),
        previous,
    })
}

fn load_board_rollback_safe_optimistic_action(
    loads: &mut [LoadBoardLoad],
    snapshot: LoadBoardOptimisticSnapshot,
) -> bool {
    let Some(load) = loads.iter_mut().find(|load| load.id == snapshot.load_id) else {
        return false;
    };
    *load = snapshot.previous;
    true
}

fn load_board_rollback_optimistic_if_needed(
    snapshot: &mut Option<LoadBoardOptimisticSnapshot>,
    loads: RwSignal<Vec<LoadBoardLoad>>,
    status: Option<u16>,
) {
    if !load_board_action_should_rollback_optimistic_failure(status) {
        return;
    }
    if let Some(snapshot) = snapshot.take() {
        loads.update(|rows| {
            load_board_rollback_safe_optimistic_action(rows, snapshot);
        });
    }
}

fn load_board_action_should_rollback_optimistic_failure(status: Option<u16>) -> bool {
    status
        .map(|status| !(200..300).contains(&status))
        .unwrap_or(true)
}

fn load_board_safe_optimistic_state(
    load: &LoadBoardLoad,
    action: LoadBoardOperatorAction,
) -> Option<&'static str> {
    let state = normalized_board_state(load.stloads_state.as_deref(), &load.status);
    load_board_posting_lifecycle_next_state(
        load_board_posting_lifecycle_state_for_operator(state),
        load_board_posting_lifecycle_action_for_operator(action),
    )
}

fn load_board_posting_lifecycle_state_for_operator(state: &str) -> &str {
    match state {
        "ready" | "not_posted" => "draft",
        other => other,
    }
}

fn load_board_posting_lifecycle_action_for_operator(
    action: LoadBoardOperatorAction,
) -> &'static str {
    match action {
        LoadBoardOperatorAction::Push => "queue",
        LoadBoardOperatorAction::Withdraw => "withdraw",
        LoadBoardOperatorAction::Close => "close",
        LoadBoardOperatorAction::Requeue => "retry",
    }
}

fn load_board_posting_lifecycle_states() -> Vec<&'static str> {
    vec![
        "draft",
        "queued",
        "posted",
        "refreshed",
        "booked",
        "failed",
        "withdrawn",
        "expired",
        "closed",
        "canceled",
    ]
}

fn load_board_posting_lifecycle_next_state(from: &str, action: &str) -> Option<&'static str> {
    match (from, action) {
        ("draft", "queue") => Some("queued"),
        ("queued", "provider_posted") => Some("posted"),
        ("posted", "refresh") => Some("refreshed"),
        ("refreshed", "provider_posted") => Some("posted"),
        ("posted", "provider_booked") => Some("booked"),
        ("queued", "provider_failed") => Some("failed"),
        ("queued", "withdraw") | ("posted", "withdraw") => Some("withdrawn"),
        ("queued", "expire") => Some("expired"),
        ("posted", "close") | ("booked", "close") => Some("closed"),
        ("queued", "cancel") => Some("canceled"),
        ("failed" | "withdrawn" | "expired" | "canceled", "retry") => Some("queued"),
        _ => None,
    }
}

fn load_board_posting_lifecycle_denial_reason(
    from: &str,
    action: &str,
    permissions: &[String],
    stale_state: bool,
    provider_failure: bool,
) -> &'static str {
    if let Some(operator_action) = load_board_posting_lifecycle_operator_action(action) {
        if !load_board_has_action_permission(operator_action, permissions) {
            return "Not permitted";
        }
    } else if !load_board_has_stloads_permission(permissions) {
        return "Not permitted";
    }
    if stale_state {
        return "Stale state";
    }
    if provider_failure {
        return "Provider failure";
    }
    if load_board_posting_lifecycle_next_state(from, action).is_none() {
        return "Invalid transition";
    }
    "Ready"
}

fn load_board_posting_lifecycle_operator_action(action: &str) -> Option<LoadBoardOperatorAction> {
    match action {
        "queue" => Some(LoadBoardOperatorAction::Push),
        "withdraw" => Some(LoadBoardOperatorAction::Withdraw),
        "close" => Some(LoadBoardOperatorAction::Close),
        "retry" => Some(LoadBoardOperatorAction::Requeue),
        _ => None,
    }
}

fn load_board_posting_lifecycle_mutation_evidence(
    action: &str,
    load_id: &str,
) -> LoadBoardPostingLifecycleEvidence {
    let route = match load_board_posting_lifecycle_operator_action(action) {
        Some(operator_action) => operator_action.route(load_id),
        None if action == "refresh" => {
            format!("/api/loadboard/loads?selected_id={load_id}&limit=1")
        }
        None => "/api/loadboard/stloads/webhooks/status".to_string(),
    };
    LoadBoardPostingLifecycleEvidence {
        route,
        audit_event: load_board_posting_lifecycle_audit_event(action),
        idempotency_key: format!("loadboard-lifecycle-{action}-{load_id}"),
    }
}

fn load_board_posting_lifecycle_audit_event(action: &str) -> &'static str {
    match action {
        "queue" => "loadboard_posting_lifecycle_queued",
        "provider_posted" => "loadboard_posting_lifecycle_posted",
        "refresh" => "loadboard_posting_lifecycle_refreshed",
        "provider_booked" => "loadboard_posting_lifecycle_booked",
        "provider_failed" => "loadboard_posting_lifecycle_failed",
        "withdraw" => "loadboard_posting_lifecycle_withdrawn",
        "expire" => "loadboard_posting_lifecycle_expired",
        "close" => "loadboard_posting_lifecycle_closed",
        "cancel" => "loadboard_posting_lifecycle_canceled",
        "retry" => "loadboard_posting_lifecycle_retried",
        _ => "loadboard_posting_lifecycle_mutated",
    }
}

fn load_board_posting_lifecycle_audit_fields() -> Vec<&'static str> {
    vec![
        "actor",
        "company",
        "source load",
        "provider record",
        "reason",
        "timestamp",
        "idempotency key",
        "audit event",
    ]
}

fn load_board_duplicate_posting_key(candidate: &LoadBoardDuplicatePostingCandidate) -> String {
    [
        load_board_duplicate_posting_token(&candidate.load_id),
        load_board_duplicate_posting_token(&candidate.lane),
        load_board_duplicate_posting_token(&candidate.customer_rule),
        load_board_duplicate_posting_provider_bucket(&candidate.provider_state).to_string(),
        load_board_duplicate_posting_token(&candidate.visibility_profile),
    ]
    .join("|")
}

fn load_board_duplicate_posting_decision(
    candidate: &LoadBoardDuplicatePostingCandidate,
    existing: &[LoadBoardDuplicatePostingCandidate],
) -> LoadBoardDuplicatePostingDecision {
    let duplicate_key = load_board_duplicate_posting_key(candidate);
    let duplicate_active_post = existing
        .iter()
        .any(|existing| load_board_duplicate_posting_key(existing) == duplicate_key);

    if duplicate_active_post && !candidate.approved_repost {
        return LoadBoardDuplicatePostingDecision {
            allowed: false,
            reason: "Duplicate active posting",
            audit_event: "loadboard_duplicate_posting_blocked",
            idempotency_key: candidate.idempotency_key.clone(),
        };
    }

    LoadBoardDuplicatePostingDecision {
        allowed: true,
        reason: if duplicate_active_post {
            "Approved repost"
        } else {
            "Ready"
        },
        audit_event: if duplicate_active_post {
            "loadboard_duplicate_posting_allowed_repost"
        } else {
            "loadboard_duplicate_posting_checked"
        },
        idempotency_key: candidate.idempotency_key.clone(),
    }
}

fn load_board_bulk_duplicate_posting_review(
    candidates: &[LoadBoardDuplicatePostingCandidate],
) -> LoadBoardBulkDuplicatePostingReview {
    let mut existing = Vec::new();
    let mut allowed = 0usize;
    let mut blocked = 0usize;

    for candidate in candidates {
        let decision = load_board_duplicate_posting_decision(candidate, &existing);
        if decision.allowed {
            allowed += 1;
            existing.push(candidate.clone());
        } else {
            blocked += 1;
        }
    }

    LoadBoardBulkDuplicatePostingReview {
        checked: candidates.len(),
        allowed,
        blocked,
    }
}

fn load_board_duplicate_posting_checkpoints() -> Vec<&'static str> {
    vec!["create", "retry", "refresh", "bulk posting"]
}

fn load_board_duplicate_posting_audit_events() -> Vec<&'static str> {
    vec![
        "loadboard_duplicate_posting_checked",
        "loadboard_duplicate_posting_blocked",
        "loadboard_duplicate_posting_allowed_repost",
        "loadboard_duplicate_posting_idempotency_replay",
    ]
}

fn load_board_duplicate_posting_provider_bucket(provider_state: &str) -> &'static str {
    if matches!(
        load_board_posting_lifecycle_state_for_operator(normalized_board_state(
            Some(provider_state),
            provider_state,
        )),
        "queued" | "posted" | "refreshed" | "booked"
    ) {
        "active"
    } else {
        "inactive"
    }
}

fn load_board_duplicate_posting_token(value: &str) -> String {
    let mut token = String::new();
    let mut previous_dash = false;
    for character in value.trim().chars().flat_map(char::to_lowercase) {
        if character.is_ascii_alphanumeric() {
            token.push(character);
            previous_dash = false;
        } else if !previous_dash && !token.is_empty() {
            token.push('-');
            previous_dash = true;
        }
    }
    token.trim_matches('-').to_string()
}

fn load_board_carrier_response_actions() -> Vec<&'static str> {
    vec![
        "view",
        "accept",
        "reject",
        "counter",
        "ask question",
        "expire",
        "assign owner",
        "convert to load work",
    ]
}

fn load_board_carrier_response_links(
    response: &LoadBoardCarrierResponseWorkflowRecord,
) -> Vec<(&'static str, &str)> {
    let mut links = vec![
        ("load", response.load_id.as_str()),
        ("carrier", response.carrier_id.as_str()),
        ("contact", response.contact_id.as_str()),
        ("rate", response.rate_id.as_str()),
        ("lane", response.lane_id.as_str()),
    ];
    links.extend(
        response
            .document_ids
            .iter()
            .map(|id| ("document", id.as_str())),
    );
    links.extend(response.task_ids.iter().map(|id| ("task", id.as_str())));
    links.extend(
        response
            .audit_event_ids
            .iter()
            .map(|id| ("audit", id.as_str())),
    );
    links
}

fn load_board_carrier_response_decision(
    response: &LoadBoardCarrierResponseWorkflowRecord,
    action: LoadBoardCarrierResponseAction,
    permissions: &[String],
    expected_row_version: u64,
) -> LoadBoardCarrierResponseDecision {
    let disabled_reason = if !load_board_carrier_response_permission(action, permissions) {
        Some("Not permitted")
    } else if response.row_version != expected_row_version {
        Some("Stale response")
    } else {
        None
    };
    LoadBoardCarrierResponseDecision {
        route: load_board_carrier_response_route(action),
        audit_event: load_board_carrier_response_audit_event(action),
        notification_event: load_board_carrier_response_notification_event(action),
        disabled_reason,
    }
}

fn load_board_carrier_response_route(action: LoadBoardCarrierResponseAction) -> &'static str {
    match action {
        LoadBoardCarrierResponseAction::View => "GET /api/loadboard/stloads/carrier-responses/:id",
        LoadBoardCarrierResponseAction::Accept => {
            "POST /api/loadboard/stloads/carrier-responses/:id/accept"
        }
        LoadBoardCarrierResponseAction::Reject => {
            "POST /api/loadboard/stloads/carrier-responses/:id/reject"
        }
        LoadBoardCarrierResponseAction::Counter => {
            "POST /api/loadboard/stloads/carrier-responses/:id/counter"
        }
        LoadBoardCarrierResponseAction::AskQuestion => {
            "POST /api/loadboard/stloads/carrier-responses/:id/question"
        }
        LoadBoardCarrierResponseAction::Expire => {
            "POST /api/loadboard/stloads/carrier-responses/:id/expire"
        }
        LoadBoardCarrierResponseAction::AssignOwner => {
            "POST /api/loadboard/stloads/carrier-responses/:id/assign-owner"
        }
        LoadBoardCarrierResponseAction::ConvertToLoadWork => {
            "POST /api/loadboard/stloads/carrier-responses/:id/convert-load-work"
        }
    }
}

fn load_board_carrier_response_permission(
    action: LoadBoardCarrierResponseAction,
    permissions: &[String],
) -> bool {
    let allowed = match action {
        LoadBoardCarrierResponseAction::View => &[
            "loads.read",
            "loads.stloads",
            "loads.admin",
            "search.read",
            "search.admin",
        ][..],
        LoadBoardCarrierResponseAction::ConvertToLoadWork => &[
            "loads.stloads",
            "loads.write",
            "loads.admin",
            "tasks.create",
            "tasks.admin",
            "search.admin",
        ],
        _ => &[
            "loads.stloads",
            "loads.write",
            "loads.admin",
            "search.loads",
            "search.admin",
        ],
    };
    load_board_has_permission(permissions, allowed)
}

fn load_board_carrier_response_notification_event(
    action: LoadBoardCarrierResponseAction,
) -> Option<&'static str> {
    match action {
        LoadBoardCarrierResponseAction::View => None,
        LoadBoardCarrierResponseAction::ConvertToLoadWork => {
            Some("loadboard_carrier_response_converted_to_load_work")
        }
        _ => Some("loadboard_carrier_response_action_required"),
    }
}

fn load_board_carrier_response_notification_events() -> Vec<&'static str> {
    vec![
        "loadboard_carrier_response_received",
        "loadboard_carrier_response_action_required",
        "loadboard_carrier_response_converted_to_load_work",
    ]
}

fn load_board_carrier_response_audit_event(action: LoadBoardCarrierResponseAction) -> &'static str {
    match action {
        LoadBoardCarrierResponseAction::View => "loadboard_carrier_response_viewed",
        LoadBoardCarrierResponseAction::Accept => "loadboard_carrier_response_accepted",
        LoadBoardCarrierResponseAction::Reject => "loadboard_carrier_response_rejected",
        LoadBoardCarrierResponseAction::Counter => "loadboard_carrier_response_countered",
        LoadBoardCarrierResponseAction::AskQuestion => "loadboard_carrier_response_question_asked",
        LoadBoardCarrierResponseAction::Expire => "loadboard_carrier_response_expired",
        LoadBoardCarrierResponseAction::AssignOwner => "loadboard_carrier_response_owner_assigned",
        LoadBoardCarrierResponseAction::ConvertToLoadWork => "loadboard_carrier_response_converted",
    }
}

fn load_board_carrier_response_audit_events() -> Vec<&'static str> {
    vec![
        "loadboard_carrier_response_viewed",
        "loadboard_carrier_response_accepted",
        "loadboard_carrier_response_rejected",
        "loadboard_carrier_response_countered",
        "loadboard_carrier_response_question_asked",
        "loadboard_carrier_response_expired",
        "loadboard_carrier_response_owner_assigned",
        "loadboard_carrier_response_converted",
    ]
}

fn load_board_action_enabled(
    action: LoadBoardOperatorAction,
    load: &LoadBoardLoad,
    permissions: &[String],
) -> bool {
    if !load_board_has_action_permission(action, permissions)
        || load.id.trim().is_empty()
        || load.load_number.trim().is_empty()
        || load_board_stloads_unavailable(load)
    {
        return false;
    }

    match action {
        LoadBoardOperatorAction::Push => {
            load_board_push_disabled_reason(load, permissions) == "Ready"
        }
        LoadBoardOperatorAction::Withdraw
        | LoadBoardOperatorAction::Close
        | LoadBoardOperatorAction::Requeue => {
            load_board_safe_optimistic_state(load, action).is_some()
        }
    }
}

fn load_board_action_disabled_reason(
    action: LoadBoardOperatorAction,
    load: &LoadBoardLoad,
    permissions: &[String],
) -> String {
    load_board_action_disabled_reason_at(action, load, permissions, browser_utc_now())
}

fn load_board_action_disabled_reason_at(
    action: LoadBoardOperatorAction,
    load: &LoadBoardLoad,
    permissions: &[String],
    now: DateTime<Utc>,
) -> String {
    if !load_board_has_action_permission(action, permissions) {
        return "Not permitted".to_string();
    }
    if load.id.trim().is_empty() || load.load_number.trim().is_empty() {
        return "Missing load data".to_string();
    }
    if load_board_stloads_unavailable(load) {
        return "STLoads unavailable".to_string();
    }
    let state = normalized_board_state(load.stloads_state.as_deref(), &load.status);
    if matches!(
        load_board_freshness_label_at(load, now).as_str(),
        label if label.starts_with("Refresh required")
    ) && !matches!(state, "ready" | "not_posted")
    {
        return "Refresh required".to_string();
    }
    match action {
        LoadBoardOperatorAction::Push => load_board_push_disabled_reason(load, permissions),
        LoadBoardOperatorAction::Withdraw => match state {
            "queued" | "posted" => "Ready".to_string(),
            "booked" => "Booked loads cannot be withdrawn here".to_string(),
            "withdrawn" => "Already withdrawn".to_string(),
            "closed" => "Already closed".to_string(),
            _ => "Not posted".to_string(),
        },
        LoadBoardOperatorAction::Close => match state {
            "posted" | "booked" => "Ready".to_string(),
            "closed" => "Already closed".to_string(),
            "withdrawn" => "Already withdrawn".to_string(),
            _ => "Not posted".to_string(),
        },
        LoadBoardOperatorAction::Requeue => match state {
            "failed" | "withdrawn" | "expired" | "canceled" => "Ready".to_string(),
            "queued" => "Already queued".to_string(),
            "posted" | "booked" => "Already posted".to_string(),
            _ => "No failed handoff".to_string(),
        },
    }
}

fn load_board_action_enabled_for_provider_outage(
    action: LoadBoardOperatorAction,
    load: &LoadBoardLoad,
    permissions: &[String],
    outage_error: Option<&str>,
) -> bool {
    load_board_has_action_permission(action, permissions)
        && load_board_action_disabled_reason_for_provider_outage(
            action,
            load,
            permissions,
            outage_error,
        ) == "Queued until STLoads returns"
}

fn load_board_action_disabled_reason_for_provider_outage(
    action: LoadBoardOperatorAction,
    load: &LoadBoardLoad,
    permissions: &[String],
    outage_error: Option<&str>,
) -> String {
    if load_board_provider_outage_mode(outage_error).is_none() {
        return load_board_action_disabled_reason(action, load, permissions);
    }
    if !load_board_has_action_permission(action, permissions) {
        return "Not permitted".to_string();
    }
    if load.id.trim().is_empty() || load.load_number.trim().is_empty() {
        return "Missing load data".to_string();
    }

    match load_board_provider_outage_action_rule(action).behavior {
        LoadBoardOutageBehavior::Queued => match action {
            LoadBoardOperatorAction::Push => {
                let issues = publish_readiness_issues(load);
                if issues.is_empty()
                    && matches!(
                        normalized_board_state(load.stloads_state.as_deref(), &load.status),
                        "not_posted" | "draft"
                    )
                {
                    "Queued until STLoads returns".to_string()
                } else if issues.is_empty() {
                    "Not eligible".to_string()
                } else {
                    issues.join(", ")
                }
            }
            LoadBoardOperatorAction::Requeue => {
                if matches!(
                    normalized_board_state(load.stloads_state.as_deref(), &load.status),
                    "failed" | "withdrawn" | "expired" | "canceled" | "not_posted" | "draft"
                ) {
                    "Queued until STLoads returns".to_string()
                } else {
                    "No failed handoff".to_string()
                }
            }
            LoadBoardOperatorAction::Withdraw | LoadBoardOperatorAction::Close => {
                "Blocked until STLoads returns".to_string()
            }
        },
        LoadBoardOutageBehavior::Blocked => "Blocked until STLoads returns".to_string(),
        LoadBoardOutageBehavior::Hidden => "Hidden until STLoads returns".to_string(),
        LoadBoardOutageBehavior::ReadOnly => "Read-only".to_string(),
    }
}

fn load_board_stloads_unavailable(load: &LoadBoardLoad) -> bool {
    let text = format!(
        "{} {}",
        load.stloads_state.as_deref().unwrap_or_default(),
        load.status
    )
    .to_ascii_lowercase();
    text.contains("stloads unavailable")
        || text.contains("stloads_unavailable")
        || text.contains("provider unavailable")
}

fn load_board_can_push_to_stloads(load: &LoadBoardLoad, permissions: &[String]) -> bool {
    load_board_action_enabled(LoadBoardOperatorAction::Push, load, permissions)
}

fn load_board_can_withdraw_from_stloads(load: &LoadBoardLoad, permissions: &[String]) -> bool {
    load_board_action_enabled(LoadBoardOperatorAction::Withdraw, load, permissions)
}

fn load_board_has_stloads_permission(permissions: &[String]) -> bool {
    load_board_has_permission(
        permissions,
        &[
            "loads.stloads",
            "loads.write",
            "loads.admin",
            "search.loads",
            "search.admin",
        ],
    )
}

fn load_board_can_read_board_state(permissions: &[String]) -> bool {
    load_board_has_permission(
        permissions,
        &[
            "loads.read",
            "loads.stloads",
            "loads.write",
            "loads.push",
            "loads.withdraw",
            "loads.close",
            "loads.retry",
            "loads.requeue",
            "loads.export",
            "loads.admin",
            "search.read",
            "search.loads",
            "search.admin",
        ],
    )
}

fn load_board_has_action_permission(
    action: LoadBoardOperatorAction,
    permissions: &[String],
) -> bool {
    if load_board_has_stloads_permission(permissions) {
        return true;
    }
    let allowed: &[&str] = match action {
        LoadBoardOperatorAction::Push => &["loads.push", "loads.admin", "search.admin"],
        LoadBoardOperatorAction::Withdraw => &["loads.withdraw", "loads.admin", "search.admin"],
        LoadBoardOperatorAction::Close => &["loads.close", "loads.admin", "search.admin"],
        LoadBoardOperatorAction::Requeue => &[
            "loads.retry",
            "loads.requeue",
            "loads.admin",
            "search.admin",
        ],
    };
    load_board_has_permission(permissions, allowed)
}

fn load_board_can_retry_failed_sync(permissions: &[String]) -> bool {
    load_board_has_permission(
        permissions,
        &[
            "loads.retry",
            "loads.requeue",
            "loads.stloads",
            "loads.write",
            "loads.admin",
            "search.loads",
            "search.admin",
        ],
    )
}

fn load_board_can_view_financial_fields(permissions: &[String]) -> bool {
    load_board_has_permission(
        permissions,
        &[
            "loads.financials",
            "loads.rate",
            "loads.admin",
            "search.accounting",
            "search.admin",
        ],
    )
}

fn load_board_has_export_permission(permissions: &[String]) -> bool {
    load_board_has_permission(
        permissions,
        &[
            "loads.export",
            "loads.admin",
            "search.export",
            "search.admin",
        ],
    )
}

fn load_board_has_permission(permissions: &[String], allowed: &[&str]) -> bool {
    permissions
        .iter()
        .map(|permission| permission.trim())
        .any(|permission| allowed.iter().any(|allowed| permission == *allowed))
}

fn load_board_push_disabled_reason(load: &LoadBoardLoad, permissions: &[String]) -> String {
    if !load_board_has_action_permission(LoadBoardOperatorAction::Push, permissions) {
        return "Not permitted".to_string();
    }
    let issues = publish_readiness_issues_for_permissions(load, permissions);
    if !issues.is_empty() {
        return issues.join(", ");
    }
    let public_board_decision = load_board_public_board_action_decision(load);
    if !public_board_decision.allowed {
        return public_board_decision.blocked_reasons.join(", ");
    }
    match normalized_board_state(load.stloads_state.as_deref(), &load.status) {
        "ready" | "not_posted" | "draft" => "Ready".to_string(),
        "queued" => "Already queued".to_string(),
        "posted" | "booked" => "Already posted".to_string(),
        "closed" | "withdrawn" => "Closed".to_string(),
        "failed" => "Use retry".to_string(),
        _ => "Not eligible".to_string(),
    }
}

fn load_board_bulk_queue_review(
    loads: &[LoadBoardLoad],
    selected_ids: &[String],
    permissions: &[String],
) -> LoadBoardBulkQueueReview {
    let queueable = selected_ids
        .iter()
        .filter_map(|id| loads.iter().find(|load| &load.id == id))
        .filter(|load| load_board_can_push_to_stloads(load, permissions))
        .cloned()
        .collect::<Vec<_>>();
    LoadBoardBulkQueueReview {
        selected: selected_ids.len(),
        skipped: selected_ids.len().saturating_sub(queueable.len()),
        queueable,
    }
}

fn load_board_bulk_queue_route(load: &LoadBoardLoad) -> String {
    LoadBoardOperatorAction::Push.route(&load.id)
}

fn load_board_bulk_queue_audit_note(load: &LoadBoardLoad) -> String {
    format!("bulk queue from load boards for {}", load.load_number)
}

fn load_board_bulk_queue_idempotency_key(load: &LoadBoardLoad, index: usize) -> String {
    let timestamp = js_sys::Date::now() as u64;
    load_board_bulk_queue_idempotency_key_with_timestamp(load, index, timestamp)
}

fn load_board_bulk_queue_idempotency_key_with_timestamp(
    load: &LoadBoardLoad,
    index: usize,
    timestamp: u64,
) -> String {
    format!("loadboard-bulk-queue:{}:{index}:{timestamp}", load.id)
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':') {
                ch
            } else {
                '-'
            }
        })
        .collect()
}

fn load_board_bulk_queue_result_message(queued: usize, failed: usize, skipped: usize) -> String {
    let mut parts = Vec::new();
    if load_board_partial_failure_label(queued, failed) == "Partial failure" {
        parts.push("Partial failure".to_string());
    }
    if queued > 0 {
        parts.push(format!("Queued {queued} for STLoads"));
    }
    if failed > 0 {
        parts.push(format!("{failed} failed"));
    }
    if skipped > 0 {
        parts.push(format!("{skipped} skipped"));
    }
    if parts.is_empty() {
        "No loads ready to queue".to_string()
    } else {
        parts.join("; ")
    }
}

fn load_board_bulk_withdraw_review(
    loads: &[LoadBoardLoad],
    selected_ids: &[String],
    permissions: &[String],
) -> LoadBoardBulkWithdrawReview {
    let withdrawable = selected_ids
        .iter()
        .filter_map(|id| loads.iter().find(|load| &load.id == id))
        .filter(|load| load_board_can_withdraw_from_stloads(load, permissions))
        .cloned()
        .collect::<Vec<_>>();
    LoadBoardBulkWithdrawReview {
        selected: selected_ids.len(),
        skipped: selected_ids.len().saturating_sub(withdrawable.len()),
        withdrawable,
    }
}

fn load_board_bulk_withdraw_route(load: &LoadBoardLoad) -> String {
    LoadBoardOperatorAction::Withdraw.route(&load.id)
}

fn load_board_bulk_withdraw_audit_note(load: &LoadBoardLoad) -> String {
    format!("bulk withdraw from load boards for {}", load.load_number)
}

fn load_board_bulk_withdraw_confirmation_message(eligible: usize, skipped: usize) -> String {
    if skipped > 0 {
        format!("Withdraw {eligible} selected loads from STLoads? {skipped} selected loads will be skipped.")
    } else {
        format!("Withdraw {eligible} selected loads from STLoads?")
    }
}

fn load_board_bulk_withdraw_confirm(eligible: usize, skipped: usize) -> bool {
    load_board_confirm_message(Some(load_board_bulk_withdraw_confirmation_message(
        eligible, skipped,
    )))
}

fn load_board_bulk_withdraw_idempotency_key(load: &LoadBoardLoad, index: usize) -> String {
    let timestamp = js_sys::Date::now() as u64;
    load_board_bulk_withdraw_idempotency_key_with_timestamp(load, index, timestamp)
}

fn load_board_bulk_withdraw_idempotency_key_with_timestamp(
    load: &LoadBoardLoad,
    index: usize,
    timestamp: u64,
) -> String {
    format!("loadboard-bulk-withdraw:{}:{index}:{timestamp}", load.id)
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':') {
                ch
            } else {
                '-'
            }
        })
        .collect()
}

fn load_board_bulk_withdraw_result_message(
    withdrawn: usize,
    failed: usize,
    skipped: usize,
) -> String {
    let mut parts = Vec::new();
    if load_board_partial_failure_label(withdrawn, failed) == "Partial failure" {
        parts.push("Partial failure".to_string());
    }
    if withdrawn > 0 {
        parts.push(format!("Withdrew {withdrawn} from STLoads"));
    }
    if failed > 0 {
        parts.push(format!("{failed} failed"));
    }
    if skipped > 0 {
        parts.push(format!("{skipped} skipped"));
    }
    if parts.is_empty() {
        "No loads ready to withdraw".to_string()
    } else {
        parts.join("; ")
    }
}

fn load_board_bulk_close_review(
    loads: &[LoadBoardLoad],
    selected_ids: &[String],
    permissions: &[String],
) -> LoadBoardBulkCloseReview {
    let closeable = selected_ids
        .iter()
        .filter_map(|id| loads.iter().find(|load| &load.id == id))
        .filter(|load| load_board_action_enabled(LoadBoardOperatorAction::Close, load, permissions))
        .cloned()
        .collect::<Vec<_>>();
    LoadBoardBulkCloseReview {
        selected: selected_ids.len(),
        skipped: selected_ids.len().saturating_sub(closeable.len()),
        closeable,
    }
}

fn load_board_bulk_close_route(load: &LoadBoardLoad) -> String {
    LoadBoardOperatorAction::Close.route(&load.id)
}

fn load_board_bulk_close_audit_note(load: &LoadBoardLoad) -> String {
    format!("bulk close from load boards for {}", load.load_number)
}

fn load_board_bulk_close_confirmation_message(eligible: usize, skipped: usize) -> String {
    if skipped > 0 {
        format!(
            "Close {eligible} selected loads on STLoads? {skipped} selected loads will be skipped."
        )
    } else {
        format!("Close {eligible} selected loads on STLoads?")
    }
}

fn load_board_bulk_close_confirm(eligible: usize, skipped: usize) -> bool {
    load_board_confirm_message(Some(load_board_bulk_close_confirmation_message(
        eligible, skipped,
    )))
}

fn load_board_bulk_close_idempotency_key(load: &LoadBoardLoad, index: usize) -> String {
    let timestamp = js_sys::Date::now() as u64;
    load_board_bulk_close_idempotency_key_with_timestamp(load, index, timestamp)
}

fn load_board_bulk_close_idempotency_key_with_timestamp(
    load: &LoadBoardLoad,
    index: usize,
    timestamp: u64,
) -> String {
    format!("loadboard-bulk-close:{}:{index}:{timestamp}", load.id)
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':') {
                ch
            } else {
                '-'
            }
        })
        .collect()
}

fn load_board_bulk_close_result_message(closed: usize, failed: usize, skipped: usize) -> String {
    let mut parts = Vec::new();
    if load_board_partial_failure_label(closed, failed) == "Partial failure" {
        parts.push("Partial failure".to_string());
    }
    if closed > 0 {
        parts.push(format!("Closed {closed} on STLoads"));
    }
    if failed > 0 {
        parts.push(format!("{failed} failed"));
    }
    if skipped > 0 {
        parts.push(format!("{skipped} skipped"));
    }
    if parts.is_empty() {
        "No loads ready to close".to_string()
    } else {
        parts.join("; ")
    }
}

fn load_board_bulk_export(
    rows: &[LoadBoardLoad],
    filters: &LoadBoardFilters,
    view: LoadBoardView,
    permissions: &[String],
    loading: bool,
) -> LoadBoardBulkExport {
    let row_count = rows.len();
    let capped_count = row_count.min(LOAD_BOARD_BULK_EXPORT_MAX_ROWS);
    let enabled = !loading && load_board_has_export_permission(permissions) && capped_count > 0;
    let reason = if loading {
        "Loading"
    } else if !load_board_has_export_permission(permissions) {
        "Not permitted"
    } else if capped_count == 0 {
        "No records to export"
    } else {
        "Ready"
    };

    LoadBoardBulkExport {
        enabled,
        url: load_board_bulk_export_url(rows, filters, view),
        row_count,
        capped_count,
        reason,
        loading,
    }
}

fn load_board_bulk_export_url(
    rows: &[LoadBoardLoad],
    filters: &LoadBoardFilters,
    view: LoadBoardView,
) -> String {
    let mut params = Vec::<String>::new();
    push_load_board_export_param(&mut params, "archive_scope", "all");
    push_load_board_export_param(&mut params, "sort", &load_board_export_sort(filters));
    push_load_board_export_param(
        &mut params,
        "selected_ids",
        &load_board_export_selected_ids(rows),
    );
    push_load_board_export_param(&mut params, "q", &filters.search);
    push_load_board_export_param(&mut params, "status", &filters.board_status);
    push_load_board_export_param(&mut params, "customer", &filters.customer);
    push_load_board_export_param(&mut params, "owner", &filters.posted_by);
    push_load_board_export_param(&mut params, "stloads_state", load_board_export_state(view));

    if params.is_empty() {
        LOAD_BOARD_EXPORT_ROUTE.to_string()
    } else {
        format!("{LOAD_BOARD_EXPORT_ROUTE}?{}", params.join("&"))
    }
}

fn load_board_export_selected_ids(rows: &[LoadBoardLoad]) -> String {
    rows.iter()
        .take(LOAD_BOARD_BULK_EXPORT_MAX_ROWS)
        .map(|load| load.id.trim())
        .filter(|id| !id.is_empty())
        .collect::<Vec<_>>()
        .join(",")
}

fn load_board_filter_loads_for_company(
    loads: Vec<LoadBoardLoad>,
    session_company: Option<&str>,
) -> Vec<LoadBoardLoad> {
    loads
        .into_iter()
        .filter(|load| {
            load_board_record_is_in_session_company(load.company_name.as_deref(), session_company)
        })
        .collect()
}

fn load_board_filter_webhook_events_for_company(
    events: Vec<StloadsWebhookEvent>,
    session_company: Option<&str>,
) -> Vec<StloadsWebhookEvent> {
    events
        .into_iter()
        .filter(|event| {
            load_board_record_is_in_session_company(event.company_name.as_deref(), session_company)
        })
        .collect()
}

fn load_board_filter_events_for_company(
    events: Vec<LoadBoardEvent>,
    session_company: Option<&str>,
) -> Vec<LoadBoardEvent> {
    events
        .into_iter()
        .filter(|event| {
            load_board_record_is_in_session_company(event.company_name.as_deref(), session_company)
        })
        .collect()
}

fn load_board_record_is_in_session_company(
    record_company: Option<&str>,
    session_company: Option<&str>,
) -> bool {
    let Some(record_company) = load_board_normalized_company(record_company) else {
        return true;
    };
    let Some(session_company) = load_board_normalized_company(session_company) else {
        return false;
    };
    record_company == session_company
}

fn load_board_normalized_company(company: Option<&str>) -> Option<String> {
    company
        .map(str::trim)
        .filter(|company| !company.is_empty())
        .map(|company| company.to_ascii_lowercase())
}

fn load_board_export_sort(filters: &LoadBoardFilters) -> String {
    match filters.sort.trim() {
        "updated_asc" => "updated_asc".to_string(),
        "customer_asc" => "customer_asc".to_string(),
        "origin_asc" => "origin_asc".to_string(),
        "destination_asc" => "destination_asc".to_string(),
        "posted_desc" | "updated_desc" | "status_asc" | "equipment_asc" | "failures_desc"
        | "retries_desc" => "updated_desc".to_string(),
        _ => "updated_desc".to_string(),
    }
}

fn load_board_export_state(view: LoadBoardView) -> &'static str {
    match view {
        LoadBoardView::PostingQueue | LoadBoardView::Queued => "queued",
        LoadBoardView::Posted => "posted",
        LoadBoardView::Booked => "booked",
        LoadBoardView::Failed | LoadBoardView::SyncErrors => "failed",
        LoadBoardView::Withdrawn => "withdrawn",
        LoadBoardView::Closed => "closed",
        _ => "",
    }
}

fn push_load_board_export_param(params: &mut Vec<String>, key: &str, value: &str) {
    let value = value.trim();
    if value.is_empty() {
        return;
    }
    params.push(format!("{key}={}", urlencoding::encode(value)));
}

fn load_board_bulk_export_summary(export: &LoadBoardBulkExport) -> String {
    if export.loading {
        return "Preparing export".to_string();
    }
    if export.reason == "Not permitted" {
        return "Export not permitted".to_string();
    }
    if export.row_count == 0 {
        return "No records to export".to_string();
    }
    if export.row_count > export.capped_count {
        format!(
            "Export first {} of {} filtered records",
            export.capped_count, export.row_count
        )
    } else {
        format!("Export {} filtered records", export.row_count)
    }
}

fn load_board_action_idempotency_key(
    load: &LoadBoardLoad,
    action: LoadBoardOperatorAction,
) -> String {
    let timestamp = js_sys::Date::now() as u64;
    format!("loadboard-{}:{}:{timestamp}", action.label(), load.id)
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':') {
                ch
            } else {
                '-'
            }
        })
        .collect()
}

fn load_board_action_payload(
    load: &LoadBoardLoad,
    action: LoadBoardOperatorAction,
) -> serde_json::Value {
    serde_json::json!({
        "action": action.label(),
        "load_id": load.id,
        "expected_updated_at": load.updated_at,
    })
}

fn load_board_action_error_message(status: u16, action: LoadBoardOperatorAction) -> String {
    if status == 409 {
        format!("Conflict; refresh before retrying {}", action.label())
    } else {
        load_board_error_message_for_status(status, LoadBoardErrorSurface::Mutation)
    }
}

fn load_board_action_response_requires_refresh(status: u16) -> bool {
    status == 409
}

fn load_board_last_request(events: &[LoadBoardEvent]) -> String {
    events
        .iter()
        .find(|event| {
            let value = event.event_type.to_ascii_lowercase();
            value.contains("push") || value.contains("request") || value.contains("queued")
        })
        .map(|event| {
            format!(
                "{} at {}",
                load_board_event_label(event),
                compact_timestamp(&event.backend_timestamp)
            )
        })
        .unwrap_or_else(|| "No request recorded".to_string())
}

fn load_board_last_response(events: &[LoadBoardEvent]) -> String {
    events
        .iter()
        .find(|event| {
            let value = event.event_type.to_ascii_lowercase();
            value.contains("webhook")
                || value.contains("response")
                || value.contains("received")
                || value.contains("failed")
        })
        .map(|event| {
            format!(
                "{} at {}",
                load_board_event_result(event),
                compact_timestamp(&event.backend_timestamp)
            )
        })
        .unwrap_or_else(|| "No response recorded".to_string())
}

fn load_board_can_view_technical_details(permissions: &[String]) -> bool {
    load_board_has_permission(
        permissions,
        &[
            "loads.admin",
            "search.admin",
            "support.admin",
            "support.loadboards",
        ],
    )
}

fn load_board_technical_detail_panel(events: &[LoadBoardEvent]) -> View {
    let rows = load_board_technical_detail_rows(events);
    if rows.is_empty() {
        return view! { <p class="loadboards-inspector-note">"No technical metadata"</p> }
            .into_view();
    }

    let rows = rows
        .into_iter()
        .map(|(label, value)| {
            view! {
                <div class="loadboards-event-row">
                    <span>{label}</span>
                    <strong>{value}</strong>
                    <em>"Redacted"</em>
                </div>
            }
        })
        .collect_view();

    view! { <div class="loadboards-event-list">{rows}</div> }.into_view()
}

fn load_board_technical_detail_rows(events: &[LoadBoardEvent]) -> Vec<(String, String)> {
    let Some(event) = events.first() else {
        return Vec::new();
    };

    [
        (
            "Route",
            ["route", "callback_route", "request_route"].as_slice(),
        ),
        ("Correlation", ["correlation_id", "correlation"].as_slice()),
        (
            "Provider",
            ["remote_record_id", "remote_load_id", "stloads_id"].as_slice(),
        ),
        ("Request", ["request_id", "event_id"].as_slice()),
        (
            "Response",
            ["response_code", "status_code", "http_status"].as_slice(),
        ),
    ]
    .into_iter()
    .filter_map(|(label, keys)| {
        load_board_event_metadata_value(event, keys).map(|value| {
            (
                label.to_string(),
                load_board_redacted_metadata_value(&value),
            )
        })
    })
    .collect()
}

fn load_board_event_metadata_value(event: &LoadBoardEvent, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| {
        event
            .event_data
            .get(*key)
            .and_then(|value| {
                value
                    .as_str()
                    .map(str::to_string)
                    .or_else(|| Some(value.to_string()))
            })
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty() && value != "null")
    })
}

fn load_board_redacted_metadata_value(value: &str) -> String {
    let trimmed = value.trim();
    let lower = trimmed.to_ascii_lowercase();
    if lower.contains("token")
        || lower.contains("secret")
        || lower.contains("password")
        || lower.contains("authorization")
        || lower.contains("cookie")
        || lower.contains("bearer")
    {
        return "[redacted]".to_string();
    }
    if trimmed.len() > 72 {
        format!("{}...", trimmed.chars().take(69).collect::<String>())
    } else {
        trimmed.to_string()
    }
}

fn load_board_event_label(event: &LoadBoardEvent) -> String {
    load_board_operator_code_label(&event.event_type)
}

fn load_board_event_result(event: &LoadBoardEvent) -> String {
    event
        .event_data
        .get("status")
        .or_else(|| event.event_data.get("push_status"))
        .or_else(|| event.event_data.get("normalized_status"))
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(load_board_operator_code_label)
        .unwrap_or_else(|| "Recorded".to_string())
}

fn load_board_filters_active(filters: &LoadBoardFilters) -> bool {
    !filters.search.trim().is_empty()
        || !filters.board_status.trim().is_empty()
        || !filters.customer.trim().is_empty()
        || !filters.lane.trim().is_empty()
        || !filters.equipment.trim().is_empty()
        || !filters.posted_by.trim().is_empty()
        || !filters.failure_type.trim().is_empty()
        || !filters.date_from.trim().is_empty()
        || !filters.date_to.trim().is_empty()
        || filters.flags.needs_action
        || filters.flags.booked
        || filters.flags.not_synced
        || filters.flags.rate_missing
        || filters.flags.documents_missing
}

fn load_board_filter_chips(filters: &LoadBoardFilters) -> Vec<LoadBoardFilterChip> {
    let mut chips = Vec::new();
    load_board_push_filter_chip(
        &mut chips,
        LoadBoardFilterChipId::Search,
        "Search",
        &filters.search,
    );
    load_board_push_filter_chip(
        &mut chips,
        LoadBoardFilterChipId::BoardStatus,
        "Status",
        &filters.board_status,
    );
    load_board_push_filter_chip(
        &mut chips,
        LoadBoardFilterChipId::Customer,
        "Customer",
        &filters.customer,
    );
    load_board_push_filter_chip(
        &mut chips,
        LoadBoardFilterChipId::Lane,
        "Lane",
        &filters.lane,
    );
    load_board_push_filter_chip(
        &mut chips,
        LoadBoardFilterChipId::Equipment,
        "Equipment",
        &filters.equipment,
    );
    load_board_push_filter_chip(
        &mut chips,
        LoadBoardFilterChipId::PostedBy,
        "Posted by",
        &filters.posted_by,
    );
    load_board_push_filter_chip(
        &mut chips,
        LoadBoardFilterChipId::FailureType,
        "Failure",
        &filters.failure_type,
    );
    load_board_push_filter_chip(
        &mut chips,
        LoadBoardFilterChipId::DateFrom,
        "From",
        &filters.date_from,
    );
    load_board_push_filter_chip(
        &mut chips,
        LoadBoardFilterChipId::DateTo,
        "To",
        &filters.date_to,
    );
    if !filters.sort.trim().is_empty() {
        chips.push(LoadBoardFilterChip {
            id: LoadBoardFilterChipId::Sort,
            label: "Sort".to_string(),
            value: load_board_sort_label(&filters.sort).to_string(),
        });
    }
    if filters.flags.needs_action {
        chips.push(load_board_on_filter_chip(
            LoadBoardFilterChipId::NeedsAction,
            "Needs action",
        ));
    }
    if filters.flags.booked {
        chips.push(load_board_on_filter_chip(
            LoadBoardFilterChipId::Booked,
            "Booked",
        ));
    }
    if filters.flags.not_synced {
        chips.push(load_board_on_filter_chip(
            LoadBoardFilterChipId::NotSynced,
            "Not synced",
        ));
    }
    if filters.flags.rate_missing {
        chips.push(load_board_on_filter_chip(
            LoadBoardFilterChipId::RateMissing,
            "Rate missing",
        ));
    }
    if filters.flags.documents_missing {
        chips.push(load_board_on_filter_chip(
            LoadBoardFilterChipId::DocumentsMissing,
            "Docs missing",
        ));
    }
    chips
}

fn load_board_push_filter_chip(
    chips: &mut Vec<LoadBoardFilterChip>,
    id: LoadBoardFilterChipId,
    label: &str,
    value: &str,
) {
    let value = value.trim();
    if !value.is_empty() {
        chips.push(LoadBoardFilterChip {
            id,
            label: label.to_string(),
            value: value.to_string(),
        });
    }
}

fn load_board_on_filter_chip(id: LoadBoardFilterChipId, label: &str) -> LoadBoardFilterChip {
    LoadBoardFilterChip {
        id,
        label: label.to_string(),
        value: "On".to_string(),
    }
}

fn load_board_clear_filter_chip(filters: &mut LoadBoardFilters, chip: LoadBoardFilterChipId) {
    match chip {
        LoadBoardFilterChipId::Search => filters.search.clear(),
        LoadBoardFilterChipId::BoardStatus => filters.board_status.clear(),
        LoadBoardFilterChipId::Customer => filters.customer.clear(),
        LoadBoardFilterChipId::Lane => filters.lane.clear(),
        LoadBoardFilterChipId::Equipment => filters.equipment.clear(),
        LoadBoardFilterChipId::PostedBy => filters.posted_by.clear(),
        LoadBoardFilterChipId::FailureType => filters.failure_type.clear(),
        LoadBoardFilterChipId::DateFrom => filters.date_from.clear(),
        LoadBoardFilterChipId::DateTo => filters.date_to.clear(),
        LoadBoardFilterChipId::Sort => filters.sort.clear(),
        LoadBoardFilterChipId::NeedsAction => filters.flags.needs_action = false,
        LoadBoardFilterChipId::Booked => filters.flags.booked = false,
        LoadBoardFilterChipId::NotSynced => filters.flags.not_synced = false,
        LoadBoardFilterChipId::RateMissing => filters.flags.rate_missing = false,
        LoadBoardFilterChipId::DocumentsMissing => filters.flags.documents_missing = false,
    }
}

fn load_board_clear_all_filters_preserving_saved_view(
    _filters: LoadBoardFilters,
    selected_saved_view: String,
) -> (LoadBoardFilters, String) {
    (LoadBoardFilters::default(), selected_saved_view)
}

fn load_board_sort_label(sort: &str) -> &'static str {
    match sort.trim() {
        "updated_desc" => "Updated newest",
        "updated_asc" => "Updated oldest",
        "posted_desc" => "Posted newest",
        "status_asc" => "Status A-Z",
        "customer_asc" => "Customer A-Z",
        "origin_asc" => "Origin A-Z",
        "destination_asc" => "Destination A-Z",
        "equipment_asc" => "Equipment A-Z",
        "failures_desc" => "Most failures",
        "retries_desc" => "Most retries",
        _ => "Current order",
    }
}

fn load_board_empty_state(
    view: LoadBoardView,
    source_count: usize,
    filters: &LoadBoardFilters,
) -> LoadBoardEmptyState {
    if source_count > 0 && load_board_filters_active(filters) {
        return LoadBoardEmptyState {
            title: "No matching records",
            message: "No load board records match the current filters.",
        };
    }

    match view {
        LoadBoardView::PostingQueue | LoadBoardView::Queued => LoadBoardEmptyState {
            title: "No queued posts",
            message: "Loads waiting for STLoads appear here after an operator queues a handoff.",
        },
        LoadBoardView::Posted => LoadBoardEmptyState {
            title: "No posted loads",
            message: "Posted STLoads records appear here after the board confirms publication.",
        },
        LoadBoardView::Booked => LoadBoardEmptyState {
            title: "No booked loads",
            message: "Booked STLoads records appear here after a carrier books a posted load.",
        },
        LoadBoardView::Withdrawn => LoadBoardEmptyState {
            title: "No withdrawn loads",
            message: "Withdrawn STLoads records appear here after an operator removes a posting.",
        },
        LoadBoardView::Closed => LoadBoardEmptyState {
            title: "No closed loads",
            message: "Closed STLoads records appear here after board work is complete.",
        },
        LoadBoardView::Reconciliation => LoadBoardEmptyState {
            title: "No reconciliation review",
            message: "Missing, duplicate, drifted, or failed close and withdraw records appear here.",
        },
        LoadBoardView::SyncErrors | LoadBoardView::Failed => LoadBoardEmptyState {
            title: "No sync errors",
            message: "Failed handoffs, retryable sync issues, and provider rejections appear here when they need review.",
        },
        _ => LoadBoardEmptyState {
            title: "No load board handoffs",
            message: "Handoffs appear here when loads are posted, booked, failed, withdrawn, or queued for STLoads.",
        },
    }
}

fn load_board_event_timeline_state(
    loading: bool,
    error: bool,
    event_count: usize,
) -> LoadBoardEmptyState {
    if loading {
        LoadBoardEmptyState {
            title: "Loading event history",
            message: "STLoads event history is loading.",
        }
    } else if error {
        LoadBoardEmptyState {
            title: "Event history unavailable",
            message: "Try refreshing the board.",
        }
    } else if event_count == 0 {
        LoadBoardEmptyState {
            title: "No STLoads events",
            message: "STLoads events appear here after a handoff is queued or updated.",
        }
    } else {
        LoadBoardEmptyState {
            title: "Event history loaded",
            message: "Event history is available.",
        }
    }
}

fn load_board_webhook_empty_state(source_count: usize, search_query: &str) -> LoadBoardEmptyState {
    if source_count > 0 && !search_query.trim().is_empty() {
        LoadBoardEmptyState {
            title: "No matching records",
            message: "No webhook events match the current search.",
        }
    } else {
        LoadBoardEmptyState {
            title: "No webhook events",
            message: "STLoads booked, cancelled, closed, message, status, rate, and document updates appear here after they are received.",
        }
    }
}

#[derive(Clone)]
struct LoadBoardMetric {
    label: &'static str,
    value: String,
    class_name: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LoadBoardHealthIndicator {
    label: &'static str,
    value: String,
    class_name: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LoadBoardCommandHeaderStatus {
    label: &'static str,
    route: String,
    class_name: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LoadBoardEmptyState {
    title: &'static str,
    message: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LoadBoardDegradedState {
    label: &'static str,
    message: &'static str,
    alert_class: &'static str,
    table_class: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LoadBoardEmergencyStopBanner {
    label: &'static str,
    message: String,
    class_name: &'static str,
    route: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LoadBoardErrorSurface {
    BoardRead,
    StloadsRead,
    Inspector,
    Mutation,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LoadBoardErrorState {
    label: &'static str,
    message: &'static str,
    retryable: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LoadBoardRefreshFailurePolicy {
    preserve_rows: bool,
    preserve_selection: bool,
    preserve_inspector_events: bool,
    banner_label: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LoadBoardCredentialHealth {
    label: &'static str,
    summary: &'static str,
    action: &'static str,
    class_name: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LoadBoardQueueDepthHealth {
    label: &'static str,
    value: String,
    class_name: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LoadBoardLatencyHealth {
    label: &'static str,
    value: String,
    class_name: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LoadBoardFreshnessHealth {
    label: &'static str,
    value: String,
    class_name: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LoadBoardFreshnessState {
    Fresh,
    Stale,
    Delayed,
    OutOfSync,
    Failed,
    Unknown,
    ProviderUnavailable,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LoadBoardFreshnessDisplayRule {
    state: LoadBoardFreshnessState,
    label: &'static str,
    severity: &'static str,
    class_name: &'static str,
    surfaces: Vec<&'static str>,
}

fn load_board_freshness_display_rules() -> Vec<LoadBoardFreshnessDisplayRule> {
    let surfaces = || {
        vec![
            "overview metrics",
            "handoff rows",
            "inspector",
            "webhook events",
            "sync errors",
            "health panels",
            "exports",
        ]
    };

    vec![
        LoadBoardFreshnessDisplayRule {
            state: LoadBoardFreshnessState::Fresh,
            label: "Current",
            severity: "normal",
            class_name: "loadboards-freshness-fresh",
            surfaces: surfaces(),
        },
        LoadBoardFreshnessDisplayRule {
            state: LoadBoardFreshnessState::Stale,
            label: "Refresh needed",
            severity: "medium",
            class_name: "loadboards-freshness-stale",
            surfaces: surfaces(),
        },
        LoadBoardFreshnessDisplayRule {
            state: LoadBoardFreshnessState::Delayed,
            label: "Delayed",
            severity: "medium",
            class_name: "loadboards-freshness-delayed",
            surfaces: surfaces(),
        },
        LoadBoardFreshnessDisplayRule {
            state: LoadBoardFreshnessState::OutOfSync,
            label: "Review mismatch",
            severity: "high",
            class_name: "loadboards-freshness-out-of-sync",
            surfaces: surfaces(),
        },
        LoadBoardFreshnessDisplayRule {
            state: LoadBoardFreshnessState::Failed,
            label: "Failed",
            severity: "high",
            class_name: "loadboards-freshness-failed",
            surfaces: surfaces(),
        },
        LoadBoardFreshnessDisplayRule {
            state: LoadBoardFreshnessState::Unknown,
            label: "Unknown",
            severity: "medium",
            class_name: "loadboards-freshness-unknown",
            surfaces: surfaces(),
        },
        LoadBoardFreshnessDisplayRule {
            state: LoadBoardFreshnessState::ProviderUnavailable,
            label: "STLoads unavailable",
            severity: "critical",
            class_name: "loadboards-freshness-provider-unavailable",
            surfaces: surfaces(),
        },
    ]
}

fn load_board_freshness_display_rule(
    state: LoadBoardFreshnessState,
) -> LoadBoardFreshnessDisplayRule {
    load_board_freshness_display_rules()
        .into_iter()
        .find(|rule| rule.state == state)
        .expect("freshness display rule exists")
}

fn load_board_metrics(
    loads: Vec<LoadBoardLoad>,
    webhook_error: Option<String>,
) -> Vec<LoadBoardMetric> {
    vec![
        LoadBoardMetric {
            label: "Posted",
            value: loads
                .iter()
                .filter(|load| board_state_is(load, "posted"))
                .count()
                .to_string(),
            class_name: "loadboards-status-card loadboards-status-card-info",
        },
        LoadBoardMetric {
            label: "Queued",
            value: loads
                .iter()
                .filter(|load| board_state_is(load, "queued"))
                .count()
                .to_string(),
            class_name: "loadboards-status-card loadboards-status-card-info",
        },
        LoadBoardMetric {
            label: "Booked",
            value: loads
                .iter()
                .filter(|load| board_state_is(load, "booked"))
                .count()
                .to_string(),
            class_name: "loadboards-status-card loadboards-status-card-info",
        },
        LoadBoardMetric {
            label: "Needs Action",
            value: loads
                .iter()
                .filter(|load| load_board_needs_action(load))
                .count()
                .to_string(),
            class_name: "loadboards-status-card loadboards-status-card-attention",
        },
        LoadBoardMetric {
            label: "Failed",
            value: loads
                .iter()
                .filter(|load| board_state_is(load, "failed"))
                .count()
                .to_string(),
            class_name: "loadboards-status-card loadboards-status-card-risk",
        },
        LoadBoardMetric {
            label: "STLoads Reachable",
            value: load_board_api_reachability(webhook_error.as_deref()),
            class_name: if webhook_error.is_some() {
                "loadboards-status-card loadboards-status-card-risk"
            } else {
                "loadboards-status-card loadboards-status-card-info"
            },
        },
    ]
}

fn load_board_last_success(loads: &[LoadBoardLoad]) -> String {
    loads
        .iter()
        .filter(|load| {
            ["queued", "posted", "booked", "withdrawn", "closed"]
                .iter()
                .any(|state| board_state_is(load, state))
        })
        .max_by(|left, right| left.updated_at.cmp(&right.updated_at))
        .map(|load| compact_timestamp(&load.updated_at))
        .unwrap_or_else(|| "-".to_string())
}

fn load_board_operational_health_indicators(
    loads: &[LoadBoardLoad],
    webhook_events: &[StloadsWebhookEvent],
    webhook_error: Option<String>,
    load_error: Option<String>,
) -> Vec<LoadBoardHealthIndicator> {
    vec![
        LoadBoardHealthIndicator {
            label: "STLoads API",
            value: load_board_api_reachability(webhook_error.as_deref()),
            class_name: load_board_health_class(webhook_error.is_none()),
        },
        LoadBoardHealthIndicator {
            label: "Last push",
            value: load_board_last_success(loads),
            class_name: "loadboards-health loadboards-health-info",
        },
        LoadBoardHealthIndicator {
            label: "Last webhook",
            value: load_board_last_webhook(webhook_events),
            class_name: "loadboards-health loadboards-health-info",
        },
        LoadBoardHealthIndicator {
            label: "Failed events",
            value: load_board_failed_event_count(loads, webhook_events).to_string(),
            class_name: if load_board_failed_event_count(loads, webhook_events) > 0 {
                "loadboards-health loadboards-health-risk"
            } else {
                "loadboards-health loadboards-health-info"
            },
        },
        LoadBoardHealthIndicator {
            label: "Queue depth",
            value: load_board_queue_depth_health(loads).value,
            class_name: load_board_queue_depth_health(loads).class_name,
        },
        LoadBoardHealthIndicator {
            label: "Push latency",
            value: load_board_latency_health(loads, webhook_events).value,
            class_name: load_board_latency_health(loads, webhook_events).class_name,
        },
        LoadBoardHealthIndicator {
            label: "Freshness",
            value: load_board_freshness_health_at(loads, browser_utc_now()).value,
            class_name: load_board_freshness_health_at(loads, browser_utc_now()).class_name,
        },
        LoadBoardHealthIndicator {
            label: "Credentials",
            value: load_board_credential_health(loads).label.to_string(),
            class_name: load_board_credential_health(loads).class_name,
        },
        LoadBoardHealthIndicator {
            label: "Database sync",
            value: load_board_database_sync_health(load_error.as_deref()),
            class_name: load_board_health_class(load_error.is_none()),
        },
    ]
}

fn load_board_command_header_status(
    health: Option<&StloadsOperationalHealthResponse>,
    health_error: Option<&str>,
) -> LoadBoardCommandHeaderStatus {
    let route = health
        .and_then(|health| {
            let route = health.route.trim();
            (!route.is_empty()).then(|| route.to_string())
        })
        .unwrap_or_else(|| format!("GET {STLOADS_OPERATIONAL_HEALTH_ROUTE}"));

    if health_error.is_some() {
        LoadBoardCommandHeaderStatus {
            label: "STLoads unavailable",
            route,
            class_name: "loadboards-command-status loadboards-command-status-risk",
        }
    } else {
        LoadBoardCommandHeaderStatus {
            label: "STLoads reachable",
            route,
            class_name: "loadboards-command-status loadboards-command-status-reachable",
        }
    }
}

fn load_board_emergency_stop_banner(
    health: Option<&StloadsOperationalHealthResponse>,
) -> Option<LoadBoardEmergencyStopBanner> {
    let health = health?;
    if !health.emergency_stop_enabled {
        return None;
    }

    Some(LoadBoardEmergencyStopBanner {
        label: "Outbound actions paused",
        message: health
            .emergency_stop_message
            .clone()
            .filter(|message| !message.trim().is_empty())
            .unwrap_or_else(|| "Load board outbound actions are paused.".to_string()),
        class_name: "loadboards-emergency-stop-banner",
        route: if health.route.trim().is_empty() {
            "GET /api/loadboard/stloads/health".to_string()
        } else {
            health.route.clone()
        },
    })
}

fn load_board_api_reachability(webhook_error: Option<&str>) -> String {
    if webhook_error.is_some() {
        "Unavailable".to_string()
    } else {
        "Reachable".to_string()
    }
}

fn load_board_last_webhook(events: &[StloadsWebhookEvent]) -> String {
    events
        .iter()
        .max_by(|left, right| left.received_at.cmp(&right.received_at))
        .map(|event| compact_timestamp(&event.received_at))
        .unwrap_or_else(|| "-".to_string())
}

fn load_board_failed_event_count(
    loads: &[LoadBoardLoad],
    webhook_events: &[StloadsWebhookEvent],
) -> usize {
    let load_failures = loads
        .iter()
        .filter(|load| board_state_is(load, "failed"))
        .count();
    let webhook_failures = webhook_events
        .iter()
        .filter(|event| load_board_webhook_event_can_retry(event))
        .count();
    load_failures + webhook_failures
}

fn load_board_latency_health(
    loads: &[LoadBoardLoad],
    webhook_events: &[StloadsWebhookEvent],
) -> LoadBoardLatencyHealth {
    let Some(oldest_queued) = loads
        .iter()
        .filter(|load| board_state_is(load, "queued"))
        .filter_map(|load| parse_load_board_timestamp(&load.updated_at))
        .min()
    else {
        return LoadBoardLatencyHealth {
            label: "Latency clear",
            value: "-".to_string(),
            class_name: "loadboards-health loadboards-health-info",
        };
    };

    let Some(latest_webhook) = webhook_events
        .iter()
        .filter_map(|event| parse_load_board_timestamp(&event.received_at))
        .max()
    else {
        return LoadBoardLatencyHealth {
            label: "Latency pending",
            value: "Pending metric".to_string(),
            class_name: "loadboards-health loadboards-health-warning",
        };
    };

    let latency_minutes = (latest_webhook - oldest_queued).num_minutes().max(0);
    if latency_minutes >= LOAD_BOARD_LATENCY_CRITICAL_MINUTES {
        LoadBoardLatencyHealth {
            label: "Latency critical",
            value: format!("{latency_minutes}m"),
            class_name: "loadboards-health loadboards-health-risk",
        }
    } else if latency_minutes >= LOAD_BOARD_LATENCY_WARNING_MINUTES {
        LoadBoardLatencyHealth {
            label: "Latency warning",
            value: format!("{latency_minutes}m"),
            class_name: "loadboards-health loadboards-health-warning",
        }
    } else {
        LoadBoardLatencyHealth {
            label: "Latency normal",
            value: format!("{latency_minutes}m"),
            class_name: "loadboards-health loadboards-health-info",
        }
    }
}

fn load_board_freshness_health_at(
    loads: &[LoadBoardLoad],
    now: DateTime<Utc>,
) -> LoadBoardFreshnessHealth {
    let Some(latest_update) = loads
        .iter()
        .filter_map(|load| parse_load_board_timestamp(&load.updated_at))
        .max()
    else {
        return LoadBoardFreshnessHealth {
            label: "Unknown",
            value: "-".to_string(),
            class_name: "loadboards-health loadboards-health-info",
        };
    };

    let age_minutes = (now - latest_update).num_minutes().max(0);
    if age_minutes >= LOAD_BOARD_FRESHNESS_CRITICAL_MINUTES {
        LoadBoardFreshnessHealth {
            label: "Refresh required",
            value: format!("{age_minutes}m stale"),
            class_name: "loadboards-health loadboards-health-risk",
        }
    } else if age_minutes >= LOAD_BOARD_FRESHNESS_STALE_MINUTES {
        LoadBoardFreshnessHealth {
            label: "Stale",
            value: format!("{age_minutes}m stale"),
            class_name: "loadboards-health loadboards-health-warning",
        }
    } else {
        LoadBoardFreshnessHealth {
            label: "Fresh",
            value: "Fresh".to_string(),
            class_name: "loadboards-health",
        }
    }
}

fn load_board_freshness_label_at(load: &LoadBoardLoad, now: DateTime<Utc>) -> String {
    let Some(updated_at) = parse_load_board_timestamp(&load.updated_at) else {
        return "Unknown".to_string();
    };
    let age_minutes = (now - updated_at).num_minutes().max(0);

    if age_minutes >= LOAD_BOARD_FRESHNESS_CRITICAL_MINUTES {
        format!("Refresh required {age_minutes}m")
    } else if age_minutes >= LOAD_BOARD_FRESHNESS_STALE_MINUTES {
        format!("Stale {age_minutes}m")
    } else {
        "Fresh".to_string()
    }
}

fn load_board_freshness_state_at(
    load: &LoadBoardLoad,
    now: DateTime<Utc>,
) -> LoadBoardFreshnessState {
    if load_board_stloads_unavailable(load) {
        return LoadBoardFreshnessState::ProviderUnavailable;
    }
    if load_board_has_state_mismatch(load) {
        return LoadBoardFreshnessState::OutOfSync;
    }
    if load_board_has_sync_error(load) {
        return LoadBoardFreshnessState::Failed;
    }

    let Some(updated_at) = parse_load_board_timestamp(&load.updated_at) else {
        return LoadBoardFreshnessState::Unknown;
    };
    let age_minutes = (now - updated_at).num_minutes().max(0);
    if age_minutes >= LOAD_BOARD_FRESHNESS_STALE_MINUTES {
        if board_state_is(load, "queued") {
            LoadBoardFreshnessState::Delayed
        } else {
            LoadBoardFreshnessState::Stale
        }
    } else {
        LoadBoardFreshnessState::Fresh
    }
}

fn load_board_freshness_display_label(load: &LoadBoardLoad) -> &'static str {
    load_board_freshness_display_label_at(load, browser_utc_now())
}

fn load_board_freshness_display_label_at(load: &LoadBoardLoad, now: DateTime<Utc>) -> &'static str {
    load_board_freshness_display_rule(load_board_freshness_state_at(load, now)).label
}

fn load_board_export_freshness_label_at(load: &LoadBoardLoad, now: DateTime<Utc>) -> &'static str {
    load_board_freshness_display_label_at(load, now)
}

fn load_board_freshness_badge_class(load: &LoadBoardLoad) -> String {
    load_board_freshness_badge_class_at(load, browser_utc_now())
}

fn load_board_freshness_badge_class_at(load: &LoadBoardLoad, now: DateTime<Utc>) -> String {
    let rule = load_board_freshness_display_rule(load_board_freshness_state_at(load, now));
    format!("loadboards-status {}", rule.class_name)
}

fn load_board_row_class(load: &LoadBoardLoad, selected: bool) -> String {
    load_board_row_class_at(load, selected, browser_utc_now())
}

fn load_board_row_class_at(load: &LoadBoardLoad, selected: bool, now: DateTime<Utc>) -> String {
    let rule = load_board_freshness_display_rule(load_board_freshness_state_at(load, now));
    let mut classes = vec!["loadboards-row", rule.class_name];
    if selected {
        classes.push("loadboards-row-selected");
    }
    classes.join(" ")
}

fn load_board_webhook_freshness_state_at(
    event: &StloadsWebhookEvent,
    now: DateTime<Utc>,
) -> LoadBoardFreshnessState {
    let text = format!("{} {} {}", event.status, event.result, event.message).to_ascii_lowercase();
    if text.contains("provider unavailable")
        || text.contains("stloads unavailable")
        || text.contains("service unavailable")
    {
        return LoadBoardFreshnessState::ProviderUnavailable;
    }
    if text.contains("mismatch") || text.contains("drift") || text.contains("out of sync") {
        return LoadBoardFreshnessState::OutOfSync;
    }
    if text.contains("failed")
        || text.contains("error")
        || text.contains("reject")
        || text.contains("timeout")
    {
        return LoadBoardFreshnessState::Failed;
    }

    let Some(received_at) = parse_load_board_timestamp(&event.received_at) else {
        return LoadBoardFreshnessState::Unknown;
    };
    let age_minutes = (now - received_at).num_minutes().max(0);
    if age_minutes >= LOAD_BOARD_FRESHNESS_STALE_MINUTES {
        LoadBoardFreshnessState::Stale
    } else {
        LoadBoardFreshnessState::Fresh
    }
}

fn load_board_webhook_freshness_display_label_at(
    event: &StloadsWebhookEvent,
    now: DateTime<Utc>,
) -> &'static str {
    load_board_freshness_display_rule(load_board_webhook_freshness_state_at(event, now)).label
}

fn load_board_webhook_freshness_badge_class(event: &StloadsWebhookEvent) -> String {
    load_board_webhook_freshness_badge_class_at(event, browser_utc_now())
}

fn load_board_webhook_freshness_badge_class_at(
    event: &StloadsWebhookEvent,
    now: DateTime<Utc>,
) -> String {
    let rule = load_board_freshness_display_rule(load_board_webhook_freshness_state_at(event, now));
    format!("loadboards-status {}", rule.class_name)
}

fn load_board_webhook_row_class(event: &StloadsWebhookEvent, selected: bool) -> String {
    let rule = load_board_freshness_display_rule(load_board_webhook_freshness_state_at(
        event,
        browser_utc_now(),
    ));
    let mut classes = vec!["loadboards-row", rule.class_name];
    if selected {
        classes.push("loadboards-row-selected");
    }
    classes.join(" ")
}

fn load_board_has_state_mismatch(load: &LoadBoardLoad) -> bool {
    let text = format!(
        "{} {}",
        load.stloads_state.as_deref().unwrap_or_default(),
        load.status
    )
    .to_ascii_lowercase();
    text.contains("mismatch")
        || text.contains("drift")
        || text.contains("out_of_sync")
        || text.contains("out of sync")
}

fn parse_load_board_timestamp(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .map(|timestamp| timestamp.with_timezone(&Utc))
        .ok()
}

fn load_board_queue_depth_health(loads: &[LoadBoardLoad]) -> LoadBoardQueueDepthHealth {
    let queued = loads
        .iter()
        .filter(|load| board_state_is(load, "queued"))
        .count();

    if queued >= LOAD_BOARD_QUEUE_DEPTH_CRITICAL_THRESHOLD {
        LoadBoardQueueDepthHealth {
            label: "Queue critical",
            value: format!("{queued} queued"),
            class_name: "loadboards-health loadboards-health-risk",
        }
    } else if queued >= LOAD_BOARD_QUEUE_DEPTH_WARNING_THRESHOLD {
        LoadBoardQueueDepthHealth {
            label: "Queue building",
            value: format!("{queued} queued"),
            class_name: "loadboards-health loadboards-health-warning",
        }
    } else {
        LoadBoardQueueDepthHealth {
            label: "Queue normal",
            value: format!("{queued} queued"),
            class_name: "loadboards-health",
        }
    }
}

fn load_board_has_credential_issue(load: &LoadBoardLoad) -> bool {
    !matches!(load_board_credential_state_label(load), "Valid" | "Unknown")
}

fn load_board_credential_health(loads: &[LoadBoardLoad]) -> LoadBoardCredentialHealth {
    let label = loads
        .iter()
        .map(load_board_credential_state_label)
        .find(|label| *label == "Permission denied")
        .or_else(|| {
            loads
                .iter()
                .map(load_board_credential_state_label)
                .find(|label| *label == "Expired")
        })
        .or_else(|| {
            loads
                .iter()
                .map(load_board_credential_state_label)
                .find(|label| *label == "Invalid")
        })
        .or_else(|| {
            loads
                .iter()
                .map(load_board_credential_state_label)
                .find(|label| *label == "Missing")
        })
        .unwrap_or(if loads.is_empty() { "Unknown" } else { "Valid" });

    match label {
        "Permission denied" => LoadBoardCredentialHealth {
            label,
            summary: "STLoads access denied",
            action: "Ask an admin to update STLoads access",
            class_name: "loadboards-health loadboards-health-risk",
        },
        "Expired" => LoadBoardCredentialHealth {
            label,
            summary: "STLoads credentials expired",
            action: "Refresh STLoads credentials",
            class_name: "loadboards-health loadboards-health-risk",
        },
        "Invalid" => LoadBoardCredentialHealth {
            label,
            summary: "STLoads credentials invalid",
            action: "Replace STLoads credentials",
            class_name: "loadboards-health loadboards-health-risk",
        },
        "Missing" => LoadBoardCredentialHealth {
            label,
            summary: "STLoads credentials missing",
            action: "Add STLoads credentials",
            class_name: "loadboards-health loadboards-health-risk",
        },
        "Unknown" => LoadBoardCredentialHealth {
            label,
            summary: "No STLoads credential signal",
            action: "Check after first handoff",
            class_name: "loadboards-health",
        },
        _ => LoadBoardCredentialHealth {
            label: "Valid",
            summary: "STLoads credentials ready",
            action: "No credential action needed",
            class_name: "loadboards-health",
        },
    }
}

fn load_board_credential_state_label(load: &LoadBoardLoad) -> &'static str {
    let state = load
        .stloads_state
        .as_deref()
        .unwrap_or(&load.status)
        .to_ascii_lowercase();

    if state.contains("permission")
        || state.contains("forbidden")
        || state.contains("denied")
        || state.contains("scope")
    {
        "Permission denied"
    } else if state.contains("expired") || state.contains("expire") {
        "Expired"
    } else if state.contains("invalid")
        || state.contains("auth_failed")
        || state.contains("unauthorized")
        || state.contains("bad_token")
    {
        "Invalid"
    } else if state.contains("credential")
        || state.contains("token")
        || state.contains("secret")
        || state.contains("api_key")
    {
        if state.contains("missing")
            || state.contains("not_configured")
            || state.contains("required")
        {
            "Missing"
        } else {
            "Invalid"
        }
    } else if state.trim().is_empty() {
        "Unknown"
    } else {
        "Valid"
    }
}

fn load_board_database_sync_health(load_error: Option<&str>) -> String {
    if load_error.is_some() {
        "Unavailable".to_string()
    } else {
        "Healthy".to_string()
    }
}

fn load_board_health_class(healthy: bool) -> &'static str {
    if healthy {
        "loadboards-health loadboards-health-info"
    } else {
        "loadboards-health loadboards-health-risk"
    }
}

fn load_board_refresh_error_message(has_existing_loads: bool) -> String {
    if has_existing_loads {
        "Stale data".to_string()
    } else {
        "Backend unavailable".to_string()
    }
}

fn load_board_refresh_failure_policy(
    existing_rows: usize,
    selected_load_present: bool,
    inspector_event_count: usize,
) -> LoadBoardRefreshFailurePolicy {
    let preserve_rows = existing_rows > 0;
    LoadBoardRefreshFailurePolicy {
        preserve_rows,
        preserve_selection: preserve_rows && selected_load_present,
        preserve_inspector_events: preserve_rows
            && selected_load_present
            && inspector_event_count > 0,
        banner_label: if preserve_rows {
            "Stale data"
        } else {
            "Backend unavailable"
        },
    }
}

fn load_board_error_state_for_status(
    status: u16,
    surface: LoadBoardErrorSurface,
) -> LoadBoardErrorState {
    match status {
        401 | 403 => LoadBoardErrorState {
            label: "Not permitted",
            message: "You do not have access to Load Boards.",
            retryable: false,
        },
        429 => LoadBoardErrorState {
            label: "Rate limited",
            message: "Too many Load Boards requests. Wait and try again.",
            retryable: true,
        },
        400 | 422 => LoadBoardErrorState {
            label: "Validation failed",
            message: "The request needs corrected load board details.",
            retryable: false,
        },
        409 => LoadBoardErrorState {
            label: "Conflict",
            message: "This record changed. Refresh before trying again.",
            retryable: true,
        },
        502 | 503 | 504 if surface == LoadBoardErrorSurface::StloadsRead => LoadBoardErrorState {
            label: "STLoads unavailable",
            message: "STLoads is not responding. Showing Saber TMS state where available.",
            retryable: true,
        },
        500..=599 => LoadBoardErrorState {
            label: "Backend unavailable",
            message: "Saber TMS could not load Load Boards right now.",
            retryable: true,
        },
        _ if surface == LoadBoardErrorSurface::StloadsRead => LoadBoardErrorState {
            label: "STLoads unavailable",
            message: "STLoads is not responding. Showing Saber TMS state where available.",
            retryable: true,
        },
        _ => LoadBoardErrorState {
            label: "Backend unavailable",
            message: "Saber TMS could not complete the Load Boards request.",
            retryable: true,
        },
    }
}

fn load_board_error_message_for_status(status: u16, surface: LoadBoardErrorSurface) -> String {
    let state = load_board_error_state_for_status(status, surface);
    state.label.to_string()
}

fn load_board_network_error_message(surface: LoadBoardErrorSurface) -> String {
    match surface {
        LoadBoardErrorSurface::StloadsRead => "STLoads unavailable".to_string(),
        _ => "Backend unavailable".to_string(),
    }
}

fn load_board_partial_failure_label(success: usize, failed: usize) -> &'static str {
    if success > 0 && failed > 0 {
        "Partial failure"
    } else if failed > 0 {
        "Failed"
    } else {
        "Complete"
    }
}

fn load_board_degraded_state(
    existing_rows: usize,
    load_error: Option<String>,
    webhook_error: Option<String>,
) -> Option<LoadBoardDegradedState> {
    if existing_rows == 0 {
        return None;
    }

    if webhook_error.is_some() {
        return Some(LoadBoardDegradedState {
            label: "STLoads unavailable",
            message: "Showing last Saber TMS board state.",
            alert_class: "loadboards-alert loadboards-alert-stale",
            table_class: "loadboards-table-scroll loadboards-table-stale",
        });
    }

    if load_error.is_some() {
        return Some(LoadBoardDegradedState {
            label: "Stale data",
            message: "Showing last loaded board state.",
            alert_class: "loadboards-alert loadboards-alert-stale",
            table_class: "loadboards-table-scroll loadboards-table-stale",
        });
    }

    None
}

fn load_board_table_shell_class(
    existing_rows: usize,
    load_error: Option<String>,
    webhook_error: Option<String>,
) -> &'static str {
    load_board_degraded_state(existing_rows, load_error, webhook_error)
        .map(|state| state.table_class)
        .unwrap_or("loadboards-table-scroll")
}

fn board_state_is(load: &LoadBoardLoad, expected: &str) -> bool {
    normalized_board_state(load.stloads_state.as_deref(), &load.status) == expected
}

fn normalized_board_state(stloads_state: Option<&str>, load_status: &str) -> &'static str {
    let state = stloads_state
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(load_status)
        .to_ascii_lowercase();

    if state.contains("fail") || state.contains("error") || state.contains("reject") {
        "failed"
    } else if state.contains("cancel") {
        "canceled"
    } else if state.contains("expire") {
        "expired"
    } else if state.contains("refresh") {
        "refreshed"
    } else if state.contains("draft") {
        "draft"
    } else if state.contains("queue") || state.contains("waiting") {
        "queued"
    } else if state.contains("book") || state.contains("covered") {
        "booked"
    } else if state.contains("withdraw") {
        "withdrawn"
    } else if state.contains("close") || state.contains("deliver") {
        "closed"
    } else if state.contains("post") || state.contains("publish") || state.contains("sync") {
        "posted"
    } else {
        "not_posted"
    }
}

fn load_board_status_label(load: &LoadBoardLoad) -> &'static str {
    match normalized_board_state(load.stloads_state.as_deref(), &load.status) {
        "failed" => "Push failed",
        "queued" => "Waiting for STLoads",
        "posted" => "Posted",
        "booked" => "Booked on STLoads",
        "withdrawn" => "Withdrawn",
        "closed" => "Closed",
        _ if load_board_needs_action(load) => "Needs review",
        _ => "Ready to post",
    }
}

fn load_board_operator_code_label(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return "-".to_string();
    }

    let lower = trimmed.to_ascii_lowercase();
    if lower.contains("stloads_push_queued") || lower == "queued" || lower.contains("push queued") {
        "Waiting for STLoads".to_string()
    } else if lower.contains("stloads_webhook_status_received") {
        "Status update".to_string()
    } else if lower.contains("stloads_webhook_rate_received") {
        "Rate response".to_string()
    } else if lower.contains("stloads_webhook_document_received") {
        "Document update".to_string()
    } else if lower.contains("stloads_sync_error_retry_requested") {
        "Retry requested".to_string()
    } else if lower.contains("stloads_sync_error_resolved") {
        "Sync issue resolved".to_string()
    } else if lower.contains("stloads_sync_error_dismissed") {
        "Sync issue dismissed".to_string()
    } else if lower.contains("stloads_push_failed") {
        "Push failed".to_string()
    } else if lower.contains("loadboard_source_id") {
        "Board record".to_string()
    } else if lower.contains("sync_error_id") {
        "Sync issue".to_string()
    } else if lower.contains("webhook_event_type") {
        "Webhook event".to_string()
    } else if lower.contains("provider_response_body") {
        "Provider response".to_string()
    } else if lower.contains("raw_payload") {
        "Provider detail".to_string()
    } else if lower.contains("validation_failed") {
        "Validation failed".to_string()
    } else if lower.contains("provider_rejected") || lower.contains("provider rejected") {
        "STLoads rejected the handoff".to_string()
    } else if lower.contains("credential") {
        "STLoads credentials invalid".to_string()
    } else if lower.contains("timeout") || lower.contains("connection") {
        "STLoads connection failed".to_string()
    } else {
        load_board_humanize_code(trimmed)
    }
}

fn load_board_humanize_code(value: &str) -> String {
    if value.contains(' ') && !value.contains('_') {
        return value.to_string();
    }

    let words = value
        .replace(['_', '-'], " ")
        .split_whitespace()
        .map(|word| word.to_ascii_lowercase())
        .collect::<Vec<_>>();

    if words.is_empty() {
        return "-".to_string();
    }

    let mut label = words.join(" ");
    if let Some(first) = label.get_mut(0..1) {
        first.make_ascii_uppercase();
    }
    label
}

fn load_board_operator_message_label(value: &str) -> String {
    let mapped = value
        .replace("stloads_push_queued", "Waiting for STLoads")
        .replace("loadboard_source_id", "Board record")
        .replace("sync_error_id", "Sync issue")
        .replace("webhook_event_type", "Webhook event")
        .replace("provider_response_body", "Provider response")
        .replace("raw_payload", "Provider detail")
        .replace("validation_failed", "Validation failed");

    mapped
        .split_whitespace()
        .map(|token| {
            if token.contains('_') || token.contains('-') {
                load_board_operator_code_label(token)
            } else {
                token.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn load_board_webhook_status_label(status: &str) -> String {
    let lower = status.trim().to_ascii_lowercase();
    if lower.contains("book") {
        "Booked".to_string()
    } else if lower.contains("cancel") {
        "Cancelled".to_string()
    } else if lower.contains("close") {
        "Closed".to_string()
    } else if lower.contains("rate") {
        "Rate response".to_string()
    } else if lower.contains("document") {
        "Document update".to_string()
    } else if lower.contains("carrier") && lower.contains("message") {
        "Carrier message".to_string()
    } else if lower.contains("webhook") || lower.contains("status") || lower.contains("received") {
        "Status update".to_string()
    } else {
        load_board_operator_code_label(status)
    }
}

fn load_board_webhook_result_label(result: &str) -> String {
    let lower = result.trim().to_ascii_lowercase();
    if lower.contains("processed") || lower.contains("success") || lower.contains("accepted") {
        "Processed".to_string()
    } else if lower.contains("needs review") || lower.contains("held") || lower.contains("retry") {
        "Needs review".to_string()
    } else {
        load_board_operator_code_label(result)
    }
}

fn load_board_status_class(load: &LoadBoardLoad) -> &'static str {
    match normalized_board_state(load.stloads_state.as_deref(), &load.status) {
        "failed" => "loadboards-status loadboards-status-risk",
        "queued" => "loadboards-status loadboards-status-waiting",
        "posted" => "loadboards-status loadboards-status-posted",
        "booked" => "loadboards-status loadboards-status-booked",
        "withdrawn" | "closed" => "loadboards-status loadboards-status-closed",
        _ if load_board_needs_action(load) => "loadboards-status loadboards-status-warning",
        _ => "loadboards-status loadboards-status-ready",
    }
}

fn load_board_needs_action(load: &LoadBoardLoad) -> bool {
    load_board_has_sync_error(load)
        || load.customer.as_deref().is_none_or_blank()
        || load.origin.as_deref().is_none_or_blank()
        || load.destination.as_deref().is_none_or_blank()
        || load.rate.as_deref().is_none_or_blank()
        || load.equipment_requirements.as_deref().is_none_or_blank()
        || load.customer_contact.as_deref().is_none_or_blank()
        || load.documents.as_deref().is_none_or_blank()
        || readiness_label(load.documents.as_deref()) == "Needs review"
}

fn load_board_has_sync_error(load: &LoadBoardLoad) -> bool {
    let state = load
        .stloads_state
        .as_deref()
        .unwrap_or(&load.status)
        .to_ascii_lowercase();

    normalized_board_state(load.stloads_state.as_deref(), &load.status) == "failed"
        || state.contains("webhook")
        || state.contains("reject")
        || state.contains("duplicate")
        || state.contains("credential")
        || state.contains("auth")
        || state.contains("timeout")
        || state.contains("network")
        || state.contains("unavailable")
        || state.contains("validation")
}

fn load_board_in_posting_queue(load: &LoadBoardLoad) -> bool {
    let state = normalized_board_state(load.stloads_state.as_deref(), &load.status);
    state == "queued"
        || state == "failed"
        || (state == "not_posted"
            && !matches!(
                load.status.trim().to_ascii_lowercase().as_str(),
                "closed" | "cancelled" | "archived" | "delivered"
            ))
}

trait BlankOption {
    fn is_none_or_blank(self) -> bool;
}

impl BlankOption for Option<&str> {
    fn is_none_or_blank(self) -> bool {
        self.map(str::trim).is_none_or(str::is_empty)
    }
}

fn load_board_apply_filters(
    loads: Vec<LoadBoardLoad>,
    filters: &LoadBoardFilters,
) -> Vec<LoadBoardLoad> {
    let filtered = loads
        .into_iter()
        .filter(|load| load_board_matches_filters(load, filters))
        .collect();
    load_board_apply_sort(filtered, &filters.sort)
}

fn merge_load_board_pages(
    mut existing: Vec<LoadBoardLoad>,
    incoming: Vec<LoadBoardLoad>,
) -> Vec<LoadBoardLoad> {
    for load in incoming {
        if !existing.iter().any(|current| current.id == load.id) {
            existing.push(load);
        }
    }
    existing
}

fn merge_load_board_webhook_event_pages(
    mut existing: Vec<StloadsWebhookEvent>,
    incoming: Vec<StloadsWebhookEvent>,
) -> Vec<StloadsWebhookEvent> {
    for event in incoming {
        if !existing.iter().any(|current| current.id == event.id) {
            existing.push(event);
        }
    }
    existing
}

fn load_board_matches_filters(load: &LoadBoardLoad, filters: &LoadBoardFilters) -> bool {
    load_board_matches_search(load, &filters.search)
        && load_board_filter_text_match(load_board_status_label(load), &filters.board_status)
        && load_board_filter_text_match(
            load.customer.as_deref().unwrap_or_default(),
            &filters.customer,
        )
        && load_board_lane_matches(load, &filters.lane)
        && load_board_filter_text_match(
            load.equipment_requirements.as_deref().unwrap_or_default(),
            &filters.equipment,
        )
        && load_board_filter_text_match(
            load.owner.as_deref().unwrap_or_default(),
            &filters.posted_by,
        )
        && load_board_failure_matches(load, &filters.failure_type)
        && load_board_date_matches(load, &filters.date_from, &filters.date_to)
        && load_board_flag_matches(load, &filters.flags)
}

fn load_board_matches_search(load: &LoadBoardLoad, query: &str) -> bool {
    let query = query.trim().to_ascii_lowercase();
    if query.is_empty() {
        return true;
    }
    let search_text = [
        load.id.as_str(),
        load.load_number.as_str(),
        load.status.as_str(),
        load.customer.as_deref().unwrap_or_default(),
        load.origin.as_deref().unwrap_or_default(),
        load.destination.as_deref().unwrap_or_default(),
        load.equipment_requirements.as_deref().unwrap_or_default(),
        load.owner.as_deref().unwrap_or_default(),
        load.carrier.as_deref().unwrap_or_default(),
        load.stloads_state.as_deref().unwrap_or_default(),
        &load_board_operator_code_label(load.stloads_state.as_deref().unwrap_or_default()),
        load_board_status_label(load),
        sync_error_reason(load),
    ]
    .join(" ")
    .to_ascii_lowercase();
    search_text.contains(&query)
}

fn load_board_webhook_event_matches_search(event: &StloadsWebhookEvent, query: &str) -> bool {
    let query = query.trim().to_ascii_lowercase();
    if query.is_empty() {
        return true;
    }
    [
        event.id.as_str(),
        event.load_id.as_str(),
        event.load_number.as_str(),
        event.status.as_str(),
        &load_board_webhook_status_label(&event.status),
        event.result.as_str(),
        &load_board_webhook_result_label(&event.result),
        event.message.as_str(),
        &load_board_operator_message_label(&event.message),
        event.remote_record_id.as_deref().unwrap_or_default(),
        event.actor_email.as_deref().unwrap_or_default(),
    ]
    .join(" ")
    .to_ascii_lowercase()
    .contains(&query)
}

fn load_board_filter_text_match(value: &str, filter: &str) -> bool {
    let filter = filter.trim().to_ascii_lowercase();
    filter.is_empty() || value.to_ascii_lowercase().contains(&filter)
}

fn load_board_lane_matches(load: &LoadBoardLoad, lane: &str) -> bool {
    let lane = lane.trim().to_ascii_lowercase();
    if lane.is_empty() {
        return true;
    }
    [
        load.origin.as_deref().unwrap_or_default(),
        load.destination.as_deref().unwrap_or_default(),
    ]
    .join(" ")
    .to_ascii_lowercase()
    .contains(&lane)
}

fn load_board_failure_matches(load: &LoadBoardLoad, failure_type: &str) -> bool {
    let failure_type = failure_type.trim().to_ascii_lowercase();
    if failure_type.is_empty() {
        return true;
    }
    let state = load
        .stloads_state
        .as_deref()
        .unwrap_or(&load.status)
        .to_ascii_lowercase();
    let reason = sync_error_reason(load).to_ascii_lowercase();
    state.contains(&failure_type) || reason.contains(&failure_type)
}

fn load_board_date_matches(load: &LoadBoardLoad, date_from: &str, date_to: &str) -> bool {
    let date = load.updated_at.get(0..10).unwrap_or_default();
    let from = date_from.trim();
    let to = date_to.trim();
    (from.is_empty() || date >= from) && (to.is_empty() || date <= to)
}

fn load_board_flag_matches(load: &LoadBoardLoad, flags: &LoadBoardFilterFlags) -> bool {
    (!flags.needs_action || load_board_needs_action(load))
        && (!flags.booked || board_state_is(load, "booked"))
        && (!flags.not_synced || board_state_is(load, "not_posted"))
        && (!flags.rate_missing || load.rate.as_deref().is_none_or_blank())
        && (!flags.documents_missing
            || load.documents.as_deref().is_none_or_blank()
            || readiness_label(load.documents.as_deref()) == "Needs review")
}

fn load_board_apply_sort(mut loads: Vec<LoadBoardLoad>, sort: &str) -> Vec<LoadBoardLoad> {
    match sort.trim() {
        "updated_desc" => loads.sort_by(load_board_updated_desc),
        "updated_asc" => loads.sort_by(load_board_updated_asc),
        "posted_desc" => loads.sort_by(load_board_posted_desc),
        "status_asc" => loads.sort_by(|left, right| {
            load_board_status_label(left)
                .cmp(load_board_status_label(right))
                .then_with(|| left.load_number.cmp(&right.load_number))
        }),
        "customer_asc" => loads.sort_by(|left, right| {
            load_board_sort_text(left.customer.as_deref())
                .cmp(&load_board_sort_text(right.customer.as_deref()))
                .then_with(|| left.load_number.cmp(&right.load_number))
        }),
        "origin_asc" => loads.sort_by(|left, right| {
            load_board_sort_text(left.origin.as_deref())
                .cmp(&load_board_sort_text(right.origin.as_deref()))
                .then_with(|| left.load_number.cmp(&right.load_number))
        }),
        "destination_asc" => loads.sort_by(|left, right| {
            load_board_sort_text(left.destination.as_deref())
                .cmp(&load_board_sort_text(right.destination.as_deref()))
                .then_with(|| left.load_number.cmp(&right.load_number))
        }),
        "equipment_asc" => loads.sort_by(|left, right| {
            load_board_sort_text(left.equipment_requirements.as_deref())
                .cmp(&load_board_sort_text(
                    right.equipment_requirements.as_deref(),
                ))
                .then_with(|| left.load_number.cmp(&right.load_number))
        }),
        "failures_desc" => loads.sort_by(|left, right| {
            load_board_failure_count(right)
                .cmp(&load_board_failure_count(left))
                .then_with(|| load_board_updated_desc(left, right))
        }),
        "retries_desc" => loads.sort_by(|left, right| {
            load_board_retry_count(right)
                .cmp(&load_board_retry_count(left))
                .then_with(|| load_board_updated_desc(left, right))
        }),
        _ => {}
    }
    loads
}

fn load_board_updated_desc(left: &LoadBoardLoad, right: &LoadBoardLoad) -> std::cmp::Ordering {
    right
        .updated_at
        .cmp(&left.updated_at)
        .then_with(|| left.load_number.cmp(&right.load_number))
}

fn load_board_updated_asc(left: &LoadBoardLoad, right: &LoadBoardLoad) -> std::cmp::Ordering {
    left.updated_at
        .cmp(&right.updated_at)
        .then_with(|| left.load_number.cmp(&right.load_number))
}

fn load_board_posted_desc(left: &LoadBoardLoad, right: &LoadBoardLoad) -> std::cmp::Ordering {
    load_board_posted_sort_value(right)
        .cmp(&load_board_posted_sort_value(left))
        .then_with(|| load_board_updated_desc(left, right))
}

fn load_board_posted_sort_value(load: &LoadBoardLoad) -> &str {
    match normalized_board_state(load.stloads_state.as_deref(), &load.status) {
        "queued" | "posted" | "booked" | "withdrawn" | "closed" | "failed" => &load.updated_at,
        _ => "",
    }
}

fn load_board_sort_text(value: Option<&str>) -> String {
    value.unwrap_or_default().trim().to_ascii_lowercase()
}

fn load_board_failure_count(load: &LoadBoardLoad) -> usize {
    let state = load
        .stloads_state
        .as_deref()
        .unwrap_or(&load.status)
        .to_ascii_lowercase();
    let reason = sync_error_reason(load).to_ascii_lowercase();
    [
        "webhook",
        "reject",
        "duplicate",
        "credential",
        "auth",
        "timeout",
        "network",
        "unavailable",
        "validation",
        "failed",
        "error",
    ]
    .into_iter()
    .filter(|needle| state.contains(needle) || reason.contains(needle))
    .count()
}

fn load_board_retry_count(load: &LoadBoardLoad) -> usize {
    let state = load
        .stloads_state
        .as_deref()
        .unwrap_or(&load.status)
        .to_ascii_lowercase();
    let reason = sync_error_reason(load).to_ascii_lowercase();
    usize::from(state.contains("retry") || reason.contains("retry"))
}

fn load_board_next_action(load: &LoadBoardLoad) -> &'static str {
    match normalized_board_state(load.stloads_state.as_deref(), &load.status) {
        "failed" => "Retry available",
        "queued" => "Wait for STLoads",
        "posted" => "Monitor responses",
        "booked" => "Open load",
        "withdrawn" | "closed" => "No action",
        _ if load_board_needs_action(load) => "Complete load details",
        _ => "Ready to post",
    }
}

fn load_board_action_state(load: &LoadBoardLoad) -> &'static str {
    match normalized_board_state(load.stloads_state.as_deref(), &load.status) {
        "failed" => "Requeue available",
        "queued" => "Push queued",
        "posted" => "Withdraw or close",
        "booked" => "Close after delivery",
        "withdrawn" => "Requeue available",
        "closed" => "Closed",
        _ if load_board_needs_action(load) => "Blocked",
        _ => "Push available",
    }
}

fn load_board_booking_state(load: &LoadBoardLoad) -> &'static str {
    match normalized_board_state(load.stloads_state.as_deref(), &load.status) {
        "booked" => "Carrier booked on STLoads",
        "posted" => "Open for booking",
        "queued" => "Not posted yet",
        "withdrawn" => "Withdrawn before booking",
        "closed" => "Closed",
        "failed" => "Blocked by failure",
        _ => "Not booked",
    }
}

fn load_board_result_message(load: &LoadBoardLoad) -> &'static str {
    match normalized_board_state(load.stloads_state.as_deref(), &load.status) {
        "failed" => "STLoads needs operator review",
        "queued" => "Waiting for STLoads",
        "posted" => "Visible on STLoads",
        "booked" => "Carrier booked on STLoads",
        "withdrawn" => "Removed from STLoads",
        "closed" => "No board action open",
        _ if load_board_needs_action(load) => "Complete required fields",
        _ => "Ready",
    }
}

fn sync_error_reason(load: &LoadBoardLoad) -> &'static str {
    let state = load
        .stloads_state
        .as_deref()
        .unwrap_or(&load.status)
        .to_ascii_lowercase();

    if state.contains("webhook") {
        "Webhook processing failed"
    } else if state.contains("reject") {
        "STLoads rejected the handoff"
    } else if state.contains("duplicate") {
        "Possible duplicate posting"
    } else if matches!(
        load_board_credential_state_label(load),
        "Missing" | "Invalid" | "Expired" | "Permission denied"
    ) {
        match load_board_credential_state_label(load) {
            "Missing" => "STLoads credentials are missing",
            "Expired" => "STLoads credentials expired",
            "Permission denied" => "STLoads access denied",
            _ => "STLoads credentials invalid",
        }
    } else if state.contains("timeout")
        || state.contains("network")
        || state.contains("unavailable")
    {
        "STLoads connection failed"
    } else if state.contains("validation") || state.contains("missing") {
        "Load details need review"
    } else if load_board_has_sync_error(load) {
        "STLoads sync failed"
    } else {
        "None"
    }
}

fn sync_error_retry_state(load: &LoadBoardLoad) -> &'static str {
    let state = load
        .stloads_state
        .as_deref()
        .unwrap_or(&load.status)
        .to_ascii_lowercase();

    if !load_board_has_sync_error(load) {
        "Not needed"
    } else if load_board_has_credential_issue(load)
        || state.contains("auth")
        || state.contains("validation")
    {
        "Fix required first"
    } else {
        "Retry available"
    }
}

fn sync_error_resolution_state(load: &LoadBoardLoad) -> &'static str {
    if load_board_has_sync_error(load) {
        "Open"
    } else {
        "Clear"
    }
}

fn publish_readiness_issues(load: &LoadBoardLoad) -> Vec<&'static str> {
    publish_readiness_issues_for_permissions(load, &[])
}

fn publish_readiness_issues_for_permissions(
    load: &LoadBoardLoad,
    permissions: &[String],
) -> Vec<&'static str> {
    load_board_posting_readiness_blockers(load, permissions)
        .into_iter()
        .map(|blocker| blocker.message)
        .collect()
}

fn load_board_posting_readiness_blockers(
    load: &LoadBoardLoad,
    permissions: &[String],
) -> Vec<LoadBoardPostingReadinessBlocker> {
    let mut blockers = Vec::new();
    let customer_text = load
        .customer
        .as_deref()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let carrier_text = load
        .carrier
        .as_deref()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let equipment_text = load
        .equipment_requirements
        .as_deref()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let lane_text = format!(
        "{} {}",
        load.origin.as_deref().unwrap_or_default(),
        load.destination.as_deref().unwrap_or_default()
    )
    .to_ascii_lowercase();
    let document_text = load
        .documents
        .as_deref()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let visibility_text = format!(
        "{} {} {}",
        load.tracking.as_deref().unwrap_or_default(),
        load.stloads_state.as_deref().unwrap_or_default(),
        load.status
    )
    .to_ascii_lowercase();
    let all_text = format!(
        "{customer_text} {carrier_text} {equipment_text} {lane_text} {document_text} {visibility_text}"
    );

    if load_board_text_contains_any(
        &carrier_text,
        &[
            "do not use",
            "blocked",
            "safety",
            "insurance expired",
            "authority inactive",
            "identity mismatch",
            "fraud",
            "compliance review",
        ],
    ) {
        blockers.push(LoadBoardPostingReadinessBlocker {
            category: "carrier",
            message: "Carrier needs safety review",
            next_action: "Resolve carrier safety review",
        });
    }

    if load.customer.as_deref().is_none_or_blank() {
        blockers.push(LoadBoardPostingReadinessBlocker {
            category: "customer",
            message: "Add customer",
            next_action: "Add the customer before posting",
        });
    } else if load_board_text_contains_any(
        &customer_text,
        &[
            "customer rule",
            "customer hold",
            "no public",
            "approval required",
        ],
    ) {
        blockers.push(LoadBoardPostingReadinessBlocker {
            category: "customer",
            message: "Customer must allow public board posting",
            next_action: "Review customer posting rules",
        });
    }

    if load.equipment_requirements.as_deref().is_none_or_blank() {
        blockers.push(LoadBoardPostingReadinessBlocker {
            category: "equipment",
            message: "Missing equipment",
            next_action: "Complete equipment requirements",
        });
    } else if load_board_text_contains_any(
        &equipment_text,
        &["incomplete", "missing", "unknown", "review"],
    ) {
        blockers.push(LoadBoardPostingReadinessBlocker {
            category: "equipment",
            message: "Equipment requirements are incomplete",
            next_action: "Complete equipment requirements",
        });
    }

    if load.origin.as_deref().is_none_or_blank() || load.destination.as_deref().is_none_or_blank() {
        blockers.push(LoadBoardPostingReadinessBlocker {
            category: "lane",
            message: "Complete lane",
            next_action: "Complete lane and lane restrictions",
        });
    } else if load_board_text_contains_any(
        &lane_text,
        &["restricted lane", "lane hold", "lane review"],
    ) {
        blockers.push(LoadBoardPostingReadinessBlocker {
            category: "lane",
            message: "Lane needs review",
            next_action: "Complete lane and lane restrictions",
        });
    }

    if load.rate.as_deref().is_none_or_blank() {
        blockers.push(LoadBoardPostingReadinessBlocker {
            category: "rate",
            message: if load_board_can_view_financial_fields(permissions) {
                "Rate must be set before posting"
            } else {
                "Rate needs authorized review"
            },
            next_action: "Have an authorized user review the rate",
        });
    }

    if load_board_appointment_window_invalid(load) {
        blockers.push(LoadBoardPostingReadinessBlocker {
            category: "appointment",
            message: "Appointment window needs review",
            next_action: "Fix pickup and delivery timing",
        });
    }

    if load.customer_contact.as_deref().is_none_or_blank()
        && load.carrier_contact.as_deref().is_none_or_blank()
    {
        blockers.push(LoadBoardPostingReadinessBlocker {
            category: "contact",
            message: "Add contact",
            next_action: "Add a public contact method",
        });
    }

    if load.documents.as_deref().is_none_or_blank()
        || readiness_label(load.documents.as_deref()) == "Needs review"
    {
        let compliance_document = load_board_text_contains_any(
            &document_text,
            &["insurance", "certificate", "compliance"],
        );
        blockers.push(LoadBoardPostingReadinessBlocker {
            category: "document",
            message: if compliance_document {
                "Documents need review"
            } else {
                "Review documents"
            },
            next_action: "Review required documents",
        });
    }

    if load_board_text_contains_any(
        &all_text,
        &[
            "compliance",
            "insurance certificate",
            "authority",
            "hazmat",
            "certificate",
        ],
    ) {
        blockers.push(LoadBoardPostingReadinessBlocker {
            category: "compliance",
            message: "Compliance review required",
            next_action: "Resolve compliance review",
        });
    }

    if load_board_text_contains_any(
        &customer_text,
        &[
            "customer rule",
            "customer hold",
            "no public",
            "approval required",
        ],
    ) {
        blockers.push(LoadBoardPostingReadinessBlocker {
            category: "customer_rule",
            message: "Customer rule blocks posting",
            next_action: "Review customer posting profile",
        });
    }

    if load_board_text_contains_any(
        &lane_text,
        &["facility rule", "facility hold", "facility review"],
    ) {
        blockers.push(LoadBoardPostingReadinessBlocker {
            category: "facility_rule",
            message: "Facility rule blocks posting",
            next_action: "Review facility posting rules",
        });
    }

    if load_board_text_contains_any(
        &visibility_text,
        &[
            "visibility restricted",
            "visibility review",
            "hidden",
            "masked",
        ],
    ) {
        blockers.push(LoadBoardPostingReadinessBlocker {
            category: "visibility",
            message: "Visibility settings need review",
            next_action: "Review public visibility settings",
        });
    }

    if normalized_board_state(load.stloads_state.as_deref(), &load.status) == "failed" {
        blockers.push(LoadBoardPostingReadinessBlocker {
            category: "provider_failure",
            message: "Review STLoads failure",
            next_action: "Review provider failure before retry",
        });
    }

    blockers
}

fn load_board_posting_readiness_next_action(
    load: &LoadBoardLoad,
    permissions: &[String],
) -> &'static str {
    load_board_posting_readiness_blockers(load, permissions)
        .first()
        .map(|blocker| blocker.next_action)
        .unwrap_or("Queue for STLoads")
}

fn load_board_posting_readiness_refresh_route(load: &LoadBoardLoad) -> String {
    format!(
        "/api/loadboard/loads?selected_id={}&limit=1",
        urlencoding::encode(&load.id)
    )
}

fn load_board_posting_readiness_audit_events() -> Vec<&'static str> {
    vec![
        "loadboard_posting_readiness_checked",
        "loadboard_posting_readiness_blocked",
        "loadboard_posting_readiness_refreshed",
    ]
}

fn publish_readiness_summary(load: &LoadBoardLoad) -> String {
    let issues = publish_readiness_issues(load);
    if issues.is_empty() {
        "Ready; permission checked on action".to_string()
    } else {
        issues.join(", ")
    }
}

fn load_board_page_state(
    loading: bool,
    refreshing: bool,
    visible_count: usize,
    next_cursor: Option<usize>,
) -> String {
    if loading {
        "Loading".to_string()
    } else if refreshing {
        "Refreshing".to_string()
    } else if visible_count == 0 {
        "No records".to_string()
    } else if next_cursor.is_some() {
        format!("{visible_count} shown")
    } else {
        format!("{visible_count} records")
    }
}

fn load_board_webhook_page_state(
    loading: bool,
    refreshing: bool,
    count: usize,
    next_cursor: Option<usize>,
) -> String {
    if loading {
        "Loading".to_string()
    } else if refreshing {
        "Refreshing".to_string()
    } else if next_cursor.is_some() {
        format!("{count} shown")
    } else {
        format!("{count} events")
    }
}

fn load_board_pagination_button_label(loading: bool, next_cursor: Option<usize>) -> &'static str {
    if loading {
        "Loading"
    } else if next_cursor.is_some() {
        "Load more"
    } else {
        "All records loaded"
    }
}

fn load_board_webhook_pagination_button_label(
    loading: bool,
    next_cursor: Option<usize>,
) -> &'static str {
    if loading {
        "Loading"
    } else if next_cursor.is_some() {
        "Load more"
    } else {
        "All events loaded"
    }
}

fn load_board_bulk_queue_button_label(loading: bool) -> &'static str {
    if loading {
        "Queueing"
    } else {
        "Queue selected"
    }
}

fn load_board_bulk_withdraw_button_label(loading: bool) -> &'static str {
    if loading {
        "Withdrawing"
    } else {
        "Withdraw selected"
    }
}

fn load_board_bulk_close_button_label(loading: bool) -> &'static str {
    if loading {
        "Closing"
    } else {
        "Close selected"
    }
}

fn load_board_bulk_retry_button_label(loading: bool) -> &'static str {
    if loading {
        "Retrying"
    } else {
        "Retry selected"
    }
}

fn load_board_inline_retry_button_label(loading: bool) -> &'static str {
    if loading {
        "Retrying"
    } else {
        "Retry"
    }
}

fn load_board_webhook_status_class(status: &str) -> &'static str {
    match status {
        "Booked" => "loadboards-status loadboards-status-booked",
        "Cancelled" | "Closed" => "loadboards-status loadboards-status-closed",
        "Rate response" | "Document update" => "loadboards-status loadboards-status-posted",
        "Carrier message" => "loadboards-status loadboards-status-warning",
        _ => "loadboards-status loadboards-status-ready",
    }
}

fn load_board_webhook_retry_state(event: &StloadsWebhookEvent) -> &'static str {
    if load_board_webhook_event_can_retry(event) {
        "Retry"
    } else {
        "Not needed"
    }
}

fn load_board_webhook_retry_disabled_reason(
    event: &StloadsWebhookEvent,
    permissions: &[String],
) -> &'static str {
    if !load_board_can_retry_failed_sync(permissions) {
        "Not permitted"
    } else if load_board_webhook_retry_state(event) != "Retry" {
        "Not retryable"
    } else {
        "Ready"
    }
}

fn load_board_webhook_retry_disabled_reason_for_provider_outage(
    event: &StloadsWebhookEvent,
    permissions: &[String],
    outage_error: Option<&str>,
) -> &'static str {
    if load_board_provider_outage_mode(outage_error).is_none() {
        return load_board_webhook_retry_disabled_reason(event, permissions);
    }
    if !load_board_can_retry_failed_sync(permissions) {
        "Not permitted"
    } else if load_board_webhook_retry_state(event) != "Retry" {
        "Not retryable"
    } else {
        "Queued until STLoads returns"
    }
}

fn load_board_webhook_event_can_retry(event: &StloadsWebhookEvent) -> bool {
    event.result.eq_ignore_ascii_case("needs review")
        || event.result.to_ascii_lowercase().contains("held")
        || event.message.to_ascii_lowercase().contains("retry")
}

fn load_board_webhook_event_retry_allowed(
    event: &StloadsWebhookEvent,
    permissions: &[String],
) -> bool {
    load_board_can_retry_failed_sync(permissions) && load_board_webhook_event_can_retry(event)
}

fn load_board_bulk_retry_review(
    events: &[StloadsWebhookEvent],
    selected_ids: &[String],
    permissions: &[String],
) -> LoadBoardBulkRetryReview {
    let retryable = selected_ids
        .iter()
        .filter_map(|id| events.iter().find(|event| &event.id == id))
        .filter(|event| load_board_webhook_event_retry_allowed(event, permissions))
        .cloned()
        .collect::<Vec<_>>();
    LoadBoardBulkRetryReview {
        selected: selected_ids.len(),
        skipped: selected_ids.len().saturating_sub(retryable.len()),
        retryable,
    }
}

fn load_board_bulk_retry_route(event: &StloadsWebhookEvent) -> String {
    format!("/api/loadboard/stloads/errors/{}/retry", event.id)
}

fn toggle_load_board_selected_id(ids: &mut Vec<String>, id: &str, selected: bool) {
    if selected {
        if !ids.iter().any(|existing| existing == id) {
            ids.push(id.to_string());
        }
    } else {
        ids.retain(|existing| existing != id);
    }
}

fn load_board_keyboard_selects_row(key: &str) -> bool {
    matches!(key, "Enter" | "ArrowDown" | "ArrowUp" | "Escape")
}

fn load_board_keyboard_target_load_id(
    rows: &[LoadBoardLoad],
    current_id: Option<&str>,
    key: &str,
) -> Option<String> {
    load_board_keyboard_target_id(
        rows.iter()
            .map(|load| load.id.as_str())
            .collect::<Vec<_>>()
            .as_slice(),
        current_id,
        key,
    )
}

fn load_board_keyboard_target_webhook_event_id(
    rows: &[StloadsWebhookEvent],
    current_id: Option<&str>,
    key: &str,
) -> Option<String> {
    load_board_keyboard_target_id(
        rows.iter()
            .map(|event| event.id.as_str())
            .collect::<Vec<_>>()
            .as_slice(),
        current_id,
        key,
    )
}

fn load_board_keyboard_target_id(
    row_ids: &[&str],
    current_id: Option<&str>,
    key: &str,
) -> Option<String> {
    if row_ids.is_empty() || key == "Escape" {
        return None;
    }

    let current_index = current_id.and_then(|id| row_ids.iter().position(|row_id| *row_id == id));
    if current_index.is_none() {
        return row_ids.first().map(|id| (*id).to_string());
    }
    let current_index = current_index.unwrap_or(0);
    let target_index = match key {
        "ArrowDown" => (current_index + 1).min(row_ids.len().saturating_sub(1)),
        "ArrowUp" => current_index.saturating_sub(1),
        "Enter" => current_index,
        _ => return current_id.map(str::to_string),
    };

    row_ids.get(target_index).map(|id| (*id).to_string())
}

fn load_board_webhook_keyboard_can_toggle(
    event: &StloadsWebhookEvent,
    permissions: &[String],
    key: &str,
) -> bool {
    matches!(key, " " | "Spacebar") && load_board_webhook_event_retry_allowed(event, permissions)
}

fn load_board_accessibility_contract() -> Vec<&'static str> {
    vec![
        "Load board handoffs table",
        "STLoads webhook events table",
        "polite status announcements",
        "assertive error announcements",
        "selected row state",
        "focus-visible controls",
    ]
}

fn load_board_dark_theme_visual_contract() -> Vec<&'static str> {
    vec![
        "square enterprise tabs",
        "high contrast borders",
        "operator status chips",
        "restrained focus states",
        "no playful pill treatment",
    ]
}

fn load_board_icon_contract() -> Vec<LoadBoardIcon> {
    vec![
        LoadBoardIcon::Refresh,
        LoadBoardIcon::Reset,
        LoadBoardIcon::NewLoad,
        LoadBoardIcon::Export,
        LoadBoardIcon::Retry,
        LoadBoardIcon::Open,
        LoadBoardIcon::Filter,
        LoadBoardIcon::Columns,
        LoadBoardIcon::Inspector,
        LoadBoardIcon::Task,
        LoadBoardIcon::Queue,
        LoadBoardIcon::Withdraw,
        LoadBoardIcon::Close,
    ]
}

fn load_board_icon_symbol(icon: LoadBoardIcon) -> &'static str {
    match icon {
        LoadBoardIcon::Refresh => "↻",
        LoadBoardIcon::Reset => "R",
        LoadBoardIcon::NewLoad => "+",
        LoadBoardIcon::Export => "⇩",
        LoadBoardIcon::Retry => "↻",
        LoadBoardIcon::Open => "↗",
        LoadBoardIcon::Filter => "⌕",
        LoadBoardIcon::Columns => "▥",
        LoadBoardIcon::Inspector => "i",
        LoadBoardIcon::Task => "!",
        LoadBoardIcon::Queue => "↑",
        LoadBoardIcon::Withdraw => "−",
        LoadBoardIcon::Close => "×",
    }
}

fn load_board_icon_label(icon: LoadBoardIcon) -> &'static str {
    match icon {
        LoadBoardIcon::Refresh => "Refresh",
        LoadBoardIcon::Reset => "Reset",
        LoadBoardIcon::NewLoad => "New load",
        LoadBoardIcon::Export => "Export",
        LoadBoardIcon::Retry => "Retry",
        LoadBoardIcon::Open => "Open",
        LoadBoardIcon::Filter => "Filter",
        LoadBoardIcon::Columns => "Columns",
        LoadBoardIcon::Inspector => "Inspector",
        LoadBoardIcon::Task => "Task",
        LoadBoardIcon::Queue => "Queue",
        LoadBoardIcon::Withdraw => "Withdraw",
        LoadBoardIcon::Close => "Close",
    }
}

fn load_board_icon_view(icon: LoadBoardIcon) -> View {
    view! {
        <span
            class="loadboards-action-icon"
            aria-hidden="true"
            title=load_board_icon_label(icon)
        >
            {load_board_icon_symbol(icon)}
        </span>
    }
    .into_view()
}

impl LoadBoardDensity {
    fn label(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Standard => "Standard",
        }
    }

    fn class_name(self) -> &'static str {
        match self {
            Self::Compact => "loadboards-density-compact",
            Self::Standard => "loadboards-density-standard",
        }
    }
}

fn load_board_density_contract() -> Vec<&'static str> {
    vec![
        LoadBoardDensity::Compact.label(),
        LoadBoardDensity::Standard.label(),
    ]
}

fn load_board_table_class(webhook: bool, density: LoadBoardDensity) -> String {
    if webhook {
        format!(
            "loadboards-table loadboards-webhook-table {}",
            density.class_name()
        )
    } else {
        format!("loadboards-table {}", density.class_name())
    }
}

fn load_board_density_controls(density: RwSignal<LoadBoardDensity>) -> View {
    view! {
        <div class="loadboards-density-toggle" aria-label="Load board table density">
            {[LoadBoardDensity::Compact, LoadBoardDensity::Standard].into_iter().map(|mode| {
                view! {
                    <button
                        type="button"
                        class:active=move || density.get() == mode
                        aria-pressed=move || (density.get() == mode).to_string()
                        on:click=move |_| density.set(mode)
                    >
                        {mode.label()}
                    </button>
                }
            }).collect_view()}
        </div>
    }
    .into_view()
}

fn load_board_layout_class(inspector_open: bool) -> &'static str {
    if inspector_open {
        "loadboards-layout"
    } else {
        "loadboards-layout loadboards-inspector-closed"
    }
}

fn load_board_layout_style(width: u16) -> String {
    format!(
        "--loadboards-inspector-width: {}px;",
        load_board_normalize_inspector_width(width)
    )
}

fn load_board_default_preferences() -> LoadBoardPreferences {
    LoadBoardPreferences {
        selected_saved_view: "all-handoffs".to_string(),
        filters: LoadBoardFilters::default(),
        density: LoadBoardDensity::default(),
        handoff_columns: load_board_handoff_column_preferences(),
        webhook_columns: load_board_webhook_column_preferences(),
        inspector_width_px: LOAD_BOARD_INSPECTOR_WIDTH_DEFAULT,
        inspector_open: true,
    }
}

fn load_board_reset_preferences() -> LoadBoardPreferences {
    load_board_default_preferences()
}

fn load_board_default_url_state() -> LoadBoardUrlState {
    let defaults = load_board_default_preferences();
    LoadBoardUrlState {
        selected_saved_view: defaults.selected_saved_view,
        selected_id: None,
        filters: defaults.filters,
        cursor: None,
        webhook_cursor: None,
        inspector_open: defaults.inspector_open,
    }
}

fn load_board_url_state_to_query(state: &LoadBoardUrlState) -> String {
    let mut params = Vec::<(String, String)>::new();
    let defaults = load_board_default_url_state();
    load_board_push_url_param(
        &mut params,
        "view",
        &state.selected_saved_view,
        &defaults.selected_saved_view,
    );
    if let Some(selected_id) = state.selected_id.as_deref() {
        load_board_push_url_param(&mut params, "selected", selected_id, "");
    }
    load_board_push_url_param(
        &mut params,
        "q",
        &state.filters.search,
        &defaults.filters.search,
    );
    load_board_push_url_param(
        &mut params,
        "status",
        &state.filters.board_status,
        &defaults.filters.board_status,
    );
    load_board_push_url_param(
        &mut params,
        "customer",
        &state.filters.customer,
        &defaults.filters.customer,
    );
    load_board_push_url_param(
        &mut params,
        "lane",
        &state.filters.lane,
        &defaults.filters.lane,
    );
    load_board_push_url_param(
        &mut params,
        "equipment",
        &state.filters.equipment,
        &defaults.filters.equipment,
    );
    load_board_push_url_param(
        &mut params,
        "posted_by",
        &state.filters.posted_by,
        &defaults.filters.posted_by,
    );
    load_board_push_url_param(
        &mut params,
        "failure",
        &state.filters.failure_type,
        &defaults.filters.failure_type,
    );
    load_board_push_url_param(
        &mut params,
        "from",
        &state.filters.date_from,
        &defaults.filters.date_from,
    );
    load_board_push_url_param(
        &mut params,
        "to",
        &state.filters.date_to,
        &defaults.filters.date_to,
    );
    load_board_push_url_param(
        &mut params,
        "sort",
        &state.filters.sort,
        &defaults.filters.sort,
    );
    if state.filters.flags.needs_action {
        params.push(("needs_action".to_string(), "1".to_string()));
    }
    if state.filters.flags.booked {
        params.push(("booked".to_string(), "1".to_string()));
    }
    if state.filters.flags.not_synced {
        params.push(("not_synced".to_string(), "1".to_string()));
    }
    if state.filters.flags.rate_missing {
        params.push(("rate_missing".to_string(), "1".to_string()));
    }
    if state.filters.flags.documents_missing {
        params.push(("docs_missing".to_string(), "1".to_string()));
    }
    if let Some(cursor) = state.cursor {
        params.push(("cursor".to_string(), cursor.to_string()));
    }
    if let Some(cursor) = state.webhook_cursor {
        params.push(("webhook_cursor".to_string(), cursor.to_string()));
    }
    if state.inspector_open != defaults.inspector_open {
        params.push((
            "inspector".to_string(),
            if state.inspector_open {
                "open"
            } else {
                "closed"
            }
            .to_string(),
        ));
    }
    params
        .into_iter()
        .map(|(key, value)| {
            format!(
                "{}={}",
                urlencoding::encode(&key),
                urlencoding::encode(&value)
            )
        })
        .collect::<Vec<_>>()
        .join("&")
}

fn load_board_url_state_from_query(query: &str) -> Option<LoadBoardUrlState> {
    let query = query.trim().trim_start_matches('?');
    let mut values = HashMap::<String, String>::new();
    for pair in query.split('&').filter(|part| !part.trim().is_empty()) {
        let mut pieces = pair.splitn(2, '=');
        let Some(key) = pieces.next() else {
            continue;
        };
        let value = pieces.next().unwrap_or_default();
        let key = urlencoding::decode(key).ok()?.into_owned();
        let value = urlencoding::decode(value).ok()?.into_owned();
        values.insert(key, value);
    }
    let mut state = load_board_default_url_state();
    if let Some(value) = load_board_take_url_value(&values, "view") {
        state.selected_saved_view = value;
    }
    state.selected_id = load_board_take_url_value(&values, "selected");
    state.filters.search = load_board_take_url_value(&values, "q").unwrap_or_default();
    state.filters.board_status = load_board_take_url_value(&values, "status").unwrap_or_default();
    state.filters.customer = load_board_take_url_value(&values, "customer").unwrap_or_default();
    state.filters.lane = load_board_take_url_value(&values, "lane").unwrap_or_default();
    state.filters.equipment = load_board_take_url_value(&values, "equipment").unwrap_or_default();
    state.filters.posted_by = load_board_take_url_value(&values, "posted_by").unwrap_or_default();
    state.filters.failure_type = load_board_take_url_value(&values, "failure").unwrap_or_default();
    state.filters.date_from = load_board_take_url_value(&values, "from").unwrap_or_default();
    state.filters.date_to = load_board_take_url_value(&values, "to").unwrap_or_default();
    state.filters.sort = load_board_take_url_value(&values, "sort").unwrap_or_default();
    state.filters.flags.needs_action = load_board_url_bool(&values, "needs_action");
    state.filters.flags.booked = load_board_url_bool(&values, "booked");
    state.filters.flags.not_synced = load_board_url_bool(&values, "not_synced");
    state.filters.flags.rate_missing = load_board_url_bool(&values, "rate_missing");
    state.filters.flags.documents_missing = load_board_url_bool(&values, "docs_missing");
    state.cursor =
        load_board_take_url_value(&values, "cursor").and_then(|value| value.parse().ok());
    state.webhook_cursor =
        load_board_take_url_value(&values, "webhook_cursor").and_then(|value| value.parse().ok());
    if let Some(value) = load_board_take_url_value(&values, "inspector") {
        state.inspector_open = value != "closed" && value != "0" && value != "false";
    }
    Some(state)
}

fn load_board_push_url_param(
    params: &mut Vec<(String, String)>,
    key: &str,
    value: &str,
    default: &str,
) {
    let value = value.trim();
    if !value.is_empty() && value != default {
        params.push((key.to_string(), value.to_string()));
    }
}

fn load_board_take_url_value(values: &HashMap<String, String>, key: &str) -> Option<String> {
    values
        .get(key)
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

fn load_board_url_bool(values: &HashMap<String, String>, key: &str) -> bool {
    values
        .get(key)
        .map(|value| matches!(value.as_str(), "1" | "true" | "yes" | "on"))
        .unwrap_or(false)
}

#[cfg(target_arch = "wasm32")]
fn load_board_read_url_state() -> Option<LoadBoardUrlState> {
    let search = web_sys::window()?.location().search().ok()?;
    load_board_url_state_from_query(&search)
}

#[cfg(not(target_arch = "wasm32"))]
fn load_board_read_url_state() -> Option<LoadBoardUrlState> {
    None
}

#[cfg(target_arch = "wasm32")]
fn load_board_write_url_state(state: &LoadBoardUrlState) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let query = load_board_url_state_to_query(state);
    let path = window
        .location()
        .pathname()
        .unwrap_or_else(|_| "/load-boards".to_string());
    let next_url = if query.is_empty() {
        path
    } else {
        format!("{path}?{query}")
    };
    if let Ok(history) = window.history() {
        let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&next_url));
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn load_board_write_url_state(state: &LoadBoardUrlState) {
    let _ = load_board_url_state_to_query(state);
}

fn load_board_preferences_storage_value(preferences: &LoadBoardPreferences) -> String {
    serde_json::to_string(preferences).unwrap_or_else(|_| "{}".to_string())
}

fn load_board_preferences_from_storage(raw: &str) -> Option<LoadBoardPreferences> {
    let mut preferences = serde_json::from_str::<LoadBoardPreferences>(raw).ok()?;
    preferences.inspector_width_px =
        load_board_normalize_inspector_width(preferences.inspector_width_px);
    preferences.handoff_columns = load_board_merge_column_preferences(
        load_board_handoff_column_preferences(),
        preferences.handoff_columns,
    );
    preferences.webhook_columns = load_board_merge_column_preferences(
        load_board_webhook_column_preferences(),
        preferences.webhook_columns,
    );
    Some(preferences)
}

fn load_board_preferences_storage_key(
    user_email: Option<&str>,
    company_name: Option<&str>,
) -> String {
    let user = user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.to_ascii_lowercase())
        .or_else(|| {
            company_name
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(|value| {
                    value
                        .to_ascii_lowercase()
                        .chars()
                        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '-' })
                        .collect::<String>()
                        .split('-')
                        .filter(|part| !part.is_empty())
                        .collect::<Vec<_>>()
                        .join("-")
                })
        })
        .unwrap_or_else(|| "workspace".to_string());
    format!("sabertms-loadboards-preferences-{user}")
}

fn load_board_normalize_inspector_width(width: u16) -> u16 {
    width.clamp(
        LOAD_BOARD_INSPECTOR_WIDTH_MIN,
        LOAD_BOARD_INSPECTOR_WIDTH_MAX,
    )
}

fn load_board_merge_column_preferences(
    defaults: Vec<LoadBoardColumnPreference>,
    stored: Vec<LoadBoardColumnPreference>,
) -> Vec<LoadBoardColumnPreference> {
    defaults
        .into_iter()
        .map(|mut column| {
            if let Some(saved) = stored.iter().find(|saved| saved.id == column.id) {
                column.visible = saved.visible || column.required;
            }
            column
        })
        .collect()
}

#[cfg(target_arch = "wasm32")]
fn load_board_read_preferences(key: &str) -> Option<LoadBoardPreferences> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
        .and_then(|raw| load_board_preferences_from_storage(&raw))
}

#[cfg(not(target_arch = "wasm32"))]
fn load_board_read_preferences(_key: &str) -> Option<LoadBoardPreferences> {
    None
}

#[cfg(target_arch = "wasm32")]
fn load_board_write_preferences(key: &str, preferences: &LoadBoardPreferences) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, &load_board_preferences_storage_value(preferences));
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn load_board_write_preferences(_key: &str, preferences: &LoadBoardPreferences) {
    let _ = load_board_preferences_storage_value(preferences);
}

fn load_board_handoff_column_preferences() -> Vec<LoadBoardColumnPreference> {
    vec![
        load_board_column(LoadBoardColumnId::Select, "Select", true),
        load_board_column(LoadBoardColumnId::Load, "Load", true),
        load_board_column(LoadBoardColumnId::Status, "Status", true),
        load_board_column(LoadBoardColumnId::Customer, "Customer", false),
        load_board_column(LoadBoardColumnId::Lane, "Lane", false),
        load_board_column(LoadBoardColumnId::Schedule, "Schedule", false),
        load_board_column(LoadBoardColumnId::Equipment, "Equipment", false),
        load_board_column(LoadBoardColumnId::Carrier, "Carrier", false),
        load_board_column(LoadBoardColumnId::Rate, "Rate", false),
        load_board_column(LoadBoardColumnId::BoardAction, "Board Action", false),
        load_board_column(LoadBoardColumnId::TriggeredBy, "Triggered By", false),
        load_board_column(LoadBoardColumnId::Result, "Result", false),
        load_board_column(LoadBoardColumnId::LastSync, "Last Sync", false),
    ]
}

fn load_board_webhook_column_preferences() -> Vec<LoadBoardColumnPreference> {
    vec![
        load_board_column(LoadBoardColumnId::Select, "Select", true),
        load_board_column(LoadBoardColumnId::Received, "Received", false),
        load_board_column(LoadBoardColumnId::Event, "Event", true),
        load_board_column(LoadBoardColumnId::Result, "Result", false),
        load_board_column(LoadBoardColumnId::Load, "Load", true),
        load_board_column(LoadBoardColumnId::StloadsRecord, "STLoads Record", false),
        load_board_column(LoadBoardColumnId::Task, "Task", false),
        load_board_column(LoadBoardColumnId::Retry, "Retry", false),
        load_board_column(LoadBoardColumnId::Message, "Message", false),
    ]
}

fn load_board_column(
    id: LoadBoardColumnId,
    label: &'static str,
    required: bool,
) -> LoadBoardColumnPreference {
    LoadBoardColumnPreference {
        id,
        label: label.to_string(),
        required,
        visible: true,
    }
}

fn load_board_column_visible(columns: &[LoadBoardColumnPreference], id: LoadBoardColumnId) -> bool {
    columns
        .iter()
        .find(|column| column.id == id)
        .is_none_or(|column| column.visible || column.required)
}

fn load_board_column_can_toggle(
    columns: &[LoadBoardColumnPreference],
    id: LoadBoardColumnId,
) -> bool {
    columns
        .iter()
        .find(|column| column.id == id)
        .is_some_and(|column| !column.required)
}

fn load_board_toggle_column(columns: &mut [LoadBoardColumnPreference], id: LoadBoardColumnId) {
    if let Some(column) = columns.iter_mut().find(|column| column.id == id) {
        if !column.required {
            column.visible = !column.visible;
        }
    }
}

fn load_board_visible_column_count(columns: &[LoadBoardColumnPreference]) -> usize {
    columns
        .iter()
        .filter(|column| column.visible || column.required)
        .count()
        .max(1)
}

fn load_board_header_cell(
    columns: &[LoadBoardColumnPreference],
    id: LoadBoardColumnId,
    label: &'static str,
) -> View {
    if load_board_column_visible(columns, id) {
        view! { <th scope="col">{label}</th> }.into_view()
    } else {
        view! {}.into_view()
    }
}

fn load_board_column_controls(
    label: &'static str,
    columns: RwSignal<Vec<LoadBoardColumnPreference>>,
) -> View {
    view! {
        <details class="loadboards-column-menu">
            <summary>
                {load_board_icon_view(LoadBoardIcon::Columns)}
                <span>{label}</span>
            </summary>
            <div>
                {move || columns.get().into_iter().map(|column| {
                    let column_id = column.id;
                    let can_toggle = !column.required;
                    view! {
                        <button
                            type="button"
                            class:active-column=column.visible || column.required
                            disabled=!can_toggle
                            title=if column.required { "Required column" } else { "Toggle column" }
                            on:click=move |_| {
                                columns.update(|next| load_board_toggle_column(next, column_id));
                            }
                        >
                            <span>{column.label}</span>
                        </button>
                    }
                }).collect_view()}
            </div>
        </details>
    }
    .into_view()
}

fn load_board_row_aria_selected(selected: bool) -> &'static str {
    if selected {
        "true"
    } else {
        "false"
    }
}

fn load_board_status_announcement(
    view_label: &str,
    visible_count: usize,
    selected_load: Option<&str>,
    action_message: Option<&str>,
) -> String {
    let mut parts = vec![format!(
        "{} view, {} {}",
        view_label,
        visible_count,
        if visible_count == 1 {
            "record"
        } else {
            "records"
        }
    )];
    if let Some(selected_load) = selected_load
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        parts.push(format!("Selected load {selected_load}"));
    }
    if let Some(action_message) = action_message
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        parts.push(action_message.to_string());
    }
    parts.join(". ")
}

fn load_board_error_announcement(
    board_error: Option<&str>,
    webhook_error: Option<&str>,
    inspector_error: Option<&str>,
) -> String {
    [board_error, webhook_error, inspector_error]
        .into_iter()
        .flatten()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .collect::<Vec<_>>()
        .join(". ")
}

fn load_board_bulk_retry_idempotency_key(event: &StloadsWebhookEvent, index: usize) -> String {
    let timestamp = js_sys::Date::now() as u64;
    load_board_bulk_retry_idempotency_key_with_timestamp(event, index, timestamp)
}

fn load_board_bulk_retry_idempotency_key_with_timestamp(
    event: &StloadsWebhookEvent,
    index: usize,
    timestamp: u64,
) -> String {
    format!("loadboard-bulk-retry:{}:{index}:{timestamp}", event.id)
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':') {
                ch
            } else {
                '-'
            }
        })
        .collect()
}

fn load_board_bulk_retry_result_message(queued: usize, failed: usize, skipped: usize) -> String {
    let mut parts = Vec::new();
    if load_board_partial_failure_label(queued, failed) == "Partial failure" {
        parts.push("Partial failure".to_string());
    }
    if queued > 0 {
        parts.push(format!("Retry queued for {queued}"));
    }
    if failed > 0 {
        parts.push(format!("{failed} failed"));
    }
    if skipped > 0 {
        parts.push(format!("{skipped} skipped"));
    }
    if parts.is_empty() {
        "No retryable failures selected".to_string()
    } else {
        parts.join("; ")
    }
}

fn load_board_sync_retry_idempotency_key(event: &StloadsWebhookEvent) -> String {
    let timestamp = js_sys::Date::now() as u64;
    format!("loadboard-sync-retry:{}:{timestamp}", event.id)
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':') {
                ch
            } else {
                '-'
            }
        })
        .collect()
}

fn load_board_remote_record_link(remote_record_id: Option<&str>) -> View {
    let Some(remote_record_id) = remote_record_id
        .map(str::trim)
        .filter(|remote_record_id| !remote_record_id.is_empty())
    else {
        return view! { <span>"-"</span> }.into_view();
    };

    view! {
        <a
            href=format!("https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/?record_id={remote_record_id}")
            target="_blank"
            rel="noreferrer"
        >{remote_record_id.to_string()}</a>
    }.into_view()
}

fn load_board_remote_record_visible(outage_error: Option<&str>) -> bool {
    load_board_provider_outage_mode(outage_error).is_none()
}

fn display_value(value: Option<&str>) -> String {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("-")
        .to_string()
}

fn empty_cell() -> String {
    "-".to_string()
}

fn compact_timestamp(value: &str) -> String {
    value
        .split_once('T')
        .map(|(date, time)| format!("{} {}", date, time.chars().take(5).collect::<String>()))
        .unwrap_or_else(|| value.to_string())
        .replace('Z', "")
}

fn load_board_schedule(load: &LoadBoardLoad) -> String {
    match (load.pickup_at.as_deref(), load.delivery_at.as_deref()) {
        (Some(pickup), Some(delivery)) => {
            format!(
                "{} / {}",
                compact_timestamp(pickup),
                compact_timestamp(delivery)
            )
        }
        (Some(pickup), None) => compact_timestamp(pickup),
        (None, Some(delivery)) => compact_timestamp(delivery),
        (None, None) => "-".to_string(),
    }
}

fn rate_visibility_label(rate: Option<&str>) -> String {
    rate.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|_| "Rate set".to_string())
        .unwrap_or_else(|| "Needs rate".to_string())
}

fn rate_visibility_label_for_permissions(rate: Option<&str>, permissions: &[String]) -> String {
    if !load_board_can_view_financial_fields(permissions) {
        return "Restricted".to_string();
    }
    rate_visibility_label(rate)
}

fn margin_label(margin: Option<&str>) -> String {
    margin
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|_| "Ready".to_string())
        .unwrap_or_else(|| "Not posted".to_string())
}

fn margin_visibility_label_for_permissions(margin: Option<&str>, permissions: &[String]) -> String {
    if !load_board_can_view_financial_fields(permissions) {
        return "Restricted".to_string();
    }
    margin_label(margin)
}

fn financial_text_visibility_label_for_permissions(value: &str, permissions: &[String]) -> String {
    if !load_board_can_view_financial_fields(permissions)
        && load_board_text_has_financial_value(value)
    {
        return "Financial detail restricted".to_string();
    }
    value.to_string()
}

fn load_board_text_has_financial_value(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    let mentions_financial_context = [
        "$", " rate", "rate ", "margin", "revenue", "profit", " cost", "cost ", "pay ", " payout",
        "invoice",
    ]
    .iter()
    .any(|token| lower.contains(token));
    mentions_financial_context && value.chars().any(|ch| ch.is_ascii_digit())
}

fn readiness_label(value: Option<&str>) -> String {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return "Needs review".to_string();
    };
    let lower = value.to_ascii_lowercase();
    if lower.contains("missing") || lower.contains("fail") || lower.contains("stale") {
        "Needs review".to_string()
    } else {
        "Ready".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn load_with_state(stloads_state: Option<&str>) -> LoadBoardLoad {
        LoadBoardLoad {
            id: "load-1".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            load_number: "SBR-1".to_string(),
            status: "entered".to_string(),
            customer: Some("Acme".to_string()),
            origin: Some("Dallas, TX".to_string()),
            destination: Some("Atlanta, GA".to_string()),
            pickup_at: Some("2026-05-25T08:00:00Z".to_string()),
            delivery_at: None,
            carrier: None,
            customer_contact: Some("Jane Dispatch".to_string()),
            carrier_contact: None,
            equipment_requirements: Some("Dry van".to_string()),
            rate: Some("1800".to_string()),
            margin: None,
            documents: Some("ready".to_string()),
            tracking: Some("current".to_string()),
            stloads_state: stloads_state.map(str::to_string),
            owner: Some("ops@saber.test".to_string()),
            updated_at: "2026-05-25T12:30:00Z".to_string(),
        }
    }

    #[test]
    fn load_board_status_copy_is_plain_english() {
        assert_eq!(
            load_board_status_label(&load_with_state(Some("stloads_push_queued"))),
            "Waiting for STLoads"
        );
        assert_eq!(
            load_board_status_label(&load_with_state(Some("provider_sync_failed"))),
            "Push failed"
        );
        assert_eq!(
            load_board_status_label(&load_with_state(Some("carrier_booked"))),
            "Booked on STLoads"
        );
    }

    #[test]
    fn load_board_machine_codes_are_mapped_to_operator_copy() {
        assert_eq!(
            load_board_operator_code_label("stloads_push_queued"),
            "Waiting for STLoads"
        );
        assert_eq!(
            load_board_operator_code_label("loadboard_source_id"),
            "Board record"
        );
        assert_eq!(
            load_board_operator_code_label("sync_error_id"),
            "Sync issue"
        );
        assert_eq!(
            load_board_operator_code_label("webhook_event_type"),
            "Webhook event"
        );
        assert_eq!(
            load_board_operator_code_label("validation_failed"),
            "Validation failed"
        );
        assert_eq!(
            load_board_operator_message_label("validation_failed sync_error_id"),
            "Validation failed Sync issue"
        );
        assert_eq!(
            load_board_event_label(&LoadBoardEvent {
                id: "event-1".to_string(),
                company_name: Some("Saber Logistics".to_string()),
                event_type: "stloads_webhook_status_received".to_string(),
                category: "stloads".to_string(),
                actor_email: None,
                event_data: serde_json::json!({}),
                backend_timestamp: "2026-05-25T10:00:00Z".to_string(),
            }),
            "Status update"
        );
    }

    #[test]
    fn normal_visible_row_copy_does_not_expose_raw_machine_codes() {
        let load = load_with_state(Some("stloads_push_failed_provider_rejected"));
        let event = StloadsWebhookEvent {
            id: "event-raw-copy".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            load_id: load.id.clone(),
            load_number: load.load_number.clone(),
            status: "stloads_webhook_status_received".to_string(),
            result: "validation_failed".to_string(),
            message: "provider_response_body raw_payload sync_error_id validation_failed"
                .to_string(),
            remote_record_id: Some("remote-1".to_string()),
            actor_email: None,
            received_at: "2026-05-25T10:00:00Z".to_string(),
        };
        let normal_permissions = vec!["loads.read".to_string()];
        let visible_copy = vec![
            load_board_status_label(&load).to_string(),
            load_board_action_state(&load).to_string(),
            sync_error_reason(&load).to_string(),
            load_board_webhook_status_label(&event.status),
            load_board_webhook_result_label(&event.result),
            load_board_operator_message_label(&financial_text_visibility_label_for_permissions(
                &event.message,
                &normal_permissions,
            )),
        ];

        for value in visible_copy {
            let lower = value.to_ascii_lowercase();
            assert!(
                !lower.contains('_')
                    && !lower.contains("raw_payload")
                    && !lower.contains("provider_response_body")
                    && !lower.contains("sync_error_id")
                    && !lower.contains("validation_failed")
                    && !lower.contains("stloads_webhook"),
                "normal row copy exposed raw code: {value}"
            );
        }
    }

    #[test]
    fn load_board_empty_states_match_view_and_filters() {
        let default_filters = LoadBoardFilters::default();
        assert_eq!(
            load_board_empty_state(LoadBoardView::All, 0, &default_filters),
            LoadBoardEmptyState {
                title: "No load board handoffs",
                message: "Handoffs appear here when loads are posted, booked, failed, withdrawn, or queued for STLoads.",
            }
        );
        assert_eq!(
            load_board_empty_state(LoadBoardView::PostingQueue, 0, &default_filters),
            LoadBoardEmptyState {
                title: "No queued posts",
                message:
                    "Loads waiting for STLoads appear here after an operator queues a handoff.",
            }
        );
        assert_eq!(
            load_board_empty_state(LoadBoardView::SyncErrors, 0, &default_filters),
            LoadBoardEmptyState {
                title: "No sync errors",
                message: "Failed handoffs, retryable sync issues, and provider rejections appear here when they need review.",
            }
        );

        let filtered = LoadBoardFilters {
            search: "missing lane".to_string(),
            ..LoadBoardFilters::default()
        };
        assert_eq!(
            load_board_empty_state(LoadBoardView::All, 3, &filtered),
            LoadBoardEmptyState {
                title: "No matching records",
                message: "No load board records match the current filters.",
            }
        );
        assert_eq!(
            load_board_webhook_empty_state(2, "carrier missing"),
            LoadBoardEmptyState {
                title: "No matching records",
                message: "No webhook events match the current search.",
            }
        );
        assert_eq!(
            load_board_webhook_empty_state(0, ""),
            LoadBoardEmptyState {
                title: "No webhook events",
                message: "STLoads booked, cancelled, closed, message, status, rate, and document updates appear here after they are received.",
            }
        );
    }

    #[test]
    fn load_board_empty_state_actions_use_existing_safe_controls() {
        let source = include_str!("load_boards.rs");
        let production_source = source
            .split("#[cfg(test)]")
            .next()
            .expect("production source before tests");

        assert!(production_source.contains("class=\"loadboards-empty-actions\""));
        assert!(production_source.contains("refresh_tick.update(|tick| *tick += 1)"));
        assert!(production_source.contains("<span>\"Refresh\"</span>"));
        assert!(production_source.contains("href=\"#loadboards-sync-details\""));
        assert!(production_source.contains("\"View sync details\""));
        assert!(production_source.contains("id=\"loadboards-sync-details\""));
        assert!(!production_source.contains("href=\"/load-boards/sync-details\""));
    }

    #[test]
    fn load_board_empty_inspector_summarizes_current_view_and_safe_guidance() {
        let source = include_str!("load_boards.rs");
        let production_source = source
            .split("#[cfg(test)]")
            .next()
            .expect("production source before tests");

        assert!(production_source.contains("load_board_empty_inspector("));
        assert!(production_source.contains("selected_view.get()"));
        assert!(production_source.contains("visible_loads.get().len()"));
        assert!(production_source.contains("load_board_command_header_status("));
        assert!(production_source.contains("class=\"loadboards-inspector-kpis\""));
        assert!(production_source.contains("<dt>\"Current view\"</dt>"));
        assert!(production_source.contains("<dt>\"Records\"</dt>"));
        assert!(production_source.contains("<dt>\"STLoads API\"</dt>"));
        assert!(production_source.contains("\"No handoffs need attention\""));
        assert!(production_source.contains("Select a handoff row to review posting status, booking state, failures, audit, and available actions."));
    }

    #[test]
    fn selected_load_inspector_prioritizes_status_audit_and_safe_actions() {
        let source = include_str!("load_boards.rs");
        let styles = include_str!("../../styles.css");
        let production_source = source
            .split("#[cfg(test)]")
            .next()
            .expect("production source before tests");

        let priority_index = production_source
            .find("class=\"loadboards-inspector-priority\"")
            .expect("selected inspector priority summary exists");
        let safe_actions_index = production_source
            .find("class=\"loadboards-inspector-safe-actions\"")
            .expect("safe actions block exists");
        let activity_index = production_source
            .find("<h3>\"Activity and audit\"</h3>")
            .expect("activity and audit section exists");
        let technical_index = production_source
            .find("<h3>\"Technical Detail\"</h3>")
            .expect("technical detail section exists");

        assert!(priority_index < safe_actions_index);
        assert!(safe_actions_index < activity_index);
        assert!(activity_index < technical_index);
        assert!(production_source.contains("<dt>\"Related load\"</dt>"));
        assert!(production_source.contains("<dt>\"Posting status\"</dt>"));
        assert!(production_source.contains("<dt>\"Booking state\"</dt>"));
        assert!(production_source.contains("<dt>\"Failure reason\"</dt>"));
        assert!(production_source.contains("<dt>\"Retry eligibility\"</dt>"));
        assert!(production_source.contains("<h3>\"Safe actions\"</h3>"));
        assert!(production_source.contains("load_board_event_timeline(events.clone()"));
        assert!(production_source.contains("load_board_audit_trail(&events)"));
        assert!(styles.contains(".loadboards-inspector-priority"));
        assert!(styles.contains(".loadboards-inspector-safe-actions"));
    }

    #[test]
    fn load_board_secondary_controls_stay_below_queue_and_primary_action() {
        let source = include_str!("load_boards.rs");
        let styles = include_str!("../../styles.css");
        let production_source = source
            .split("#[cfg(test)]")
            .next()
            .expect("production source before tests");

        let primary_action_index = production_source
            .find("class=\"primary-action\"")
            .expect("primary route action exists");
        let table_index = production_source
            .find("<caption class=\"sr-only\">\"Load board handoffs table\"</caption>")
            .expect("handoff table exists");
        let export_index = production_source
            .find("class=\"loadboards-table-secondary-actions\"")
            .expect("secondary table actions exist");
        let diagnostics_index = production_source
            .find("class=\"loadboards-sync-details\"")
            .expect("sync diagnostics disclosure exists");

        assert!(primary_action_index < table_index);
        assert!(table_index < export_index);
        assert!(export_index < diagnostics_index);
        assert!(production_source.contains("class=\"loadboards-secondary-tools\""));
        assert!(production_source.contains("<summary>\"View options\"</summary>"));
        assert!(production_source.contains("class=\"loadboards-inspector-secondary-tools\""));
        assert!(production_source.contains("<summary>\"Inspector width\"</summary>"));
        assert!(production_source.contains("loadboards-export-secondary"));
        assert!(styles.contains(".loadboards-secondary-tools"));
        assert!(styles.contains(".loadboards-table-secondary-actions"));
        assert!(styles.contains(".loadboards-inspector-secondary-tools"));
        assert!(styles.contains(".loadboards-export-secondary"));
    }

    #[test]
    fn load_boards_visual_emphasis_reserves_strong_treatment_for_work_surfaces() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".loadboards-status-card-info"));
        assert!(styles.contains(".loadboards-health-info"));
        assert!(styles.contains(".loadboards-status-card-info strong"));
        assert!(styles.contains(".loadboards-health-info strong"));
        assert!(styles.contains(".loadboards-table-scroll {\n  border: 1px solid #365063;"));
        assert!(styles.contains(".loadboards-tabs button.active"));
        assert!(styles.contains(".loadboards-table tbody tr.loadboards-row-selected td"));
        assert!(styles.contains(".loadboards-status-card-attention"));
        assert!(styles.contains(".loadboards-status-card-risk"));
        assert!(styles.contains(".loadboards-inspector {"));
        assert!(styles.contains("box-shadow: inset 3px 0 0 rgba(117, 196, 230, 0.5);"));
    }

    #[test]
    fn load_boards_horizontal_scroll_stays_inside_handoff_table_region() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".loadboards-page {\n  overflow-x: clip;"));
        assert!(styles.contains(".loadboards-layout {\n  overflow-x: clip;"));
        assert!(
            styles.contains(".loadboards-panel,\n.loadboards-inspector {\n  contain: inline-size;")
        );
        assert!(styles.contains(".loadboards-panel {\n  overflow-x: clip;"));
        assert!(styles.contains(".loadboards-inspector {\n  overflow-x: clip;"));
        assert!(styles.contains(".loadboards-table-scroll {\n  border: 1px solid #365063;\n  width: 100%;\n  max-width: 100%;\n  overflow-x: auto;"));
        assert!(styles.contains(".loadboards-table {\n  width: max-content;"));
        assert!(styles.contains("@media (max-width: 1100px) {\n  .loadboards-layout {\n    grid-template-columns: minmax(0, 1fr);"));
    }

    #[test]
    fn load_board_loading_states_cover_refresh_inspector_export_and_retry() {
        assert_eq!(load_board_page_state(true, false, 0, None), "Loading");
        assert_eq!(load_board_page_state(false, true, 12, None), "Refreshing");
        assert_eq!(
            load_board_webhook_page_state(false, true, 4, None),
            "Refreshing"
        );
        assert_eq!(
            load_board_event_timeline_state(true, false, 0),
            LoadBoardEmptyState {
                title: "Loading event history",
                message: "STLoads event history is loading.",
            }
        );

        let export = LoadBoardBulkExport {
            enabled: false,
            url: "#".to_string(),
            row_count: 0,
            capped_count: 0,
            reason: "Loading",
            loading: true,
        };
        assert_eq!(load_board_bulk_export_summary(&export), "Preparing export");
        assert_eq!(load_board_bulk_queue_button_label(true), "Queueing");
        assert_eq!(load_board_bulk_withdraw_button_label(true), "Withdrawing");
        assert_eq!(load_board_bulk_retry_button_label(true), "Retrying");
        assert_eq!(load_board_inline_retry_button_label(true), "Retrying");
        assert_eq!(
            load_board_pagination_button_label(true, Some(75)),
            "Loading"
        );
        assert_eq!(
            load_board_pagination_button_label(false, Some(75)),
            "Load more"
        );
        assert_eq!(
            load_board_pagination_button_label(false, None),
            "All records loaded"
        );
        assert_eq!(
            load_board_webhook_pagination_button_label(true, Some(75)),
            "Loading"
        );
        assert_eq!(
            load_board_webhook_pagination_button_label(false, None),
            "All events loaded"
        );
    }

    #[test]
    fn load_board_error_states_cover_required_operator_failures() {
        assert_eq!(
            load_board_error_state_for_status(403, LoadBoardErrorSurface::BoardRead),
            LoadBoardErrorState {
                label: "Not permitted",
                message: "You do not have access to Load Boards.",
                retryable: false,
            }
        );
        assert_eq!(
            load_board_error_state_for_status(503, LoadBoardErrorSurface::StloadsRead),
            LoadBoardErrorState {
                label: "STLoads unavailable",
                message: "STLoads is not responding. Showing Saber TMS state where available.",
                retryable: true,
            }
        );
        assert_eq!(
            load_board_error_state_for_status(500, LoadBoardErrorSurface::BoardRead).label,
            "Backend unavailable"
        );
        assert_eq!(
            load_board_error_state_for_status(429, LoadBoardErrorSurface::Mutation).label,
            "Rate limited"
        );
        assert_eq!(
            load_board_error_state_for_status(422, LoadBoardErrorSurface::Mutation).label,
            "Validation failed"
        );
        assert_eq!(
            load_board_error_state_for_status(409, LoadBoardErrorSurface::Mutation).label,
            "Conflict"
        );
        assert_eq!(load_board_partial_failure_label(1, 1), "Partial failure");
        assert_eq!(
            load_board_degraded_state(3, Some("Backend unavailable".to_string()), None)
                .expect("stale data should be visible")
                .label,
            "Stale data"
        );
    }

    #[test]
    fn load_board_state_regression_covers_empty_loading_error_stale_partial_and_degraded() {
        let empty =
            load_board_empty_state(LoadBoardView::SyncErrors, 0, &LoadBoardFilters::default());
        assert_eq!(empty.title, "No sync errors");
        assert_eq!(load_board_page_state(true, false, 0, None), "Loading");

        let backend_error =
            load_board_error_state_for_status(500, LoadBoardErrorSurface::BoardRead);
        assert_eq!(backend_error.label, "Backend unavailable");
        assert!(backend_error.retryable);

        let degraded =
            load_board_degraded_state(4, None, Some("Webhook events unavailable".to_string()))
                .expect("existing rows should remain visible when STLoads is degraded");
        assert_eq!(degraded.label, "STLoads unavailable");
        assert_eq!(degraded.message, "Showing last Saber TMS board state.");
        assert_eq!(
            load_board_table_shell_class(4, None, Some("Webhook events unavailable".to_string()),),
            "loadboards-table-scroll loadboards-table-stale"
        );

        let stale_policy = load_board_refresh_failure_policy(4, true, 2);
        assert!(stale_policy.preserve_rows);
        assert!(stale_policy.preserve_selection);
        assert!(stale_policy.preserve_inspector_events);
        assert_eq!(stale_policy.banner_label, "Stale data");

        assert_eq!(load_board_partial_failure_label(2, 1), "Partial failure");
        assert_eq!(
            load_board_bulk_queue_result_message(2, 1, 1),
            "Partial failure; Queued 2 for STLoads; 1 failed; 1 skipped"
        );
    }

    #[test]
    fn load_board_refresh_failure_policy_preserves_usable_rows_selection_and_inspector() {
        assert_eq!(
            load_board_refresh_failure_policy(3, true, 2),
            LoadBoardRefreshFailurePolicy {
                preserve_rows: true,
                preserve_selection: true,
                preserve_inspector_events: true,
                banner_label: "Stale data",
            }
        );
        assert_eq!(
            load_board_refresh_failure_policy(3, false, 0),
            LoadBoardRefreshFailurePolicy {
                preserve_rows: true,
                preserve_selection: false,
                preserve_inspector_events: false,
                banner_label: "Stale data",
            }
        );
        assert_eq!(
            load_board_refresh_failure_policy(0, false, 0),
            LoadBoardRefreshFailurePolicy {
                preserve_rows: false,
                preserve_selection: false,
                preserve_inspector_events: false,
                banner_label: "Backend unavailable",
            }
        );
    }

    #[test]
    fn load_board_conflict_handling_sends_expected_row_version_and_operator_message() {
        let load = load_with_state(Some("posted"));
        let payload = load_board_action_payload(&load, LoadBoardOperatorAction::Withdraw);

        assert_eq!(
            payload
                .get("expected_updated_at")
                .and_then(|value| value.as_str()),
            Some(load.updated_at.as_str())
        );
        assert_eq!(
            payload.get("action").and_then(|value| value.as_str()),
            Some("Withdraw")
        );
        assert_eq!(
            load_board_action_error_message(409, LoadBoardOperatorAction::Withdraw),
            "Conflict; refresh before retrying Withdraw"
        );
        assert!(load_board_action_response_requires_refresh(409));
        assert!(!load_board_action_response_requires_refresh(422));
    }

    #[test]
    fn operator_status_copy_covers_required_load_board_language() {
        let ready = load_with_state(None);
        let mut missing = load_with_state(None);
        missing.rate = None;
        missing.equipment_requirements = None;

        let copy = vec![
            load_board_status_label(&ready).to_string(),
            load_board_status_label(&load_with_state(Some("posted"))).to_string(),
            load_board_status_label(&load_with_state(Some("queued"))).to_string(),
            rate_visibility_label(None),
            publish_readiness_issues(&missing).join(", "),
            load_board_status_label(&load_with_state(Some("failed"))).to_string(),
            load_board_next_action(&load_with_state(Some("failed"))).to_string(),
            load_board_status_label(&load_with_state(Some("booked"))).to_string(),
            load_board_status_label(&load_with_state(Some("withdrawn"))).to_string(),
            load_board_status_label(&load_with_state(Some("closed"))).to_string(),
        ]
        .join(" | ");

        for expected in [
            "Ready to post",
            "Posted",
            "Waiting for STLoads",
            "Needs rate",
            "Missing equipment",
            "Push failed",
            "Retry available",
            "Booked on STLoads",
            "Withdrawn",
            "Closed",
        ] {
            assert!(
                copy.contains(expected),
                "missing required operator copy: {expected}"
            );
        }
    }

    #[test]
    fn load_board_metrics_count_operator_states() {
        let metrics = load_board_metrics(
            vec![
                load_with_state(Some("posted")),
                load_with_state(Some("queued")),
                load_with_state(Some("failed")),
            ],
            None,
        );

        assert_eq!(metrics.len(), 6);
        assert_eq!(
            metrics
                .iter()
                .map(|metric| metric.label)
                .collect::<Vec<_>>(),
            vec![
                "Posted",
                "Queued",
                "Booked",
                "Needs Action",
                "Failed",
                "STLoads Reachable"
            ]
        );
        assert_eq!(metric_value(&metrics, "Posted"), "1");
        assert_eq!(metric_value(&metrics, "Queued"), "1");
        assert_eq!(metric_value(&metrics, "Failed"), "1");
        assert_eq!(metric_value(&metrics, "STLoads Reachable"), "Reachable");
        assert!(!metrics.iter().any(|metric| metric.label == "Sync Health"));
        assert!(!metrics.iter().any(|metric| metric.label == "Last STLoads"));
        assert!(!metrics.iter().any(|metric| metric.label == "Freshness"));
        assert!(LoadBoardView::PostingQueue.includes(&load_with_state(Some("queued"))));
        assert!(LoadBoardView::PostingQueue.includes(&load_with_state(Some("failed"))));
        assert!(LoadBoardView::SyncErrors.includes(&load_with_state(Some("failed"))));
    }

    #[test]
    fn operational_health_indicators_cover_stloads_dependency_signals() {
        let mut posted = load_with_state(Some("posted"));
        posted.updated_at = "2026-05-25T12:30:00Z".to_string();
        let mut queued = load_with_state(Some("queued"));
        queued.updated_at = "2026-05-25T12:45:00Z".to_string();
        let credential = load_with_state(Some("credential_error"));
        let failed = load_with_state(Some("failed"));
        let events = vec![
            StloadsWebhookEvent {
                id: "event-1".to_string(),
                company_name: Some("Saber Logistics".to_string()),
                load_id: "load-1".to_string(),
                load_number: "SAB-1".to_string(),
                status: "Status update".to_string(),
                result: "Processed".to_string(),
                message: "Posted".to_string(),
                remote_record_id: Some("remote-1".to_string()),
                actor_email: None,
                received_at: "2026-05-25T12:50:00Z".to_string(),
            },
            StloadsWebhookEvent {
                id: "event-2".to_string(),
                company_name: Some("Saber Logistics".to_string()),
                load_id: "load-2".to_string(),
                load_number: "SAB-2".to_string(),
                status: "Status update".to_string(),
                result: "Needs review".to_string(),
                message: "Retry available".to_string(),
                remote_record_id: None,
                actor_email: None,
                received_at: "2026-05-25T12:55:00Z".to_string(),
            },
        ];

        let indicators = load_board_operational_health_indicators(
            &[posted, queued, credential, failed],
            &events,
            None,
            None,
        );

        assert_eq!(health_value(&indicators, "STLoads API"), "Reachable");
        assert_eq!(health_value(&indicators, "Last push"), "2026-05-25 12:45");
        assert_eq!(
            health_value(&indicators, "Last webhook"),
            "2026-05-25 12:55"
        );
        assert_eq!(health_value(&indicators, "Failed events"), "3");
        assert_eq!(health_value(&indicators, "Queue depth"), "1 queued");
        assert_eq!(health_value(&indicators, "Push latency"), "10m");
        assert_eq!(health_value(&indicators, "Credentials"), "Invalid");
        assert_eq!(health_value(&indicators, "Database sync"), "Healthy");
    }

    #[test]
    fn load_board_secondary_diagnostics_live_in_sync_details_disclosure() {
        let source = include_str!("load_boards.rs");
        let styles = include_str!("../../styles.css");

        assert!(source.contains("class=\"loadboards-sync-details\""));
        assert!(source.contains("<summary class=\"loadboards-sync-details-summary\">"));
        assert!(source.contains("\"Sync details\""));
        assert!(source.contains("class=\"loadboards-sync-details-body\""));
        assert!(source.contains("aria-label=\"STLoads operational health\""));
        assert!(styles.contains(".loadboards-sync-details"));
        assert!(styles.contains(".loadboards-sync-details-summary"));
        assert!(styles.contains(".loadboards-sync-details-body"));
    }

    #[test]
    fn load_board_handoff_queue_appears_before_sync_details() {
        let source = include_str!("load_boards.rs");
        let status_index = source
            .find("class=\"loadboards-status-strip\"")
            .expect("status strip exists");
        let layout_index = source
            .find("class=move || load_board_layout_class(inspector_open.get())")
            .expect("handoff layout exists");
        let sync_details_index = source
            .find("class=\"loadboards-sync-details\"")
            .expect("sync details exists");

        assert!(
            status_index < layout_index,
            "status strip should appear before the handoff queue"
        );
        assert!(
            layout_index < sync_details_index,
            "handoff queue should appear before secondary sync diagnostics"
        );
        assert!(
            source.contains("<caption class=\"sr-only\">\"Load board handoffs table\"</caption>")
        );
    }

    #[test]
    fn load_boards_command_header_shows_route_backed_status_and_subtitle() {
        let reachable = load_board_command_header_status(None, None);
        assert_eq!(reachable.label, "STLoads reachable");
        assert_eq!(reachable.route, "GET /api/loadboard/stloads/health");
        assert_eq!(
            reachable.class_name,
            "loadboards-command-status loadboards-command-status-reachable"
        );

        let unreachable = load_board_command_header_status(None, Some("Health unavailable"));
        assert_eq!(unreachable.label, "STLoads unavailable");
        assert_eq!(unreachable.route, "GET /api/loadboard/stloads/health");
        assert_eq!(
            unreachable.class_name,
            "loadboards-command-status loadboards-command-status-risk"
        );

        let source = include_str!("load_boards.rs");
        let styles = include_str!("../../styles.css");
        for required in [
            "class=\"loadboards-command-header\"",
            "STLoads handoffs, posting status, booking changes, and sync exceptions.",
            "load_board_command_header_status(",
            "data-route=route",
            "role=\"status\"",
        ] {
            assert!(
                source.contains(required),
                "missing command header source contract {required}"
            );
        }
        for required in [
            ".loadboards-command-header",
            ".loadboards-command-title",
            ".loadboards-command-subtitle",
            ".loadboards-command-status",
            ".loadboards-command-status-reachable",
            ".loadboards-command-status-risk",
        ] {
            assert!(
                styles.contains(required),
                "missing command header style contract {required}"
            );
        }
    }

    #[test]
    fn emergency_stop_banner_uses_health_state_and_plain_operator_copy() {
        let enabled = StloadsOperationalHealthResponse {
            emergency_stop_enabled: true,
            emergency_stop_message: Some("Load board outbound actions are paused.".to_string()),
            route: "GET /api/loadboard/stloads/health".to_string(),
        };
        let banner = load_board_emergency_stop_banner(Some(&enabled)).expect("enabled banner");

        assert_eq!(banner.label, "Outbound actions paused");
        assert_eq!(banner.message, "Load board outbound actions are paused.");
        assert_eq!(banner.class_name, "loadboards-emergency-stop-banner");
        assert_eq!(banner.route, "GET /api/loadboard/stloads/health");

        let disabled = StloadsOperationalHealthResponse {
            emergency_stop_enabled: false,
            emergency_stop_message: None,
            route: "GET /api/loadboard/stloads/health".to_string(),
        };
        assert!(load_board_emergency_stop_banner(Some(&disabled)).is_none());
        assert!(load_board_emergency_stop_banner(None).is_none());

        let source = include_str!("load_boards.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        for required in [
            "StloadsOperationalHealthResponse",
            "load_board_emergency_stop_banner(",
            "loadboards-emergency-stop-banner",
            "Outbound actions paused",
            "Load board outbound actions are paused.",
            "GET /api/loadboard/stloads/health",
        ] {
            assert!(
                source.contains(required),
                "missing emergency stop banner code {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing emergency stop banner route doc {required}"
            );
        }
    }

    #[test]
    fn operational_health_marks_provider_and_database_failures_without_fake_values() {
        let indicators = load_board_operational_health_indicators(
            &[],
            &[],
            Some("Webhook events unavailable".to_string()),
            Some("Load board records unavailable".to_string()),
        );

        assert_eq!(health_value(&indicators, "STLoads API"), "Unavailable");
        assert_eq!(health_value(&indicators, "Last push"), "-");
        assert_eq!(health_value(&indicators, "Last webhook"), "-");
        assert_eq!(health_value(&indicators, "Credentials"), "Unknown");
        assert_eq!(health_value(&indicators, "Database sync"), "Unavailable");
    }

    #[test]
    fn credential_health_distinguishes_missing_invalid_expired_and_denied_states() {
        let missing = load_with_state(Some("stloads_credentials_missing"));
        let invalid = load_with_state(Some("invalid_token"));
        let expired = load_with_state(Some("credential_expired"));
        let denied = load_with_state(Some("permission_denied"));
        let valid = load_with_state(Some("posted"));

        assert_eq!(load_board_credential_health(&[missing]).label, "Missing");
        assert_eq!(load_board_credential_health(&[invalid]).label, "Invalid");
        assert_eq!(load_board_credential_health(&[expired]).label, "Expired");
        assert_eq!(
            load_board_credential_health(&[denied]).label,
            "Permission denied"
        );
        assert_eq!(load_board_credential_health(&[valid]).label, "Valid");
        assert_eq!(load_board_credential_health(&[]).label, "Unknown");

        let credential = load_board_credential_health(&[
            load_with_state(Some("posted")),
            load_with_state(Some("permission_denied")),
        ]);
        assert_eq!(credential.summary, "STLoads access denied");
        assert_eq!(credential.action, "Ask an admin to update STLoads access");
        assert_eq!(
            load_board_credential_state_label(&load_with_state(Some("auth_failed"))),
            "Invalid"
        );
    }

    #[test]
    fn queue_depth_health_warns_when_configured_thresholds_are_exceeded() {
        let normal = (0..4)
            .map(|index| {
                let mut load = load_with_state(Some("queued"));
                load.id = format!("queued-normal-{index}");
                load
            })
            .collect::<Vec<_>>();
        let warning = (0..LOAD_BOARD_QUEUE_DEPTH_WARNING_THRESHOLD)
            .map(|index| {
                let mut load = load_with_state(Some("queued"));
                load.id = format!("queued-warning-{index}");
                load
            })
            .collect::<Vec<_>>();
        let critical = (0..LOAD_BOARD_QUEUE_DEPTH_CRITICAL_THRESHOLD)
            .map(|index| {
                let mut load = load_with_state(Some("queued"));
                load.id = format!("queued-critical-{index}");
                load
            })
            .collect::<Vec<_>>();

        assert_eq!(load_board_queue_depth_health(&normal).value, "4 queued");
        assert_eq!(load_board_queue_depth_health(&normal).label, "Queue normal");
        assert_eq!(load_board_queue_depth_health(&warning).value, "10 queued");
        assert_eq!(
            load_board_queue_depth_health(&warning).label,
            "Queue building"
        );
        assert_eq!(
            load_board_queue_depth_health(&critical).label,
            "Queue critical"
        );
        assert_eq!(
            load_board_queue_depth_health(&critical).class_name,
            "loadboards-health loadboards-health-risk"
        );
    }

    #[test]
    fn latency_health_warns_when_push_or_webhook_processing_exceeds_thresholds() {
        let mut queued = load_with_state(Some("queued"));
        queued.updated_at = "2026-05-25T10:00:00Z".to_string();
        let warning_event = StloadsWebhookEvent {
            id: "event-warning".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            load_id: "load-1".to_string(),
            load_number: "SBR-1".to_string(),
            status: "Status update".to_string(),
            result: "Processed".to_string(),
            message: "Posted".to_string(),
            remote_record_id: None,
            actor_email: None,
            received_at: "2026-05-25T10:45:00Z".to_string(),
        };
        let critical_event = StloadsWebhookEvent {
            received_at: "2026-05-25T11:15:00Z".to_string(),
            ..warning_event.clone()
        };

        let warning = load_board_latency_health(&[queued.clone()], &[warning_event]);
        assert_eq!(warning.value, "45m");
        assert_eq!(warning.label, "Latency warning");
        assert_eq!(
            warning.class_name,
            "loadboards-health loadboards-health-warning"
        );

        let critical = load_board_latency_health(&[queued], &[critical_event]);
        assert_eq!(critical.value, "75m");
        assert_eq!(critical.label, "Latency critical");
        assert_eq!(
            critical.class_name,
            "loadboards-health loadboards-health-risk"
        );

        assert_eq!(load_board_latency_health(&[], &[]).value, "-");
        assert_eq!(
            load_board_latency_health(&[load_with_state(Some("queued"))], &[]).value,
            "Pending metric"
        );
    }

    #[test]
    fn freshness_health_marks_board_state_stale_after_configured_window() {
        let now = DateTime::parse_from_rfc3339("2026-05-25T12:30:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let mut fresh = load_with_state(Some("posted"));
        fresh.updated_at = "2026-05-25T12:00:00Z".to_string();
        let mut stale = load_with_state(Some("posted"));
        stale.updated_at = "2026-05-25T11:15:00Z".to_string();
        let mut critical = load_with_state(Some("posted"));
        critical.updated_at = "2026-05-25T10:00:00Z".to_string();

        assert_eq!(
            load_board_freshness_health_at(&[fresh.clone()], now).label,
            "Fresh"
        );
        assert_eq!(
            load_board_freshness_health_at(&[stale.clone()], now).label,
            "Stale"
        );
        assert_eq!(
            load_board_freshness_health_at(&[critical.clone()], now).label,
            "Refresh required"
        );
        assert_eq!(
            load_board_freshness_health_at(&[critical], now).class_name,
            "loadboards-health loadboards-health-risk"
        );
        assert_eq!(load_board_freshness_label_at(&fresh, now), "Fresh");
        assert_eq!(load_board_freshness_label_at(&stale, now), "Stale 75m");
    }

    #[test]
    fn freshness_display_rules_cover_all_load_board_ui_surfaces() {
        let rules = load_board_freshness_display_rules();
        let rule_states = rules.iter().map(|rule| rule.state).collect::<Vec<_>>();

        assert_eq!(
            rule_states,
            vec![
                LoadBoardFreshnessState::Fresh,
                LoadBoardFreshnessState::Stale,
                LoadBoardFreshnessState::Delayed,
                LoadBoardFreshnessState::OutOfSync,
                LoadBoardFreshnessState::Failed,
                LoadBoardFreshnessState::Unknown,
                LoadBoardFreshnessState::ProviderUnavailable,
            ]
        );

        for surface in [
            "overview metrics",
            "handoff rows",
            "inspector",
            "webhook events",
            "sync errors",
            "health panels",
            "exports",
        ] {
            assert!(
                rules.iter().all(|rule| rule.surfaces.contains(&surface)),
                "missing freshness display surface {surface}"
            );
        }

        let now = DateTime::parse_from_rfc3339("2026-05-25T12:30:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let mut fresh = load_with_state(Some("posted"));
        fresh.updated_at = "2026-05-25T12:10:00Z".to_string();
        let mut stale = load_with_state(Some("posted"));
        stale.updated_at = "2026-05-25T11:00:00Z".to_string();
        let mut delayed = load_with_state(Some("queued"));
        delayed.updated_at = "2026-05-25T11:00:00Z".to_string();
        let out_of_sync = load_with_state(Some("status_drift"));
        let failed = load_with_state(Some("provider_rejected"));
        let mut unknown = load_with_state(Some("posted"));
        unknown.updated_at.clear();
        let unavailable = load_with_state(Some("provider unavailable"));

        assert_eq!(
            load_board_freshness_state_at(&fresh, now),
            LoadBoardFreshnessState::Fresh
        );
        assert_eq!(
            load_board_freshness_state_at(&stale, now),
            LoadBoardFreshnessState::Stale
        );
        assert_eq!(
            load_board_freshness_state_at(&delayed, now),
            LoadBoardFreshnessState::Delayed
        );
        assert_eq!(
            load_board_freshness_state_at(&out_of_sync, now),
            LoadBoardFreshnessState::OutOfSync
        );
        assert_eq!(
            load_board_freshness_state_at(&failed, now),
            LoadBoardFreshnessState::Failed
        );
        assert_eq!(
            load_board_freshness_state_at(&unknown, now),
            LoadBoardFreshnessState::Unknown
        );
        assert_eq!(
            load_board_freshness_state_at(&unavailable, now),
            LoadBoardFreshnessState::ProviderUnavailable
        );

        assert_eq!(
            load_board_freshness_display_label_at(&delayed, now),
            "Delayed"
        );
        assert_eq!(
            load_board_row_class_at(&failed, false, now),
            "loadboards-row loadboards-freshness-failed"
        );
        assert_eq!(
            load_board_row_class_at(&stale, true, now),
            "loadboards-row loadboards-freshness-stale loadboards-row-selected"
        );
        assert_eq!(
            load_board_freshness_badge_class_at(&unavailable, now),
            "loadboards-status loadboards-freshness-provider-unavailable"
        );
        assert_eq!(
            load_board_export_freshness_label_at(&out_of_sync, now),
            "Review mismatch"
        );

        let event = StloadsWebhookEvent {
            id: "event-failed".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            load_id: "load-1".to_string(),
            load_number: "SBR-1".to_string(),
            status: "Status update".to_string(),
            result: "Failed".to_string(),
            message: "Provider rejected".to_string(),
            remote_record_id: None,
            actor_email: None,
            received_at: "2026-05-25T12:15:00Z".to_string(),
        };
        assert_eq!(
            load_board_webhook_freshness_display_label_at(&event, now),
            "Failed"
        );
        assert_eq!(
            load_board_webhook_freshness_badge_class_at(&event, now),
            "loadboards-status loadboards-freshness-failed"
        );

        let styles = include_str!("../../styles.css");
        for class_name in [
            ".loadboards-freshness-fresh",
            ".loadboards-freshness-stale",
            ".loadboards-freshness-delayed",
            ".loadboards-freshness-out-of-sync",
            ".loadboards-freshness-failed",
            ".loadboards-freshness-unknown",
            ".loadboards-freshness-provider-unavailable",
        ] {
            assert!(styles.contains(class_name), "missing CSS {class_name}");
        }

        let routes = include_str!("../../../apiroutes.md");
        assert!(routes.contains("Load Boards freshness display rules"));
        assert!(routes.contains("docs/loadboards-freshness-display-rules.md"));
    }

    #[test]
    fn load_board_degraded_state_marks_existing_rows_stale_when_stloads_is_unreachable() {
        let degraded =
            load_board_degraded_state(3, None, Some("Webhook events unavailable".to_string()))
                .expect("existing rows should stay visible in degraded state");

        assert_eq!(degraded.label, "STLoads unavailable");
        assert_eq!(degraded.message, "Showing last Saber TMS board state.");
        assert_eq!(
            degraded.table_class,
            "loadboards-table-scroll loadboards-table-stale"
        );
        assert_eq!(
            load_board_table_shell_class(3, None, Some("Webhook events unavailable".to_string())),
            "loadboards-table-scroll loadboards-table-stale"
        );
        assert_eq!(load_board_refresh_error_message(true), "Stale data");
        assert_eq!(
            load_board_refresh_error_message(false),
            "Backend unavailable"
        );
        assert!(
            load_board_degraded_state(0, None, Some("Webhook events unavailable".to_string()))
                .is_none()
        );
    }

    #[test]
    fn provider_outage_mode_defines_queued_blocked_hidden_and_read_only_actions() {
        let permissions = vec!["loads.stloads".to_string(), "loads.export".to_string()];
        let unavailable = Some("STLoads unavailable".to_string());
        let mode = load_board_provider_outage_mode(unavailable.as_deref()).expect("outage mode");

        assert_eq!(mode.label, "Provider outage mode");
        assert_eq!(mode.route, "GET /api/loadboard/stloads/health");
        assert_eq!(mode.audit_event, "loadboard_provider_outage_mode_applied");
        assert_eq!(
            mode.message,
            "STLoads is unavailable. Saber TMS is read-only except safe local queues."
        );

        let actions = LoadBoardOperatorAction::all()
            .into_iter()
            .map(|action| {
                let rule = load_board_provider_outage_action_rule(action);
                (action, rule.behavior, rule.label)
            })
            .collect::<Vec<_>>();
        assert_eq!(
            actions,
            vec![
                (
                    LoadBoardOperatorAction::Push,
                    LoadBoardOutageBehavior::Queued,
                    "Queue locally"
                ),
                (
                    LoadBoardOperatorAction::Withdraw,
                    LoadBoardOutageBehavior::Blocked,
                    "Blocked until STLoads returns"
                ),
                (
                    LoadBoardOperatorAction::Close,
                    LoadBoardOutageBehavior::Blocked,
                    "Blocked until STLoads returns"
                ),
                (
                    LoadBoardOperatorAction::Requeue,
                    LoadBoardOutageBehavior::Queued,
                    "Queue locally"
                ),
            ]
        );

        assert_eq!(
            load_board_provider_outage_surface_rule(LoadBoardOutageSurface::Rows).behavior,
            LoadBoardOutageBehavior::ReadOnly
        );
        assert_eq!(
            load_board_provider_outage_surface_rule(LoadBoardOutageSurface::Inspector).behavior,
            LoadBoardOutageBehavior::ReadOnly
        );
        assert_eq!(
            load_board_provider_outage_surface_rule(LoadBoardOutageSurface::Export).behavior,
            LoadBoardOutageBehavior::ReadOnly
        );
        assert_eq!(
            load_board_provider_outage_surface_rule(LoadBoardOutageSurface::ProviderLinks).behavior,
            LoadBoardOutageBehavior::Hidden
        );
        assert_eq!(
            load_board_provider_outage_surface_rule(LoadBoardOutageSurface::WebhookRetry).behavior,
            LoadBoardOutageBehavior::Queued
        );

        let mut ready = load_with_state(None);
        ready.status = "entered".to_string();
        let mut posted = load_with_state(Some("posted"));
        posted.status = "posted".to_string();
        let mut failed = load_with_state(Some("failed"));
        failed.status = "failed".to_string();

        assert_eq!(
            load_board_action_disabled_reason_for_provider_outage(
                LoadBoardOperatorAction::Push,
                &ready,
                &permissions,
                unavailable.as_deref(),
            ),
            "Queued until STLoads returns"
        );
        assert!(load_board_action_enabled_for_provider_outage(
            LoadBoardOperatorAction::Push,
            &ready,
            &permissions,
            unavailable.as_deref(),
        ));
        assert_eq!(
            load_board_action_disabled_reason_for_provider_outage(
                LoadBoardOperatorAction::Withdraw,
                &posted,
                &permissions,
                unavailable.as_deref(),
            ),
            "Blocked until STLoads returns"
        );
        assert!(!load_board_action_enabled_for_provider_outage(
            LoadBoardOperatorAction::Withdraw,
            &posted,
            &permissions,
            unavailable.as_deref(),
        ));
        assert_eq!(
            load_board_action_disabled_reason_for_provider_outage(
                LoadBoardOperatorAction::Requeue,
                &failed,
                &permissions,
                unavailable.as_deref(),
            ),
            "Queued until STLoads returns"
        );

        let retry_event = StloadsWebhookEvent {
            id: "event-outage".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            load_id: "load-1".to_string(),
            load_number: "SBR-1".to_string(),
            status: "Status update".to_string(),
            result: "Failed".to_string(),
            message: "Retry after checking the load".to_string(),
            remote_record_id: Some("remote-1".to_string()),
            actor_email: None,
            received_at: "2026-05-25T10:00:00Z".to_string(),
        };
        assert_eq!(
            load_board_webhook_retry_disabled_reason_for_provider_outage(
                &retry_event,
                &permissions,
                unavailable.as_deref(),
            ),
            "Queued until STLoads returns"
        );
        assert!(!load_board_remote_record_visible(unavailable.as_deref()));

        let routes = include_str!("../../../apiroutes.md");
        assert!(routes.contains("Load Boards provider outage mode"));
        assert!(routes.contains("docs/loadboards-provider-outage-mode.md"));
    }

    #[test]
    fn outage_recovery_rechecks_credentials_drains_queues_retries_safe_failures_and_reviews_unsafe_failures(
    ) {
        let permissions = vec!["loads.stloads".to_string()];
        let mut queued = load_with_state(Some("queued"));
        queued.id = "queued-load".to_string();
        queued.load_number = "SBR-Q".to_string();
        let mut failed_safe = load_with_state(Some("failed"));
        failed_safe.id = "failed-safe".to_string();
        failed_safe.load_number = "SBR-F".to_string();
        let mut unsafe_close = load_with_state(Some("failed_close"));
        unsafe_close.id = "unsafe-close".to_string();
        unsafe_close.load_number = "SBR-U".to_string();
        let retry_event = StloadsWebhookEvent {
            id: "event-retry".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            load_id: "failed-safe".to_string(),
            load_number: "SBR-F".to_string(),
            status: "Status update".to_string(),
            result: "Needs review".to_string(),
            message: "Retry after provider recovers".to_string(),
            remote_record_id: Some("remote-1".to_string()),
            actor_email: None,
            received_at: "2026-05-25T10:00:00Z".to_string(),
        };

        let plan = load_board_outage_recovery_plan(
            &[queued, failed_safe, unsafe_close],
            &[retry_event],
            &permissions,
        );

        assert_eq!(plan.route, "GET /api/loadboard/stloads/health");
        assert_eq!(
            plan.steps,
            vec![
                LoadBoardOutageRecoveryStep::RecheckCredentials,
                LoadBoardOutageRecoveryStep::DrainQueuedActions,
                LoadBoardOutageRecoveryStep::RetrySafeFailures,
                LoadBoardOutageRecoveryStep::MarkUnsafeFailuresForReview,
                LoadBoardOutageRecoveryStep::RecordAuditEvents,
            ]
        );
        assert_eq!(plan.credential_route, "GET /api/loadboard/stloads/health");
        assert_eq!(
            plan.drain_routes,
            vec!["POST /api/loadboard/stloads/requeue?load_id=queued-load"]
        );
        assert_eq!(
            plan.safe_retry_routes,
            vec!["POST /api/loadboard/stloads/errors/event-retry/retry"]
        );
        assert_eq!(
            plan.review_routes,
            vec!["POST /api/dashboard/actions/create-task?source=loadboards&load_id=unsafe-close"]
        );
        assert_eq!(
            plan.audit_events,
            vec![
                "loadboard_outage_recovery_started",
                "loadboard_outage_credentials_rechecked",
                "loadboard_outage_queue_drained",
                "loadboard_outage_safe_retry_requested",
                "loadboard_outage_unsafe_failure_marked_for_review",
                "loadboard_outage_recovery_completed",
            ]
        );
        assert_eq!(
            load_board_outage_recovery_status_label(&plan),
            "Recovery ready"
        );
        assert_eq!(
            load_board_outage_recovery_action_for_load(&load_with_state(Some("failed_close"))),
            LoadBoardOutageRecoveryAction::Review
        );

        let routes = include_str!("../../../apiroutes.md");
        assert!(routes.contains("Load Boards outage recovery behavior"));
        assert!(routes.contains("docs/loadboards-outage-recovery.md"));
    }

    #[test]
    fn load_board_readiness_uses_operator_language() {
        assert_eq!(rate_visibility_label(None), "Needs rate");
        assert_eq!(rate_visibility_label(Some("1200")), "Rate set");
        assert_eq!(readiness_label(Some("missing POD")), "Needs review");
        assert_eq!(readiness_label(Some("ready")), "Ready");
        assert_eq!(
            load_board_action_state(&load_with_state(Some("posted"))),
            "Withdraw or close"
        );
        assert_eq!(
            load_board_result_message(&load_with_state(Some("failed"))),
            "STLoads needs operator review"
        );
    }

    #[test]
    fn publish_readiness_identifies_missing_operator_requirements() {
        let mut load = load_with_state(None);
        load.customer = None;
        load.origin = None;
        load.rate = None;
        load.equipment_requirements = None;
        load.customer_contact = None;
        load.documents = Some("missing BOL".to_string());

        let issues = publish_readiness_issues(&load);

        assert!(issues.contains(&"Add customer"));
        assert!(issues.contains(&"Complete lane"));
        assert!(issues.contains(&"Rate needs authorized review"));
        assert!(issues.contains(&"Missing equipment"));
        assert!(issues.contains(&"Add contact"));
        assert!(issues.contains(&"Review documents"));
    }

    #[test]
    fn posting_readiness_covers_all_blockers_next_actions_redaction_refresh_and_audit() {
        let mut load = load_with_state(None);
        load.customer = Some("Customer rule hold".to_string());
        load.carrier = Some("Carrier compliance review".to_string());
        load.equipment_requirements = Some("Equipment incomplete".to_string());
        load.origin = Some("Facility rule hold".to_string());
        load.destination = Some("Restricted lane".to_string());
        load.rate = None;
        load.pickup_at = Some("2026-05-25T10:00:00Z".to_string());
        load.delivery_at = Some("2026-05-24T10:00:00Z".to_string());
        load.documents = Some("Missing insurance certificate".to_string());
        load.tracking = Some("Visibility restricted".to_string());
        load.stloads_state = Some("compliance blocked visibility review".to_string());

        let permissions = vec!["loads.push".to_string()];
        let blockers = load_board_posting_readiness_blockers(&load, &permissions);
        let categories = blockers
            .iter()
            .map(|blocker| blocker.category)
            .collect::<Vec<_>>();

        for required in [
            "carrier",
            "customer",
            "equipment",
            "lane",
            "rate",
            "appointment",
            "document",
            "compliance",
            "customer_rule",
            "facility_rule",
            "visibility",
        ] {
            assert!(
                categories.contains(&required),
                "missing posting readiness blocker {required}"
            );
        }

        assert!(blockers
            .iter()
            .all(|blocker| !blocker.message.contains("/api")
                && !blocker.message.contains("stloads_")
                && !blocker.next_action.trim().is_empty()));
        assert!(blockers
            .iter()
            .any(|blocker| blocker.message == "Rate needs authorized review"));
        assert!(publish_readiness_issues(&load).contains(&"Rate needs authorized review"));
        assert_eq!(
            load_board_posting_readiness_next_action(&load, &permissions),
            "Resolve carrier safety review"
        );
        assert_eq!(
            load_board_posting_readiness_refresh_route(&load),
            "/api/loadboard/loads?selected_id=load-1&limit=1"
        );
        assert_eq!(
            load_board_posting_readiness_audit_events(),
            vec![
                "loadboard_posting_readiness_checked",
                "loadboard_posting_readiness_blocked",
                "loadboard_posting_readiness_refreshed",
            ]
        );
        assert_eq!(
            load_board_push_disabled_reason(&load, &permissions),
            "Carrier needs safety review, Customer must allow public board posting, Equipment requirements are incomplete, Lane needs review, Rate needs authorized review, Appointment window needs review, Documents need review, Compliance review required, Customer rule blocks posting, Facility rule blocks posting, Visibility settings need review"
        );
        assert!(!load_board_can_push_to_stloads(&load, &permissions));
    }

    #[test]
    fn posting_readiness_rate_copy_is_permission_redacted() {
        let mut load = load_with_state(None);
        load.carrier = Some("Carrier Ready".to_string());
        load.rate = None;

        assert_eq!(
            publish_readiness_issues(&load),
            vec!["Rate needs authorized review"]
        );
        assert_eq!(
            load_board_posting_readiness_blockers(&load, &["search.admin".to_string()])[0].message,
            "Rate must be set before posting"
        );
    }

    #[test]
    fn public_board_acceptance_criteria_protects_contracts_carriers_reputation_and_operator_clarity(
    ) {
        let criteria = load_board_public_board_acceptance_criteria();

        assert_eq!(
            criteria
                .iter()
                .map(|criterion| criterion.area)
                .collect::<Vec<_>>(),
            vec![
                LoadBoardPublicBoardAcceptanceArea::CustomerContracts,
                LoadBoardPublicBoardAcceptanceArea::CarrierSafety,
                LoadBoardPublicBoardAcceptanceArea::CompanyReputation,
                LoadBoardPublicBoardAcceptanceArea::OperatorClarity,
            ]
        );
        assert!(criteria.iter().all(|criterion| criterion.required));
        assert!(criteria
            .iter()
            .all(|criterion| criterion.blocks_public_board_action));

        let mut contract_blocked = load_with_state(Some("no_public_board contract_required"));
        contract_blocked.documents = Some("ready".to_string());
        assert_eq!(
            load_board_public_board_action_decision(&contract_blocked).blocked_reasons,
            vec!["Customer contract blocks public board posting"]
        );

        let mut unsafe_carrier = load_with_state(None);
        unsafe_carrier.carrier = Some("Do not use carrier".to_string());
        assert_eq!(
            load_board_public_board_action_decision(&unsafe_carrier).blocked_reasons,
            vec!["Carrier safety review required"]
        );

        let mut reputation_risk = load_with_state(None);
        reputation_risk.pickup_at = Some("2026-05-25T10:00:00Z".to_string());
        reputation_risk.delivery_at = Some("2026-05-24T10:00:00Z".to_string());
        assert_eq!(
            load_board_public_board_action_decision(&reputation_risk).blocked_reasons,
            vec!["Appointment window needs review"]
        );

        let mut unclear = load_with_state(None);
        unclear.customer_contact = None;
        unclear.carrier_contact = None;
        unclear.documents = Some("missing BOL".to_string());
        assert_eq!(
            load_board_public_board_action_decision(&unclear).blocked_reasons,
            vec![
                "Operator needs contact clarity",
                "Operator needs document clarity",
            ]
        );

        let ready = load_with_state(None);
        let decision = load_board_public_board_action_decision(&ready);
        assert!(decision.allowed);
        assert_eq!(decision.operator_label, "Ready for public board");
        assert_eq!(
            load_board_push_disabled_reason(&ready, &["loads.stloads".to_string()]),
            "Ready"
        );
        assert_eq!(
            load_board_push_disabled_reason(&contract_blocked, &["loads.stloads".to_string()]),
            "Customer contract blocks public board posting"
        );

        let routes = include_str!("../../../apiroutes.md");
        assert!(routes.contains("Load Boards public board acceptance criteria"));
        assert!(routes.contains("docs/loadboards-public-board-acceptance-criteria.md"));
    }

    #[test]
    fn sync_error_view_uses_plain_english_reasons() {
        let rejected = load_with_state(Some("provider_rejected"));
        let credential = load_with_state(Some("credential_error"));
        let timeout = load_with_state(Some("network_timeout"));

        assert_eq!(sync_error_reason(&rejected), "STLoads rejected the handoff");
        assert_eq!(
            sync_error_reason(&credential),
            "STLoads credentials invalid"
        );
        assert_eq!(sync_error_reason(&timeout), "STLoads connection failed");
        assert_eq!(sync_error_retry_state(&credential), "Fix required first");
        assert_eq!(sync_error_resolution_state(&timeout), "Open");
    }

    #[test]
    fn webhook_events_view_uses_plain_english_event_states() {
        let event = StloadsWebhookEvent {
            id: "event-1".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            load_id: "load-1".to_string(),
            load_number: "SAB-1".to_string(),
            status: "Carrier message".to_string(),
            result: "Processed".to_string(),
            message: "Carrier replied".to_string(),
            remote_record_id: Some("remote-1".to_string()),
            actor_email: None,
            received_at: "2026-05-25T10:00:00Z".to_string(),
        };

        assert_eq!(
            load_board_webhook_status_class(&event.status),
            "loadboards-status loadboards-status-warning"
        );
        assert_eq!(load_board_webhook_retry_state(&event), "Not needed");
        assert_eq!(
            load_board_webhook_page_state(false, false, 1, None),
            "1 events"
        );
        assert_eq!(
            load_board_webhook_page_state(false, false, 75, Some(75)),
            "75 shown"
        );
    }

    #[test]
    fn webhook_events_view_marks_reviewable_failures() {
        let event = StloadsWebhookEvent {
            id: "event-2".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            load_id: "load-2".to_string(),
            load_number: "SAB-2".to_string(),
            status: "Status update".to_string(),
            result: "Needs review".to_string(),
            message: "Retry after checking the load".to_string(),
            remote_record_id: None,
            actor_email: None,
            received_at: "2026-05-25T10:00:00Z".to_string(),
        };

        assert_eq!(load_board_webhook_retry_state(&event), "Retry");
    }

    #[test]
    fn selected_inspector_derives_safe_request_response_and_related_task_route() {
        let load = load_with_state(Some("posted"));
        let events = vec![
            LoadBoardEvent {
                id: "event-1".to_string(),
                company_name: Some("Saber Logistics".to_string()),
                event_type: "stloads_push_queued".to_string(),
                category: "stloads".to_string(),
                actor_email: Some("ops@saber.test".to_string()),
                event_data: serde_json::json!({"push_status": "queued", "provider_response_body": "hidden"}),
                backend_timestamp: "2026-05-25T10:00:00Z".to_string(),
            },
            LoadBoardEvent {
                id: "event-2".to_string(),
                company_name: Some("Saber Logistics".to_string()),
                event_type: "stloads_webhook_status_received".to_string(),
                category: "stloads".to_string(),
                actor_email: None,
                event_data: serde_json::json!({"normalized_status": "booked", "remote_record_id": "remote-1", "raw_payload": "hidden"}),
                backend_timestamp: "2026-05-25T10:05:00Z".to_string(),
            },
        ];

        assert_eq!(
            load_board_related_tasks_route(&load),
            "/tasks?source=stloads&related_type=load&related=load-1"
        );
        assert_eq!(
            load_board_stloads_record_route(&events),
            "https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/?record_id=remote-1"
        );
        assert_eq!(
            load_board_last_request(&events),
            "Waiting for STLoads at 2026-05-25 10:00"
        );
        assert_eq!(
            load_board_last_response(&events),
            "Booked at 2026-05-25 10:05"
        );
    }

    #[test]
    fn technical_detail_panel_is_admin_only_and_redacts_metadata() {
        let events = vec![LoadBoardEvent {
            id: "event-1".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            event_type: "stloads_webhook_status_received".to_string(),
            category: "stloads".to_string(),
            actor_email: None,
            event_data: serde_json::json!({
                "route": "POST /api/loadboard/stloads/webhooks/status",
                "correlation_id": "corr-1",
                "remote_load_id": "stloads-123",
                "request_id": "req-1",
                "response_code": 202,
                "authorization": "Bearer secret-token"
            }),
            backend_timestamp: "2026-05-25T10:05:00Z".to_string(),
        }];

        assert!(load_board_can_view_technical_details(&vec![
            "loads.admin".to_string()
        ]));
        assert!(load_board_can_view_technical_details(&vec![
            "support.admin".to_string()
        ]));
        assert!(!load_board_can_view_technical_details(&vec![
            "loads.stloads".to_string()
        ]));

        let rows = load_board_technical_detail_rows(&events);
        assert!(rows.contains(&(
            "Route".to_string(),
            "POST /api/loadboard/stloads/webhooks/status".to_string()
        )));
        assert!(rows.contains(&("Provider".to_string(), "stloads-123".to_string())));
        assert_eq!(
            load_board_redacted_metadata_value("Bearer secret-token"),
            "[redacted]"
        );
    }

    #[test]
    fn push_to_stloads_action_requires_permission_readiness_and_unposted_state() {
        let ready = load_with_state(None);
        let posted = load_with_state(Some("posted"));
        let mut missing_rate = load_with_state(None);
        missing_rate.rate = None;

        assert!(load_board_can_push_to_stloads(
            &ready,
            &vec!["loads.stloads".to_string()]
        ));
        assert!(!load_board_can_push_to_stloads(
            &ready,
            &vec!["search.read".to_string()]
        ));
        assert!(!load_board_can_push_to_stloads(
            &posted,
            &vec!["loads.stloads".to_string()]
        ));
        assert!(!load_board_can_push_to_stloads(
            &missing_rate,
            &vec!["loads.stloads".to_string()]
        ));
        assert_eq!(
            load_board_push_disabled_reason(&posted, &vec!["loads.stloads".to_string()]),
            "Already posted"
        );
    }

    #[test]
    fn optimistic_operator_actions_update_one_row_and_restore_exact_prior_state() {
        let posted = load_with_state(Some("posted"));
        let untouched = LoadBoardLoad {
            id: "load-2".to_string(),
            load_number: "SBR-2".to_string(),
            ..load_with_state(Some("not_posted"))
        };
        let mut loads = vec![posted.clone(), untouched.clone()];

        let snapshot = load_board_apply_safe_optimistic_action(
            &mut loads,
            &posted.id,
            LoadBoardOperatorAction::Withdraw,
        )
        .expect("posted load can be optimistically withdrawn");

        assert_eq!(snapshot.load_id, posted.id);
        assert_eq!(snapshot.previous, posted);
        assert_eq!(loads[0].stloads_state.as_deref(), Some("withdrawn"));
        assert_eq!(loads[0].status, "entered");
        assert_eq!(loads[1], untouched);
        assert_eq!(
            loads
                .iter()
                .find(|load| load.id == snapshot.load_id)
                .map(load_board_status_label),
            Some("Withdrawn")
        );

        assert!(load_board_rollback_safe_optimistic_action(
            &mut loads, snapshot
        ));
        assert_eq!(loads, vec![posted, untouched]);
    }

    #[test]
    fn optimistic_rollback_policy_covers_all_failed_operator_action_paths() {
        assert!(!load_board_action_should_rollback_optimistic_failure(Some(
            200
        )));
        assert!(!load_board_action_should_rollback_optimistic_failure(Some(
            202
        )));

        for status in [400, 401, 403, 409, 422, 429, 500, 503] {
            assert!(
                load_board_action_should_rollback_optimistic_failure(Some(status)),
                "status {status} should rollback optimistic state"
            );
        }

        assert!(load_board_action_should_rollback_optimistic_failure(None));
    }

    #[test]
    fn permission_gates_cover_board_read_mutations_retries_export_and_financial_fields() {
        let mut ready = load_with_state(None);
        ready.updated_at = "2026-05-27T02:00:00Z".to_string();
        let mut posted = load_with_state(Some("posted"));
        posted.updated_at = "2026-05-27T02:00:00Z".to_string();
        let mut failed = load_with_state(Some("failed"));
        failed.updated_at = "2026-05-27T02:00:00Z".to_string();
        let now = Utc.with_ymd_and_hms(2026, 5, 27, 2, 5, 0).unwrap();
        let read_only = vec!["loads.read".to_string()];
        let push_only = vec!["loads.push".to_string()];
        let stloads = vec!["loads.stloads".to_string()];
        let finance = vec!["loads.financials".to_string()];
        let export = vec!["loads.export".to_string()];
        let admin = vec!["loads.admin".to_string()];
        let retryable_event = StloadsWebhookEvent {
            id: "event-1".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            load_id: "load-1".to_string(),
            load_number: "SBR-1".to_string(),
            status: "Status update".to_string(),
            result: "Needs review".to_string(),
            message: "Retry available".to_string(),
            remote_record_id: None,
            actor_email: None,
            received_at: "2026-05-25T10:00:00Z".to_string(),
        };

        assert!(load_board_can_read_board_state(&read_only));
        assert!(load_board_can_read_board_state(&push_only));
        assert!(load_board_can_read_board_state(&admin));
        assert!(!load_board_can_push_to_stloads(&ready, &read_only));
        assert!(load_board_can_push_to_stloads(&ready, &stloads));
        assert_eq!(
            load_board_action_disabled_reason_at(
                LoadBoardOperatorAction::Withdraw,
                &posted,
                &stloads,
                now,
            ),
            "Ready"
        );
        assert_eq!(
            load_board_action_disabled_reason_at(
                LoadBoardOperatorAction::Close,
                &posted,
                &stloads,
                now,
            ),
            "Ready"
        );
        assert_eq!(
            load_board_action_disabled_reason_at(
                LoadBoardOperatorAction::Requeue,
                &failed,
                &stloads,
                now,
            ),
            "Ready"
        );
        assert!(!load_board_webhook_event_retry_allowed(
            &retryable_event,
            &read_only
        ));
        assert!(load_board_webhook_event_retry_allowed(
            &retryable_event,
            &stloads
        ));
        assert!(!load_board_has_export_permission(&read_only));
        assert!(load_board_has_export_permission(&export));
        assert_eq!(
            rate_visibility_label_for_permissions(Some("1800"), &read_only),
            "Restricted"
        );
        assert_eq!(
            rate_visibility_label_for_permissions(Some("1800"), &finance),
            "Rate set"
        );
        assert_eq!(
            margin_visibility_label_for_permissions(Some("240"), &read_only),
            "Restricted"
        );
        assert_eq!(
            margin_visibility_label_for_permissions(Some("240"), &finance),
            "Ready"
        );
    }

    #[test]
    fn permission_gate_regression_covers_financial_technical_mutations_and_export() {
        let mut ready = load_with_state(None);
        ready.updated_at = "2026-05-27T02:00:00Z".to_string();
        let mut posted = load_with_state(Some("posted"));
        posted.updated_at = "2026-05-27T02:00:00Z".to_string();
        let mut failed = load_with_state(Some("failed"));
        failed.updated_at = "2026-05-27T02:00:00Z".to_string();

        let read_only = vec!["loads.read".to_string()];
        let finance = vec!["loads.financials".to_string()];
        let support = vec!["support.loadboards".to_string()];
        let export = vec!["loads.export".to_string()];
        let admin = vec!["loads.admin".to_string()];
        let push_only = vec!["loads.push".to_string()];
        let withdraw_only = vec!["loads.withdraw".to_string()];
        let close_only = vec!["loads.close".to_string()];
        let retry_only = vec!["loads.retry".to_string()];

        assert_eq!(
            rate_visibility_label_for_permissions(Some("1800"), &read_only),
            "Restricted"
        );
        assert_eq!(
            margin_visibility_label_for_permissions(Some("240"), &read_only),
            "Restricted"
        );
        assert_eq!(
            financial_text_visibility_label_for_permissions("Posted rate $1,800", &read_only),
            "Financial detail restricted"
        );
        assert_eq!(
            rate_visibility_label_for_permissions(Some("1800"), &finance),
            "Rate set"
        );
        assert_eq!(
            margin_visibility_label_for_permissions(Some("240"), &admin),
            "Ready"
        );

        assert!(!load_board_can_view_technical_details(&read_only));
        assert!(!load_board_can_view_technical_details(&finance));
        assert!(load_board_can_view_technical_details(&support));
        assert!(load_board_can_view_technical_details(&admin));

        assert_eq!(
            load_board_action_disabled_reason_at(
                LoadBoardOperatorAction::Push,
                &ready,
                &read_only,
                Utc.with_ymd_and_hms(2026, 5, 27, 2, 5, 0).unwrap(),
            ),
            "Not permitted"
        );
        assert_eq!(
            load_board_action_disabled_reason_at(
                LoadBoardOperatorAction::Push,
                &ready,
                &push_only,
                Utc.with_ymd_and_hms(2026, 5, 27, 2, 5, 0).unwrap(),
            ),
            "Ready"
        );
        assert_eq!(
            load_board_action_disabled_reason_at(
                LoadBoardOperatorAction::Withdraw,
                &posted,
                &withdraw_only,
                Utc.with_ymd_and_hms(2026, 5, 27, 2, 5, 0).unwrap(),
            ),
            "Ready"
        );
        assert_eq!(
            load_board_action_disabled_reason_at(
                LoadBoardOperatorAction::Close,
                &posted,
                &close_only,
                Utc.with_ymd_and_hms(2026, 5, 27, 2, 5, 0).unwrap(),
            ),
            "Ready"
        );
        assert_eq!(
            load_board_action_disabled_reason_at(
                LoadBoardOperatorAction::Requeue,
                &failed,
                &retry_only,
                Utc.with_ymd_and_hms(2026, 5, 27, 2, 5, 0).unwrap(),
            ),
            "Ready"
        );
        assert_eq!(
            load_board_action_disabled_reason_at(
                LoadBoardOperatorAction::Close,
                &posted,
                &push_only,
                Utc.with_ymd_and_hms(2026, 5, 27, 2, 5, 0).unwrap(),
            ),
            "Not permitted"
        );

        let rows = vec![ready.clone()];
        let denied_export = load_board_bulk_export(
            &rows,
            &LoadBoardFilters::default(),
            LoadBoardView::All,
            &read_only,
            false,
        );
        assert!(!denied_export.enabled);
        assert_eq!(denied_export.reason, "Not permitted");

        let loading_export = load_board_bulk_export(
            &rows,
            &LoadBoardFilters::default(),
            LoadBoardView::All,
            &export,
            true,
        );
        assert!(!loading_export.enabled);
        assert_eq!(loading_export.reason, "Loading");

        let allowed_export = load_board_bulk_export(
            &rows,
            &LoadBoardFilters::default(),
            LoadBoardView::All,
            &export,
            false,
        );
        assert!(allowed_export.enabled);
        assert_eq!(allowed_export.reason, "Ready");
        assert!(allowed_export.url.starts_with(LOAD_BOARD_EXPORT_ROUTE));
    }

    #[test]
    fn financial_message_text_is_restricted_without_financial_permission() {
        let read_only = vec!["loads.read".to_string()];
        let finance = vec!["loads.financials".to_string()];

        assert_eq!(
            financial_text_visibility_label_for_permissions(
                "Carrier offered rate $1,850 with margin 12%",
                &read_only
            ),
            "Financial detail restricted"
        );
        assert_eq!(
            financial_text_visibility_label_for_permissions(
                "Carrier offered rate $1,850 with margin 12%",
                &finance
            ),
            "Carrier offered rate $1,850 with margin 12%"
        );
        assert_eq!(
            financial_text_visibility_label_for_permissions("Carrier message received", &read_only),
            "Carrier message received"
        );
    }

    #[test]
    fn company_scope_filters_rows_events_actions_and_export_inputs() {
        let mut own_load = load_with_state(None);
        own_load.id = "own-load".to_string();
        own_load.company_name = Some("Saber Logistics".to_string());
        let mut other_load = load_with_state(None);
        other_load.id = "other-load".to_string();
        other_load.company_name = Some("Other Company".to_string());
        let legacy_load = LoadBoardLoad {
            id: "legacy-load".to_string(),
            company_name: None,
            ..load_with_state(Some("posted"))
        };

        let scoped_loads = load_board_filter_loads_for_company(
            vec![own_load.clone(), other_load.clone(), legacy_load.clone()],
            Some(" saber logistics "),
        );

        assert_eq!(
            scoped_loads
                .iter()
                .map(|load| load.id.as_str())
                .collect::<Vec<_>>(),
            vec!["own-load", "legacy-load"]
        );
        let queue_review = load_board_bulk_queue_review(
            &scoped_loads,
            &["other-load".to_string(), "own-load".to_string()],
            &["loads.stloads".to_string()],
        );
        assert_eq!(
            queue_review
                .queueable
                .iter()
                .map(|load| load.id.as_str())
                .collect::<Vec<_>>(),
            vec!["own-load"]
        );
        assert!(!load_board_bulk_export(
            &scoped_loads,
            &LoadBoardFilters::default(),
            LoadBoardView::All,
            &["loads.export".to_string()],
            false,
        )
        .url
        .contains("other-load"));

        let own_event = StloadsWebhookEvent {
            id: "own-event".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            load_id: "own-load".to_string(),
            load_number: "SBR-1".to_string(),
            status: "Status update".to_string(),
            result: "Needs review".to_string(),
            message: "Retry available".to_string(),
            remote_record_id: None,
            actor_email: None,
            received_at: "2026-05-25T10:00:00Z".to_string(),
        };
        let other_event = StloadsWebhookEvent {
            id: "other-event".to_string(),
            company_name: Some("Other Company".to_string()),
            ..own_event.clone()
        };
        assert_eq!(
            load_board_filter_webhook_events_for_company(
                vec![own_event.clone(), other_event],
                Some("Saber Logistics"),
            ),
            vec![own_event]
        );

        let own_timeline_event = LoadBoardEvent {
            id: "own-timeline".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            event_type: "stloads_push_queued".to_string(),
            category: "stloads".to_string(),
            actor_email: None,
            event_data: serde_json::json!({"push_status": "queued"}),
            backend_timestamp: "2026-05-25T10:00:00Z".to_string(),
        };
        let other_timeline_event = LoadBoardEvent {
            id: "other-timeline".to_string(),
            company_name: Some("Other Company".to_string()),
            ..own_timeline_event.clone()
        };
        assert_eq!(
            load_board_filter_events_for_company(
                vec![own_timeline_event.clone(), other_timeline_event],
                Some("Saber Logistics"),
            ),
            vec![own_timeline_event]
        );
    }

    #[test]
    fn bulk_queue_review_validates_selected_publishable_loads_and_counts_skips() {
        let ready = load_with_state(None);
        let posted = load_with_state(Some("posted"));
        let mut missing_rate = load_with_state(None);
        missing_rate.id = "load-missing-rate".to_string();
        missing_rate.rate = None;

        let review = load_board_bulk_queue_review(
            &[ready.clone(), posted, missing_rate],
            &[
                ready.id.clone(),
                "load-posted".to_string(),
                "load-missing-rate".to_string(),
                "missing".to_string(),
            ],
            &["loads.stloads".to_string()],
        );

        assert_eq!(review.selected, 4);
        assert_eq!(review.queueable.len(), 1);
        assert_eq!(review.queueable[0].id, ready.id);
        assert_eq!(review.skipped, 3);
        assert_eq!(
            load_board_bulk_queue_result_message(1, 1, 3),
            "Partial failure; Queued 1 for STLoads; 1 failed; 3 skipped"
        );
    }

    #[test]
    fn bulk_queue_uses_existing_push_route_with_idempotency_and_audit_note() {
        let load = load_with_state(None);

        assert_eq!(
            load_board_bulk_queue_route(&load),
            format!("/api/loadboard/stloads/push?load_id={}", load.id)
        );
        assert_eq!(
            load_board_bulk_queue_idempotency_key_with_timestamp(&load, 2, 9),
            format!("loadboard-bulk-queue:{}:2:9", load.id)
        );
        assert_eq!(
            load_board_bulk_queue_audit_note(&load),
            format!("bulk queue from load boards for {}", load.load_number)
        );
    }

    #[test]
    fn bulk_withdraw_review_validates_selected_eligible_loads_and_counts_skips() {
        let queued = load_with_state(Some("queued"));
        let posted = load_with_state(Some("posted"));
        let ready = load_with_state(None);
        let booked = load_with_state(Some("booked"));

        let review = load_board_bulk_withdraw_review(
            &[queued.clone(), posted.clone(), ready, booked],
            &[
                queued.id.clone(),
                posted.id.clone(),
                "load-ready".to_string(),
                "missing".to_string(),
            ],
            &["loads.stloads".to_string()],
        );

        assert_eq!(review.selected, 4);
        assert_eq!(review.withdrawable.len(), 2);
        assert_eq!(
            review
                .withdrawable
                .iter()
                .map(|load| load.id.as_str())
                .collect::<Vec<_>>(),
            vec![queued.id.as_str(), posted.id.as_str()]
        );
        assert_eq!(review.skipped, 2);
        assert_eq!(
            load_board_bulk_withdraw_result_message(2, 1, 2),
            "Partial failure; Withdrew 2 from STLoads; 1 failed; 2 skipped"
        );
    }

    #[test]
    fn bulk_withdraw_uses_existing_withdraw_route_idempotency_and_confirmation_copy() {
        let load = load_with_state(Some("posted"));

        assert_eq!(
            load_board_bulk_withdraw_route(&load),
            format!("/api/loadboard/stloads/withdraw?load_id={}", load.id)
        );
        assert_eq!(
            load_board_bulk_withdraw_idempotency_key_with_timestamp(&load, 3, 11),
            format!("loadboard-bulk-withdraw:{}:3:11", load.id)
        );
        assert_eq!(
            load_board_bulk_withdraw_audit_note(&load),
            format!("bulk withdraw from load boards for {}", load.load_number)
        );
        assert_eq!(
            load_board_bulk_withdraw_confirmation_message(2, 1),
            "Withdraw 2 selected loads from STLoads? 1 selected loads will be skipped."
        );
    }

    #[test]
    fn bulk_export_url_uses_current_filtered_rows_permissions_and_row_cap() {
        let mut first = load_with_state(Some("posted"));
        first.id = "load-1".to_string();
        let mut second = load_with_state(Some("queued"));
        second.id = "load-2".to_string();

        let filters = LoadBoardFilters {
            search: "SBR".to_string(),
            board_status: "Posted".to_string(),
            customer: "Acme".to_string(),
            lane: "Dallas".to_string(),
            equipment: "Reefer".to_string(),
            posted_by: "ops@saber.test".to_string(),
            failure_type: "timeout".to_string(),
            date_from: "2026-05-01".to_string(),
            date_to: "2026-05-26".to_string(),
            sort: "updated_desc".to_string(),
            flags: LoadBoardFilterFlags {
                needs_action: true,
                booked: false,
                not_synced: true,
                rate_missing: false,
                documents_missing: true,
            },
        };

        let export = load_board_bulk_export(
            &[first.clone(), second.clone()],
            &filters,
            LoadBoardView::Posted,
            &["loads.export".to_string()],
            false,
        );

        assert!(export.enabled);
        assert_eq!(export.row_count, 2);
        assert_eq!(export.capped_count, 2);
        assert!(export.url.starts_with("/api/loadboard/loads/export?"));
        assert!(export.url.contains("archive_scope=all"));
        assert!(export.url.contains("selected_ids=load-1%2Cload-2"));
        assert!(export.url.contains("q=SBR"));
        assert!(export.url.contains("status=Posted"));
        assert!(export.url.contains("customer=Acme"));
        assert!(export.url.contains("stloads_state=posted"));
        assert!(export.url.contains("sort=updated_desc"));
        assert!(!export.url.contains("equipment=Reefer"));
        assert_eq!(
            load_board_bulk_export_summary(&export),
            "Export 2 filtered records"
        );

        let denied = load_board_bulk_export(&[first], &filters, LoadBoardView::Posted, &[], false);
        assert!(!denied.enabled);
        assert_eq!(denied.reason, "Not permitted");
    }

    #[test]
    fn bulk_export_limits_selected_ids_and_reports_capped_rows() {
        let rows = (0..105)
            .map(|index| {
                let mut load = load_with_state(Some("posted"));
                load.id = format!("load-{index}");
                load
            })
            .collect::<Vec<_>>();

        let export = load_board_bulk_export(
            &rows,
            &LoadBoardFilters::default(),
            LoadBoardView::All,
            &["search.export".to_string()],
            false,
        );

        assert!(export.enabled);
        assert_eq!(export.row_count, 105);
        assert_eq!(export.capped_count, LOAD_BOARD_BULK_EXPORT_MAX_ROWS);
        assert!(export.url.contains("selected_ids=load-0%2Cload-1"));
        assert!(!export.url.contains("load-100"));
        assert_eq!(
            load_board_bulk_export_summary(&export),
            "Export first 100 of 105 filtered records"
        );
    }

    #[test]
    fn lifecycle_actions_match_board_state() {
        let permissions = vec!["loads.stloads".to_string()];

        assert!(load_board_action_enabled(
            LoadBoardOperatorAction::Withdraw,
            &load_with_state(Some("posted")),
            &permissions
        ));
        assert!(load_board_action_enabled(
            LoadBoardOperatorAction::Close,
            &load_with_state(Some("booked")),
            &permissions
        ));
        assert!(load_board_action_enabled(
            LoadBoardOperatorAction::Requeue,
            &load_with_state(Some("failed")),
            &permissions
        ));
        assert!(!load_board_action_enabled(
            LoadBoardOperatorAction::Withdraw,
            &load_with_state(None),
            &permissions
        ));
    }

    #[test]
    fn posting_lifecycle_validates_states_transitions_stale_provider_retry_permissions_and_audit() {
        assert_eq!(
            load_board_posting_lifecycle_states(),
            vec![
                "draft",
                "queued",
                "posted",
                "refreshed",
                "booked",
                "failed",
                "withdrawn",
                "expired",
                "closed",
                "canceled",
            ]
        );

        for (from, action, to) in [
            ("draft", "queue", "queued"),
            ("queued", "provider_posted", "posted"),
            ("posted", "refresh", "refreshed"),
            ("refreshed", "provider_posted", "posted"),
            ("posted", "provider_booked", "booked"),
            ("queued", "provider_failed", "failed"),
            ("queued", "withdraw", "withdrawn"),
            ("posted", "withdraw", "withdrawn"),
            ("queued", "expire", "expired"),
            ("posted", "close", "closed"),
            ("queued", "cancel", "canceled"),
            ("failed", "retry", "queued"),
            ("withdrawn", "retry", "queued"),
            ("expired", "retry", "queued"),
            ("canceled", "retry", "queued"),
        ] {
            assert_eq!(
                load_board_posting_lifecycle_next_state(from, action),
                Some(to),
                "missing lifecycle transition {from} + {action}"
            );
        }

        assert_eq!(
            load_board_posting_lifecycle_next_state("closed", "retry"),
            None
        );
        assert_eq!(
            load_board_posting_lifecycle_next_state("draft", "withdraw"),
            None
        );
        assert_eq!(
            load_board_posting_lifecycle_denial_reason("posted", "withdraw", &[], false, false),
            "Not permitted"
        );
        assert_eq!(
            load_board_posting_lifecycle_denial_reason(
                "posted",
                "withdraw",
                &["loads.withdraw".to_string()],
                true,
                false
            ),
            "Stale state"
        );
        assert_eq!(
            load_board_posting_lifecycle_denial_reason(
                "queued",
                "provider_posted",
                &["loads.admin".to_string()],
                false,
                true
            ),
            "Provider failure"
        );
        assert_eq!(
            load_board_posting_lifecycle_denial_reason(
                "closed",
                "retry",
                &["loads.retry".to_string()],
                false,
                false
            ),
            "Invalid transition"
        );
        assert_eq!(
            load_board_safe_optimistic_state(
                &load_with_state(Some("draft")),
                LoadBoardOperatorAction::Push
            ),
            Some("queued")
        );
        assert_eq!(
            load_board_safe_optimistic_state(
                &load_with_state(Some("expired")),
                LoadBoardOperatorAction::Requeue
            ),
            Some("queued")
        );

        let evidence = load_board_posting_lifecycle_mutation_evidence("withdraw", "load-1");
        assert_eq!(
            evidence.route,
            "/api/loadboard/stloads/withdraw?load_id=load-1"
        );
        assert_eq!(
            evidence.audit_event,
            "loadboard_posting_lifecycle_withdrawn"
        );
        assert_eq!(
            evidence.idempotency_key,
            "loadboard-lifecycle-withdraw-load-1"
        );
        assert_eq!(
            load_board_posting_lifecycle_audit_fields(),
            vec![
                "actor",
                "company",
                "source load",
                "provider record",
                "reason",
                "timestamp",
                "idempotency key",
                "audit event",
            ]
        );
    }

    #[test]
    fn duplicate_posting_prevention_blocks_bulk_duplicates_and_allows_explicit_repost() {
        let active = LoadBoardDuplicatePostingCandidate {
            load_id: "load-1".to_string(),
            lane: "Dallas TX > Tulsa OK".to_string(),
            customer_rule: "public-board-standard".to_string(),
            provider_state: "posted".to_string(),
            visibility_profile: "public-rate-visible".to_string(),
            approved_repost: false,
            idempotency_key: "idem-1".to_string(),
        };
        let duplicate = LoadBoardDuplicatePostingCandidate {
            load_id: "load-1".to_string(),
            lane: "dallas, tx>tulsa, ok".to_string(),
            customer_rule: "Public Board Standard".to_string(),
            provider_state: "queued".to_string(),
            visibility_profile: "Public Rate Visible".to_string(),
            approved_repost: false,
            idempotency_key: "idem-2".to_string(),
        };
        let approved_repost = LoadBoardDuplicatePostingCandidate {
            approved_repost: true,
            idempotency_key: "idem-3".to_string(),
            ..duplicate.clone()
        };

        assert_eq!(
            load_board_duplicate_posting_key(&active),
            "load-1|dallas-tx-tulsa-ok|public-board-standard|active|public-rate-visible"
        );
        assert_eq!(
            load_board_duplicate_posting_decision(&duplicate, &[active.clone()]),
            LoadBoardDuplicatePostingDecision {
                allowed: false,
                reason: "Duplicate active posting",
                audit_event: "loadboard_duplicate_posting_blocked",
                idempotency_key: "idem-2".to_string(),
            }
        );
        assert_eq!(
            load_board_duplicate_posting_decision(&approved_repost, &[active.clone()]).audit_event,
            "loadboard_duplicate_posting_allowed_repost"
        );

        let review =
            load_board_bulk_duplicate_posting_review(&[active.clone(), duplicate, approved_repost]);
        assert_eq!(review.checked, 3);
        assert_eq!(review.blocked, 1);
        assert_eq!(review.allowed, 2);
        assert_eq!(
            load_board_duplicate_posting_checkpoints(),
            vec!["create", "retry", "refresh", "bulk posting"]
        );
        assert_eq!(
            load_board_duplicate_posting_audit_events(),
            vec![
                "loadboard_duplicate_posting_checked",
                "loadboard_duplicate_posting_blocked",
                "loadboard_duplicate_posting_allowed_repost",
                "loadboard_duplicate_posting_idempotency_replay",
            ]
        );
    }

    #[test]
    fn follow_up_task_action_targets_dashboard_create_route() {
        let mut load = load_with_state(Some("failed"));
        load.id = "00000000-0000-0000-0000-000000000201".to_string();

        let action = load_board_follow_up_task_action(&load, &[]);

        assert_eq!(action.route, "/api/dashboard/actions/create-task");
        assert_eq!(action.csrf_header, ("x-sabertms-csrf", "dashboard.v1"));
        assert_eq!(action.idempotency_header.0, "idempotency-key");
        assert_eq!(action.payload.source_record_kind, "load");
        assert_eq!(
            action.payload.source_record_id,
            "00000000-0000-0000-0000-000000000201"
        );
        assert_eq!(
            action.payload.title,
            "Follow up SBR-1: STLoads sync needs review"
        );
    }

    #[test]
    fn follow_up_task_reason_covers_carrier_response_missing_data_and_unresolved_sync() {
        let carrier_event = StloadsWebhookEvent {
            id: "event-1".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            load_id: "00000000-0000-0000-0000-000000000202".to_string(),
            load_number: "SBR-2".to_string(),
            status: "Carrier message".to_string(),
            result: "Processed".to_string(),
            message: "Carrier replied with a question".to_string(),
            remote_record_id: None,
            actor_email: None,
            received_at: "2026-05-25T10:00:00Z".to_string(),
        };
        let missing_data = LoadBoardLoad {
            rate: None,
            equipment_requirements: None,
            ..load_with_state(None)
        };
        let unresolved_sync = load_with_state(Some("retry_requested"));

        assert_eq!(
            load_board_follow_up_reason_for_event(&carrier_event),
            "Carrier response needs review"
        );
        assert_eq!(
            load_board_follow_up_reason_for_load(&missing_data, &[]),
            "Missing load board data"
        );
        assert_eq!(
            load_board_follow_up_reason_for_load(&unresolved_sync, &[]),
            "Unresolved STLoads sync"
        );
    }

    #[test]
    fn carrier_response_workflow_covers_actions_conversion_permissions_stale_notifications_and_audit(
    ) {
        let response = LoadBoardCarrierResponseWorkflowRecord {
            response_id: "response-1".to_string(),
            load_id: "load-1".to_string(),
            carrier_id: "carrier-1".to_string(),
            contact_id: "contact-1".to_string(),
            rate_id: "rate-1".to_string(),
            lane_id: "lane-1".to_string(),
            document_ids: vec!["doc-1".to_string()],
            task_ids: vec!["task-1".to_string()],
            audit_event_ids: vec!["audit-1".to_string()],
            state: "new_offer".to_string(),
            row_version: 7,
        };
        let permissions = vec!["loads.stloads".to_string(), "tasks.create".to_string()];

        assert_eq!(
            load_board_carrier_response_actions(),
            vec![
                "view",
                "accept",
                "reject",
                "counter",
                "ask question",
                "expire",
                "assign owner",
                "convert to load work",
            ]
        );
        assert_eq!(
            load_board_carrier_response_links(&response),
            vec![
                ("load", "load-1"),
                ("carrier", "carrier-1"),
                ("contact", "contact-1"),
                ("rate", "rate-1"),
                ("lane", "lane-1"),
                ("document", "doc-1"),
                ("task", "task-1"),
                ("audit", "audit-1"),
            ]
        );
        assert_eq!(
            load_board_carrier_response_decision(
                &response,
                LoadBoardCarrierResponseAction::Accept,
                &permissions,
                7,
            )
            .route,
            "POST /api/loadboard/stloads/carrier-responses/:id/accept"
        );
        assert_eq!(
            load_board_carrier_response_decision(
                &response,
                LoadBoardCarrierResponseAction::ConvertToLoadWork,
                &permissions,
                7,
            )
            .route,
            "POST /api/loadboard/stloads/carrier-responses/:id/convert-load-work"
        );
        assert_eq!(
            load_board_carrier_response_decision(
                &response,
                LoadBoardCarrierResponseAction::Accept,
                &[],
                7,
            )
            .disabled_reason,
            Some("Not permitted")
        );
        assert_eq!(
            load_board_carrier_response_decision(
                &response,
                LoadBoardCarrierResponseAction::Reject,
                &permissions,
                6,
            )
            .disabled_reason,
            Some("Stale response")
        );
        assert_eq!(
            load_board_carrier_response_notification_events(),
            vec![
                "loadboard_carrier_response_received",
                "loadboard_carrier_response_action_required",
                "loadboard_carrier_response_converted_to_load_work",
            ]
        );
        assert_eq!(
            load_board_carrier_response_audit_events(),
            vec![
                "loadboard_carrier_response_viewed",
                "loadboard_carrier_response_accepted",
                "loadboard_carrier_response_rejected",
                "loadboard_carrier_response_countered",
                "loadboard_carrier_response_question_asked",
                "loadboard_carrier_response_expired",
                "loadboard_carrier_response_owner_assigned",
                "loadboard_carrier_response_converted",
            ]
        );
    }

    #[test]
    fn follow_up_task_reason_covers_stloads_reconciliation_task_types() {
        let mut missing_remote = load_with_state(Some("stloads_record_missing"));
        missing_remote.status = "covered".to_string();

        let missing_local = StloadsWebhookEvent {
            id: "event-missing-local".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            load_id: "remote-only".to_string(),
            load_number: "SBR-remote".to_string(),
            status: "STLoads status update".to_string(),
            result: "Needs review".to_string(),
            message: "Missing Saber load for STLoads record".to_string(),
            remote_record_id: Some("stloads-remote-1".to_string()),
            actor_email: None,
            received_at: "2026-05-25T10:00:00Z".to_string(),
        };

        let duplicate_remote = LoadBoardEvent {
            id: "event-duplicate".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            event_type: "load_reconciliation_failed".to_string(),
            category: "stloads".to_string(),
            actor_email: None,
            event_data: serde_json::json!({
                "code": "duplicate_remote_record",
                "message": "Duplicate STLoads record found"
            }),
            backend_timestamp: "2026-05-25T10:00:00Z".to_string(),
        };

        let status_drift = LoadBoardEvent {
            id: "event-status-drift".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            event_type: "load_reconciliation_failed".to_string(),
            category: "stloads".to_string(),
            actor_email: None,
            event_data: serde_json::json!({
                "code": "stloads_state_mismatch",
                "message": "Saber load board state differs from the latest STLoads state"
            }),
            backend_timestamp: "2026-05-25T10:00:00Z".to_string(),
        };

        let failed_close = StloadsWebhookEvent {
            id: "event-failed-close".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            load_id: "load-1".to_string(),
            load_number: "SBR-1".to_string(),
            status: "Close failed".to_string(),
            result: "Failed".to_string(),
            message: "Failed close request from Saber TMS".to_string(),
            remote_record_id: Some("stloads-1".to_string()),
            actor_email: None,
            received_at: "2026-05-25T10:00:00Z".to_string(),
        };

        assert_eq!(
            load_board_follow_up_reason_for_load(&missing_remote, &[]),
            "STLoads record missing"
        );
        assert_eq!(
            load_board_follow_up_reason_for_event(&missing_local),
            "Saber load missing"
        );
        assert_eq!(
            load_board_follow_up_reason_for_load(
                &load_with_state(Some("posted")),
                &[duplicate_remote]
            ),
            "Duplicate STLoads record"
        );
        assert_eq!(
            load_board_follow_up_reason_for_load(&load_with_state(Some("posted")), &[status_drift]),
            "Saber and STLoads status differ"
        );
        assert_eq!(
            load_board_follow_up_reason_for_event(&failed_close),
            "Close or withdraw failed"
        );
    }

    #[test]
    fn advanced_filters_match_status_customer_lane_equipment_owner_failure_and_dates() {
        let mut posted = load_with_state(Some("posted"));
        posted.customer = Some("Acme Foods".to_string());
        posted.origin = Some("Dallas, TX".to_string());
        posted.destination = Some("Atlanta, GA".to_string());
        posted.equipment_requirements = Some("Dry van".to_string());
        posted.owner = Some("pat@saber.test".to_string());
        posted.updated_at = "2026-05-25T12:00:00Z".to_string();

        let mut failed = load_with_state(Some("credential_error"));
        failed.customer = Some("Northwind".to_string());
        failed.origin = Some("Austin, TX".to_string());
        failed.destination = Some("Miami, FL".to_string());
        failed.equipment_requirements = Some("Reefer".to_string());
        failed.owner = Some("ops@saber.test".to_string());
        failed.updated_at = "2026-05-24T09:00:00Z".to_string();

        let filters = LoadBoardFilters {
            search: "".to_string(),
            board_status: "Posted".to_string(),
            customer: "acme".to_string(),
            lane: "atlanta".to_string(),
            equipment: "dry".to_string(),
            posted_by: "pat@".to_string(),
            failure_type: "".to_string(),
            date_from: "2026-05-25".to_string(),
            date_to: "2026-05-25".to_string(),
            sort: "".to_string(),
            flags: LoadBoardFilterFlags::default(),
        };

        let filtered = load_board_apply_filters(vec![posted.clone(), failed.clone()], &filters);
        assert_eq!(filtered, vec![posted]);

        let failure_filters = LoadBoardFilters {
            failure_type: "credential".to_string(),
            ..LoadBoardFilters::default()
        };
        assert_eq!(
            load_board_apply_filters(vec![failed.clone()], &failure_filters),
            vec![failed]
        );
    }

    #[test]
    fn advanced_filter_flags_cover_needs_action_booked_not_synced_rate_and_documents() {
        let booked = load_with_state(Some("booked"));
        let not_synced = load_with_state(None);
        let mut missing_rate = load_with_state(None);
        missing_rate.rate = None;
        let mut missing_documents = load_with_state(None);
        missing_documents.documents = None;

        assert!(load_board_matches_filters(
            &booked,
            &LoadBoardFilters {
                flags: LoadBoardFilterFlags {
                    booked: true,
                    ..LoadBoardFilterFlags::default()
                },
                ..LoadBoardFilters::default()
            }
        ));
        assert!(load_board_matches_filters(
            &not_synced,
            &LoadBoardFilters {
                flags: LoadBoardFilterFlags {
                    not_synced: true,
                    ..LoadBoardFilterFlags::default()
                },
                ..LoadBoardFilters::default()
            }
        ));
        assert!(load_board_matches_filters(
            &missing_rate,
            &LoadBoardFilters {
                flags: LoadBoardFilterFlags {
                    rate_missing: true,
                    needs_action: true,
                    ..LoadBoardFilterFlags::default()
                },
                ..LoadBoardFilters::default()
            }
        ));
        assert!(load_board_matches_filters(
            &missing_documents,
            &LoadBoardFilters {
                flags: LoadBoardFilterFlags {
                    documents_missing: true,
                    ..LoadBoardFilterFlags::default()
                },
                ..LoadBoardFilters::default()
            }
        ));
    }

    #[test]
    fn saved_views_cover_required_load_board_workflows() {
        let views = builtin_load_board_saved_views();
        let labels = views.iter().map(|view| view.label).collect::<Vec<_>>();

        assert_eq!(
            labels,
            vec![
                "All Handoffs",
                "Needs Action",
                "Reconciliation",
                "Failed Sync",
                "Queued",
                "Posted",
                "Booked",
                "Failed",
                "Withdrawn",
                "Closed",
                "Webhook Issues",
            ]
        );

        assert_eq!(
            load_board_saved_view_by_id("reconciliation").view,
            LoadBoardView::Reconciliation
        );
        assert_eq!(
            load_board_saved_view_by_id("failed-sync").view,
            LoadBoardView::SyncErrors
        );
        assert_eq!(
            load_board_saved_view_by_id("webhook-issues").view,
            LoadBoardView::WebhookEvents
        );
    }

    #[test]
    fn load_boards_primary_queue_row_uses_five_operator_tabs() {
        let primary = load_board_primary_queue_views();
        let labels = primary.iter().map(|view| view.label).collect::<Vec<_>>();

        assert_eq!(
            labels,
            vec![
                "All Handoffs",
                "Needs Action",
                "Failed Sync",
                "Queued",
                "Posted"
            ]
        );
        assert_eq!(
            primary.iter().map(|view| view.view).collect::<Vec<_>>(),
            vec![
                LoadBoardView::All,
                LoadBoardView::NeedsAction,
                LoadBoardView::SyncErrors,
                LoadBoardView::Queued,
                LoadBoardView::Posted
            ]
        );

        let source = include_str!("load_boards.rs");
        let production_source = source
            .split("#[cfg(test)]")
            .next()
            .expect("production source before tests");
        assert!(production_source.contains("load_board_primary_queue_views().into_iter().map"));
        assert!(!production_source.contains("<nav class=\"loadboards-saved-views\""));
        assert!(!production_source.contains("LoadBoardView::all().into_iter().map"));
    }

    #[test]
    fn load_boards_secondary_states_move_to_secondary_saved_view_filter() {
        let secondary = load_board_secondary_saved_views();
        let labels = secondary.iter().map(|view| view.label).collect::<Vec<_>>();

        assert_eq!(
            labels,
            vec![
                "Reconciliation",
                "Booked",
                "Failed",
                "Withdrawn",
                "Closed",
                "Webhook Issues"
            ]
        );
        assert_eq!(
            secondary.iter().map(|view| view.view).collect::<Vec<_>>(),
            vec![
                LoadBoardView::Reconciliation,
                LoadBoardView::Booked,
                LoadBoardView::Failed,
                LoadBoardView::Withdrawn,
                LoadBoardView::Closed,
                LoadBoardView::WebhookEvents
            ]
        );

        let source = include_str!("load_boards.rs");
        let styles = include_str!("../../styles.css");
        let production_source = source
            .split("#[cfg(test)]")
            .next()
            .expect("production source before tests");
        assert!(production_source.contains("load_board_secondary_saved_views().into_iter().map"));
        assert!(production_source.contains("class=\"loadboards-secondary-view-filter\""));
        assert!(production_source.contains("aria-label=\"Secondary load board view\""));
        assert!(styles.contains(".loadboards-secondary-view-filter"));
    }

    #[test]
    fn load_boards_v1_production_surface_has_required_route_backed_views() {
        let required_views = [
            ("posted", "Posted", LoadBoardView::Posted),
            ("queued", "Queued", LoadBoardView::Queued),
            ("booked", "Booked", LoadBoardView::Booked),
            ("failed", "Failed", LoadBoardView::Failed),
            ("withdrawn", "Withdrawn", LoadBoardView::Withdrawn),
            ("closed", "Closed", LoadBoardView::Closed),
            ("needs-action", "Needs Action", LoadBoardView::NeedsAction),
            (
                "webhook-issues",
                "Webhook Issues",
                LoadBoardView::WebhookEvents,
            ),
        ];
        let all_views = LoadBoardView::all();
        let saved_views = builtin_load_board_saved_views();

        for (id, label, expected_view) in required_views {
            assert!(
                all_views.contains(&expected_view),
                "missing first-class Load Boards v1 view {label}"
            );
            let saved_view = saved_views
                .iter()
                .find(|view| view.id == id)
                .unwrap_or_else(|| panic!("missing saved view {id}"));
            assert_eq!(saved_view.label, label);
            assert_eq!(saved_view.view, expected_view);
            assert_eq!(
                load_board_saved_view_route_contract(saved_view),
                "GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc"
            );
        }
    }

    #[test]
    fn saved_views_apply_specific_filters_without_new_routes() {
        let withdrawn = load_board_saved_view_by_id("withdrawn");
        let closed = load_board_saved_view_by_id("closed");
        let queued = load_board_saved_view_by_id("queued");

        assert_eq!(withdrawn.view, LoadBoardView::Withdrawn);
        assert_eq!(withdrawn.filters.board_status, "Withdrawn");
        assert_eq!(closed.filters.board_status, "Closed");
        assert_eq!(queued.filters.board_status, "Waiting for STLoads");
        assert_eq!(
            load_board_saved_view_route_contract(&queued),
            "GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc"
        );
    }

    #[test]
    fn reconciliation_view_filters_records_needing_operator_review() {
        assert!(LoadBoardView::Reconciliation
            .includes(&load_with_state(Some("duplicate_remote_record"))));
        assert!(LoadBoardView::Reconciliation
            .includes(&load_with_state(Some("stloads_state_mismatch"))));
        assert!(LoadBoardView::Reconciliation.includes(&load_with_state(Some("failed_withdraw"))));
        assert!(!LoadBoardView::Reconciliation.includes(&load_with_state(Some("posted"))));
    }

    #[test]
    fn reconciliation_actions_use_plain_english_labels_and_existing_routes() {
        let load = load_with_state(Some("stloads_state_mismatch"));
        let events = vec![LoadBoardEvent {
            id: "00000000-0000-0000-0000-000000000601".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            event_type: "load_reconciliation_failed".to_string(),
            category: "stloads".to_string(),
            actor_email: None,
            event_data: serde_json::json!({
                "code": "stloads_state_mismatch",
                "message": "Saber load board state differs from the latest STLoads state"
            }),
            backend_timestamp: "2026-05-25T10:00:00Z".to_string(),
        }];
        let permissions = vec!["loads.stloads".to_string()];

        let accept =
            LoadBoardReconciliationAction::AcceptStloadsState.plan(&load, &events, &permissions);
        let resend =
            LoadBoardReconciliationAction::ResendSaberState.plan(&load, &events, &permissions);
        let resolved =
            LoadBoardReconciliationAction::MarkResolved.plan(&load, &events, &permissions);

        assert_eq!(accept.label, "Accept STLoads State");
        assert_eq!(
            accept.route,
            "/api/loadboard/stloads/errors/00000000-0000-0000-0000-000000000601/dismiss"
        );
        assert_eq!(resend.label, "Resend Saber State");
        assert_eq!(
            resend.route,
            "/api/loadboard/stloads/requeue?load_id=load-1"
        );
        assert_eq!(resolved.label, "Mark Resolved");
        assert_eq!(
            resolved.route,
            "/api/loadboard/stloads/errors/00000000-0000-0000-0000-000000000601/resolve"
        );
        assert!(accept.enabled);
        assert!(resend.enabled);
        assert!(resolved.enabled);
    }

    #[test]
    fn search_matches_load_number_customer_lane_equipment_operator_and_failure_copy() {
        let mut load = load_with_state(Some("credential_error"));
        load.load_number = "SBR-900".to_string();
        load.customer = Some("Blue River".to_string());
        load.origin = Some("Dallas, TX".to_string());
        load.destination = Some("Denver, CO".to_string());
        load.equipment_requirements = Some("Flatbed".to_string());
        load.owner = Some("broker@saber.test".to_string());

        for query in [
            "SBR-900",
            "blue river",
            "denver",
            "flatbed",
            "broker@saber",
            "credentials",
        ] {
            assert!(load_board_matches_search(&load, query), "query {query}");
        }
        assert!(!load_board_matches_search(&load, "reefer"));
    }

    #[test]
    fn search_matches_stloads_webhook_record_id_operator_and_failure_message() {
        let event = StloadsWebhookEvent {
            id: "event-100".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            load_id: "load-100".to_string(),
            load_number: "SBR-100".to_string(),
            status: "Status update".to_string(),
            result: "Needs review".to_string(),
            message: "Carrier rejected rate confirmation".to_string(),
            remote_record_id: Some("stloads-789".to_string()),
            actor_email: Some("carrier@saber.test".to_string()),
            received_at: "2026-05-25T10:00:00Z".to_string(),
        };

        for query in ["SBR-100", "stloads-789", "carrier@saber", "rejected rate"] {
            assert!(
                load_board_webhook_event_matches_search(&event, query),
                "query {query}"
            );
        }
        assert!(!load_board_webhook_event_matches_search(
            &event,
            "missing docs"
        ));
    }

    #[test]
    fn load_board_sort_orders_by_updated_posted_status_lane_equipment_failures_and_retries() {
        let mut first = load_with_state(Some("posted"));
        first.load_number = "SBR-001".to_string();
        first.customer = Some("Beta Foods".to_string());
        first.origin = Some("Dallas, TX".to_string());
        first.destination = Some("Denver, CO".to_string());
        first.equipment_requirements = Some("Reefer".to_string());
        first.updated_at = "2026-05-24T10:00:00Z".to_string();

        let mut second = load_with_state(Some("credential_error retry_requested"));
        second.load_number = "SBR-002".to_string();
        second.customer = Some("Acme Foods".to_string());
        second.origin = Some("Atlanta, GA".to_string());
        second.destination = Some("Chicago, IL".to_string());
        second.equipment_requirements = Some("Dry van".to_string());
        second.updated_at = "2026-05-25T10:00:00Z".to_string();

        let cases = [
            ("updated_desc", vec!["SBR-002", "SBR-001"]),
            ("updated_asc", vec!["SBR-001", "SBR-002"]),
            ("posted_desc", vec!["SBR-002", "SBR-001"]),
            ("status_asc", vec!["SBR-001", "SBR-002"]),
            ("customer_asc", vec!["SBR-002", "SBR-001"]),
            ("origin_asc", vec!["SBR-002", "SBR-001"]),
            ("destination_asc", vec!["SBR-002", "SBR-001"]),
            ("equipment_asc", vec!["SBR-002", "SBR-001"]),
            ("failures_desc", vec!["SBR-002", "SBR-001"]),
            ("retries_desc", vec!["SBR-002", "SBR-001"]),
        ];

        for (sort, expected) in cases {
            let filters = LoadBoardFilters {
                sort: sort.to_string(),
                ..LoadBoardFilters::default()
            };
            let actual = load_board_apply_filters(vec![first.clone(), second.clone()], &filters)
                .into_iter()
                .map(|load| load.load_number)
                .collect::<Vec<_>>();
            assert_eq!(actual, expected, "sort {sort}");
        }
    }

    #[test]
    fn load_board_page_routes_include_bounded_limit_cursor_and_sort_contract() {
        assert_eq!(
            load_board_loads_page_route(None),
            "/api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc"
        );
        assert_eq!(
            load_board_loads_page_route(Some(150)),
            "/api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc&cursor=150"
        );
        assert_eq!(
            load_board_webhook_events_page_route(None),
            "/api/loadboard/stloads/events?limit=75"
        );
        assert_eq!(
            load_board_webhook_events_page_route(Some(225)),
            "/api/loadboard/stloads/events?limit=75&cursor=225"
        );
    }

    #[test]
    fn load_board_page_append_preserves_existing_rows_and_deduplicates_by_id() {
        let first = load_with_state(Some("posted"));
        let mut second = load_with_state(Some("booked"));
        second.id = "load-2".to_string();
        second.load_number = "SBR-002".to_string();

        let merged =
            merge_load_board_pages(vec![first.clone()], vec![first.clone(), second.clone()]);
        assert_eq!(merged, vec![first, second]);

        let first_event = StloadsWebhookEvent {
            id: "event-1".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            load_id: "load-1".to_string(),
            load_number: "SBR-001".to_string(),
            status: "Status update".to_string(),
            result: "Processed".to_string(),
            message: "Posted".to_string(),
            remote_record_id: None,
            actor_email: None,
            received_at: "2026-05-25T10:00:00Z".to_string(),
        };
        let mut second_event = first_event.clone();
        second_event.id = "event-2".to_string();

        let merged_events = merge_load_board_webhook_event_pages(
            vec![first_event.clone()],
            vec![first_event.clone(), second_event.clone()],
        );
        assert_eq!(merged_events, vec![first_event, second_event]);
    }

    #[test]
    fn bulk_retry_review_validates_selected_retryable_events_and_counts_skips() {
        let retryable = StloadsWebhookEvent {
            id: "event-1".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            load_id: "load-1".to_string(),
            load_number: "SBR-001".to_string(),
            status: "Status update".to_string(),
            result: "Needs review".to_string(),
            message: "Timeout retry available".to_string(),
            remote_record_id: Some("stloads-1".to_string()),
            actor_email: Some("ops@saber.test".to_string()),
            received_at: "2026-05-25T10:00:00Z".to_string(),
        };
        let not_retryable = StloadsWebhookEvent {
            id: "event-2".to_string(),
            result: "Processed".to_string(),
            message: "Accepted".to_string(),
            ..retryable.clone()
        };

        let review = load_board_bulk_retry_review(
            &[retryable.clone(), not_retryable],
            &[
                "event-1".to_string(),
                "event-2".to_string(),
                "missing".to_string(),
            ],
            &["loads.stloads".to_string()],
        );

        assert_eq!(review.selected, 3);
        assert_eq!(review.retryable.len(), 1);
        assert_eq!(review.retryable[0].id, retryable.id);
        assert_eq!(review.skipped, 2);
        assert_eq!(
            load_board_bulk_retry_result_message(1, 1, 2),
            "Partial failure; Retry queued for 1; 1 failed; 2 skipped"
        );
    }

    #[test]
    fn bulk_retry_routes_are_existing_per_record_retry_routes_with_idempotency() {
        let event = StloadsWebhookEvent {
            id: "event-300".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            load_id: "load-300".to_string(),
            load_number: "SBR-300".to_string(),
            status: "Status update".to_string(),
            result: "Needs review".to_string(),
            message: "Retry".to_string(),
            remote_record_id: None,
            actor_email: None,
            received_at: "2026-05-25T10:00:00Z".to_string(),
        };

        assert_eq!(
            load_board_bulk_retry_route(&event),
            "/api/loadboard/stloads/errors/event-300/retry"
        );
        let key = load_board_bulk_retry_idempotency_key_with_timestamp(&event, 2, 7);
        assert_eq!(key, "loadboard-bulk-retry:event-300:2:7");
        assert!(key
            .chars()
            .all(|ch| { ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':') }));
    }

    #[test]
    fn bulk_retry_selection_toggle_adds_once_and_removes_by_id() {
        let mut selected = Vec::new();

        toggle_load_board_selected_id(&mut selected, "event-1", true);
        toggle_load_board_selected_id(&mut selected, "event-1", true);
        toggle_load_board_selected_id(&mut selected, "event-2", true);

        assert_eq!(selected, vec!["event-1".to_string(), "event-2".to_string()]);

        toggle_load_board_selected_id(&mut selected, "event-1", false);

        assert_eq!(selected, vec!["event-2".to_string()]);
    }

    #[test]
    fn keyboard_navigation_moves_between_load_board_rows() {
        let mut first = load_with_state(Some("posted"));
        first.id = "load-1".to_string();
        let mut second = load_with_state(Some("failed"));
        second.id = "load-2".to_string();
        let mut third = load_with_state(Some("queued"));
        third.id = "load-3".to_string();
        let rows = vec![first, second, third];

        assert_eq!(
            load_board_keyboard_target_load_id(&rows, Some("load-1"), "ArrowDown"),
            Some("load-2".to_string())
        );
        assert_eq!(
            load_board_keyboard_target_load_id(&rows, Some("load-2"), "ArrowUp"),
            Some("load-1".to_string())
        );
        assert_eq!(
            load_board_keyboard_target_load_id(&rows, Some("load-3"), "ArrowDown"),
            Some("load-3".to_string())
        );
        assert_eq!(
            load_board_keyboard_target_load_id(&rows, None, "ArrowDown"),
            Some("load-1".to_string())
        );
        assert_eq!(
            load_board_keyboard_target_load_id(&rows, Some("load-1"), "Enter"),
            Some("load-1".to_string())
        );
        assert_eq!(
            load_board_keyboard_target_load_id(&rows, Some("load-1"), "Escape"),
            None
        );
    }

    #[test]
    fn keyboard_navigation_toggles_retryable_webhook_events_only() {
        let retryable = StloadsWebhookEvent {
            id: "event-1".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            load_id: "load-1".to_string(),
            load_number: "SBR-001".to_string(),
            status: "Status update".to_string(),
            result: "Needs review".to_string(),
            message: "Timeout retry available".to_string(),
            remote_record_id: Some("stloads-1".to_string()),
            actor_email: Some("ops@saber.test".to_string()),
            received_at: "2026-05-25T10:00:00Z".to_string(),
        };
        let accepted = StloadsWebhookEvent {
            id: "event-2".to_string(),
            result: "Processed".to_string(),
            message: "Accepted".to_string(),
            ..retryable.clone()
        };
        let permissions = vec!["loads.stloads".to_string()];

        assert_eq!(
            load_board_keyboard_target_webhook_event_id(
                &[retryable.clone(), accepted.clone()],
                Some("event-1"),
                "ArrowDown"
            ),
            Some("event-2".to_string())
        );
        assert!(load_board_webhook_keyboard_can_toggle(
            &retryable,
            &permissions,
            " "
        ));
        assert!(!load_board_webhook_keyboard_can_toggle(
            &accepted,
            &permissions,
            " "
        ));
        assert!(!load_board_webhook_keyboard_can_toggle(
            &retryable,
            &[],
            "Enter"
        ));
    }

    #[test]
    fn accessibility_contract_names_tables_live_regions_and_selection() {
        let contract = load_board_accessibility_contract();

        assert!(contract.contains(&"Load board handoffs table"));
        assert!(contract.contains(&"STLoads webhook events table"));
        assert!(contract.contains(&"polite status announcements"));
        assert!(contract.contains(&"assertive error announcements"));
        assert_eq!(load_board_row_aria_selected(true), "true");
        assert_eq!(load_board_row_aria_selected(false), "false");
        assert_eq!(
            load_board_status_announcement("Failed", 4, Some("SBR-1"), Some("Retry queued")),
            "Failed view, 4 records. Selected load SBR-1. Retry queued"
        );
        assert_eq!(
            load_board_error_announcement(
                Some("Backend unavailable"),
                None,
                Some("Inspector unavailable")
            ),
            "Backend unavailable. Inspector unavailable"
        );
    }

    #[test]
    fn dark_theme_visual_contract_stays_professional_and_legible() {
        let contract = load_board_dark_theme_visual_contract();

        assert!(contract.contains(&"square enterprise tabs"));
        assert!(contract.contains(&"high contrast borders"));
        assert!(contract.contains(&"operator status chips"));
        assert!(contract.contains(&"restrained focus states"));
        assert!(contract.contains(&"no playful pill treatment"));
    }

    #[test]
    fn load_board_icon_contract_covers_operator_controls() {
        let contract = load_board_icon_contract();

        assert!(contract.contains(&LoadBoardIcon::Refresh));
        assert!(contract.contains(&LoadBoardIcon::Export));
        assert!(contract.contains(&LoadBoardIcon::Retry));
        assert!(contract.contains(&LoadBoardIcon::Open));
        assert!(contract.contains(&LoadBoardIcon::Filter));
        assert!(contract.contains(&LoadBoardIcon::Columns));
        assert!(contract.contains(&LoadBoardIcon::Inspector));
        assert_eq!(load_board_icon_symbol(LoadBoardIcon::Refresh), "↻");
        assert_eq!(load_board_icon_label(LoadBoardIcon::Export), "Export");
    }

    #[test]
    fn load_board_column_preferences_cover_handoffs_sync_errors_and_webhooks() {
        let handoffs = load_board_handoff_column_preferences();
        let webhooks = load_board_webhook_column_preferences();

        assert!(handoffs
            .iter()
            .any(|column| column.id == LoadBoardColumnId::Result));
        assert!(handoffs
            .iter()
            .any(|column| column.id == LoadBoardColumnId::LastSync));
        assert!(webhooks
            .iter()
            .any(|column| column.id == LoadBoardColumnId::Message));
        assert!(webhooks
            .iter()
            .any(|column| column.id == LoadBoardColumnId::Retry));
        assert!(load_board_column_visible(
            &handoffs,
            LoadBoardColumnId::Load
        ));
        assert!(!load_board_column_can_toggle(
            &handoffs,
            LoadBoardColumnId::Select
        ));

        let mut next = handoffs.clone();
        load_board_toggle_column(&mut next, LoadBoardColumnId::Carrier);
        assert!(!load_board_column_visible(
            &next,
            LoadBoardColumnId::Carrier
        ));
        load_board_toggle_column(&mut next, LoadBoardColumnId::Select);
        assert!(load_board_column_visible(&next, LoadBoardColumnId::Select));
        assert_eq!(load_board_visible_column_count(&next), handoffs.len() - 1);
    }

    #[test]
    fn load_board_density_preference_maps_to_operator_table_classes() {
        assert_eq!(LoadBoardDensity::default(), LoadBoardDensity::Standard);
        assert_eq!(LoadBoardDensity::Compact.label(), "Compact");
        assert_eq!(LoadBoardDensity::Standard.label(), "Standard");
        assert_eq!(
            load_board_table_class(false, LoadBoardDensity::Compact),
            "loadboards-table loadboards-density-compact"
        );
        assert_eq!(
            load_board_table_class(true, LoadBoardDensity::Standard),
            "loadboards-table loadboards-webhook-table loadboards-density-standard"
        );
        assert_eq!(load_board_density_contract(), vec!["Compact", "Standard"]);
    }

    #[test]
    fn load_board_preferences_are_user_scoped_and_round_trip_storage() {
        let mut filters = LoadBoardFilters {
            search: "carrier".to_string(),
            sort: "customer_asc".to_string(),
            ..LoadBoardFilters::default()
        };
        filters.flags.booked = true;
        let mut handoff_columns = load_board_handoff_column_preferences();
        load_board_toggle_column(&mut handoff_columns, LoadBoardColumnId::Carrier);
        let preferences = LoadBoardPreferences {
            selected_saved_view: "booked".to_string(),
            filters,
            density: LoadBoardDensity::Compact,
            handoff_columns,
            webhook_columns: load_board_webhook_column_preferences(),
            inspector_width_px: 440,
            inspector_open: false,
        };

        let encoded = load_board_preferences_storage_value(&preferences);
        let restored = load_board_preferences_from_storage(&encoded).unwrap();

        assert_eq!(restored.selected_saved_view, "booked");
        assert_eq!(restored.filters.search, "carrier");
        assert_eq!(restored.filters.sort, "customer_asc");
        assert!(restored.filters.flags.booked);
        assert_eq!(restored.density, LoadBoardDensity::Compact);
        assert!(!load_board_column_visible(
            &restored.handoff_columns,
            LoadBoardColumnId::Carrier
        ));
        assert_eq!(restored.inspector_width_px, 440);
        assert!(!restored.inspector_open);
        assert_eq!(
            load_board_preferences_storage_key(
                Some(" Operator@SaberTechLogistics.com "),
                Some("Saber Logistics")
            ),
            "sabertms-loadboards-preferences-operator@sabertechlogistics.com"
        );
        assert_eq!(
            load_board_preferences_storage_key(None, Some(" Saber Logistics ")),
            "sabertms-loadboards-preferences-saber-logistics"
        );
        assert_eq!(load_board_layout_class(true), "loadboards-layout");
        assert_eq!(
            load_board_layout_class(false),
            "loadboards-layout loadboards-inspector-closed"
        );
        assert_eq!(
            load_board_layout_style(900),
            "--loadboards-inspector-width: 520px;"
        );
    }

    #[test]
    fn load_board_reset_preferences_restores_production_defaults() {
        let reset = load_board_reset_preferences();

        assert_eq!(reset.selected_saved_view, "all-handoffs");
        assert_eq!(reset.filters, LoadBoardFilters::default());
        assert_eq!(reset.density, LoadBoardDensity::default());
        assert_eq!(
            reset.handoff_columns,
            load_board_handoff_column_preferences()
        );
        assert_eq!(
            reset.webhook_columns,
            load_board_webhook_column_preferences()
        );
        assert_eq!(reset.inspector_width_px, LOAD_BOARD_INSPECTOR_WIDTH_DEFAULT);
        assert!(reset.inspector_open);
    }

    #[test]
    fn load_board_url_state_round_trips_route_safe_operator_state() {
        let mut filters = LoadBoardFilters {
            search: "ACME & Dallas".to_string(),
            board_status: "failed".to_string(),
            customer: "ACME Logistics".to_string(),
            lane: "Dallas > Austin".to_string(),
            equipment: "Van 53".to_string(),
            posted_by: "ops@saber.test".to_string(),
            failure_type: "credential".to_string(),
            date_from: "2026-05-01".to_string(),
            date_to: "2026-05-26".to_string(),
            sort: "customer_asc".to_string(),
            ..LoadBoardFilters::default()
        };
        filters.flags.needs_action = true;
        filters.flags.not_synced = true;
        let state = LoadBoardUrlState {
            selected_saved_view: "failed-sync".to_string(),
            selected_id: Some("load 42".to_string()),
            filters,
            cursor: Some(150),
            webhook_cursor: Some(225),
            inspector_open: false,
        };

        let query = load_board_url_state_to_query(&state);
        assert!(query.contains("q=ACME%20%26%20Dallas"));
        assert!(query.contains("selected=load%2042"));

        let restored = load_board_url_state_from_query(&query).unwrap();
        assert_eq!(restored.selected_saved_view, "failed-sync");
        assert_eq!(restored.selected_id.as_deref(), Some("load 42"));
        assert_eq!(restored.filters.search, "ACME & Dallas");
        assert_eq!(restored.filters.lane, "Dallas > Austin");
        assert_eq!(restored.filters.sort, "customer_asc");
        assert!(restored.filters.flags.needs_action);
        assert!(restored.filters.flags.not_synced);
        assert_eq!(restored.cursor, Some(150));
        assert_eq!(restored.webhook_cursor, Some(225));
        assert!(!restored.inspector_open);
    }

    #[test]
    fn load_board_operator_state_regression_covers_filters_sort_paging_preferences_and_url() {
        let mut target = load_with_state(Some("posted"));
        target.id = "load-target".to_string();
        target.load_number = "SBR-500".to_string();
        target.customer = Some("Acme Distribution".to_string());
        target.origin = Some("Dallas, TX".to_string());
        target.destination = Some("Atlanta, GA".to_string());
        target.equipment_requirements = Some("Dry van".to_string());
        target.owner = Some("operator@saber.test".to_string());
        target.updated_at = "2026-05-27T14:00:00Z".to_string();

        let mut other = load_with_state(Some("failed"));
        other.id = "load-other".to_string();
        other.load_number = "SBR-499".to_string();
        other.customer = Some("Northwind".to_string());
        other.origin = Some("Austin, TX".to_string());
        other.destination = Some("Miami, FL".to_string());
        other.equipment_requirements = Some("Reefer".to_string());
        other.owner = Some("other@saber.test".to_string());
        other.updated_at = "2026-05-26T14:00:00Z".to_string();

        let mut filters = LoadBoardFilters {
            search: "SBR-500".to_string(),
            board_status: "Posted".to_string(),
            customer: "Acme".to_string(),
            lane: "Atlanta".to_string(),
            equipment: "Dry".to_string(),
            posted_by: "operator@".to_string(),
            date_from: "2026-05-27".to_string(),
            date_to: "2026-05-27".to_string(),
            sort: "customer_asc".to_string(),
            ..LoadBoardFilters::default()
        };
        filters.flags.booked = false;

        let filtered = load_board_apply_filters(vec![other, target.clone()], &filters);
        assert_eq!(filtered, vec![target.clone()]);

        let queued_view = load_board_saved_view_by_id("queued");
        assert_eq!(queued_view.view, LoadBoardView::Queued);
        assert_eq!(
            load_board_saved_view_route_contract(&queued_view),
            "GET /api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc"
        );

        assert_eq!(
            load_board_loads_page_route(Some(75)),
            "/api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc&cursor=75"
        );
        assert_eq!(
            load_board_webhook_events_page_route(Some(75)),
            "/api/loadboard/stloads/events?limit=75&cursor=75"
        );
        assert_eq!(load_board_sort_label("customer_asc"), "Customer A-Z");

        let mut handoff_columns = load_board_handoff_column_preferences();
        load_board_toggle_column(&mut handoff_columns, LoadBoardColumnId::Carrier);
        assert!(load_board_column_visible(
            &handoff_columns,
            LoadBoardColumnId::Load
        ));
        assert!(!load_board_column_visible(
            &handoff_columns,
            LoadBoardColumnId::Carrier
        ));
        assert_eq!(
            load_board_table_class(false, LoadBoardDensity::Compact),
            "loadboards-table loadboards-density-compact"
        );

        let state = LoadBoardUrlState {
            selected_saved_view: queued_view.id.to_string(),
            selected_id: Some(target.id.clone()),
            filters: filters.clone(),
            cursor: Some(75),
            webhook_cursor: Some(75),
            inspector_open: false,
        };
        let query = load_board_url_state_to_query(&state);
        let restored = load_board_url_state_from_query(&query).unwrap();
        assert_eq!(restored.selected_saved_view, queued_view.id);
        assert_eq!(restored.selected_id.as_deref(), Some("load-target"));
        assert_eq!(restored.filters, filters);
        assert_eq!(restored.cursor, Some(75));
        assert_eq!(restored.webhook_cursor, Some(75));
        assert!(!restored.inspector_open);

        let preferences = LoadBoardPreferences {
            selected_saved_view: restored.selected_saved_view,
            filters: restored.filters,
            density: LoadBoardDensity::Compact,
            handoff_columns,
            webhook_columns: load_board_webhook_column_preferences(),
            inspector_width_px: 460,
            inspector_open: restored.inspector_open,
        };
        let restored_preferences = load_board_preferences_from_storage(
            &load_board_preferences_storage_value(&preferences),
        )
        .unwrap();
        assert_eq!(restored_preferences.selected_saved_view, "queued");
        assert_eq!(restored_preferences.filters.search, "SBR-500");
        assert_eq!(restored_preferences.density, LoadBoardDensity::Compact);
        assert!(!load_board_column_visible(
            &restored_preferences.handoff_columns,
            LoadBoardColumnId::Carrier
        ));
    }

    #[test]
    fn load_board_filter_chips_clear_individual_filters_and_all_without_saved_view_reset() {
        let mut filters = LoadBoardFilters {
            search: "Dallas".to_string(),
            board_status: "Push failed".to_string(),
            customer: "ACME".to_string(),
            sort: "updated_desc".to_string(),
            ..LoadBoardFilters::default()
        };
        filters.flags.needs_action = true;

        let chips = load_board_filter_chips(&filters);
        assert_eq!(
            chips
                .iter()
                .map(|chip| (chip.label.as_str(), chip.value.as_str()))
                .collect::<Vec<_>>(),
            vec![
                ("Search", "Dallas"),
                ("Status", "Push failed"),
                ("Customer", "ACME"),
                ("Sort", "Updated newest"),
                ("Needs action", "On")
            ]
        );

        let mut cleared_one = filters.clone();
        load_board_clear_filter_chip(&mut cleared_one, LoadBoardFilterChipId::Customer);
        assert!(cleared_one.customer.is_empty());
        assert_eq!(cleared_one.search, "Dallas");
        assert!(cleared_one.flags.needs_action);

        let selected_saved_view = "failed-sync".to_string();
        let cleared_all = load_board_clear_all_filters_preserving_saved_view(
            filters,
            selected_saved_view.clone(),
        );
        assert_eq!(cleared_all.0, LoadBoardFilters::default());
        assert_eq!(cleared_all.1, selected_saved_view);
    }

    #[test]
    fn load_board_confirmation_copy_covers_destructive_actions() {
        let load = load_with_state(Some("posted"));

        assert_eq!(
            load_board_operator_confirmation_message(LoadBoardOperatorAction::Withdraw, &load),
            Some("Withdraw SBR-1 from STLoads?".to_string())
        );
        assert_eq!(
            load_board_operator_confirmation_message(LoadBoardOperatorAction::Close, &load),
            Some("Close SBR-1 on STLoads?".to_string())
        );
        assert_eq!(
            load_board_operator_confirmation_message(LoadBoardOperatorAction::Push, &load),
            None
        );
        assert_eq!(
            load_board_bulk_withdraw_confirmation_message(2, 1),
            "Withdraw 2 selected loads from STLoads? 1 selected loads will be skipped."
        );
        assert_eq!(
            load_board_bulk_close_confirmation_message(3, 0),
            "Close 3 selected loads on STLoads?"
        );
        assert_eq!(
            LoadBoardReconciliationAction::AcceptStloadsState.confirmation_message("SBR-100"),
            Some("Accept STLoads as current for SBR-100?".to_string())
        );
        assert_eq!(
            LoadBoardReconciliationAction::ResendSaberState.confirmation_message("SBR-100"),
            Some("Resend Saber state to STLoads for SBR-100?".to_string())
        );
        assert_eq!(
            LoadBoardReconciliationAction::MarkResolved.confirmation_message("SBR-100"),
            Some("Mark reconciliation resolved for SBR-100?".to_string())
        );
    }

    #[test]
    fn load_board_disabled_reasons_cover_operator_blockers() {
        let permissions = vec!["loads.stloads".to_string()];
        let now = DateTime::parse_from_rfc3339("2026-05-25T13:30:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let mut missing = load_with_state(Some("posted"));
        missing.id.clear();
        let mut stale = load_with_state(Some("posted"));
        stale.updated_at = "2026-05-25T11:00:00Z".to_string();
        let unavailable = load_with_state(Some("stloads_unavailable"));

        assert_eq!(
            load_board_action_disabled_reason_at(
                LoadBoardOperatorAction::Withdraw,
                &load_with_state(Some("posted")),
                &[],
                now,
            ),
            "Not permitted"
        );
        assert_eq!(
            load_board_action_disabled_reason_at(
                LoadBoardOperatorAction::Withdraw,
                &missing,
                &permissions,
                now,
            ),
            "Missing load data"
        );
        assert_eq!(
            load_board_action_disabled_reason_at(
                LoadBoardOperatorAction::Push,
                &load_with_state(Some("posted")),
                &permissions,
                now,
            ),
            "Already posted"
        );
        assert_eq!(
            load_board_action_disabled_reason_at(
                LoadBoardOperatorAction::Close,
                &load_with_state(Some("withdrawn")),
                &permissions,
                now,
            ),
            "Already withdrawn"
        );
        assert_eq!(
            load_board_action_disabled_reason_at(
                LoadBoardOperatorAction::Close,
                &load_with_state(Some("closed")),
                &permissions,
                now,
            ),
            "Already closed"
        );
        assert_eq!(
            load_board_action_disabled_reason_at(
                LoadBoardOperatorAction::Withdraw,
                &stale,
                &permissions,
                now,
            ),
            "Refresh required"
        );
        assert_eq!(
            load_board_action_disabled_reason_at(
                LoadBoardOperatorAction::Push,
                &unavailable,
                &permissions,
                now,
            ),
            "STLoads unavailable"
        );

        let event = StloadsWebhookEvent {
            id: "event-1".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            load_id: "load-1".to_string(),
            load_number: "SBR-1".to_string(),
            status: "Posted".to_string(),
            result: "Processed".to_string(),
            message: "Accepted".to_string(),
            remote_record_id: None,
            actor_email: None,
            received_at: "2026-05-25T10:00:00Z".to_string(),
        };
        assert_eq!(
            load_board_webhook_retry_disabled_reason(&event, &permissions),
            "Not retryable"
        );
        assert_eq!(
            load_board_webhook_retry_disabled_reason(&event, &[]),
            "Not permitted"
        );
    }

    fn metric_value(metrics: &[LoadBoardMetric], label: &str) -> String {
        metrics
            .iter()
            .find(|metric| metric.label == label)
            .map(|metric| metric.value.clone())
            .unwrap()
    }

    fn health_value(indicators: &[LoadBoardHealthIndicator], label: &str) -> String {
        indicators
            .iter()
            .find(|indicator| indicator.label == label)
            .map(|indicator| indicator.value.clone())
            .unwrap()
    }
}
