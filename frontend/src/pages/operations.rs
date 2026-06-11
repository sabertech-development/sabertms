use gloo_net::http::Request;
use leptos::*;
use leptos_router::use_navigate;
use serde::{Deserialize, Serialize};
use wasm_bindgen_futures::spawn_local;

const COMMAND_CENTER_BASE_ROUTE: &str = "/api/operations/command-center?limit=75";
const OPERATIONS_PREFERENCES_ROUTE: &str = "/api/operations/preferences";
const OPERATIONS_SESSION_ROUTE: &str = "/api/auth/session";
const OPERATIONS_EXPORTS_ROUTE: &str = "/api/operations/exports";
const OPERATIONS_EXCEPTIONS_ROUTE: &str = "/api/operations/exceptions";
const OPERATIONS_SAVED_VIEWS_ROUTE: &str = "/api/operations/saved-views";
const OPERATIONS_SLA_RULES_ROUTE: &str = "/api/operations/sla-rules";
const OPERATIONS_REASON_CODES_ROUTE: &str = "/api/operations/reason-codes";
const OPERATIONS_HANDOFFS_ROUTE: &str = "/api/operations/handoffs";
const OPERATIONS_SUPERVISOR_REVIEWS_ROUTE: &str = "/api/operations/supervisor-reviews";
const OPERATIONS_DATA_QUALITY_ROUTE: &str = "/api/operations/data-quality";
const OPERATIONS_RETENTION_POLICY_ROUTE: &str = "/api/operations/retention-policy";
const OPERATIONS_ACTIVITY_ROUTE: &str = "/api/operations/activity";
const OPERATIONS_VISIBILITY_CONTRACT_ROUTE: &str = "/api/operations/visibility-contract";
const OPERATIONS_OBSERVABILITY_ROUTE: &str = "/api/operations/observability";
const OPERATIONS_AUDIT_ROUTE: &str = "/api/operations/audit";
const OPERATIONS_LEGAL_HOLDS_ROUTE: &str = "/api/operations/legal-holds";
const OPERATIONS_BULK_REVIEW_ROUTE: &str = "/api/operations/bulk-review";
const DEFAULT_SORT: &str = "priority_desc";
const COMMAND_CENTER_ASSIGN_OWNER_CSRF: &str = "operations.command_center.assign_owner.v1";
const COMMAND_CENTER_MARK_REVIEWED_CSRF: &str = "operations.command_center.mark_reviewed.v1";
const COMMAND_CENTER_ESCALATE_CSRF: &str = "operations.command_center.escalate.v1";
const COMMAND_CENTER_SNOOZE_CSRF: &str = "operations.command_center.snooze.v1";
const COMMAND_CENTER_REQUEST_UPDATE_CSRF: &str = "operations.command_center.request_update.v1";

#[derive(Clone, Debug, Deserialize)]
struct CommandCenterResponse {
    modules: Vec<CommandCenterModule>,
    queue: Vec<CommandCenterItem>,
    next_cursor: Option<i64>,
}

#[derive(Clone, Debug, Deserialize)]
struct CommandCenterModule {
    module: String,
    label: String,
    count: usize,
    blockers: usize,
}

#[derive(Clone, Debug, Deserialize)]
struct CommandCenterItem {
    id: String,
    #[serde(default)]
    record_id: String,
    module: String,
    label: String,
    source_route: String,
    title: String,
    status: String,
    urgency: String,
    sla_risk: String,
    customer_priority: String,
    revenue_impact: String,
    assigned_owner: String,
    due_time: Option<String>,
    blocking_state: String,
    customer: Option<String>,
    carrier: Option<String>,
    severity: String,
    next_action: String,
    responsible_role: String,
    assignment_state: String,
    assignment_source: String,
    blocked_state: String,
    #[serde(default)]
    sla_timer_kind: String,
    #[serde(default)]
    sla_timer_state: String,
    #[serde(default)]
    sla_timer_due_time: Option<String>,
    #[serde(default)]
    escalation_state: String,
    #[serde(default)]
    escalation_owner: Option<String>,
    #[serde(default)]
    escalation_reason_code: Option<String>,
    #[serde(default)]
    escalation_reason: Option<String>,
    #[serde(default)]
    escalation_due_time: Option<String>,
    #[serde(default)]
    review_state: String,
    #[serde(default)]
    reviewed_by: Option<String>,
    #[serde(default)]
    reviewed_at: Option<String>,
    #[serde(default)]
    review_reason: Option<String>,
    #[serde(default)]
    review_source_hash: String,
    #[serde(default)]
    snooze_state: String,
    #[serde(default)]
    snoozed_by: Option<String>,
    #[serde(default)]
    snoozed_until: Option<String>,
    #[serde(default)]
    snooze_reason: Option<String>,
    #[serde(default)]
    update_request_state: String,
    #[serde(default)]
    last_update_requested_party: Option<String>,
    #[serde(default)]
    last_update_request_channel: Option<String>,
    #[serde(default)]
    last_update_request_due_time: Option<String>,
    #[serde(default)]
    last_update_request_template: Option<String>,
    #[serde(default)]
    last_update_requested_by: Option<String>,
    #[serde(default)]
    last_update_requested_at: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct OperationsPreferences {
    sort: String,
}

#[derive(Clone, Debug, Deserialize)]
struct OperationsSessionResponse {
    authenticated: bool,
    user: Option<OperationsSessionUser>,
}

#[derive(Clone, Debug, Deserialize)]
struct OperationsSessionUser {
    #[serde(default)]
    permissions: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
struct OperationsExportRequest {
    dataset: String,
    format: String,
    filters: serde_json::Value,
    selected_record_ids: Vec<String>,
    limit: Option<i64>,
    reason: String,
}

#[derive(Clone, Debug, Deserialize)]
struct OperationsExportResponse {
    download_url: String,
    filename: String,
    content_type: String,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct CommandCenterAssignOwnerRequest {
    owner: String,
    reason: String,
    expected_owner: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterAssignOwnerResponse {
    item_id: String,
    record_id: String,
    module: String,
    previous_owner: String,
    assigned_owner: String,
    assignment_state: String,
    assignment_source: String,
    blocked_state: String,
    selection_preserved: bool,
    filters_preserved: bool,
    pagination_preserved: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct CommandCenterMarkReviewedRequest {
    reason: String,
    expected_source_hash: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterMarkReviewedResponse {
    item_id: String,
    record_id: String,
    module: String,
    source_route: String,
    review_state: String,
    reviewed_by: String,
    reviewed_at: String,
    reason: String,
    source_hash: String,
    selection_preserved: bool,
    filters_preserved: bool,
    pagination_preserved: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct CommandCenterEscalationRequest {
    manager_queue: String,
    reason_code: String,
    reason: String,
    severity: String,
    next_action: String,
    due_time: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterEscalationResponse {
    item_id: String,
    record_id: String,
    module: String,
    escalation_state: String,
    escalation_owner: Option<String>,
    reason_code: String,
    reason: String,
    severity: String,
    next_action: String,
    due_time: String,
    selection_preserved: bool,
    filters_preserved: bool,
    pagination_preserved: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct CommandCenterSnoozeRequest {
    snoozed_until: String,
    reason: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterSnoozeResponse {
    item_id: String,
    record_id: String,
    module: String,
    snooze_state: String,
    snoozed_by: String,
    snoozed_until: String,
    reason: String,
    manager_visible: bool,
    selection_preserved: bool,
    filters_preserved: bool,
    pagination_preserved: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct CommandCenterRequestUpdateRequest {
    channel: String,
    requested_party: String,
    due_time: String,
    message_template: String,
    reason: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct CommandCenterRequestUpdateResponse {
    item_id: String,
    record_id: String,
    module: String,
    update_request_state: String,
    requested_party: String,
    channel: String,
    due_time: String,
    message_template: String,
    requested_by: String,
    requested_at: String,
    selection_preserved: bool,
    filters_preserved: bool,
    pagination_preserved: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum OperationsExportState {
    Idle,
    Pending,
    Ready,
    Failed,
    Denied,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct OperationsExportControlState {
    dataset: &'static str,
    label: &'static str,
    state: OperationsExportState,
    download_url: Option<String>,
    filename: Option<String>,
    content_type: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum OperationsWorkflowState {
    Idle,
    Pending,
    Ready,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct OperationsWorkflowControlState {
    id: &'static str,
    label: &'static str,
    route: &'static str,
    mutation_route: Option<&'static str>,
    family: &'static str,
    admin_only: bool,
    mutation_only: bool,
    state: OperationsWorkflowState,
    summary: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct OperatorActionFeedback {
    state: &'static str,
    message: &'static str,
    retry_available: bool,
    blocked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct OperationsStandardState {
    kind: &'static str,
    label: &'static str,
    detail: &'static str,
    next_step: &'static str,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct OperationsOwnershipFilters {
    responsible_role: String,
    assignment_state: String,
    assignment_source: String,
    blocked_state: String,
}

#[component]
pub fn OperationsPage() -> impl IntoView {
    let navigate = use_navigate();
    let data = create_rw_signal(None::<CommandCenterResponse>);
    let loading = create_rw_signal(true);
    let error = create_rw_signal(None::<String>);
    let sort = create_rw_signal(DEFAULT_SORT.to_string());
    let active_queue = create_rw_signal("all".to_string());
    let active_module = create_rw_signal(None::<String>);
    let selected_item = create_rw_signal(None::<CommandCenterItem>);
    let ownership_filters = create_rw_signal(OperationsOwnershipFilters::default());
    let refresh_version = create_rw_signal(0_u32);
    let refresh_pending = create_rw_signal(false);
    let preferences_pending = create_rw_signal(false);
    let can_export_operations = create_rw_signal(false);
    let export_states = create_rw_signal(operations_export_initial_states());
    let operations_permissions = create_rw_signal(Vec::<String>::new());
    let workflow_states = create_rw_signal(operations_workflow_initial_states());
    let operator_feedback = create_rw_signal(None::<OperatorActionFeedback>);
    let command_center_navigate = navigate.clone();
    let preferences_navigate = navigate.clone();
    let session_navigate = navigate.clone();

    create_effect(move |_| {
        loading.set(true);
        error.set(None);
        let active_sort = sort.get();
        let active_queue = active_queue.get();
        let active_module = active_module.get();
        let ownership_filters = ownership_filters.get();
        let _refresh_version = refresh_version.get();
        let refresh_started_by_operator = refresh_pending.get_untracked();
        let auth_navigate = command_center_navigate.clone();
        spawn_local(async move {
            match Request::get(&command_center_route(
                &active_sort,
                &active_queue,
                active_module.as_deref(),
                &ownership_filters,
                None,
            ))
            .send()
            .await
            {
                Ok(response) if response.ok() => {
                    match response.json::<CommandCenterResponse>().await {
                        Ok(payload) => {
                            data.set(Some(payload));
                            if refresh_started_by_operator {
                                operator_feedback.set(Some(operator_action_feedback(
                                    "saved",
                                    "Command center refreshed",
                                    false,
                                    false,
                                )));
                            }
                        }
                        Err(_) => {
                            error.set(Some("Command center unavailable".to_string()));
                            if refresh_started_by_operator {
                                operator_feedback.set(Some(operator_action_feedback(
                                    "failed",
                                    "Refresh failed. Retry available.",
                                    true,
                                    false,
                                )));
                            }
                        }
                    }
                }
                Ok(response) => {
                    if matches!(response.status(), 401 | 403) {
                        auth_navigate("/login", Default::default());
                    } else {
                        error.set(Some("Command center unavailable".to_string()));
                        if refresh_started_by_operator {
                            operator_feedback.set(Some(operator_action_feedback(
                                "failed",
                                "Refresh failed. Retry available.",
                                true,
                                false,
                            )));
                        }
                    }
                }
                Err(_) => {
                    error.set(Some("Command center unavailable".to_string()));
                    if refresh_started_by_operator {
                        operator_feedback.set(Some(operator_action_feedback(
                            "retry",
                            "Refresh failed. Retry available.",
                            true,
                            false,
                        )));
                    }
                }
            }
            loading.set(false);
            if refresh_started_by_operator {
                refresh_pending.set(false);
            }
        });
    });

    create_effect(move |_| {
        let auth_navigate = preferences_navigate.clone();
        spawn_local(async move {
            match Request::get(OPERATIONS_PREFERENCES_ROUTE).send().await {
                Ok(response) if response.ok() => {
                    if let Ok(preferences) = response.json::<OperationsPreferences>().await {
                        sort.set(operations_sort_token(&preferences.sort).to_string());
                    }
                }
                Ok(response) if matches!(response.status(), 401 | 403) => {
                    auth_navigate("/login", Default::default());
                }
                _ => {}
            }
        });
    });

    create_effect(move |_| {
        let auth_navigate = session_navigate.clone();
        spawn_local(async move {
            match Request::get(OPERATIONS_SESSION_ROUTE).send().await {
                Ok(response) if response.ok() => {
                    if let Ok(session) = response.json::<OperationsSessionResponse>().await {
                        if !session.authenticated {
                            auth_navigate("/login", Default::default());
                            return;
                        }
                        let permissions = session
                            .user
                            .map(|user| user.permissions)
                            .unwrap_or_default();
                        operations_permissions.set(permissions.clone());
                        can_export_operations
                            .set(operations_permissions_allow_export(&permissions));
                    }
                }
                Ok(response) if matches!(response.status(), 401 | 403) => {
                    auth_navigate("/login", Default::default());
                }
                _ => {
                    operations_permissions.set(Vec::new());
                    can_export_operations.set(false);
                }
            }
        });
    });

    view! {
        <section class="feature-page operations-visual-contract">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>"Command Center"</h1>
                </div>
                <button
                    class="primary-action operator-action-button"
                    type="button"
                    data-action-state=move || operator_action_state(refresh_pending.get(), operator_feedback.get())
                    aria-busy=move || operator_action_busy_label(refresh_pending.get())
                    disabled=move || refresh_pending.get()
                    on:click=move |_| {
                        if refresh_pending.get_untracked() {
                            operator_feedback.set(Some(operator_action_feedback(
                                "blocked",
                                "Refresh already in progress.",
                                false,
                                true,
                            )));
                            return;
                        }
                        operator_feedback.set(Some(operator_action_feedback(
                            "clicked",
                            "Refresh requested.",
                            false,
                            false,
                        )));
                        refresh_pending.set(true);
                        operator_feedback.set(Some(operator_action_feedback(
                            "pending",
                            "Refreshing command center.",
                            false,
                            false,
                        )));
                        refresh_version.update(|version| *version = version.saturating_add(1));
                    }
                >
                    {move || if refresh_pending.get() { "Refreshing" } else { "Refresh" }}
                </button>
            </header>
            <div class="operator-action-feedback-stack" aria-live="polite">
                {move || operator_feedback.get().map(operator_action_feedback_view)}
            </div>

            <section class="operations-export-controls" aria-label="Operations exports">
                {move || export_states.get().into_iter().map(|control| {
                    operations_export_control_view(
                        control,
                        can_export_operations,
                        export_states,
                        operator_feedback,
                        sort,
                        active_queue,
                        active_module,
                        ownership_filters,
                        data,
                    )
                }).collect_view()}
            </section>

            <section class="operations-workflow-surface" aria-label="Operations workflows">
                {move || workflow_states.get().into_iter().filter_map(|control| {
                    operations_workflow_control_view(
                        control,
                        operations_permissions,
                        workflow_states,
                        operator_feedback,
                    )
                }).collect_view()}
            </section>

            <section class="operations-kpi-strip" aria-label="Operations module summary">
                {move || data.get().map(|payload| payload.modules.into_iter().map(|module| module_card(module, active_module)).collect_view()).unwrap_or_else(|| view! {
                    <div class="operations-module-kpi operations-module-card operations-module-card-static operations-state-loading">
                        <span>"Operations"</span>
                        <strong>{if loading.get() { "Loading" } else { "Unavailable" }}</strong>
                    </div>
                }.into_view())}
            </section>

            <section class="feature-layout operations-layout-stable">
                <section class="work-area operations-work-area">
                    <nav class="queue-tabs operations-queue-tabs" aria-label="Operations queues">
                        {operations_queue_tabs().into_iter().map(|tab| {
                            let token = tab.token.to_string();
                            let token_for_active = token.clone();
                            let token_for_pressed = token.clone();
                            let token_for_click = token.clone();
                            let label = tab.label;
                            let sort_token = tab.sort_token.map(str::to_string);
                            view! {
                            <button
                                type="button"
                                class:active=move || active_queue.get() == token_for_active
                                aria-pressed=move || active_queue.get() == token_for_pressed
                                on:click=move |_| {
                                    active_queue.set(token_for_click.clone());
                                    if let Some(sort_token) = sort_token.clone() {
                                        sort.set(sort_token);
                                    }
                                }
                            >
                                {label}
                            </button>
                            }
                        }).collect_view()}
                    </nav>
                    <div class="grid-header">
                        <h2>"Unified Work Queue"</h2>
                        <div class="grid-tools">
                            <select
                                aria-label="Sort operations work"
                                prop:value=move || sort.get()
                                disabled=move || preferences_pending.get()
                                on:change=move |event| {
                                    let selected = operations_sort_token(&event_target_value(&event)).to_string();
                                    if preferences_pending.get_untracked() {
                                        operator_feedback.set(Some(operator_action_feedback(
                                            "blocked",
                                            "Sort preference is already saving.",
                                            false,
                                            true,
                                        )));
                                        return;
                                    }
                                    operator_feedback.set(Some(operator_action_feedback(
                                        "clicked",
                                        "Sort change requested.",
                                        false,
                                        false,
                                    )));
                                    preferences_pending.set(true);
                                    operator_feedback.set(Some(operator_action_feedback(
                                        "pending",
                                        "Saving sort preference.",
                                        false,
                                        false,
                                    )));
                                    sort.set(selected.clone());
                                    spawn_local(async move {
                                        let payload = OperationsPreferences { sort: selected };
                                        if let Ok(request) = Request::put(OPERATIONS_PREFERENCES_ROUTE).json(&payload) {
                                            match request.send().await {
                                                Ok(response) if response.ok() => {
                                                    operator_feedback.set(Some(operator_action_feedback(
                                                        "saved",
                                                        "Sort preference saved.",
                                                        false,
                                                        false,
                                                    )));
                                                }
                                                _ => {
                                                    operator_feedback.set(Some(operator_action_feedback(
                                                        "failed",
                                                        "Sort preference not saved. Retry available.",
                                                        true,
                                                        false,
                                                    )));
                                                }
                                            }
                                        } else {
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "retry",
                                                "Sort preference not saved. Retry available.",
                                                true,
                                                false,
                                            )));
                                        }
                                        preferences_pending.set(false);
                                    });
                                }
                            >
                                <option value="priority_desc">"Priority"</option>
                                <option value="due_asc">"Due time"</option>
                                <option value="owner_asc">"Owner"</option>
                                <option value="customer_priority_desc">"Customer priority"</option>
                                <option value="revenue_desc">"Revenue"</option>
                                <option value="module_asc">"Module"</option>
                            </select>
                            <select
                                aria-label="Responsible role"
                                prop:value=move || ownership_filters.get().responsible_role
                                on:change=move |event| {
                                    let selected = ownership_filter_token(&event_target_value(&event)).to_string();
                                    ownership_filters.update(|filters| filters.responsible_role = selected);
                                }
                            >
                                <option value="">"Role"</option>
                                <option value="dispatcher">"Dispatcher"</option>
                                <option value="csr">"CSR"</option>
                                <option value="tracking">"Tracking"</option>
                                <option value="document_owner">"Documents"</option>
                                <option value="billing">"Billing"</option>
                                <option value="manager">"Manager"</option>
                            </select>
                            <select
                                aria-label="Assignment state"
                                prop:value=move || ownership_filters.get().assignment_state
                                on:change=move |event| {
                                    let selected = ownership_filter_token(&event_target_value(&event)).to_string();
                                    ownership_filters.update(|filters| filters.assignment_state = selected);
                                }
                            >
                                <option value="">"Assignment"</option>
                                <option value="assigned">"Assigned"</option>
                                <option value="manual_assignment_required">"Needs owner"</option>
                            </select>
                            <select
                                aria-label="Assignment source"
                                prop:value=move || ownership_filters.get().assignment_source
                                on:change=move |event| {
                                    let selected = ownership_filter_token(&event_target_value(&event)).to_string();
                                    ownership_filters.update(|filters| filters.assignment_source = selected);
                                }
                            >
                                <option value="">"Source"</option>
                                <option value="record_owner">"Record owner"</option>
                                <option value="module_default">"Module default"</option>
                                <option value="fallback_queue">"Fallback queue"</option>
                            </select>
                            <select
                                aria-label="Ownership block state"
                                prop:value=move || ownership_filters.get().blocked_state
                                on:change=move |event| {
                                    let selected = ownership_filter_token(&event_target_value(&event)).to_string();
                                    ownership_filters.update(|filters| filters.blocked_state = selected);
                                }
                            >
                                <option value="">"Ownership"</option>
                                <option value="clear">"Clear"</option>
                                <option value="ownership_blocked">"Blocked"</option>
                            </select>
                        </div>
                    </div>
                    {move || command_center_table(loading.get(), error.get(), data.get().map(|payload| payload.queue), selected_item)}
                </section>

                <aside class="inspector operations-inspector">
                    {move || operations_inspector(
                        selected_item,
                        data,
                        operations_permissions,
                        operator_feedback,
                        data.get().and_then(|payload| payload.next_cursor),
                    )}
                </aside>
            </section>
        </section>
    }
}

#[derive(Clone, Copy)]
struct OperationsQueueTab {
    token: &'static str,
    label: &'static str,
    sort_token: Option<&'static str>,
}

fn operations_queue_tabs() -> [OperationsQueueTab; 11] {
    [
        OperationsQueueTab {
            token: "all",
            label: "All",
            sort_token: None,
        },
        OperationsQueueTab {
            token: "my_work",
            label: "My Work",
            sort_token: Some("owner_asc"),
        },
        OperationsQueueTab {
            token: "exceptions",
            label: "Exceptions",
            sort_token: None,
        },
        OperationsQueueTab {
            token: "blocked",
            label: "Blocked",
            sort_token: None,
        },
        OperationsQueueTab {
            token: "late_risk",
            label: "Late Risk",
            sort_token: Some("due_asc"),
        },
        OperationsQueueTab {
            token: "stale",
            label: "Stale",
            sort_token: Some("due_asc"),
        },
        OperationsQueueTab {
            token: "failed_handoffs",
            label: "Failed Handoffs",
            sort_token: Some("due_asc"),
        },
        OperationsQueueTab {
            token: "missing_documents",
            label: "Missing Documents",
            sort_token: Some("due_asc"),
        },
        OperationsQueueTab {
            token: "billing_holds",
            label: "Billing Holds",
            sort_token: Some("due_asc"),
        },
        OperationsQueueTab {
            token: "data_quality",
            label: "Data Quality",
            sort_token: Some("due_asc"),
        },
        OperationsQueueTab {
            token: "supervisor_review",
            label: "Supervisor Review",
            sort_token: Some("due_asc"),
        },
    ]
}

fn command_center_route(
    sort: &str,
    queue: &str,
    module: Option<&str>,
    ownership_filters: &OperationsOwnershipFilters,
    cursor: Option<i64>,
) -> String {
    let mut route = format!(
        "{COMMAND_CENTER_BASE_ROUTE}&sort={}",
        operations_sort_token(sort)
    );
    match queue {
        "my_work" => route.push_str("&owner=me"),
        "exceptions" => route.push_str("&module=edi_tenders&unresolved_blockers=true"),
        "blocked" => route.push_str("&unresolved_blockers=true"),
        "late_risk" => route.push_str("&due_window=late_risk"),
        "stale" => route.push_str("&due_window=stale"),
        "failed_handoffs" => route.push_str("&module=load_boards&severity=failed_handoff"),
        "missing_documents" => route.push_str("&module=documents&unresolved_blockers=true"),
        "billing_holds" => {
            route.push_str("&responsible_role=billing&blocked_state=ownership_blocked")
        }
        "data_quality" => route.push_str("&assignment_state=manual_assignment_required"),
        "supervisor_review" => route.push_str("&responsible_role=manager&unresolved_blockers=true"),
        _ => {}
    }
    if let Some(module) = module.filter(|module| !module.trim().is_empty()) {
        route.push_str("&module=");
        route.push_str(module.trim());
    }
    append_query_param(
        &mut route,
        "responsible_role",
        &ownership_filters.responsible_role,
    );
    append_query_param(
        &mut route,
        "assignment_state",
        &ownership_filters.assignment_state,
    );
    append_query_param(
        &mut route,
        "assignment_source",
        &ownership_filters.assignment_source,
    );
    append_query_param(
        &mut route,
        "blocked_state",
        &ownership_filters.blocked_state,
    );
    if let Some(cursor) = cursor.filter(|cursor| *cursor > 0) {
        route.push_str("&cursor=");
        route.push_str(&cursor.to_string());
    }
    route
}

fn append_query_param(route: &mut String, key: &str, value: &str) {
    let value = ownership_filter_token(value);
    if !value.is_empty() {
        route.push('&');
        route.push_str(key);
        route.push('=');
        route.push_str(value);
    }
}

fn ownership_filter_token(value: &str) -> &'static str {
    match value.trim().to_lowercase().as_str() {
        "dispatcher" => "dispatcher",
        "csr" => "csr",
        "tracking" => "tracking",
        "document_owner" => "document_owner",
        "billing" => "billing",
        "manager" => "manager",
        "admin" => "admin",
        "assigned" => "assigned",
        "manual_assignment_required" => "manual_assignment_required",
        "record_owner" => "record_owner",
        "module_default" => "module_default",
        "fallback_queue" => "fallback_queue",
        "clear" => "clear",
        "ownership_blocked" => "ownership_blocked",
        _ => "",
    }
}

fn operations_sort_token(value: &str) -> &'static str {
    match value.trim() {
        "due_asc" => "due_asc",
        "owner_asc" => "owner_asc",
        "customer_priority_desc" => "customer_priority_desc",
        "revenue_desc" => "revenue_desc",
        "module_asc" => "module_asc",
        _ => DEFAULT_SORT,
    }
}

fn operator_action_feedback(
    state: &'static str,
    message: &'static str,
    retry_available: bool,
    blocked: bool,
) -> OperatorActionFeedback {
    debug_assert!(operator_action_feedback_is_plain_english(message));
    OperatorActionFeedback {
        state,
        message,
        retry_available,
        blocked,
    }
}

fn operator_action_feedback_is_plain_english(message: &str) -> bool {
    !message.contains("/api/")
        && !message.contains("::")
        && !message.contains('{')
        && !message.contains('}')
        && !message.split_whitespace().any(|part| {
            let trimmed = part.trim_matches(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_');
            trimmed.contains('_') && trimmed.chars().any(|ch| ch.is_ascii_alphabetic())
        })
}

fn operator_action_state(pending: bool, feedback: Option<OperatorActionFeedback>) -> &'static str {
    if pending {
        "pending"
    } else {
        feedback.map(|feedback| feedback.state).unwrap_or("idle")
    }
}

fn operator_action_busy_label(pending: bool) -> &'static str {
    if pending {
        "true"
    } else {
        "false"
    }
}

fn operator_action_feedback_view(feedback: OperatorActionFeedback) -> impl IntoView {
    view! {
        <p
            class="operator-action-feedback"
            data-state=feedback.state
            data-retry=feedback.retry_available.to_string()
            data-blocked=feedback.blocked.to_string()
            role="status"
        >
            {feedback.message}
        </p>
    }
}

fn operations_workflow_initial_states() -> Vec<OperationsWorkflowControlState> {
    vec![
        operations_workflow_control(
            "exceptions",
            "Review exceptions",
            OPERATIONS_EXCEPTIONS_ROUTE,
            None,
            "Exceptions",
            false,
            false,
        ),
        operations_workflow_control(
            "saved_views",
            "Saved views",
            OPERATIONS_SAVED_VIEWS_ROUTE,
            None,
            "Saved views",
            false,
            false,
        ),
        operations_workflow_control(
            "sla_rules",
            "SLA rules",
            OPERATIONS_SLA_RULES_ROUTE,
            None,
            "SLA rules",
            false,
            false,
        ),
        operations_workflow_control(
            "reason_codes",
            "Reason codes",
            OPERATIONS_REASON_CODES_ROUTE,
            None,
            "Reason codes",
            false,
            false,
        ),
        operations_workflow_control(
            "handoffs",
            "Handoffs",
            OPERATIONS_HANDOFFS_ROUTE,
            None,
            "Handoffs",
            false,
            false,
        ),
        operations_workflow_control(
            "supervisor_reviews",
            "Supervisor reviews",
            OPERATIONS_SUPERVISOR_REVIEWS_ROUTE,
            None,
            "Supervisor reviews",
            false,
            false,
        ),
        operations_workflow_control(
            "data_quality",
            "Data quality",
            OPERATIONS_DATA_QUALITY_ROUTE,
            None,
            "Data quality",
            false,
            false,
        ),
        operations_workflow_control(
            "legal_holds",
            "Legal hold policy",
            OPERATIONS_RETENTION_POLICY_ROUTE,
            Some(OPERATIONS_LEGAL_HOLDS_ROUTE),
            "Legal holds",
            true,
            false,
        ),
        operations_workflow_control(
            "activity",
            "Activity",
            OPERATIONS_ACTIVITY_ROUTE,
            None,
            "Activity",
            false,
            false,
        ),
        operations_workflow_control(
            "visibility",
            "Visibility contract",
            OPERATIONS_VISIBILITY_CONTRACT_ROUTE,
            None,
            "Visibility",
            true,
            false,
        ),
        operations_workflow_control(
            "observability",
            "Observability",
            OPERATIONS_OBSERVABILITY_ROUTE,
            None,
            "Observability",
            true,
            false,
        ),
        operations_workflow_control(
            "audit",
            "Audit",
            OPERATIONS_AUDIT_ROUTE,
            None,
            "Audit",
            true,
            false,
        ),
        operations_workflow_control(
            "bulk_review",
            "Bulk review",
            OPERATIONS_BULK_REVIEW_ROUTE,
            Some(OPERATIONS_BULK_REVIEW_ROUTE),
            "Bulk review",
            true,
            true,
        ),
    ]
}

fn operations_workflow_control(
    id: &'static str,
    label: &'static str,
    route: &'static str,
    mutation_route: Option<&'static str>,
    family: &'static str,
    admin_only: bool,
    mutation_only: bool,
) -> OperationsWorkflowControlState {
    OperationsWorkflowControlState {
        id,
        label,
        route,
        mutation_route,
        family,
        admin_only,
        mutation_only,
        state: OperationsWorkflowState::Idle,
        summary: "Ready".to_string(),
    }
}

fn operations_workflow_control_view(
    control: OperationsWorkflowControlState,
    permissions: RwSignal<Vec<String>>,
    workflow_states: RwSignal<Vec<OperationsWorkflowControlState>>,
    operator_feedback: RwSignal<Option<OperatorActionFeedback>>,
) -> Option<View> {
    let permission_snapshot = permissions.get();
    let allowed = operations_workflow_control_allowed(&control, &permission_snapshot);
    if operations_workflow_control_hidden(&control, &permission_snapshot) {
        return None;
    }

    let id = control.id;
    let route = control.route;
    let family = control.family;
    let state = control.state.clone();
    let disabled = matches!(state, OperationsWorkflowState::Pending)
        || (control.mutation_only && allowed)
        || !allowed;
    let title = operations_workflow_unavailable_reason(&control, allowed);

    Some(
        view! {
            <article
                class="operations-workflow-control"
                data-workflow-family=control.id
                data-workflow-state=operations_workflow_state_token(&state)
            >
                <button
                    class="operations-workflow-button operator-action-button"
                    type="button"
                    disabled=disabled
                    title=title
                    data-workflow-route=route
                    data-mutation-route=control.mutation_route.unwrap_or("")
                    data-action-state=operations_workflow_action_state(&state)
                    on:click=move |_| {
                        if disabled {
                            operator_feedback.set(Some(operator_action_feedback(
                                "blocked",
                                if allowed { "Select records before bulk review." } else { "Workflow not available." },
                                false,
                                true,
                            )));
                            return;
                        }
                        operations_workflow_set_state(
                            workflow_states,
                            id,
                            OperationsWorkflowState::Pending,
                            "Loading",
                        );
                        operator_feedback.set(Some(operator_action_feedback(
                            "pending",
                            "Loading workflow.",
                            false,
                            false,
                        )));
                        spawn_local(async move {
                            let result = get_operations_workflow_summary(route, family).await;
                            match result {
                                Ok(summary) => {
                                    operations_workflow_set_state(
                                        workflow_states,
                                        id,
                                        OperationsWorkflowState::Ready,
                                        &summary,
                                    );
                                    operator_feedback.set(Some(operator_action_feedback(
                                        "saved",
                                        "Workflow loaded.",
                                        false,
                                        false,
                                    )));
                                }
                                Err(_) => {
                                    operations_workflow_set_state(
                                        workflow_states,
                                        id,
                                        OperationsWorkflowState::Failed,
                                        "Retry",
                                    );
                                    operator_feedback.set(Some(operator_action_feedback(
                                        "failed",
                                        "Workflow failed. Retry available.",
                                        true,
                                        false,
                                    )));
                                }
                            }
                        });
                    }
                >
                    {control.label}
                </button>
                <span class="operations-workflow-family">{control.family}</span>
                <span class="operations-workflow-status" data-workflow-state=operations_workflow_state_token(&state)>
                    {control.summary}
                </span>
            </article>
        }
        .into_view(),
    )
}

async fn get_operations_workflow_summary(
    route: &'static str,
    family: &'static str,
) -> Result<String, String> {
    let response = Request::get(route)
        .send()
        .await
        .map_err(|_| "operations_workflow_request_failed".to_string())?;
    if !response.ok() {
        return Err("operations_workflow_request_failed".to_string());
    }
    let payload = response
        .json::<serde_json::Value>()
        .await
        .map_err(|_| "operations_workflow_response_invalid".to_string())?;
    Ok(operations_workflow_summary_label(family, &payload))
}

fn operations_workflow_summary_label(family: &str, payload: &serde_json::Value) -> String {
    let count = [
        "exceptions",
        "views",
        "rules",
        "reason_codes",
        "handoffs",
        "reviews",
        "issues",
        "activity",
        "audit",
        "metrics",
        "alerts",
    ]
    .iter()
    .find_map(|key| {
        payload
            .get(key)
            .and_then(|value| value.as_array())
            .map(Vec::len)
    });

    match count {
        Some(1) => format!("{family}: 1 item"),
        Some(value) => format!("{family}: {value} items"),
        None => format!("{family}: ready"),
    }
}

fn operations_workflow_control_allowed(
    control: &OperationsWorkflowControlState,
    permissions: &[String],
) -> bool {
    if control.mutation_only {
        return operations_permissions_allow_admin(permissions)
            || operations_permissions_contain(permissions, "operations.bulk_review")
            || operations_permissions_contain(permissions, "operations.bulk_actions");
    }
    if control.admin_only {
        return operations_permissions_allow_admin(permissions)
            || match control.id {
                "legal_holds" => {
                    operations_permissions_contain(permissions, "operations.legal_hold")
                }
                "visibility" => {
                    operations_permissions_contain(permissions, "operations.visibility")
                }
                "observability" => {
                    operations_permissions_contain(permissions, "operations.observability")
                }
                "audit" => operations_permissions_contain(permissions, "operations.audit"),
                _ => false,
            };
    }
    operations_permissions_allow_read(permissions)
}

fn operations_workflow_control_hidden(
    control: &OperationsWorkflowControlState,
    permissions: &[String],
) -> bool {
    control.admin_only && !operations_workflow_control_allowed(control, permissions)
}

fn operations_workflow_unavailable_reason(
    control: &OperationsWorkflowControlState,
    allowed: bool,
) -> &'static str {
    if !allowed {
        "Workflow not available"
    } else if control.mutation_only {
        "Select records before bulk review"
    } else {
        ""
    }
}

fn operations_permissions_allow_read(permissions: &[String]) -> bool {
    operations_permissions_allow_admin(permissions)
        || operations_permissions_contain(permissions, "search.read")
        || operations_permissions_contain(permissions, "operations.read")
}

fn operations_permissions_allow_admin(permissions: &[String]) -> bool {
    operations_permissions_contain(permissions, "operations.admin")
        || operations_permissions_contain(permissions, "search.admin")
}

fn operations_permissions_contain(permissions: &[String], needle: &str) -> bool {
    permissions
        .iter()
        .any(|permission| permission.as_str() == needle)
}

fn operations_workflow_set_state(
    workflow_states: RwSignal<Vec<OperationsWorkflowControlState>>,
    id: &'static str,
    state: OperationsWorkflowState,
    summary: &str,
) {
    workflow_states.update(|controls| {
        if let Some(control) = controls.iter_mut().find(|control| control.id == id) {
            control.state = state;
            control.summary = summary.to_string();
        }
    });
}

fn operations_workflow_state_token(state: &OperationsWorkflowState) -> &'static str {
    match state {
        OperationsWorkflowState::Idle => "idle",
        OperationsWorkflowState::Pending => "pending",
        OperationsWorkflowState::Ready => "success",
        OperationsWorkflowState::Failed => "failure",
    }
}

fn operations_workflow_action_state(state: &OperationsWorkflowState) -> &'static str {
    match state {
        OperationsWorkflowState::Pending => "pending",
        OperationsWorkflowState::Ready => "saved",
        OperationsWorkflowState::Failed => "retry",
        OperationsWorkflowState::Idle => "idle",
    }
}

fn operations_export_initial_states() -> Vec<OperationsExportControlState> {
    vec![
        OperationsExportControlState {
            dataset: "command_center",
            label: "command center",
            state: OperationsExportState::Idle,
            download_url: None,
            filename: None,
            content_type: None,
        },
        OperationsExportControlState {
            dataset: "exceptions",
            label: "exceptions",
            state: OperationsExportState::Idle,
            download_url: None,
            filename: None,
            content_type: None,
        },
        OperationsExportControlState {
            dataset: "data_quality",
            label: "data quality",
            state: OperationsExportState::Idle,
            download_url: None,
            filename: None,
            content_type: None,
        },
    ]
}

fn operations_export_control_view(
    control: OperationsExportControlState,
    can_export_operations: RwSignal<bool>,
    export_states: RwSignal<Vec<OperationsExportControlState>>,
    operator_feedback: RwSignal<Option<OperatorActionFeedback>>,
    sort: RwSignal<String>,
    active_queue: RwSignal<String>,
    active_module: RwSignal<Option<String>>,
    ownership_filters: RwSignal<OperationsOwnershipFilters>,
    data: RwSignal<Option<CommandCenterResponse>>,
) -> impl IntoView {
    let dataset = control.dataset;
    let label = control.label;
    let state = control.state;
    let download_url = control.download_url;
    let filename = control.filename;
    let content_type = control.content_type;
    let button_dataset = dataset;
    let button_state = state.clone();
    let button_disabled_state = state.clone();
    let status_state = state.clone();
    let can_export_for_title = can_export_operations;
    let can_export_for_click = can_export_operations;
    let can_export_for_disabled = can_export_operations;
    let export_states_for_click = export_states;
    let operator_feedback_for_click = operator_feedback;

    view! {
        <div
            class="operations-export-control"
            data-export-dataset=dataset
            data-export-state=operations_export_state_token(&status_state)
        >
            <button
                class="operations-export-button operator-action-button"
                type="button"
                data-export-dataset=dataset
                data-export-state=operations_export_state_token(&button_state)
                data-action-state=operations_export_action_state(&button_state)
                title=move || operations_export_permission_denied_message(can_export_for_title.get()).unwrap_or("")
                disabled=move || !can_export_for_disabled.get() || matches!(button_disabled_state, OperationsExportState::Pending)
                on:click=move |_| {
                    if !can_export_for_click.get_untracked() {
                        operations_export_set_state(export_states_for_click, button_dataset, OperationsExportState::Denied, None);
                        operator_feedback_for_click.set(Some(operator_action_feedback(
                            "blocked",
                            "Export not available.",
                            false,
                            true,
                        )));
                        return;
                    }

                    operations_export_set_state(export_states_for_click, button_dataset, OperationsExportState::Pending, None);
                    operator_feedback_for_click.set(Some(operator_action_feedback(
                        "pending",
                        "Preparing export.",
                        false,
                        false,
                    )));
                    let payload = operations_export_payload_for_state(
                        button_dataset,
                        "csv",
                        75,
                        &sort.get_untracked(),
                        &active_queue.get_untracked(),
                        active_module.get_untracked(),
                        &ownership_filters.get_untracked(),
                        data.get_untracked(),
                    );
                    spawn_local(async move {
                        let result = post_operations_export(payload).await;
                        match result {
                            Ok(export) => {
                                operations_export_set_state(
                                    export_states_for_click,
                                    button_dataset,
                                    OperationsExportState::Ready,
                                    Some(export.clone()),
                                );
                                operator_feedback_for_click.set(Some(operator_action_feedback(
                                    "saved",
                                    "Download ready.",
                                    false,
                                    false,
                                )));
                            }
                            Err(code) if code == "operations_export_not_permitted" => {
                                operations_export_set_state(export_states_for_click, button_dataset, OperationsExportState::Denied, None);
                                operator_feedback_for_click.set(Some(operator_action_feedback(
                                    "blocked",
                                    "Export not available.",
                                    false,
                                    true,
                                )));
                            }
                            Err(_) => {
                                operations_export_set_state(export_states_for_click, button_dataset, OperationsExportState::Failed, None);
                                operator_feedback_for_click.set(Some(operator_action_feedback(
                                    "failed",
                                    "Export failed. Retry available.",
                                    true,
                                    false,
                                )));
                            }
                        }
                    });
                }
            >
                {operations_export_control_button_label(label, &state)}
            </button>
            <span class="operations-export-status" data-export-state=operations_export_state_token(&state)>
                {operations_export_status_label(&state)}
            </span>
            {download_url.map(|href| view! {
                <a
                    class="operations-export-download"
                    href=href
                    download=filename.clone().unwrap_or_else(|| "saber-operations-export.csv".to_string())
                    data-content-type=content_type.unwrap_or_else(|| "text/csv; charset=utf-8".to_string())
                >
                    "Download"
                </a>
            })}
        </div>
    }
}

async fn post_operations_export(
    payload: OperationsExportRequest,
) -> Result<OperationsExportResponse, String> {
    let request = Request::post(OPERATIONS_EXPORTS_ROUTE)
        .json(&payload)
        .map_err(|_| "operations_export_request_failed".to_string())?;
    let response = request
        .send()
        .await
        .map_err(|_| "operations_export_request_failed".to_string())?;

    if response.ok() {
        response
            .json::<OperationsExportResponse>()
            .await
            .map_err(|_| "operations_export_response_invalid".to_string())
    } else if response.status() == 403 {
        Err("operations_export_not_permitted".to_string())
    } else {
        Err("operations_export_request_failed".to_string())
    }
}

fn operations_export_payload(dataset: &str, format: &str, limit: i64) -> OperationsExportRequest {
    OperationsExportRequest {
        dataset: operations_export_dataset_token(dataset).to_string(),
        format: operations_export_format_token(format).to_string(),
        filters: serde_json::json!({}),
        selected_record_ids: Vec::new(),
        limit: Some(limit.clamp(1, 1000)),
        reason: "Operations panel export".to_string(),
    }
}

fn operations_export_payload_for_state(
    dataset: &str,
    format: &str,
    limit: i64,
    sort: &str,
    queue: &str,
    module: Option<String>,
    ownership_filters: &OperationsOwnershipFilters,
    data: Option<CommandCenterResponse>,
) -> OperationsExportRequest {
    let mut payload = operations_export_payload(dataset, format, limit);
    payload.filters = serde_json::json!({
        "sort": operations_sort_token(sort),
        "queue": operations_queue_token(queue),
        "module": module.unwrap_or_default(),
        "responsible_role": ownership_filter_token(&ownership_filters.responsible_role),
        "assignment_state": ownership_filter_token(&ownership_filters.assignment_state),
        "assignment_source": ownership_filter_token(&ownership_filters.assignment_source),
        "blocked_state": ownership_filter_token(&ownership_filters.blocked_state),
    });
    payload.selected_record_ids = data
        .map(|payload| {
            payload
                .queue
                .into_iter()
                .map(|item| item.id.trim().to_string())
                .filter(|id| !id.is_empty())
                .take(100)
                .collect()
        })
        .unwrap_or_default();
    payload
}

fn operations_export_dataset_token(value: &str) -> &'static str {
    match value.trim() {
        "exceptions" => "exceptions",
        "data_quality" => "data_quality",
        _ => "command_center",
    }
}

fn operations_export_format_token(value: &str) -> &'static str {
    match value.trim().to_ascii_lowercase().as_str() {
        "json" => "json",
        "excel" | "xls" | "xlsx" => "excel",
        _ => "csv",
    }
}

fn operations_queue_token(value: &str) -> &'static str {
    match value.trim() {
        "blocked" => "blocked",
        "due_soon" => "due_soon",
        "unassigned" => "unassigned",
        "revenue" => "revenue",
        _ => "all",
    }
}

fn operations_permissions_allow_export(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "operations.export" | "operations.admin" | "search.admin"
        )
    })
}

fn operations_permissions_allow_owner_assignment(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "operations.command_center.assign_owner"
                | "operations.exceptions.write"
                | "operations.admin"
                | "search.admin"
        )
    })
}

fn operations_permissions_allow_mark_reviewed(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "operations.command_center.mark_reviewed"
                | "operations.exceptions.write"
                | "operations.admin"
                | "search.admin"
        )
    })
}

fn operations_permissions_allow_escalation(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "operations.command_center.escalate"
                | "operations.exceptions.write"
                | "operations.admin"
                | "search.admin"
        )
    })
}

fn operations_permissions_allow_snooze(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "operations.command_center.snooze"
                | "operations.exceptions.write"
                | "operations.admin"
                | "search.admin"
        )
    })
}

fn operations_permissions_allow_request_update(permissions: &[String]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission.as_str(),
            "operations.command_center.request_update"
                | "operations.exceptions.write"
                | "operations.admin"
                | "search.admin"
        )
    })
}

fn command_center_assign_owner_route(item_id: &str) -> String {
    format!(
        "/api/operations/command-center/{}/assign-owner",
        command_center_path_segment(item_id)
    )
}

fn command_center_escalate_route(item_id: &str) -> String {
    format!(
        "/api/operations/command-center/{}/escalate",
        command_center_path_segment(item_id)
    )
}

fn command_center_snooze_route(item_id: &str) -> String {
    format!(
        "/api/operations/command-center/{}/snooze",
        command_center_path_segment(item_id)
    )
}

fn command_center_request_update_route(item_id: &str) -> String {
    format!(
        "/api/operations/command-center/{}/request-update",
        command_center_path_segment(item_id)
    )
}

fn command_center_mark_reviewed_route(item_id: &str) -> String {
    format!(
        "/api/operations/command-center/{}/mark-reviewed",
        command_center_path_segment(item_id)
    )
}

fn command_center_path_segment(value: &str) -> String {
    value
        .trim()
        .replace('%', "%25")
        .replace('/', "%2F")
        .replace('?', "%3F")
        .replace('#', "%23")
}

fn command_center_assign_owner_payload(
    item: &CommandCenterItem,
    owner: &str,
    reason: &str,
) -> CommandCenterAssignOwnerRequest {
    CommandCenterAssignOwnerRequest {
        owner: owner.trim().to_string(),
        reason: reason.trim().to_string(),
        expected_owner: Some(item.assigned_owner.clone()),
    }
}

fn command_center_mark_reviewed_payload(
    item: &CommandCenterItem,
    reason: &str,
) -> CommandCenterMarkReviewedRequest {
    CommandCenterMarkReviewedRequest {
        reason: reason.trim().to_string(),
        expected_source_hash: item.review_source_hash.trim().to_string(),
    }
}

fn command_center_escalation_payload(
    manager_queue: &str,
    reason_code: &str,
    reason: &str,
    severity: &str,
    next_action: &str,
    due_time: &str,
) -> CommandCenterEscalationRequest {
    CommandCenterEscalationRequest {
        manager_queue: manager_queue.trim().to_string(),
        reason_code: reason_code.trim().to_string(),
        reason: reason.trim().to_string(),
        severity: severity.trim().to_string(),
        next_action: next_action.trim().to_string(),
        due_time: due_time.trim().to_string(),
    }
}

fn command_center_snooze_payload(snoozed_until: &str, reason: &str) -> CommandCenterSnoozeRequest {
    CommandCenterSnoozeRequest {
        snoozed_until: snoozed_until.trim().to_string(),
        reason: reason.trim().to_string(),
    }
}

fn command_center_request_update_payload(
    channel: &str,
    requested_party: &str,
    due_time: &str,
    message_template: &str,
    reason: &str,
) -> CommandCenterRequestUpdateRequest {
    CommandCenterRequestUpdateRequest {
        channel: channel.trim().to_string(),
        requested_party: requested_party.trim().to_string(),
        due_time: due_time.trim().to_string(),
        message_template: message_template.trim().to_string(),
        reason: reason.trim().to_string(),
    }
}

async fn post_command_center_owner_assignment(
    item_id: &str,
    payload: CommandCenterAssignOwnerRequest,
) -> Result<CommandCenterAssignOwnerResponse, String> {
    let request = Request::post(&command_center_assign_owner_route(item_id))
        .header("x-sabertms-csrf", COMMAND_CENTER_ASSIGN_OWNER_CSRF)
        .header(
            "idempotency-key",
            &format!(
                "command-center-owner-{}-{}",
                command_center_path_segment(item_id),
                js_sys::Date::now() as i64
            ),
        )
        .json(&payload)
        .map_err(|_| "operations_command_center_owner_assignment_request_failed".to_string())?;
    let response = request
        .send()
        .await
        .map_err(|_| "operations_command_center_owner_assignment_request_failed".to_string())?;
    if response.ok() {
        response
            .json::<CommandCenterAssignOwnerResponse>()
            .await
            .map_err(|_| "operations_command_center_owner_assignment_response_failed".to_string())
    } else {
        Err(command_center_assignment_error_code(response.status()))
    }
}

async fn post_command_center_mark_reviewed(
    item_id: &str,
    payload: CommandCenterMarkReviewedRequest,
) -> Result<CommandCenterMarkReviewedResponse, String> {
    let request = Request::post(&command_center_mark_reviewed_route(item_id))
        .header("x-sabertms-csrf", COMMAND_CENTER_MARK_REVIEWED_CSRF)
        .header(
            "idempotency-key",
            &format!(
                "command-center-review-{}-{}",
                command_center_path_segment(item_id),
                js_sys::Date::now() as i64
            ),
        )
        .json(&payload)
        .map_err(|_| "operations_command_center_review_request_failed".to_string())?;
    let response = request
        .send()
        .await
        .map_err(|_| "operations_command_center_review_request_failed".to_string())?;
    if response.ok() {
        response
            .json::<CommandCenterMarkReviewedResponse>()
            .await
            .map_err(|_| "operations_command_center_review_response_failed".to_string())
    } else {
        Err(command_center_review_error_code(response.status()))
    }
}

async fn post_command_center_escalation(
    item_id: &str,
    payload: CommandCenterEscalationRequest,
) -> Result<CommandCenterEscalationResponse, String> {
    let request = Request::post(&command_center_escalate_route(item_id))
        .header("x-sabertms-csrf", COMMAND_CENTER_ESCALATE_CSRF)
        .header(
            "idempotency-key",
            &format!(
                "command-center-escalate-{}-{}",
                command_center_path_segment(item_id),
                js_sys::Date::now() as i64
            ),
        )
        .json(&payload)
        .map_err(|_| "operations_command_center_escalation_request_failed".to_string())?;
    let response = request
        .send()
        .await
        .map_err(|_| "operations_command_center_escalation_request_failed".to_string())?;
    if response.ok() {
        response
            .json::<CommandCenterEscalationResponse>()
            .await
            .map_err(|_| "operations_command_center_escalation_response_failed".to_string())
    } else {
        Err(command_center_escalation_error_code(response.status()))
    }
}

async fn post_command_center_snooze(
    item_id: &str,
    payload: CommandCenterSnoozeRequest,
) -> Result<CommandCenterSnoozeResponse, String> {
    let request = Request::post(&command_center_snooze_route(item_id))
        .header("x-sabertms-csrf", COMMAND_CENTER_SNOOZE_CSRF)
        .header(
            "idempotency-key",
            &format!(
                "command-center-snooze-{}-{}",
                command_center_path_segment(item_id),
                js_sys::Date::now() as i64
            ),
        )
        .json(&payload)
        .map_err(|_| "operations_command_center_snooze_request_failed".to_string())?;
    let response = request
        .send()
        .await
        .map_err(|_| "operations_command_center_snooze_request_failed".to_string())?;
    if response.ok() {
        response
            .json::<CommandCenterSnoozeResponse>()
            .await
            .map_err(|_| "operations_command_center_snooze_response_failed".to_string())
    } else {
        Err(command_center_snooze_error_code(response.status()))
    }
}

async fn post_command_center_request_update(
    item_id: &str,
    payload: CommandCenterRequestUpdateRequest,
) -> Result<CommandCenterRequestUpdateResponse, String> {
    let request = Request::post(&command_center_request_update_route(item_id))
        .header("x-sabertms-csrf", COMMAND_CENTER_REQUEST_UPDATE_CSRF)
        .header(
            "idempotency-key",
            &format!(
                "command-center-request-update-{}-{}",
                command_center_path_segment(item_id),
                js_sys::Date::now() as i64
            ),
        )
        .json(&payload)
        .map_err(|_| "operations_command_center_request_update_request_failed".to_string())?;
    let response = request
        .send()
        .await
        .map_err(|_| "operations_command_center_request_update_request_failed".to_string())?;
    if response.ok() {
        response
            .json::<CommandCenterRequestUpdateResponse>()
            .await
            .map_err(|_| "operations_command_center_request_update_response_failed".to_string())
    } else {
        Err(command_center_request_update_error_code(response.status()))
    }
}

fn apply_command_center_assignment_response(
    data: RwSignal<Option<CommandCenterResponse>>,
    selected_item: RwSignal<Option<CommandCenterItem>>,
    response: &CommandCenterAssignOwnerResponse,
) {
    data.update(|payload| {
        if let Some(payload) = payload {
            for item in &mut payload.queue {
                if item.id == response.item_id || item.record_id == response.record_id {
                    apply_command_center_assignment_to_item(item, response);
                }
            }
        }
    });
    selected_item.update(|selected| {
        if let Some(item) = selected {
            if item.id == response.item_id || item.record_id == response.record_id {
                apply_command_center_assignment_to_item(item, response);
            }
        }
    });
}

fn apply_command_center_assignment_to_item(
    item: &mut CommandCenterItem,
    response: &CommandCenterAssignOwnerResponse,
) {
    item.assigned_owner = response.assigned_owner.clone();
    item.assignment_state = response.assignment_state.clone();
    item.assignment_source = response.assignment_source.clone();
    item.blocked_state = response.blocked_state.clone();
}

fn apply_command_center_review_response(
    data: RwSignal<Option<CommandCenterResponse>>,
    selected_item: RwSignal<Option<CommandCenterItem>>,
    response: &CommandCenterMarkReviewedResponse,
) {
    data.update(|payload| {
        if let Some(payload) = payload {
            for item in &mut payload.queue {
                if item.id == response.item_id || item.record_id == response.record_id {
                    apply_command_center_review_to_item(item, response);
                }
            }
        }
    });
    selected_item.update(|selected| {
        if let Some(item) = selected {
            if item.id == response.item_id || item.record_id == response.record_id {
                apply_command_center_review_to_item(item, response);
            }
        }
    });
}

fn apply_command_center_review_to_item(
    item: &mut CommandCenterItem,
    response: &CommandCenterMarkReviewedResponse,
) {
    item.review_state = response.review_state.clone();
    item.reviewed_by = Some(response.reviewed_by.clone());
    item.reviewed_at = Some(response.reviewed_at.clone());
    item.review_reason = Some(response.reason.clone());
    item.review_source_hash = response.source_hash.clone();
}

fn apply_command_center_escalation_response(
    data: RwSignal<Option<CommandCenterResponse>>,
    selected_item: RwSignal<Option<CommandCenterItem>>,
    response: &CommandCenterEscalationResponse,
) {
    data.update(|payload| {
        if let Some(payload) = payload {
            for item in &mut payload.queue {
                if item.id == response.item_id || item.record_id == response.record_id {
                    apply_command_center_escalation_to_item(item, response);
                }
            }
        }
    });
    selected_item.update(|selected| {
        if let Some(item) = selected {
            if item.id == response.item_id || item.record_id == response.record_id {
                apply_command_center_escalation_to_item(item, response);
            }
        }
    });
}

fn apply_command_center_escalation_to_item(
    item: &mut CommandCenterItem,
    response: &CommandCenterEscalationResponse,
) {
    item.escalation_state = response.escalation_state.clone();
    item.escalation_owner = response.escalation_owner.clone();
    item.escalation_reason_code = Some(response.reason_code.clone());
    item.escalation_reason = Some(response.reason.clone());
    item.escalation_due_time = Some(response.due_time.clone());
    item.severity = response.severity.clone();
    item.next_action = response.next_action.clone();
}

fn apply_command_center_snooze_response(
    data: RwSignal<Option<CommandCenterResponse>>,
    selected_item: RwSignal<Option<CommandCenterItem>>,
    response: &CommandCenterSnoozeResponse,
) {
    data.update(|payload| {
        if let Some(payload) = payload {
            for item in &mut payload.queue {
                if item.id == response.item_id || item.record_id == response.record_id {
                    apply_command_center_snooze_to_item(item, response);
                }
            }
        }
    });
    selected_item.update(|selected| {
        if let Some(item) = selected {
            if item.id == response.item_id || item.record_id == response.record_id {
                apply_command_center_snooze_to_item(item, response);
            }
        }
    });
}

fn apply_command_center_snooze_to_item(
    item: &mut CommandCenterItem,
    response: &CommandCenterSnoozeResponse,
) {
    item.snooze_state = response.snooze_state.clone();
    item.snoozed_by = Some(response.snoozed_by.clone());
    item.snoozed_until = Some(response.snoozed_until.clone());
    item.snooze_reason = Some(response.reason.clone());
}

fn apply_command_center_request_update_response(
    data: RwSignal<Option<CommandCenterResponse>>,
    selected_item: RwSignal<Option<CommandCenterItem>>,
    response: &CommandCenterRequestUpdateResponse,
) {
    data.update(|payload| {
        if let Some(payload) = payload {
            for item in &mut payload.queue {
                if item.id == response.item_id || item.record_id == response.record_id {
                    apply_command_center_request_update_to_item(item, response);
                }
            }
        }
    });
    selected_item.update(|selected| {
        if let Some(item) = selected {
            if item.id == response.item_id || item.record_id == response.record_id {
                apply_command_center_request_update_to_item(item, response);
            }
        }
    });
}

fn apply_command_center_request_update_to_item(
    item: &mut CommandCenterItem,
    response: &CommandCenterRequestUpdateResponse,
) {
    item.update_request_state = response.update_request_state.clone();
    item.last_update_requested_party = Some(response.requested_party.clone());
    item.last_update_request_channel = Some(response.channel.clone());
    item.last_update_request_due_time = Some(response.due_time.clone());
    item.last_update_request_template = Some(response.message_template.clone());
    item.last_update_requested_by = Some(response.requested_by.clone());
    item.last_update_requested_at = Some(response.requested_at.clone());
}

fn command_center_snooze_blocked(item: &CommandCenterItem) -> bool {
    let module = item.module.trim().to_ascii_lowercase();
    let role = item.responsible_role.trim().to_ascii_lowercase();
    let blocked_state = item.blocked_state.trim().to_ascii_lowercase();
    matches!(module.as_str(), "safety" | "compliance" | "security")
        || item.severity.trim().eq_ignore_ascii_case("critical")
        || matches!(
            item.customer_priority.trim().to_ascii_lowercase().as_str(),
            "critical" | "expedite" | "vip"
        )
        || ((module == "billing" || role == "billing")
            && matches!(
                blocked_state.as_str(),
                "ownership_blocked" | "billing_hold" | "hold"
            ))
}

fn command_center_snooze_error_code(status: u16) -> String {
    match status {
        401 => "authentication_required",
        403 => "operations_command_center_snooze_not_permitted",
        404 => "operations_command_center_item_not_found",
        422 => "operations_command_center_snooze_blocked",
        _ => "operations_command_center_snooze_failed",
    }
    .to_string()
}

fn command_center_snooze_error_message(code: &str) -> &'static str {
    match code {
        "operations_command_center_snooze_blocked" => {
            "This work cannot be snoozed because policy requires active review."
        }
        "operations_command_center_snooze_not_permitted" => "Snooze is not permitted.",
        "operations_command_center_item_not_found" => "Selected work is no longer available.",
        _ => "Snooze failed. Retry available.",
    }
}

fn command_center_request_update_error_code(status: u16) -> String {
    match status {
        401 => "authentication_required",
        403 => "operations_command_center_request_update_not_permitted",
        404 => "operations_command_center_item_not_found",
        429 => "operations_command_center_request_update_rate_limited",
        _ => "operations_command_center_request_update_failed",
    }
    .to_string()
}

fn command_center_request_update_error_message(code: &str) -> &'static str {
    match code {
        "operations_command_center_request_update_rate_limited" => {
            "An update was already requested recently."
        }
        "operations_command_center_request_update_not_permitted" => {
            "Request update is not permitted."
        }
        "operations_command_center_item_not_found" => "Selected work is no longer available.",
        _ => "Update request failed. Retry available.",
    }
}

fn command_center_escalation_error_code(status: u16) -> String {
    match status {
        401 => "authentication_required",
        403 => "operations_command_center_escalation_not_permitted",
        404 => "operations_command_center_item_not_found",
        409 => "operations_command_center_escalation_duplicate",
        _ => "operations_command_center_escalation_failed",
    }
    .to_string()
}

fn command_center_escalation_error_message(code: &str) -> &'static str {
    match code {
        "operations_command_center_escalation_duplicate" => {
            "An active escalation already exists for this work."
        }
        "operations_command_center_escalation_not_permitted" => "Escalation is not permitted.",
        "operations_command_center_item_not_found" => "Selected work is no longer available.",
        "operations_command_center_escalation_stale" => {
            "Work changed since selection. Refresh and escalate again."
        }
        _ => "Escalation failed. Retry available.",
    }
}

fn command_center_review_error_code(status: u16) -> String {
    match status {
        401 => "authentication_required",
        403 => "operations_command_center_review_not_permitted",
        404 => "operations_command_center_item_not_found",
        409 => "operations_command_center_review_stale",
        422 => "operations_command_center_review_blocked",
        _ => "operations_command_center_review_failed",
    }
    .to_string()
}

fn command_center_review_error_message(code: &str) -> &'static str {
    match code {
        "operations_command_center_review_stale" => {
            "Work changed since selection. Refresh and review again."
        }
        "operations_command_center_review_not_permitted" => "Review action is not permitted.",
        "operations_command_center_item_not_found" => "Selected work is no longer available.",
        "operations_command_center_review_blocked" => "This source must be handled in its module.",
        _ => "Review action failed. Retry available.",
    }
}

fn command_center_assignment_error_code(status: u16) -> String {
    match status {
        401 => "authentication_required",
        403 => "operations_command_center_owner_assignment_not_permitted",
        404 => "operations_command_center_item_not_found",
        409 => "operations_command_center_owner_assignment_stale",
        _ => "operations_command_center_owner_assignment_failed",
    }
    .to_string()
}

fn command_center_assignment_error_message(code: &str) -> &'static str {
    match code {
        "operations_command_center_owner_assignment_stale" => {
            "Owner changed since selection. Refresh and retry."
        }
        "operations_command_center_owner_assignment_not_permitted" => {
            "Owner assignment is not permitted."
        }
        "operations_command_center_item_not_found" => "Selected work is no longer available.",
        _ => "Owner assignment failed. Retry available.",
    }
}

fn operations_export_permission_denied_message(can_export: bool) -> Option<&'static str> {
    if can_export {
        None
    } else {
        Some("Export not available")
    }
}

fn operations_export_set_state(
    export_states: RwSignal<Vec<OperationsExportControlState>>,
    dataset: &'static str,
    state: OperationsExportState,
    response: Option<OperationsExportResponse>,
) {
    export_states.update(|controls| {
        if let Some(control) = controls
            .iter_mut()
            .find(|control| control.dataset == dataset)
        {
            control.state = state;
            control.download_url = response
                .as_ref()
                .map(|response| response.download_url.clone());
            control.filename = response.as_ref().map(|response| response.filename.clone());
            control.content_type = response.map(|response| response.content_type);
        }
    });
}

fn operations_export_button_label(title_case: bool, state: &OperationsExportState) -> &'static str {
    match state {
        OperationsExportState::Pending => "Exporting",
        OperationsExportState::Ready => "Download ready",
        OperationsExportState::Failed => "Retry export",
        OperationsExportState::Denied => "Export not available",
        OperationsExportState::Idle if title_case => "Export Command Center",
        OperationsExportState::Idle => "Export command center",
    }
}

fn operations_export_control_button_label(
    label: &'static str,
    state: &OperationsExportState,
) -> String {
    match state {
        OperationsExportState::Idle => format!("Export {label}"),
        _ => operations_export_button_label(false, state).to_string(),
    }
}

fn operations_export_status_label(state: &OperationsExportState) -> &'static str {
    match state {
        OperationsExportState::Pending => "Pending",
        OperationsExportState::Ready => "Ready",
        OperationsExportState::Failed => "Failed",
        OperationsExportState::Denied => "Denied",
        OperationsExportState::Idle => "Ready",
    }
}

fn operations_export_state_token(state: &OperationsExportState) -> &'static str {
    match state {
        OperationsExportState::Idle => "idle",
        OperationsExportState::Pending => "pending",
        OperationsExportState::Ready => "success",
        OperationsExportState::Failed => "failure",
        OperationsExportState::Denied => "disabled",
    }
}

fn operations_export_action_state(state: &OperationsExportState) -> &'static str {
    match state {
        OperationsExportState::Pending => "pending",
        OperationsExportState::Failed => "retry",
        OperationsExportState::Denied => "blocked",
        OperationsExportState::Ready => "saved",
        OperationsExportState::Idle => "idle",
    }
}

fn operations_standard_state_kind(message: Option<&str>, has_filters: bool) -> &'static str {
    let normalized = message.unwrap_or_default().to_ascii_lowercase();
    if normalized.contains("permission")
        || normalized.contains("denied")
        || normalized.contains("unauthorized")
        || normalized.contains("forbidden")
    {
        "denied"
    } else if normalized.contains("degraded")
        || normalized.contains("partial")
        || normalized.contains("stale")
    {
        "degraded"
    } else if normalized.contains("unavailable") || normalized.contains("failed") {
        "error"
    } else if has_filters {
        "no-results"
    } else {
        "empty"
    }
}

fn operations_standard_state(kind: &'static str) -> OperationsStandardState {
    match kind {
        "loading" => OperationsStandardState {
            kind: "loading",
            label: "Loading",
            detail: "Loading current work.",
            next_step: "Keep this view open.",
        },
        "degraded" => OperationsStandardState {
            kind: "degraded",
            label: "Degraded",
            detail: "Some data is partially available.",
            next_step: "Use current rows and retry paused actions later.",
        },
        "denied" => OperationsStandardState {
            kind: "denied",
            label: "Permission denied",
            detail: "This work is not available for your account.",
            next_step: "Ask an administrator to review access.",
        },
        "no-results" => OperationsStandardState {
            kind: "no-results",
            label: "No matching results",
            detail: "No records match the current filters.",
            next_step: "Adjust filters or clear the selected module.",
        },
        "error" => OperationsStandardState {
            kind: "error",
            label: "Request failed",
            detail: "The work queue could not be refreshed.",
            next_step: "Retry when the service is available.",
        },
        _ => OperationsStandardState {
            kind: "empty",
            label: "No records",
            detail: "No work is waiting in this view.",
            next_step: "Refresh or switch queues.",
        },
    }
}

fn operations_empty_production_account_state() -> OperationsStandardState {
    operations_standard_state("empty")
}

fn operations_empty_module_summary_cards() -> Vec<CommandCenterModule> {
    [
        ("loads", "Loads"),
        ("tasks", "Tasks"),
        ("edi_tenders", "EDI / Tenders"),
        ("tracking", "Tracking"),
        ("documents", "Documents"),
        ("load_boards", "Load Boards"),
        ("ltl_orders", "LTL Orders"),
    ]
    .into_iter()
    .map(|(module, label)| CommandCenterModule {
        module: module.to_string(),
        label: label.to_string(),
        count: 0,
        blockers: 0,
    })
    .collect()
}

fn operations_empty_production_account_is_safe(payload: &CommandCenterResponse) -> bool {
    payload.queue.is_empty()
        && payload.next_cursor.is_none()
        && payload.modules.len() == operations_empty_module_summary_cards().len()
        && payload
            .modules
            .iter()
            .all(|module| module.count == 0 && module.blockers == 0)
        && operations_standard_state_copy_is_safe(operations_empty_production_account_state())
}

fn operations_large_data_contract_payload(row_count: usize) -> CommandCenterResponse {
    let modules = operations_empty_module_summary_cards()
        .into_iter()
        .enumerate()
        .map(|(index, mut module)| {
            let base = row_count / 7;
            let extra = usize::from(index < row_count % 7);
            module.count = base + extra;
            module.blockers = module.count / 4;
            module
        })
        .collect::<Vec<_>>();
    let module_tokens = [
        ("loads", "Loads"),
        ("tasks", "Tasks"),
        ("edi_tenders", "EDI / Tenders"),
        ("tracking", "Tracking"),
        ("documents", "Documents"),
        ("load_boards", "Load Boards"),
        ("ltl_orders", "LTL Orders"),
    ];
    let queue = (0..row_count)
        .map(|index| {
            let (module, label) = module_tokens[index % module_tokens.len()];
            CommandCenterItem {
                id: format!("ops-{index:03}"),
                record_id: format!("record-{index:03}"),
                module: module.to_string(),
                label: label.to_string(),
                source_route: format!("/{module}"),
                title: format!("Production work item {index:03}"),
                status: if index % 4 == 0 { "blocked" } else { "open" }.to_string(),
                urgency: if index % 5 == 0 { "high" } else { "normal" }.to_string(),
                sla_risk: if index % 3 == 0 { "due_soon" } else { "watch" }.to_string(),
                customer_priority: if index % 6 == 0 {
                    "critical"
                } else {
                    "standard"
                }
                .to_string(),
                revenue_impact: "restricted".to_string(),
                assigned_owner: if index % 8 == 0 {
                    "Unassigned"
                } else {
                    "Operations"
                }
                .to_string(),
                due_time: Some(format!(
                    "2026-06-{:02}T{:02}:00:00Z",
                    (index % 28) + 1,
                    index % 24
                )),
                blocking_state: if index % 4 == 0 { "blocked" } else { "clear" }.to_string(),
                customer: Some("Production Customer".to_string()),
                carrier: Some("Assigned Carrier".to_string()),
                severity: if index % 4 == 0 { "high" } else { "normal" }.to_string(),
                next_action: "Review".to_string(),
                responsible_role: "dispatcher".to_string(),
                assignment_state: if index % 8 == 0 {
                    "manual_assignment_required"
                } else {
                    "assigned"
                }
                .to_string(),
                assignment_source: if index % 8 == 0 {
                    "fallback_queue"
                } else {
                    "record_owner"
                }
                .to_string(),
                blocked_state: if index % 4 == 0 {
                    "ownership_blocked"
                } else {
                    "clear"
                }
                .to_string(),
                escalation_owner: None,
                escalation_reason_code: None,
                escalation_reason: None,
                escalation_due_time: None,
                sla_timer_kind: "operations_deadline".to_string(),
                sla_timer_state: if index % 3 == 0 {
                    "due_soon"
                } else {
                    "scheduled"
                }
                .to_string(),
                sla_timer_due_time: Some(format!(
                    "2026-06-{:02}T{:02}:30:00Z",
                    (index % 28) + 1,
                    index % 24
                )),
                escalation_state: if index % 8 == 0 {
                    "supervisor_review"
                } else {
                    "not_required"
                }
                .to_string(),
                review_state: "not_reviewed".to_string(),
                reviewed_by: None,
                reviewed_at: None,
                review_reason: None,
                review_source_hash:
                    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_string(),
                snooze_state: "not_snoozed".to_string(),
                snoozed_by: None,
                snoozed_until: None,
                snooze_reason: None,
                update_request_state: "none".to_string(),
                last_update_requested_party: None,
                last_update_request_channel: None,
                last_update_request_due_time: None,
                last_update_request_template: None,
                last_update_requested_by: None,
                last_update_requested_at: None,
            }
        })
        .collect::<Vec<_>>();

    CommandCenterResponse {
        modules,
        queue,
        next_cursor: (row_count >= 75).then_some(row_count as i64),
    }
}

fn operations_large_data_contract_is_stable(
    payload: &CommandCenterResponse,
    selected_id: &str,
) -> bool {
    payload.queue.len() >= 75
        && payload.modules.iter().all(|module| module.count > 0)
        && payload
            .queue
            .iter()
            .any(|item| item.id == selected_id && !item.title.trim().is_empty())
        && payload.next_cursor.is_some()
        && payload.queue.iter().all(|item| {
            !item.id.trim().is_empty()
                && !item.label.trim().is_empty()
                && !item.next_action.trim().is_empty()
                && operations_standard_state_copy_is_safe(OperationsStandardState {
                    kind: "large-data",
                    label: "Large data",
                    detail: "Production rows stay in the route-owned scroll container.",
                    next_step: "Use filters, sort, and next page without losing selection.",
                })
        })
}

fn operations_standard_state_copy_is_safe(state: OperationsStandardState) -> bool {
    [state.label, state.detail, state.next_step]
        .into_iter()
        .all(|text| {
            !text.contains("/api/")
                && !text.contains("::")
                && !text.to_ascii_lowercase().contains("sql")
                && !text.to_ascii_lowercase().contains("stack")
                && !text.split_whitespace().any(|part| {
                    let trimmed =
                        part.trim_matches(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_');
                    trimmed.contains('_') && trimmed.chars().any(|ch| ch.is_ascii_alphabetic())
                })
        })
}

fn operations_standard_state_view(state: OperationsStandardState) -> impl IntoView {
    debug_assert!(operations_standard_state_copy_is_safe(state));
    let class_name = format!("operations-state-standard operations-state-{}", state.kind);
    view! {
        <div class=class_name data-state=state.kind role="status">
            <strong>{state.label}</strong>
            <span>{state.detail}</span>
            <small>{state.next_step}</small>
        </div>
    }
}

fn module_card(
    module: CommandCenterModule,
    active_module: RwSignal<Option<String>>,
) -> impl IntoView {
    let module_key = module.module;
    let module_key_for_active = module_key.clone();
    let module_key_for_click = module_key.clone();
    let label = module.label;
    let count = module.count;
    let blockers = module.blockers;
    let class_name = if blockers > 0 {
        "operations-module-kpi operations-module-card has-blockers"
    } else {
        "operations-module-kpi operations-module-card"
    };
    view! {
        <button
            class=class_name
            class:active=move || active_module.get().as_deref() == Some(module_key_for_active.as_str())
            type="button"
            data-module=module_key.clone()
            aria-pressed=move || active_module.get().as_deref() == Some(module_key.as_str())
            on:click=move |_| {
                active_module.update(|active| {
                    if active.as_deref() == Some(module_key_for_click.as_str()) {
                        *active = None;
                    } else {
                        *active = Some(module_key_for_click.clone());
                    }
                });
            }
            >
            <span>{label}</span>
            <strong>{count}</strong>
            <small>{blocker_label(blockers)}</small>
            <em class="operations-module-severity">{module_severity_label(blockers)}</em>
        </button>
    }
}

fn blocker_label(blockers: usize) -> String {
    match blockers {
        0 => "No blockers".to_string(),
        1 => "1 blocker".to_string(),
        count => format!("{count} blockers"),
    }
}

fn module_severity_label(blockers: usize) -> &'static str {
    if blockers == 0 {
        "Clear"
    } else {
        "Blocked"
    }
}

fn command_center_table(
    loading: bool,
    error: Option<String>,
    queue: Option<Vec<CommandCenterItem>>,
    selected_item: RwSignal<Option<CommandCenterItem>>,
) -> impl IntoView {
    if loading {
        return operations_standard_state_view(operations_standard_state("loading")).into_view();
    }
    if let Some(message) = error {
        let kind = operations_standard_state_kind(Some(&message), false);
        return operations_standard_state_view(operations_standard_state(kind)).into_view();
    }
    let queue = queue.unwrap_or_default();
    if queue.is_empty() {
        return operations_standard_state_view(operations_standard_state("empty")).into_view();
    }

    view! {
        <div class="table-wrap operations-table-scroll">
            <table class="command-center-table">
                <colgroup>
                    <col class="command-center-col-urgency" />
                    <col class="command-center-col-module" />
                    <col class="command-center-col-work" />
                    <col class="command-center-col-customer" />
                    <col class="command-center-col-owner" />
                    <col class="command-center-col-due" />
                    <col class="command-center-col-action" />
                </colgroup>
                <thead>
                    <tr>
                        <th>"Urgency"</th>
                        <th>"Module"</th>
                        <th>"Work"</th>
                        <th>"Customer"</th>
                        <th>"Owner"</th>
                        <th>"Due"</th>
                        <th>"Next Action"</th>
                    </tr>
                </thead>
                <tbody>
                    {queue.into_iter().map(|item| {
                        let selected_for_click = item.clone();
                        let selected_for_key = item.clone();
                        let selected_record_id_for_class = item.id.clone();
                        let selected_record_id_for_aria = item.id.clone();
                        let record_id = item.id.clone();
                        let module = item.module.clone();
                        let label = item.label.clone();
                        let source_route = item.source_route.clone();
                        let title = item.title.clone();
                        let status = operator_label(&item.status);
                        let urgency = operator_label(&item.urgency);
                        let sla = operator_label(&item.sla_risk);
                        let severity = operator_label(&item.severity);
                        let owner = item.assigned_owner.clone();
                        let ownership_detail = ownership_detail_label(
                            &item.responsible_role,
                            &item.assignment_state,
                            &item.assignment_source,
                            &item.blocked_state,
                        );
                        let due = optional_text(item.due_time.clone());
                        let compact_due = compact_datetime(&due);
                        let customer = optional_text(item.customer.clone());
                        let carrier = optional_text(item.carrier.clone());
                        let priority = operator_label(&item.customer_priority);
                        let revenue = item.revenue_impact.clone();
                        let blocker = operator_label(&item.blocking_state);
                        let next_action = item.next_action.clone();

                        view! {
                            <tr
                                class="command-center-row"
                                class:command-center-row-selected=move || selected_item.get().as_ref().map(|selected| selected.id.as_str()) == Some(selected_record_id_for_class.as_str())
                                data-record-id=record_id
                                data-module=module.clone()
                                tabindex="0"
                                aria-selected=move || selected_item.get().as_ref().map(|selected| selected.id.as_str()) == Some(selected_record_id_for_aria.as_str())
                                on:click=move |_| selected_item.set(Some(selected_for_click.clone()))
                                on:keydown=move |event| {
                                    let key = event.key();
                                    if key == "Enter" || key == " " {
                                        event.prevent_default();
                                        selected_item.set(Some(selected_for_key.clone()));
                                    }
                                }
                            >
                                <td class="command-center-cell command-center-urgency-cell" title=format!("{urgency} - {sla} - {severity}")>
                                    <span>{urgency}</span>
                                    <span class="muted-line">{format!("{sla} / {severity}")}</span>
                                </td>
                                <td class="command-center-cell command-center-module-cell" title=label.clone()>{label}</td>
                                <td class="command-center-cell command-center-work-cell" title=format!("{title} - {status}")>
                                    <a class="table-link" href=source_route>{title}</a>
                                    <span class="muted-line">{status}</span>
                                </td>
                                <td class="command-center-cell command-center-customer-cell" title=format!("{customer} - {carrier}")>
                                    <span>{customer}</span>
                                    <span class="muted-line">{carrier}</span>
                                </td>
                                <td class="command-center-cell command-center-owner-cell" title=format!("{owner} - {ownership_detail}")>
                                    <span>{owner}</span>
                                    <span class="muted-line">{ownership_detail}</span>
                                </td>
                                <td class="command-center-cell" title=due>{compact_due}</td>
                                <td class="command-center-cell command-center-action-cell" title=format!("{next_action} - {priority} - {revenue} - {blocker}")>
                                    <span>{next_action}</span>
                                    <span class="muted-line">{format!("{priority} / {blocker}")}</span>
                                </td>
                            </tr>
                        }
                    }).collect_view()}
                </tbody>
            </table>
        </div>
    }.into_view()
}

fn operations_inspector(
    selected_item: RwSignal<Option<CommandCenterItem>>,
    data: RwSignal<Option<CommandCenterResponse>>,
    permissions: RwSignal<Vec<String>>,
    operator_feedback: RwSignal<Option<OperatorActionFeedback>>,
    next_cursor: Option<i64>,
) -> View {
    if let Some(item) = selected_item.get() {
        let status = operator_label(&item.status);
        let urgency = operator_label(&item.urgency);
        let sla = operator_label(&item.sla_risk);
        let priority = operator_label(&item.customer_priority);
        let blocker = operator_label(&item.blocking_state);
        let due = optional_text(item.due_time.clone());
        let customer = optional_text(item.customer.clone());
        let carrier = optional_text(item.carrier.clone());
        let record_id = if item.record_id.trim().is_empty() {
            item.id.clone()
        } else {
            item.record_id.clone()
        };
        let source_route = item.source_route.clone();
        let source_module = item.label.clone();
        let sla_timer = sla_timer_label(
            &item.sla_timer_kind,
            &item.sla_timer_state,
            item.sla_timer_due_time.as_deref(),
        );
        let escalation = operator_label(&item.escalation_state);
        let ownership_detail = ownership_detail_label(
            &item.responsible_role,
            &item.assignment_state,
            &item.assignment_source,
            &item.blocked_state,
        );
        let can_assign_owner = operations_permissions_allow_owner_assignment(&permissions.get());
        let can_mark_reviewed = operations_permissions_allow_mark_reviewed(&permissions.get());
        let can_escalate = operations_permissions_allow_escalation(&permissions.get());
        let can_snooze = operations_permissions_allow_snooze(&permissions.get());
        let can_request_update = operations_permissions_allow_request_update(&permissions.get());
        let owner_input = create_rw_signal(item.assigned_owner.clone());
        let reason_input = create_rw_signal(String::new());
        let assignment_pending = create_rw_signal(false);
        let assignment_item = item.clone();
        let assignment_disabled = move || {
            assignment_pending.get()
                || owner_input.get().trim().is_empty()
                || reason_input.get().trim().is_empty()
        };
        let review_reason_input = create_rw_signal(String::new());
        let review_pending = create_rw_signal(false);
        let review_source_hash_for_disabled = item.review_source_hash.clone();
        let review_state_for_disabled = item.review_state.clone();
        let review_disabled = move || {
            review_pending.get()
                || review_reason_input.get().trim().is_empty()
                || review_source_hash_for_disabled.trim().is_empty()
                || review_state_for_disabled == "reviewed"
        };
        let review_item = item.clone();
        let review_label = if item.review_state == "reviewed" {
            "Reviewed"
        } else {
            "Not reviewed"
        };
        let review_meta = match (&item.reviewed_by, &item.reviewed_at) {
            (Some(by), Some(at)) if !by.trim().is_empty() && !at.trim().is_empty() => {
                format!("{} / {}", by, compact_datetime(at))
            }
            _ => "-".to_string(),
        };
        let escalation_manager_input = create_rw_signal(
            item.escalation_owner
                .clone()
                .unwrap_or_else(|| "Operations Manager".to_string()),
        );
        let escalation_reason_code_input = create_rw_signal(
            item.escalation_reason_code
                .clone()
                .unwrap_or_else(|| "manager_review".to_string()),
        );
        let escalation_reason_input = create_rw_signal(String::new());
        let escalation_severity_input = create_rw_signal(if item.severity.trim().is_empty() {
            "high".to_string()
        } else {
            item.severity.clone()
        });
        let escalation_next_action_input = create_rw_signal(item.next_action.clone());
        let escalation_due_input = create_rw_signal(String::new());
        let escalation_pending = create_rw_signal(false);
        let escalation_item = item.clone();
        let escalation_disabled = move || {
            escalation_pending.get()
                || escalation_manager_input.get().trim().is_empty()
                || escalation_reason_code_input.get().trim().is_empty()
                || escalation_reason_input.get().trim().is_empty()
                || escalation_severity_input.get().trim().is_empty()
                || escalation_next_action_input.get().trim().is_empty()
                || escalation_due_input.get().trim().is_empty()
        };
        let snooze_until_input = create_rw_signal(String::new());
        let snooze_reason_input = create_rw_signal(String::new());
        let snooze_pending = create_rw_signal(false);
        let snooze_item = item.clone();
        let snooze_policy_blocked = command_center_snooze_blocked(&item);
        let snooze_disabled = move || {
            snooze_pending.get()
                || snooze_policy_blocked
                || snooze_until_input.get().trim().is_empty()
                || snooze_reason_input.get().trim().is_empty()
        };
        let snooze_label = if item.snooze_state == "snoozed" {
            "Snoozed"
        } else {
            "Active"
        };
        let snooze_meta = match (&item.snoozed_by, &item.snoozed_until) {
            (Some(by), Some(until)) if !by.trim().is_empty() && !until.trim().is_empty() => {
                format!("{} until {}", by, compact_datetime(until))
            }
            _ => "-".to_string(),
        };
        let update_request_party_input = create_rw_signal(
            item.carrier
                .clone()
                .or_else(|| item.customer.clone())
                .unwrap_or_else(|| item.assigned_owner.clone()),
        );
        let update_request_channel_input = create_rw_signal("email".to_string());
        let update_request_due_input = create_rw_signal(String::new());
        let update_request_template_input =
            create_rw_signal("Please send the current status and next action.".to_string());
        let update_request_reason_input = create_rw_signal(String::new());
        let update_request_pending = create_rw_signal(false);
        let update_request_item = item.clone();
        let update_request_disabled = move || {
            update_request_pending.get()
                || update_request_party_input.get().trim().is_empty()
                || update_request_channel_input.get().trim().is_empty()
                || update_request_due_input.get().trim().is_empty()
                || update_request_template_input.get().trim().is_empty()
                || update_request_reason_input.get().trim().is_empty()
        };
        let update_request_label = if item.update_request_state == "requested" {
            "Requested"
        } else {
            "No active request"
        };
        let update_request_meta = match (
            &item.last_update_requested_party,
            &item.last_update_request_channel,
            &item.last_update_request_due_time,
        ) {
            (Some(party), Some(channel), Some(due))
                if !party.trim().is_empty()
                    && !channel.trim().is_empty()
                    && !due.trim().is_empty() =>
            {
                format!(
                    "{} by {} due {}",
                    party,
                    operator_label(channel),
                    compact_datetime(due)
                )
            }
            _ => "-".to_string(),
        };

        return view! {
            <div class="operations-inspector-active">
                <div class="inspector-header">
                    <p class="eyebrow">"Inspector"</p>
                    <h2>{item.title}</h2>
                </div>
                <section class="operations-inspector-section">
                    <h3>"Summary"</h3>
                    <dl class="inspector-list">
                        <div><dt>"Module"</dt><dd>{source_module.clone()}</dd></div>
                        <div><dt>"Status"</dt><dd>{status}</dd></div>
                        <div><dt>"Customer"</dt><dd>{customer}</dd></div>
                        <div><dt>"Carrier"</dt><dd>{carrier}</dd></div>
                    </dl>
                </section>
                <section class="operations-inspector-section">
                    <h3>"Next Action"</h3>
                    <p>{item.next_action}</p>
                </section>
                <section class="operations-inspector-section">
                    <h3>"Assignment"</h3>
                    <dl class="inspector-list">
                        <div><dt>"Owner"</dt><dd>{item.assigned_owner.clone()}</dd></div>
                        <div><dt>"Ownership"</dt><dd>{ownership_detail}</dd></div>
                        <div><dt>"Role"</dt><dd>{operator_label(&item.responsible_role)}</dd></div>
                    </dl>
                    {can_assign_owner.then(|| view! {
                        <form
                            class="command-center-owner-assignment"
                            data-assignment-route=command_center_assign_owner_route(&assignment_item.id)
                            on:submit=move |event| {
                                event.prevent_default();
                                if assignment_pending.get()
                                    || owner_input.get().trim().is_empty()
                                    || reason_input.get().trim().is_empty()
                                {
                                    return;
                                }
                                assignment_pending.set(true);
                                let item_snapshot = assignment_item.clone();
                                let payload = command_center_assign_owner_payload(
                                    &item_snapshot,
                                    &owner_input.get(),
                                    &reason_input.get(),
                                );
                                let selected_item = selected_item;
                                let data = data;
                                let operator_feedback = operator_feedback;
                                spawn_local(async move {
                                    match post_command_center_owner_assignment(&item_snapshot.id, payload).await {
                                        Ok(response) => {
                                            apply_command_center_assignment_response(data, selected_item, &response);
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "saved",
                                                "Owner assignment saved",
                                                false,
                                                false,
                                            )));
                                        }
                                        Err(code) => {
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "failed",
                                                command_center_assignment_error_message(&code),
                                                true,
                                                code == "operations_command_center_owner_assignment_stale",
                                            )));
                                        }
                                    }
                                    assignment_pending.set(false);
                                });
                            }
                        >
                            <input
                                type="text"
                                aria-label="New owner"
                                prop:value=move || owner_input.get()
                                on:input=move |event| owner_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Assignment reason"
                                prop:value=move || reason_input.get()
                                on:input=move |event| reason_input.set(event_target_value(&event))
                            />
                            <button type="submit" disabled=assignment_disabled>"Assign"</button>
                        </form>
                    })}
                </section>
                <section class="operations-inspector-section">
                    <h3>"Review"</h3>
                    <dl class="inspector-list">
                        <div><dt>"State"</dt><dd>{review_label}</dd></div>
                        <div><dt>"Reviewed by"</dt><dd>{review_meta}</dd></div>
                        <div><dt>"Reason"</dt><dd>{optional_text(item.review_reason.clone())}</dd></div>
                    </dl>
                    {can_mark_reviewed.then(|| view! {
                        <form
                            class="command-center-review-action"
                            data-review-route=command_center_mark_reviewed_route(&review_item.id)
                            on:submit=move |event| {
                                event.prevent_default();
                                if review_pending.get()
                                    || review_reason_input.get().trim().is_empty()
                                    || review_item.review_source_hash.trim().is_empty()
                                    || review_item.review_state == "reviewed"
                                {
                                    return;
                                }
                                review_pending.set(true);
                                let item_snapshot = review_item.clone();
                                let payload = command_center_mark_reviewed_payload(
                                    &item_snapshot,
                                    &review_reason_input.get(),
                                );
                                let selected_item = selected_item;
                                let data = data;
                                let operator_feedback = operator_feedback;
                                spawn_local(async move {
                                    match post_command_center_mark_reviewed(&item_snapshot.id, payload).await {
                                        Ok(response) => {
                                            apply_command_center_review_response(data, selected_item, &response);
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "saved",
                                                "Work marked reviewed",
                                                false,
                                                false,
                                            )));
                                        }
                                        Err(code) => {
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "failed",
                                                command_center_review_error_message(&code),
                                                true,
                                                code == "operations_command_center_review_stale",
                                            )));
                                        }
                                    }
                                    review_pending.set(false);
                                });
                            }
                        >
                            <input
                                type="text"
                                aria-label="Review reason"
                                prop:value=move || review_reason_input.get()
                                on:input=move |event| review_reason_input.set(event_target_value(&event))
                            />
                            <button type="submit" disabled=review_disabled>"Mark reviewed"</button>
                        </form>
                    })}
                </section>
                <section class="operations-inspector-section">
                    <h3>"Request Update"</h3>
                    <dl class="inspector-list">
                        <div><dt>"State"</dt><dd>{update_request_label}</dd></div>
                        <div><dt>"Last request"</dt><dd>{update_request_meta}</dd></div>
                        <div><dt>"Requested by"</dt><dd>{optional_text(item.last_update_requested_by.clone())}</dd></div>
                        <div><dt>"Template"</dt><dd>{optional_text(item.last_update_request_template.clone())}</dd></div>
                    </dl>
                    {can_request_update.then(|| view! {
                        <form
                            class="command-center-request-update-action"
                            data-request-update-route=command_center_request_update_route(&update_request_item.id)
                            on:submit=move |event| {
                                event.prevent_default();
                                if update_request_disabled() {
                                    return;
                                }
                                update_request_pending.set(true);
                                let item_snapshot = update_request_item.clone();
                                let payload = command_center_request_update_payload(
                                    &update_request_channel_input.get(),
                                    &update_request_party_input.get(),
                                    &update_request_due_input.get(),
                                    &update_request_template_input.get(),
                                    &update_request_reason_input.get(),
                                );
                                let selected_item = selected_item;
                                let data = data;
                                let operator_feedback = operator_feedback;
                                spawn_local(async move {
                                    match post_command_center_request_update(&item_snapshot.id, payload).await {
                                        Ok(response) => {
                                            apply_command_center_request_update_response(data, selected_item, &response);
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "saved",
                                                "Update requested",
                                                false,
                                                false,
                                            )));
                                        }
                                        Err(code) => {
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "failed",
                                                command_center_request_update_error_message(&code),
                                                true,
                                                code == "operations_command_center_request_update_rate_limited",
                                            )));
                                        }
                                    }
                                    update_request_pending.set(false);
                                });
                            }
                        >
                            <select
                                aria-label="Update channel"
                                prop:value=move || update_request_channel_input.get()
                                on:change=move |event| update_request_channel_input.set(event_target_value(&event))
                            >
                                <option value="email">"Email"</option>
                                <option value="phone">"Phone"</option>
                                <option value="sms">"SMS"</option>
                                <option value="portal">"Portal"</option>
                                <option value="edi">"EDI"</option>
                                <option value="internal">"Internal"</option>
                            </select>
                            <input
                                type="text"
                                aria-label="Requested party"
                                prop:value=move || update_request_party_input.get()
                                on:input=move |event| update_request_party_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Update due time"
                                placeholder="2026-06-11T15:00:00Z"
                                prop:value=move || update_request_due_input.get()
                                on:input=move |event| update_request_due_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Message template"
                                prop:value=move || update_request_template_input.get()
                                on:input=move |event| update_request_template_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Request reason"
                                prop:value=move || update_request_reason_input.get()
                                on:input=move |event| update_request_reason_input.set(event_target_value(&event))
                            />
                            <button type="submit" disabled=update_request_disabled>"Request update"</button>
                        </form>
                    })}
                </section>
                <section class="operations-inspector-section">
                    <h3>"Snooze"</h3>
                    <dl class="inspector-list">
                        <div><dt>"State"</dt><dd>{snooze_label}</dd></div>
                        <div><dt>"Until"</dt><dd>{snooze_meta}</dd></div>
                        <div><dt>"Reason"</dt><dd>{optional_text(item.snooze_reason.clone())}</dd></div>
                    </dl>
                    {can_snooze.then(|| view! {
                        <form
                            class="command-center-snooze-action"
                            data-snooze-route=command_center_snooze_route(&snooze_item.id)
                            on:submit=move |event| {
                                event.prevent_default();
                                if snooze_disabled() {
                                    return;
                                }
                                snooze_pending.set(true);
                                let item_snapshot = snooze_item.clone();
                                let payload = command_center_snooze_payload(
                                    &snooze_until_input.get(),
                                    &snooze_reason_input.get(),
                                );
                                let selected_item = selected_item;
                                let data = data;
                                let operator_feedback = operator_feedback;
                                spawn_local(async move {
                                    match post_command_center_snooze(&item_snapshot.id, payload).await {
                                        Ok(response) => {
                                            apply_command_center_snooze_response(data, selected_item, &response);
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "saved",
                                                "Work snoozed",
                                                false,
                                                false,
                                            )));
                                        }
                                        Err(code) => {
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "failed",
                                                command_center_snooze_error_message(&code),
                                                true,
                                                code == "operations_command_center_snooze_blocked",
                                            )));
                                        }
                                    }
                                    snooze_pending.set(false);
                                });
                            }
                        >
                            <input
                                type="text"
                                aria-label="Snooze until"
                                placeholder="2026-06-11T15:00:00Z"
                                prop:value=move || snooze_until_input.get()
                                on:input=move |event| snooze_until_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Snooze reason"
                                prop:value=move || snooze_reason_input.get()
                                on:input=move |event| snooze_reason_input.set(event_target_value(&event))
                            />
                            <button type="submit" disabled=snooze_disabled>"Snooze"</button>
                        </form>
                    })}
                </section>
                <section class="operations-inspector-section">
                    <h3>"SLA Timer"</h3>
                    <dl class="inspector-list">
                        <div><dt>"Due"</dt><dd>{compact_datetime(&due)}</dd></div>
                        <div><dt>"State"</dt><dd>{sla}</dd></div>
                        <div><dt>"Timer"</dt><dd>{sla_timer}</dd></div>
                    </dl>
                </section>
                <section class="operations-inspector-section">
                    <h3>"Blockers"</h3>
                    <dl class="inspector-list">
                        <div><dt>"Urgency"</dt><dd>{urgency}</dd></div>
                        <div><dt>"Priority"</dt><dd>{priority}</dd></div>
                        <div><dt>"Blocker"</dt><dd>{blocker}</dd></div>
                        <div><dt>"Escalation"</dt><dd>{escalation}</dd></div>
                        <div><dt>"Manager"</dt><dd>{optional_text(item.escalation_owner.clone())}</dd></div>
                        <div><dt>"Due"</dt><dd>{compact_datetime(&optional_text(item.escalation_due_time.clone()))}</dd></div>
                    </dl>
                    {can_escalate.then(|| view! {
                        <form
                            class="command-center-escalation-action"
                            data-escalation-route=command_center_escalate_route(&escalation_item.id)
                            on:submit=move |event| {
                                event.prevent_default();
                                if escalation_disabled() {
                                    return;
                                }
                                escalation_pending.set(true);
                                let item_snapshot = escalation_item.clone();
                                let payload = command_center_escalation_payload(
                                    &escalation_manager_input.get(),
                                    &escalation_reason_code_input.get(),
                                    &escalation_reason_input.get(),
                                    &escalation_severity_input.get(),
                                    &escalation_next_action_input.get(),
                                    &escalation_due_input.get(),
                                );
                                let selected_item = selected_item;
                                let data = data;
                                let operator_feedback = operator_feedback;
                                spawn_local(async move {
                                    match post_command_center_escalation(&item_snapshot.id, payload).await {
                                        Ok(response) => {
                                            apply_command_center_escalation_response(data, selected_item, &response);
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "saved",
                                                "Escalation sent",
                                                false,
                                                false,
                                            )));
                                        }
                                        Err(code) => {
                                            operator_feedback.set(Some(operator_action_feedback(
                                                "failed",
                                                command_center_escalation_error_message(&code),
                                                true,
                                                code == "operations_command_center_escalation_duplicate",
                                            )));
                                        }
                                    }
                                    escalation_pending.set(false);
                                });
                            }
                        >
                            <input
                                type="text"
                                aria-label="Manager queue"
                                prop:value=move || escalation_manager_input.get()
                                on:input=move |event| escalation_manager_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Escalation reason code"
                                prop:value=move || escalation_reason_code_input.get()
                                on:input=move |event| escalation_reason_code_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Escalation reason"
                                prop:value=move || escalation_reason_input.get()
                                on:input=move |event| escalation_reason_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Escalation severity"
                                prop:value=move || escalation_severity_input.get()
                                on:input=move |event| escalation_severity_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Escalation next action"
                                prop:value=move || escalation_next_action_input.get()
                                on:input=move |event| escalation_next_action_input.set(event_target_value(&event))
                            />
                            <input
                                type="text"
                                aria-label="Escalation due time"
                                placeholder="2026-06-11T15:00:00Z"
                                prop:value=move || escalation_due_input.get()
                                on:input=move |event| escalation_due_input.set(event_target_value(&event))
                            />
                            <button type="submit" disabled=escalation_disabled>"Escalate"</button>
                        </form>
                    })}
                </section>
                <section class="operations-inspector-section">
                    <h3>"Related Records"</h3>
                    <dl class="inspector-list">
                        <div><dt>"Record"</dt><dd>{record_id}</dd></div>
                        <div><dt>"Source Module"</dt><dd>{source_module}</dd></div>
                        <div><dt>"Source Route"</dt><dd>"Open view"</dd></div>
                    </dl>
                </section>
                <section class="operations-inspector-section">
                    <h3>"Audit"</h3>
                    <p>"Audit evidence is retained with the source record."</p>
                </section>
                <section class="operations-inspector-section">
                    <h3>"Activity"</h3>
                    <p>"Recent activity is available through the Operations activity workflow."</p>
                </section>
                <section class="operations-inspector-section">
                    <h3>"Permitted Actions"</h3>
                    <a class="inspector-action" href=source_route>"Open view"</a>
                </section>
            </div>
        }
        .into_view();
    }

    view! {
        <div class="operations-inspector-empty">
            <div class="inspector-header">
                <p class="eyebrow">"Inspector"</p>
                <h2>"No selection"</h2>
            </div>
            <dl class="inspector-list">
                <div><dt>"Scope"</dt><dd>"Company"</dd></div>
                <div><dt>"Queue"</dt><dd>"Operations"</dd></div>
                <div><dt>"Next Page"</dt><dd>{next_cursor.map(|cursor| cursor.to_string()).unwrap_or_else(|| "-".to_string())}</dd></div>
            </dl>
        </div>
    }.into_view()
}

fn optional_text(value: Option<String>) -> String {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "-".to_string())
}

fn compact_datetime(value: &str) -> String {
    if value == "-" {
        return value.to_string();
    }

    let value = value.trim_end_matches('Z');
    let Some((date, time)) = value.split_once('T') else {
        return value.to_string();
    };
    let time = time.split('.').next().unwrap_or(time);
    let time = time.split(':').take(2).collect::<Vec<_>>().join(":");

    if time.is_empty() {
        date.to_string()
    } else {
        format!("{date} {time}")
    }
}

fn sla_timer_label(kind: &str, state: &str, due_time: Option<&str>) -> String {
    let kind = operator_label(kind);
    let state = operator_label(state);
    let due = due_time
        .map(compact_datetime)
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "-".to_string());

    if due == "-" {
        format!("{kind} / {state}")
    } else {
        format!("{kind} / {state} / {due}")
    }
}

fn ownership_detail_label(
    responsible_role: &str,
    assignment_state: &str,
    assignment_source: &str,
    blocked_state: &str,
) -> String {
    let mut parts = vec![operator_label(responsible_role)];
    if assignment_state == "manual_assignment_required" {
        parts.push("Needs Owner".to_string());
    }
    if assignment_source == "fallback_queue" {
        parts.push("Fallback Queue".to_string());
    }
    if blocked_state == "ownership_blocked" {
        parts.push("Ownership Blocked".to_string());
    }

    parts
        .into_iter()
        .filter(|part| !part.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" / ")
}

fn operator_label(value: &str) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn command_center_test_item() -> CommandCenterItem {
        CommandCenterItem {
            id: "loads:42".to_string(),
            record_id: "42".to_string(),
            module: "loads".to_string(),
            label: "Loads".to_string(),
            source_route: "/loads/42".to_string(),
            title: "Load 42".to_string(),
            status: "blocked".to_string(),
            urgency: "high".to_string(),
            sla_risk: "due_soon".to_string(),
            customer_priority: "standard".to_string(),
            revenue_impact: "1200.00".to_string(),
            assigned_owner: "Dispatcher One".to_string(),
            due_time: None,
            blocking_state: "blocked".to_string(),
            customer: Some("Atlas".to_string()),
            carrier: Some("Blue Ridge".to_string()),
            severity: "normal".to_string(),
            next_action: "Assign owner".to_string(),
            responsible_role: "dispatcher".to_string(),
            assignment_state: "manual_assignment_required".to_string(),
            assignment_source: "fallback_queue".to_string(),
            blocked_state: "ownership_blocked".to_string(),
            sla_timer_kind: "pickup".to_string(),
            sla_timer_state: "due_soon".to_string(),
            sla_timer_due_time: None,
            escalation_state: "clear".to_string(),
            escalation_owner: None,
            escalation_reason_code: None,
            escalation_reason: None,
            escalation_due_time: None,
            review_state: "not_reviewed".to_string(),
            reviewed_by: None,
            reviewed_at: None,
            review_reason: None,
            review_source_hash: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
                .to_string(),
            snooze_state: "not_snoozed".to_string(),
            snoozed_by: None,
            snoozed_until: None,
            snooze_reason: None,
            update_request_state: "none".to_string(),
            last_update_requested_party: None,
            last_update_request_channel: None,
            last_update_request_due_time: None,
            last_update_request_template: None,
            last_update_requested_by: None,
            last_update_requested_at: None,
        }
    }

    #[test]
    fn command_center_route_targets_operations_api() {
        assert_eq!(
            command_center_route(
                DEFAULT_SORT,
                "all",
                None,
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=priority_desc"
        );
    }

    #[test]
    fn command_center_owner_assignment_route_payload_and_permission_are_stable() {
        let item = command_center_test_item();
        assert_eq!(
            command_center_assign_owner_route(&item.id),
            "/api/operations/command-center/loads:42/assign-owner"
        );
        assert_eq!(
            command_center_assign_owner_route("bad/id?1"),
            "/api/operations/command-center/bad%2Fid%3F1/assign-owner"
        );

        let payload =
            command_center_assign_owner_payload(&item, " Dispatch Lead ", " Shift coverage ");
        assert_eq!(payload.owner, "Dispatch Lead");
        assert_eq!(payload.reason, "Shift coverage");
        assert_eq!(payload.expected_owner.as_deref(), Some("Dispatcher One"));

        let read_only = vec!["search.read".to_string()];
        let assignee = vec!["operations.command_center.assign_owner".to_string()];
        assert!(!operations_permissions_allow_owner_assignment(&read_only));
        assert!(operations_permissions_allow_owner_assignment(&assignee));
    }

    #[test]
    fn command_center_owner_assignment_response_updates_selected_row_context() {
        let mut item = command_center_test_item();
        let response = CommandCenterAssignOwnerResponse {
            item_id: item.id.clone(),
            record_id: item.record_id.clone(),
            module: item.module.clone(),
            previous_owner: item.assigned_owner.clone(),
            assigned_owner: "Dispatch Lead".to_string(),
            assignment_state: "assigned".to_string(),
            assignment_source: "command_center_override".to_string(),
            blocked_state: "clear".to_string(),
            selection_preserved: true,
            filters_preserved: true,
            pagination_preserved: true,
        };

        apply_command_center_assignment_to_item(&mut item, &response);

        assert_eq!(item.assigned_owner, "Dispatch Lead");
        assert_eq!(item.assignment_state, "assigned");
        assert_eq!(item.assignment_source, "command_center_override");
        assert_eq!(item.blocked_state, "clear");
        assert!(response.selection_preserved);
        assert!(response.filters_preserved);
        assert!(response.pagination_preserved);
    }

    #[test]
    fn command_center_owner_assignment_error_copy_is_operator_safe() {
        assert_eq!(
            command_center_assignment_error_code(409),
            "operations_command_center_owner_assignment_stale"
        );
        assert_eq!(
            command_center_assignment_error_message(
                "operations_command_center_owner_assignment_stale"
            ),
            "Owner changed since selection. Refresh and retry."
        );
        assert_eq!(
            command_center_assignment_error_message("unknown"),
            "Owner assignment failed. Retry available."
        );
    }

    #[test]
    fn command_center_mark_reviewed_route_payload_and_permission_are_stable() {
        let item = command_center_test_item();
        assert_eq!(
            command_center_mark_reviewed_route(&item.id),
            "/api/operations/command-center/loads:42/mark-reviewed"
        );
        assert_eq!(
            command_center_mark_reviewed_route("bad/id?1"),
            "/api/operations/command-center/bad%2Fid%3F1/mark-reviewed"
        );

        let payload = command_center_mark_reviewed_payload(&item, " Reviewed source record ");
        assert_eq!(payload.reason, "Reviewed source record");
        assert_eq!(
            payload.expected_source_hash,
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
        );

        let read_only = vec!["search.read".to_string()];
        let reviewer = vec!["operations.command_center.mark_reviewed".to_string()];
        assert!(!operations_permissions_allow_mark_reviewed(&read_only));
        assert!(operations_permissions_allow_mark_reviewed(&reviewer));
    }

    #[test]
    fn command_center_mark_reviewed_response_updates_selected_row_context() {
        let mut item = command_center_test_item();
        let response = CommandCenterMarkReviewedResponse {
            item_id: item.id.clone(),
            record_id: item.record_id.clone(),
            module: item.module.clone(),
            source_route: item.source_route.clone(),
            review_state: "reviewed".to_string(),
            reviewed_by: "ops@example.com".to_string(),
            reviewed_at: "2026-06-11T14:30:00Z".to_string(),
            reason: "Reviewed source record".to_string(),
            source_hash: item.review_source_hash.clone(),
            selection_preserved: true,
            filters_preserved: true,
            pagination_preserved: true,
        };

        apply_command_center_review_to_item(&mut item, &response);

        assert_eq!(item.review_state, "reviewed");
        assert_eq!(item.reviewed_by.as_deref(), Some("ops@example.com"));
        assert_eq!(
            item.review_reason.as_deref(),
            Some("Reviewed source record")
        );
        assert!(response.selection_preserved);
        assert!(response.filters_preserved);
        assert!(response.pagination_preserved);
    }

    #[test]
    fn command_center_mark_reviewed_error_copy_is_operator_safe() {
        assert_eq!(
            command_center_review_error_code(409),
            "operations_command_center_review_stale"
        );
        assert_eq!(
            command_center_review_error_message("operations_command_center_review_stale"),
            "Work changed since selection. Refresh and review again."
        );
        assert_eq!(
            command_center_review_error_message("operations_command_center_review_blocked"),
            "This source must be handled in its module."
        );
        assert_eq!(
            command_center_review_error_message("unknown"),
            "Review action failed. Retry available."
        );
    }

    #[test]
    fn command_center_escalation_route_payload_and_permission_are_stable() {
        let item = command_center_test_item();
        assert_eq!(
            command_center_escalate_route(&item.id),
            "/api/operations/command-center/loads:42/escalate"
        );
        assert_eq!(
            command_center_escalate_route("bad/id?1"),
            "/api/operations/command-center/bad%2Fid%3F1/escalate"
        );

        let payload = command_center_escalation_payload(
            " Dispatch Manager ",
            " pickup_at_risk ",
            " Pickup appointment is at risk ",
            " critical ",
            " Manager to call carrier ",
            "2026-06-11T15:00:00Z",
        );
        assert_eq!(payload.manager_queue, "Dispatch Manager");
        assert_eq!(payload.reason_code, "pickup_at_risk");
        assert_eq!(payload.reason, "Pickup appointment is at risk");
        assert_eq!(payload.severity, "critical");
        assert_eq!(payload.next_action, "Manager to call carrier");

        let read_only = vec!["search.read".to_string()];
        let escalator = vec!["operations.command_center.escalate".to_string()];
        assert!(!operations_permissions_allow_escalation(&read_only));
        assert!(operations_permissions_allow_escalation(&escalator));
    }

    #[test]
    fn command_center_escalation_response_updates_selected_row_context() {
        let mut item = command_center_test_item();
        let response = CommandCenterEscalationResponse {
            item_id: item.id.clone(),
            record_id: item.record_id.clone(),
            module: item.module.clone(),
            escalation_state: "escalated".to_string(),
            escalation_owner: Some("Dispatch Manager".to_string()),
            reason_code: "pickup_at_risk".to_string(),
            reason: "Pickup appointment is at risk".to_string(),
            severity: "critical".to_string(),
            next_action: "Manager to call carrier".to_string(),
            due_time: "2026-06-11T15:00:00Z".to_string(),
            selection_preserved: true,
            filters_preserved: true,
            pagination_preserved: true,
        };

        apply_command_center_escalation_to_item(&mut item, &response);

        assert_eq!(item.escalation_state, "escalated");
        assert_eq!(item.escalation_owner.as_deref(), Some("Dispatch Manager"));
        assert_eq!(
            item.escalation_reason.as_deref(),
            Some("Pickup appointment is at risk")
        );
        assert_eq!(item.severity, "critical");
        assert_eq!(item.next_action, "Manager to call carrier");
        assert_eq!(
            item.escalation_due_time.as_deref(),
            Some("2026-06-11T15:00:00Z")
        );
        assert!(response.selection_preserved);
        assert!(response.filters_preserved);
        assert!(response.pagination_preserved);
    }

    #[test]
    fn command_center_escalation_error_copy_is_operator_safe() {
        assert_eq!(
            command_center_escalation_error_code(409),
            "operations_command_center_escalation_duplicate"
        );
        assert_eq!(
            command_center_escalation_error_message(
                "operations_command_center_escalation_duplicate"
            ),
            "An active escalation already exists for this work."
        );
        assert_eq!(
            command_center_escalation_error_message("operations_command_center_escalation_stale"),
            "Work changed since selection. Refresh and escalate again."
        );
        assert_eq!(
            command_center_escalation_error_message("unknown"),
            "Escalation failed. Retry available."
        );
    }

    #[test]
    fn command_center_snooze_route_payload_and_permission_are_stable() {
        let item = command_center_test_item();
        assert_eq!(
            command_center_snooze_route(&item.id),
            "/api/operations/command-center/loads:42/snooze"
        );
        assert_eq!(
            command_center_snooze_route("bad/id?1"),
            "/api/operations/command-center/bad%2Fid%3F1/snooze"
        );

        let payload =
            command_center_snooze_payload("2026-06-11T15:00:00Z", " Waiting for callback ");
        assert_eq!(payload.snoozed_until, "2026-06-11T15:00:00Z");
        assert_eq!(payload.reason, "Waiting for callback");

        let read_only = vec!["search.read".to_string()];
        let snoozer = vec!["operations.command_center.snooze".to_string()];
        assert!(!operations_permissions_allow_snooze(&read_only));
        assert!(operations_permissions_allow_snooze(&snoozer));
        assert!(!command_center_snooze_blocked(&item));

        let mut blocked = item.clone();
        blocked.customer_priority = "critical".to_string();
        assert!(command_center_snooze_blocked(&blocked));
    }

    #[test]
    fn command_center_snooze_response_updates_selected_row_context() {
        let mut item = command_center_test_item();
        let response = CommandCenterSnoozeResponse {
            item_id: item.id.clone(),
            record_id: item.record_id.clone(),
            module: item.module.clone(),
            snooze_state: "snoozed".to_string(),
            snoozed_by: "ops@example.com".to_string(),
            snoozed_until: "2026-06-11T15:00:00Z".to_string(),
            reason: "Waiting for callback".to_string(),
            manager_visible: true,
            selection_preserved: true,
            filters_preserved: true,
            pagination_preserved: true,
        };

        apply_command_center_snooze_to_item(&mut item, &response);

        assert_eq!(item.snooze_state, "snoozed");
        assert_eq!(item.snoozed_by.as_deref(), Some("ops@example.com"));
        assert_eq!(item.snooze_reason.as_deref(), Some("Waiting for callback"));
        assert_eq!(item.snoozed_until.as_deref(), Some("2026-06-11T15:00:00Z"));
        assert!(response.manager_visible);
    }

    #[test]
    fn command_center_snooze_error_copy_is_operator_safe() {
        assert_eq!(
            command_center_snooze_error_code(422),
            "operations_command_center_snooze_blocked"
        );
        assert_eq!(
            command_center_snooze_error_message("operations_command_center_snooze_blocked"),
            "This work cannot be snoozed because policy requires active review."
        );
        assert_eq!(
            command_center_snooze_error_message("unknown"),
            "Snooze failed. Retry available."
        );
    }

    #[test]
    fn command_center_request_update_route_payload_and_permission_are_stable() {
        let item = command_center_test_item();
        assert_eq!(
            command_center_request_update_route(&item.id),
            "/api/operations/command-center/loads:42/request-update"
        );
        assert_eq!(
            command_center_request_update_route("bad/id?1"),
            "/api/operations/command-center/bad%2Fid%3F1/request-update"
        );

        let payload = command_center_request_update_payload(
            " email ",
            " Carrier dispatch ",
            "2026-06-11T15:00:00Z",
            " Please send ETA and location. ",
            " Tracking is stale. ",
        );
        assert_eq!(payload.channel, "email");
        assert_eq!(payload.requested_party, "Carrier dispatch");
        assert_eq!(payload.due_time, "2026-06-11T15:00:00Z");
        assert_eq!(payload.message_template, "Please send ETA and location.");
        assert_eq!(payload.reason, "Tracking is stale.");

        let read_only = vec!["search.read".to_string()];
        let requester = vec!["operations.command_center.request_update".to_string()];
        assert!(!operations_permissions_allow_request_update(&read_only));
        assert!(operations_permissions_allow_request_update(&requester));
    }

    #[test]
    fn command_center_request_update_response_updates_selected_row_context() {
        let mut item = command_center_test_item();
        let response = CommandCenterRequestUpdateResponse {
            item_id: item.id.clone(),
            record_id: item.record_id.clone(),
            module: item.module.clone(),
            update_request_state: "requested".to_string(),
            requested_party: "Carrier dispatch".to_string(),
            channel: "email".to_string(),
            due_time: "2026-06-11T15:00:00Z".to_string(),
            message_template: "Please send ETA and location.".to_string(),
            requested_by: "ops@example.com".to_string(),
            requested_at: "2026-06-11T14:30:00Z".to_string(),
            selection_preserved: true,
            filters_preserved: true,
            pagination_preserved: true,
        };

        apply_command_center_request_update_to_item(&mut item, &response);

        assert_eq!(item.update_request_state, "requested");
        assert_eq!(
            item.last_update_requested_party.as_deref(),
            Some("Carrier dispatch")
        );
        assert_eq!(item.last_update_request_channel.as_deref(), Some("email"));
        assert_eq!(
            item.last_update_request_template.as_deref(),
            Some("Please send ETA and location.")
        );
        assert_eq!(
            item.last_update_request_due_time.as_deref(),
            Some("2026-06-11T15:00:00Z")
        );
    }

    #[test]
    fn command_center_request_update_error_copy_is_operator_safe() {
        assert_eq!(
            command_center_request_update_error_code(429),
            "operations_command_center_request_update_rate_limited"
        );
        assert_eq!(
            command_center_request_update_error_message(
                "operations_command_center_request_update_rate_limited"
            ),
            "An update was already requested recently."
        );
        assert_eq!(
            command_center_request_update_error_message(
                "operations_command_center_request_update_not_permitted"
            ),
            "Request update is not permitted."
        );
        assert_eq!(
            command_center_request_update_error_message("unknown"),
            "Update request failed. Retry available."
        );
    }

    #[test]
    fn command_center_sort_route_uses_supported_sort_token() {
        assert_eq!(
            command_center_route(
                "owner_asc",
                "all",
                None,
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=owner_asc"
        );
        assert_eq!(
            command_center_route(
                "bad_sort",
                "all",
                None,
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=priority_desc"
        );
    }

    #[test]
    fn command_center_tabs_build_real_filter_routes() {
        let tabs = operations_queue_tabs();
        assert_eq!(tabs.len(), 11);
        for token in [
            "all",
            "my_work",
            "exceptions",
            "blocked",
            "late_risk",
            "stale",
            "failed_handoffs",
            "missing_documents",
            "billing_holds",
            "data_quality",
            "supervisor_review",
        ] {
            assert!(
                tabs.iter().any(|tab| tab.token == token),
                "missing Operations queue tab {token}"
            );
        }
        assert_eq!(
            command_center_route(
                DEFAULT_SORT,
                "blocked",
                None,
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=priority_desc&unresolved_blockers=true"
        );
        assert_eq!(
            command_center_route(
                DEFAULT_SORT,
                "late_risk",
                None,
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=priority_desc&due_window=late_risk"
        );
        assert_eq!(
            command_center_route(
                DEFAULT_SORT,
                "my_work",
                Some("tasks"),
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=priority_desc&owner=me&module=tasks"
        );
        assert_eq!(
            command_center_route(
                DEFAULT_SORT,
                "failed_handoffs",
                None,
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=priority_desc&module=load_boards&severity=failed_handoff"
        );
        assert_eq!(
            command_center_route(
                DEFAULT_SORT,
                "billing_holds",
                None,
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=priority_desc&responsible_role=billing&blocked_state=ownership_blocked"
        );
    }

    #[test]
    fn command_center_ownership_filters_build_valid_route_params() {
        let filters = OperationsOwnershipFilters {
            responsible_role: "dispatcher".to_string(),
            assignment_state: "manual_assignment_required".to_string(),
            assignment_source: "fallback_queue".to_string(),
            blocked_state: "ownership_blocked".to_string(),
        };

        assert_eq!(
            command_center_route("owner_asc", "all", Some("tasks"), &filters, Some(75)),
            "/api/operations/command-center?limit=75&sort=owner_asc&module=tasks&responsible_role=dispatcher&assignment_state=manual_assignment_required&assignment_source=fallback_queue&blocked_state=ownership_blocked&cursor=75"
        );
    }

    #[test]
    fn command_center_ownership_filter_tokens_reject_unknown_values() {
        assert_eq!(ownership_filter_token("dispatcher"), "dispatcher");
        assert_eq!(
            ownership_filter_token(" manual_assignment_required "),
            "manual_assignment_required"
        );
        assert_eq!(ownership_filter_token("bad value"), "");
    }

    #[test]
    fn command_center_preferences_route_is_operations_scoped() {
        assert_eq!(OPERATIONS_PREFERENCES_ROUTE, "/api/operations/preferences");
    }

    #[test]
    fn command_center_operator_labels_are_plain_english() {
        assert_eq!(operator_label("due_soon"), "Due Soon");
        assert_eq!(operator_label("at_risk"), "At Risk");
    }

    #[test]
    fn command_center_ownership_detail_label_is_compact_operator_text() {
        assert_eq!(
            ownership_detail_label(
                "dispatcher",
                "manual_assignment_required",
                "fallback_queue",
                "ownership_blocked",
            ),
            "Dispatcher / Needs Owner / Fallback Queue / Ownership Blocked"
        );
    }

    #[test]
    fn command_center_compacts_iso_due_time_for_dense_tables() {
        assert_eq!(
            compact_datetime("2026-06-01T20:45:03.123Z"),
            "2026-06-01 20:45"
        );
        assert_eq!(compact_datetime("-"), "-");
    }

    #[test]
    fn command_center_blocker_labels_are_operator_ready() {
        assert_eq!(blocker_label(0), "No blockers");
        assert_eq!(blocker_label(1), "1 blocker");
        assert_eq!(blocker_label(4), "4 blockers");
    }

    #[test]
    fn command_center_module_summary_cards_are_dense_equal_and_operator_ready() {
        assert_eq!(module_severity_label(0), "Clear");
        assert_eq!(module_severity_label(1), "Blocked");
        assert_eq!(module_severity_label(8), "Blocked");

        let source = include_str!("operations.rs");
        let styles = include_str!("../../styles.css");
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            "operations-module-severity",
            "module_severity_label(blockers)",
        ] {
            assert!(
                source.contains(required),
                "missing Operations summary card source guardrail {required}"
            );
        }

        for required in [
            "grid-template-columns: repeat(auto-fit, minmax(132px, 1fr))",
            "grid-auto-rows: minmax(86px, 1fr)",
            "align-items: stretch",
            "height: 100%",
            "grid-template-rows: auto 1fr auto",
            ".operations-module-severity",
            "justify-self: end",
            "border-left: 2px solid var(--ops-border-active)",
            ".operations-module-card.has-blockers .operations-module-severity",
            "border-left-color: var(--ops-border-warning)",
        ] {
            assert!(
                styles.contains(required),
                "missing Operations summary card CSS guardrail {required}"
            );
        }

        assert!(route_docs.contains("Operations command center summary cards"));
        assert!(route_docs.contains("equal-height responsive grid"));
    }

    #[test]
    fn operations_visual_smoke_contract_has_cross_route_checks() {
        let smoke = include_str!("../../../e2e/operations_smoke.spec.ts");
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            "assertOperationsVisualContract",
            "assertResponsiveDensityContract",
            "assertDarkThemeAccessibilityContrast",
            "operationsResponsiveViewports",
            "expectNoOverlappingText",
            "expectNoHiddenControls",
            "expectNoRawBrowserLinks",
            "expectNoCartoonTabs",
            "expectVisibleProductionBorders",
            "expectStableFocusStates",
            "expectContrastSample",
            "contrastRatio",
            "relativeLuminance",
            "expectUsableHorizontalScroll",
            "expectToolbarWrapsSafely",
            "expectInspectorResponsiveBehavior",
            "expectNoLayoutShift",
            "operations-visual-wide",
            "operations-visual-laptop",
            "operations-visual-desktop",
            "operations-visual-narrow",
            "page.setViewportSize({ width: 1680, height: 1000 })",
            "page.setViewportSize({ width: 1440, height: 960 })",
            "page.setViewportSize({ width: 1280, height: 900 })",
            "page.setViewportSize({ width: 900, height: 900 })",
        ] {
            assert!(
                smoke.contains(required),
                "missing Operations visual smoke coverage {required}"
            );
        }

        assert!(route_docs.contains("Operations visual contract smoke test"));
        assert!(route_docs.contains("overlapping text"));
        assert!(route_docs.contains("representative desktop and narrow viewport screenshots"));
        assert!(route_docs.contains("Operations responsive density rules"));
        assert!(
            route_docs.contains("representative wide, laptop, and narrow viewport smoke coverage")
        );
    }

    #[test]
    fn operations_visual_regression_baselines_have_repeatable_workflow() {
        use std::fs;
        use std::path::Path;

        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("frontend crate has a repo root");
        let baseline_doc =
            fs::read_to_string(root.join("docs/operations-visual-regression-baselines.md"))
                .expect("missing visual regression baseline workflow doc");
        let visual_spec = fs::read_to_string(root.join("e2e/operations_visual_regression.spec.ts"))
            .expect("missing visual regression Playwright spec");
        let route_docs = fs::read_to_string(root.join("apiroutes.md")).expect("missing route docs");
        let package_json =
            fs::read_to_string(root.join("package.json")).expect("missing package.json");
        let evidence_index =
            fs::read_to_string(root.join("docs/operations-production-evidence-index.md"))
                .expect("missing production evidence index");

        for required in [
            "Operations Visual Regression Baselines",
            "approved viewport sizes",
            "baseline screenshots",
            "repeatable test workflow",
            "panels overlap",
            "borders disappear",
            "tabs become cartoon-like",
            "raw links appear",
            "tables collide",
            "visual density drifts",
            "production evidence index",
        ] {
            assert!(
                baseline_doc.contains(required),
                "missing visual regression baseline doc term {required}"
            );
        }

        for route in [
            "/operations",
            "/loads",
            "/tracking",
            "/edi",
            "/customers",
            "/shippers",
            "/assets",
            "/carriers",
            "/locations",
        ] {
            assert!(
                visual_spec.contains(route),
                "missing visual regression route {route}"
            );
        }

        for required in [
            "toHaveScreenshot",
            "visualRegressionViewports",
            "operations visual regression baselines",
            "expectNoVisualRegressionDrift",
            "panels overlap",
            "raw links appear",
            "tables collide",
            "visual density drifts",
        ] {
            assert!(
                visual_spec.contains(required),
                "missing visual regression spec coverage {required}"
            );
        }

        assert!(package_json.contains("\"test:e2e:visual-regression\""));
        assert!(package_json.contains("\"test:e2e:visual-regression:update\""));
        assert!(route_docs.contains("Operations visual regression baselines"));
        assert!(route_docs.contains("No backend route was added"));
        assert!(route_docs.contains("existing API routes are preserved unchanged"));
        assert!(evidence_index.contains("operations-visual-regression-baselines.md"));
        assert!(evidence_index.contains("test:e2e:visual-regression"));
    }

    #[test]
    fn operations_visual_contract_guardrails_are_documented_and_styled() {
        let source = include_str!("operations.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let styles = include_str!("../../styles.css");
        let route_docs = include_str!("../../../apiroutes.md");
        let visual_contract = include_str!("../../../docs/operations-visual-contract.md");

        for required in [
            "dark, dense, professional operations visual language",
            "approved dark palette",
            "blue-silver accents",
            "typography scale",
            "density rules",
            "spacing rules",
            "desktop density tier",
            "laptop density tier",
            "narrow desktop density tier",
            "mobile-adjacent density tier",
            "table density",
            "toolbar wrapping",
            "inspector behavior",
            "side-rail interaction",
            "panel grids",
            "minimum usable widths",
            "Dark Theme Accessibility Contrast Rules",
            "text contrast",
            "muted text contrast",
            "border contrast",
            "focus ring contrast",
            "disabled state contrast",
            "selected state contrast",
            "warning state contrast",
            "error state contrast",
            "keyboard focus",
            "tables remain horizontally scrollable",
            "compact horizontal KPI strip",
            "compact segmented tabs",
            "stable right inspector",
            "raw links for commands",
            "overlapping table text",
            "weak invisible borders",
            "decorative blobs",
            "nested cards",
            "toy-like pills",
            "placeholder data",
            "verbose explanatory UI copy",
            "Playwright visual smoke suite",
            "production evidence index",
            "future agents and developers",
            "no cartoon-like tabs",
            "no oversized cards",
            "no placeholder rows",
            "no verbose instructional copy",
            "no raw route/debug panels",
        ] {
            assert!(
                visual_contract.contains(required),
                "missing Operations visual contract text {required}"
            );
        }

        for required_class in [
            "operations-visual-contract",
            "operations-work-area",
            "operations-table-scroll",
            "operations-kpi-strip",
            "operations-module-kpi",
            "operations-queue-tabs",
            "operations-inspector",
            "operations-inspector-empty",
            "operations-inspector-active",
            "operations-layout-stable",
            "operations-state-empty",
            "operations-state-error",
            "operations-state-loading",
            "operations-module-card",
            "command-center-table",
            "command-center-row",
            "command-center-row-selected",
            "command-center-cell",
        ] {
            assert!(
                source.contains(required_class) || styles.contains(required_class),
                "missing Operations visual state class {required_class}"
            );
        }

        for required_css in [
            "--ops-border-quiet",
            "--ops-border-strong",
            "--ops-border-active",
            "--ops-border-warning",
            "--ops-panel-bg",
            "--ops-panel-radius",
            "--ops-panel-padding",
            "--ops-panel-header-min-height",
            "--ops-panel-title-size",
            "--ops-panel-gap",
            "--ops-control-radius",
            "--ops-tab-min-height",
            "--ops-tab-inline-padding",
            "--ops-tab-active-inset",
            "--ops-table-row-height",
            "--ops-table-header-bg",
            "--ops-table-hover-bg",
            "--ops-table-selected-bg",
            "--ops-table-focus-ring",
            "--ops-control-bg",
            "--ops-control-hover-bg",
            "--ops-control-active-bg",
            "--ops-control-disabled-bg",
            "--ops-control-disabled-fg",
            "--ops-control-loading-bg",
            "--ops-control-success-bg",
            "--ops-control-error-bg",
            "--ops-control-warning-bg",
            "--ops-control-focus-ring",
            "--ops-text-primary",
            "--ops-text-secondary",
            "--ops-text-muted",
            "--ops-text-disabled",
            "--ops-state-selected-bg",
            "--ops-state-warning-bg",
            "--ops-state-error-bg",
            "--ops-state-success-bg",
            "--ops-disabled-border",
            "--ops-focus-ring-contrast",
            ".operations-table-scroll",
            "overflow-x: auto",
            "min-width: 1180px",
            "text-overflow: ellipsis",
            "position: sticky",
            "top: 0",
            "z-index: 2",
            ".command-center-table col",
            ".command-center-row:hover td",
            ".command-center-row:focus-visible td",
            ".command-center-row.command-center-row-selected td",
            "background: var(--ops-table-selected-bg)",
            ".command-center-cell > :is(a, span)",
            "max-width: 100%",
            ".operations-kpi-strip",
            ".operations-module-kpi",
            "repeat(auto-fit, minmax(148px, 1fr))",
            ".command-center-table tr[aria-selected=\"true\"] td",
            ".operations-queue-tabs button",
            "border-radius: 0",
            ".operations-inspector",
            "min-height: 0",
            "overflow-y: auto",
            ".feature-page :is(.work-area, .data-panel, .inspector-panel, .dashboard-panel, .tasks-table-panel, .loads-work-area, .tracking-work-area, .tracking-inspector, .edi-work-area, .document-template-inspector-panel)",
            "border: 1px solid var(--ops-border-strong)",
            "border-radius: var(--ops-panel-radius)",
            "box-shadow: inset 0 1px 0 rgba(207, 226, 240, 0.04)",
            ".feature-page :is(.grid-header, .loads-grid-header, .tracking-panel-header, .dashboard-panel-header, .loadboards-panel-header)",
            "min-height: var(--ops-panel-header-min-height)",
            ".feature-page :is(.grid-header h2, .loads-grid-header h2, .tracking-panel-header h2, .dashboard-panel-header h2, .loadboards-panel-header h2, .operations-inspector h2)",
            "font-size: var(--ops-panel-title-size)",
            ".feature-page :is(.data-panel, .dashboard-panel-body, .operations-inspector-empty, .operations-inspector-active, .document-template-inspector-panel, .inspector-panel)",
            "padding: var(--ops-panel-padding)",
            ".feature-page :is(.queue-tabs, .operations-queue-tabs, .loadboards-tabs, .tasks-saved-views, .loads-saved-filter-list, .tracking-saved-views)",
            "border-radius: 0",
            ".feature-page :is(.queue-tabs button, .queue-tabs a, .loadboards-tabs button, .tasks-saved-views button, .loads-saved-filter-list button, .tracking-saved-views button)",
            "min-height: var(--ops-tab-min-height)",
            "border-radius: var(--ops-control-radius)",
            ".feature-page :is(.queue-tabs button.active, .queue-tabs a.active, .loadboards-tabs button.active, .tasks-saved-views button.active, .loads-saved-filter-list button.active, .tracking-saved-views button.active)",
            "box-shadow: var(--ops-tab-active-inset)",
            ".feature-page :is(.queue-tabs button:focus-visible, .queue-tabs a:focus-visible, .loadboards-tabs button:focus-visible, .tasks-saved-views button:focus-visible, .loads-saved-filter-list button:focus-visible, .tracking-saved-views button:focus-visible)",
            "outline: 2px solid var(--ops-border-active)",
            ".feature-page :is(button, .primary-action, .table-link, .link-button, .loads-action-button, .inspector-action)",
            "background: var(--ops-control-bg)",
            ".feature-page :is(button:hover, .primary-action:hover, .table-link:hover, .link-button:hover, .loads-action-button:hover, .inspector-action:hover)",
            "background: var(--ops-control-hover-bg)",
            ".feature-page :is(button:active, .primary-action:active, .link-button:active, .loads-action-button:active, .inspector-action:active)",
            "background: var(--ops-control-active-bg)",
            ".feature-page :is(button:disabled, button.permission-disabled, .disabled-action)",
            "background: var(--ops-control-disabled-bg)",
            ".feature-page :is(button:focus-visible, a:focus-visible, input:focus-visible, select:focus-visible, textarea:focus-visible, [tabindex]:focus-visible)",
            "outline: 2px solid var(--ops-control-focus-ring)",
            ".feature-page :is(.operations-state-loading, .tasks-loading-state, .loads-loading-state, .tracking-loading-state)",
            "background: var(--ops-control-loading-bg)",
            ".feature-page :is(.tasks-mutation-success, .operations-state-success)",
            "background: var(--ops-control-success-bg)",
            ".feature-page :is(.operations-state-error, .tasks-error-state, .loads-error, .tracking-error-state)",
            "background: var(--ops-control-error-bg)",
            ".feature-page :is(.dashboard-summary-metric-warning, .loadboards-health-warning, .tracking-freshness-banner-warning)",
            "background: var(--ops-control-warning-bg)",
            ".feature-page :is(.queue-tabs button.active, .queue-tabs a.active, .operations-module-card.active, tr[aria-selected=\"true\"] td)",
            "border-color: var(--ops-border-active)",
            ".feature-page :is(.operations-state-error, .tasks-error-state, .tracking-row-alert, .dashboard-alert-critical)",
            "border-color: var(--ops-border-warning)",
            "@media (max-width: 760px)",
        ] {
            assert!(
                styles.contains(required_css),
                "missing Operations visual CSS guardrail {required_css}"
            );
        }

        for forbidden in [
            "demo operations row",
            "placeholder operations row",
            "marketing copy",
            "raw route/debug panel",
        ] {
            assert!(
                !production_source.to_ascii_lowercase().contains(forbidden),
                "Operations source contains forbidden visual contract term {forbidden}"
            );
        }

        assert!(route_docs.contains("Operations visual contract guardrails"));
        assert!(route_docs.contains("Operations dark-theme accessibility contrast"));
        assert!(route_docs.contains("docs/operations-visual-contract.md"));
        assert!(route_docs.contains("No new backend route"));
        assert!(route_docs.contains("compact horizontal KPI strip"));
        assert!(route_docs.contains("production border token"));
        assert!(route_docs.contains("shared panel structure token"));
        assert!(route_docs.contains("restrained operational tab treatment"));
        assert!(route_docs.contains("Operations table readability and layout discipline"));
        assert!(route_docs.contains("Operations shared visual control states"));
        assert!(route_docs.contains("dashboard, command center, loads, tasks, load boards, tracking, EDI, documents, document templates, and network tabs"));
    }

    #[test]
    fn operations_icon_and_abbreviation_contract_is_documented_styled_and_smoked() {
        let styles = include_str!("../../styles.css");
        let smoke = include_str!("../../../e2e/operations_smoke.spec.ts");
        let route_docs = include_str!("../../../apiroutes.md");
        let visual_contract = include_str!("../../../docs/operations-visual-contract.md");

        for required in [
            "Icon And Abbreviation Rules",
            "Icon-only controls are allowed only when the control has an accessible name",
            "Module abbreviation badges",
            "Abbreviations use the approved module code list",
            "Icon-plus-text buttons are reserved for primary or high-risk actions",
            "Random initials must not replace clear labels",
        ] {
            assert!(
                visual_contract.contains(required),
                "missing Operations icon and abbreviation contract text {required}"
            );
        }

        for required_css in [
            "--ops-icon-size",
            "--ops-module-code-width",
            "--ops-module-code-height",
            "--ops-module-code-radius",
            ".module-code",
            "inline-size: var(--ops-module-code-width)",
            "block-size: var(--ops-module-code-height)",
            ".feature-page :is(.icon-button, .icon-only-button)",
            "width: var(--ops-icon-size)",
            "height: var(--ops-icon-size)",
            ".feature-page :is(.icon-button, .icon-only-button)[aria-label=\"\"]",
        ] {
            assert!(
                styles.contains(required_css),
                "missing Operations icon and abbreviation CSS contract {required_css}"
            );
        }

        for required_smoke in [
            "expectIconAndAbbreviationContract",
            "approvedModuleCodes",
            "icon-only control is missing an accessible label",
            "module abbreviation badge uses an unapproved code",
            "random initials",
        ] {
            assert!(
                smoke.contains(required_smoke),
                "missing Operations icon and abbreviation smoke coverage {required_smoke}"
            );
        }

        assert!(route_docs.contains("Operations icon and abbreviation usage"));
        assert!(route_docs.contains("No backend route was added"));
        assert!(route_docs.contains("approved module code list"));
    }

    #[test]
    fn operations_operator_action_timing_feedback_contract_is_enforced() {
        let source = include_str!("operations.rs");
        let styles = include_str!("../../styles.css");
        let smoke = include_str!("../../../e2e/operations_smoke.spec.ts");
        let route_docs = include_str!("../../../apiroutes.md");
        let visual_contract = include_str!("../../../docs/operations-visual-contract.md");

        for required in [
            "OperatorActionFeedback",
            "operator_action_feedback_is_plain_english",
            "operator_action_busy_label(refresh_pending.get())",
            "refresh_pending",
            "preferences_pending",
            "disabled=move || refresh_pending.get()",
            "disabled=move || preferences_pending.get()",
            "operator-action-feedback",
            "operator-action-button",
        ] {
            assert!(
                source.contains(required),
                "missing Operations operator action timing source contract {required}"
            );
        }

        for required_state in [
            "\"clicked\"",
            "\"pending\"",
            "\"saved\"",
            "\"failed\"",
            "\"retry\"",
            "\"blocked\"",
        ] {
            assert!(
                source.contains(required_state),
                "missing Operations operator action timing state {required_state}"
            );
        }

        for required in [
            "--ops-action-clicked-bg",
            "--ops-action-pending-bg",
            "--ops-action-saved-bg",
            "--ops-action-failed-bg",
            "--ops-action-retry-bg",
            "--ops-action-blocked-bg",
            ".operator-action-feedback[data-state=\"clicked\"]",
            ".operator-action-feedback[data-state=\"pending\"]",
            ".operator-action-feedback[data-state=\"saved\"]",
            ".operator-action-feedback[data-state=\"failed\"]",
            ".operator-action-feedback[data-state=\"retry\"]",
            ".operator-action-feedback[data-state=\"blocked\"]",
            ".operator-action-button[data-action-state=\"pending\"]",
            ".operator-action-button[data-action-state=\"blocked\"]",
        ] {
            assert!(
                styles.contains(required),
                "missing Operations operator action timing CSS contract {required}"
            );
        }

        for required in [
            "assertOperatorActionTimingFeedback",
            "expectDuplicateClickPrevention",
            "expectOperatorFeedbackLanguage",
            "expectPendingSavedFailedRetryBlockedStates",
            "operator action feedback",
        ] {
            assert!(
                smoke.contains(required),
                "missing Operations operator action timing smoke coverage {required}"
            );
        }

        for required in [
            "Operator Action Timing Feedback Rules",
            "clicked",
            "pending",
            "saved",
            "failed",
            "retry available",
            "blocked",
            "double-submit",
            "plain-English",
            "no raw route names",
            "no internal enum codes",
        ] {
            assert!(
                visual_contract.contains(required),
                "missing Operations operator action timing visual contract {required}"
            );
        }

        assert!(route_docs.contains("Operations operator action timing feedback"));
        assert!(route_docs.contains("No new backend route is added"));
        assert!(route_docs.contains("GET /api/operations/command-center"));
        assert!(route_docs.contains("PUT /api/operations/preferences"));
    }

    #[test]
    fn operations_standard_state_contract_is_documented_and_smoked() {
        let source = include_str!("operations.rs");
        let styles = include_str!("../../styles.css");
        let smoke = include_str!("../../../e2e/operations_smoke.spec.ts");
        let route_docs = include_str!("../../../apiroutes.md");
        let visual_contract = include_str!("../../../docs/operations-visual-contract.md");

        for required in [
            "OperationsStandardState",
            "operations_standard_state_view",
            "operations_standard_state_kind",
            "operations_standard_state_copy_is_safe",
            "operations-state-standard",
            "operations-state-degraded",
            "operations-state-denied",
            "operations-state-no-results",
        ] {
            assert!(
                source.contains(required),
                "missing Operations standard state source contract {required}"
            );
        }

        for required_state in [
            "\"loading\"",
            "\"empty\"",
            "\"error\"",
            "\"degraded\"",
            "\"denied\"",
            "\"no-results\"",
        ] {
            assert!(
                source.contains(required_state),
                "missing Operations standard state token {required_state}"
            );
        }

        for required in [
            "--ops-state-degraded-bg",
            "--ops-state-denied-bg",
            "--ops-state-no-results-bg",
            ".operations-state-standard",
            ".operations-state-standard[data-state=\"loading\"]",
            ".operations-state-standard[data-state=\"empty\"]",
            ".operations-state-standard[data-state=\"error\"]",
            ".operations-state-standard[data-state=\"degraded\"]",
            ".operations-state-standard[data-state=\"denied\"]",
            ".operations-state-standard[data-state=\"no-results\"]",
            ".operations-state-degraded",
            ".operations-state-denied",
            ".operations-state-no-results",
        ] {
            assert!(
                styles.contains(required),
                "missing Operations standard state CSS contract {required}"
            );
        }

        for required in [
            "assertStandardOperationsStates",
            "expectStandardStateTokens",
            "expectStandardStateLayout",
            "expectStandardStateLanguage",
        ] {
            assert!(
                smoke.contains(required),
                "missing Operations standard state smoke coverage {required}"
            );
        }

        for required in [
            "Standard State Rules",
            "No records",
            "Loading",
            "Request failed",
            "Degraded",
            "Permission denied",
            "No matching results",
            "partially available data",
            "operator-safe next steps",
            "must not expose restricted routes",
        ] {
            assert!(
                visual_contract.contains(required),
                "missing Operations standard state visual contract {required}"
            );
        }

        assert!(route_docs
            .contains("Operations standard empty loading error degraded unauthorized states"));
        assert!(route_docs.contains("No new backend route is added"));
        assert!(route_docs.contains("GET /api/operations/command-center"));
    }

    #[test]
    fn operations_print_export_visual_sanity_contract_is_documented_and_smoked() {
        let styles = include_str!("../../styles.css");
        let smoke = include_str!("../../../e2e/operations_smoke.spec.ts");
        let route_docs = include_str!("../../../apiroutes.md");
        let visual_contract = include_str!("../../../docs/operations-visual-contract.md");

        for required in [
            "--ops-export-paper-bg",
            "--ops-export-paper-fg",
            "--ops-export-paper-border",
            ".operations-export-surface",
            ".operations-print-surface",
            ".document-preview-panel",
            ".document-preview-frame",
            "@media print",
            "print-color-adjust: exact",
            "box-shadow: none",
            ".app-shell",
            ".side-rail",
            ".top-bar",
            ".feature-header",
            ".operator-action-feedback-stack",
            ".operations-export-controls",
            ".operations-export-content",
            ".operations-export-redacted",
        ] {
            assert!(
                styles.contains(required),
                "missing Operations print/export CSS contract {required}"
            );
        }

        for required in [
            "assertPrintExportVisualSanity",
            "expectPrintExportTokens",
            "expectPrintMediaContract",
            "expectExportControlsSeparatedFromContent",
            "expectPreviewAndDownloadSurfacesReadable",
        ] {
            assert!(
                smoke.contains(required),
                "missing Operations print/export smoke coverage {required}"
            );
        }

        for required in [
            "Print And Export Visual Sanity Rules",
            "downloaded reports",
            "document previews",
            "printable views",
            "dark UI chrome",
            "readable contrast",
            "company identity",
            "restricted fields",
            "export UI controls separate",
        ] {
            assert!(
                visual_contract.contains(required),
                "missing Operations print/export visual contract {required}"
            );
        }

        assert!(route_docs.contains("Operations print and export visual sanity"));
        assert!(route_docs.contains("No new backend route is added"));
        assert!(route_docs.contains("GET /api/search/export"));
        assert!(route_docs.contains("GET /api/loadboard/loads/export"));
        assert!(route_docs.contains("POST /api/operations/exports"));
        assert!(route_docs.contains("POST /api/documents/export"));
        assert!(route_docs.contains("POST /api/documents/:id/download"));
        assert!(route_docs.contains("POST /api/document-templates/:template_id/export"));
    }

    #[test]
    fn operations_panel_export_controls_are_wired_permission_aware_and_smoked() {
        let source = include_str!("operations.rs");
        let styles = include_str!("../../styles.css");
        let smoke = include_str!("../../../e2e/operations_smoke.spec.ts");
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            "OPERATIONS_EXPORTS_ROUTE",
            "OperationsExportRequest",
            "OperationsExportResponse",
            "OperationsExportState",
            "operations_export_payload",
            "post_operations_export",
            "operations_export_permission_denied_message",
            "operations_export_button_label",
            "operations-export-controls",
            "data-export-dataset",
            "Download ready",
            "Export not available",
        ] {
            assert!(
                source.contains(required),
                "missing Operations panel export UI contract {required}"
            );
        }

        for required in [
            ".operations-export-controls",
            ".operations-export-button",
            ".operations-export-status",
            "data-export-state",
            "--ops-action-pending-bg",
            "--ops-action-saved-bg",
            "--ops-action-failed-bg",
        ] {
            assert!(
                styles.contains(required),
                "missing Operations panel export style contract {required}"
            );
        }

        for required in [
            "POST /api/operations/exports",
            "GET /api/operations/exports/:export_id/download",
            "Operations panel export controls",
            "command_center",
            "exceptions",
            "data_quality",
            "operations.export",
            "permission-aware",
            "disabled",
            "pending",
            "success",
            "failure",
        ] {
            assert!(
                route_docs.contains(required),
                "missing Operations panel export route doc {required}"
            );
        }

        for required in [
            "assertOperationsExportControls",
            "Export command center",
            "Export exceptions",
            "Export data quality",
            "/api/operations/exports",
            "download_url",
        ] {
            assert!(
                smoke.contains(required),
                "missing Operations panel export smoke coverage {required}"
            );
        }

        let payload = operations_export_payload("command_center", "csv", 75);
        assert_eq!(payload.dataset, "command_center");
        assert_eq!(payload.format, "csv");
        assert_eq!(payload.limit, Some(75));
        assert_eq!(payload.reason, "Operations panel export");

        assert_eq!(
            operations_export_permission_denied_message(false),
            Some("Export not available")
        );
        assert_eq!(operations_export_permission_denied_message(true), None);

        assert_eq!(
            operations_export_button_label(false, &OperationsExportState::Idle),
            "Export command center"
        );
        assert_eq!(
            operations_export_button_label(false, &OperationsExportState::Pending),
            "Exporting"
        );
        assert_eq!(
            operations_export_button_label(false, &OperationsExportState::Ready),
            "Download ready"
        );
        assert_eq!(
            operations_export_button_label(false, &OperationsExportState::Failed),
            "Retry export"
        );
        assert_eq!(
            operations_export_button_label(false, &OperationsExportState::Denied),
            "Export not available"
        );
    }

    #[test]
    fn operations_required_subroute_workflows_are_surfaced_and_smoked() {
        let source = include_str!("operations.rs");
        let styles = include_str!("../../styles.css");
        let smoke = include_str!("../../../e2e/operations_smoke.spec.ts");
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            "operations_workflow_initial_states",
            "operations_workflow_control_view",
            "get_operations_workflow_summary",
            "operations_workflow_control_allowed",
            "operations_workflow_control_hidden",
            "operations_workflow_unavailable_reason",
            "operations_permissions_allow_read",
            "operations-workflow-surface",
            "operations-workflow-control",
            "data-workflow-route",
            "data-mutation-route",
            "Review exceptions",
            "Saved views",
            "SLA rules",
            "Reason codes",
            "Handoffs",
            "Supervisor reviews",
            "Data quality",
            "Legal hold policy",
            "Activity",
            "Visibility contract",
            "Observability",
            "Audit",
            "Bulk review",
            OPERATIONS_EXCEPTIONS_ROUTE,
            OPERATIONS_SAVED_VIEWS_ROUTE,
            OPERATIONS_SLA_RULES_ROUTE,
            OPERATIONS_REASON_CODES_ROUTE,
            OPERATIONS_HANDOFFS_ROUTE,
            OPERATIONS_SUPERVISOR_REVIEWS_ROUTE,
            OPERATIONS_DATA_QUALITY_ROUTE,
            OPERATIONS_RETENTION_POLICY_ROUTE,
            OPERATIONS_ACTIVITY_ROUTE,
            OPERATIONS_VISIBILITY_CONTRACT_ROUTE,
            OPERATIONS_OBSERVABILITY_ROUTE,
            OPERATIONS_AUDIT_ROUTE,
            OPERATIONS_LEGAL_HOLDS_ROUTE,
            OPERATIONS_BULK_REVIEW_ROUTE,
        ] {
            assert!(
                source.contains(required),
                "missing Operations subroute workflow source contract {required}"
            );
        }

        for required in [
            ".operations-workflow-surface",
            ".operations-workflow-control",
            ".operations-workflow-button",
            ".operations-workflow-status",
            "data-workflow-state",
            "--ops-border-strong",
        ] {
            assert!(
                styles.contains(required),
                "missing Operations subroute workflow style contract {required}"
            );
        }

        for required in [
            "assertOperationsWorkflowControls",
            "Review exceptions",
            "Saved views",
            "SLA rules",
            "Reason codes",
            "Handoffs",
            "Supervisor reviews",
            "Data quality",
            "Legal hold policy",
            "Activity",
            "Visibility contract",
            "Observability",
            "Audit",
            "Bulk review",
            "/api/operations/exceptions",
            "/api/operations/saved-views",
            "/api/operations/sla-rules",
            "/api/operations/reason-codes",
            "/api/operations/handoffs",
            "/api/operations/supervisor-reviews",
            "/api/operations/data-quality",
            "/api/operations/retention-policy",
            "/api/operations/activity",
            "/api/operations/visibility-contract",
            "/api/operations/observability",
            "/api/operations/audit",
        ] {
            assert!(
                smoke.contains(required),
                "missing Operations subroute workflow smoke contract {required}"
            );
        }

        for required in [
            "Operations panel workflow controls",
            "GET /api/operations/exceptions",
            "GET /api/operations/saved-views",
            "GET /api/operations/sla-rules",
            "GET /api/operations/reason-codes",
            "GET /api/operations/handoffs",
            "GET /api/operations/supervisor-reviews",
            "GET /api/operations/data-quality",
            "GET /api/operations/retention-policy",
            "POST /api/operations/legal-holds",
            "GET /api/operations/activity",
            "GET /api/operations/visibility-contract",
            "GET /api/operations/observability",
            "POST /api/operations/bulk-review",
            "GET /api/operations/audit",
            "permission-aware",
            "admin/governance-only",
            "plain-English",
            "Operations role visibility expectations",
            "hidden",
            "Workflow not available",
            "Select records before bulk review",
        ] {
            assert!(
                route_docs.contains(required),
                "missing Operations subroute workflow route doc {required}"
            );
        }

        let controls = operations_workflow_initial_states();
        assert_eq!(controls.len(), 13);
        assert!(controls.iter().any(|control| control.id == "exceptions"));
        assert!(controls
            .iter()
            .any(|control| control.id == "bulk_review" && control.mutation_only));
        assert!(operations_workflow_control_allowed(
            controls
                .iter()
                .find(|control| control.id == "audit")
                .unwrap(),
            &["search.admin".to_string()]
        ));
        assert!(!operations_workflow_control_allowed(
            controls
                .iter()
                .find(|control| control.id == "audit")
                .unwrap(),
            &["search.read".to_string()]
        ));
        assert_eq!(
            operations_workflow_summary_label(
                "Exceptions",
                &serde_json::json!({"exceptions": [{ "id": "one" }]})
            ),
            "Exceptions: 1 item"
        );
    }

    #[test]
    fn operations_role_visibility_contract_matches_backend_permissions() {
        let controls = operations_workflow_initial_states();
        let control = |id: &str| controls.iter().find(|control| control.id == id).unwrap();
        let read_only = vec!["search.read".to_string()];
        let no_access = Vec::<String>::new();
        let admin = vec!["operations.admin".to_string()];
        let exporter = vec!["operations.export".to_string()];
        let legal_hold = vec![
            "search.read".to_string(),
            "operations.legal_hold".to_string(),
        ];
        let audit = vec!["search.read".to_string(), "operations.audit".to_string()];
        let bulk = vec![
            "search.read".to_string(),
            "operations.bulk_review".to_string(),
        ];

        assert!(operations_permissions_allow_export(&admin));
        assert!(operations_permissions_allow_export(&exporter));
        assert!(!operations_permissions_allow_export(&read_only));

        assert!(operations_workflow_control_allowed(
            control("exceptions"),
            &read_only
        ));
        assert!(!operations_workflow_control_allowed(
            control("exceptions"),
            &no_access
        ));
        assert!(operations_workflow_control_hidden(
            control("legal_holds"),
            &read_only
        ));
        assert!(!operations_workflow_control_hidden(
            control("legal_holds"),
            &legal_hold
        ));
        assert!(operations_workflow_control_hidden(
            control("audit"),
            &read_only
        ));
        assert!(!operations_workflow_control_hidden(
            control("audit"),
            &audit
        ));
        assert!(operations_workflow_control_hidden(
            control("bulk_review"),
            &read_only
        ));
        assert!(!operations_workflow_control_hidden(
            control("bulk_review"),
            &bulk
        ));
        assert_eq!(
            operations_workflow_unavailable_reason(control("exceptions"), false),
            "Workflow not available"
        );
        assert_eq!(
            operations_workflow_unavailable_reason(control("bulk_review"), true),
            "Select records before bulk review"
        );
    }

    #[test]
    fn operations_empty_production_account_contract_uses_true_empty_state() {
        let route_docs = include_str!("../../../apiroutes.md");
        let smoke = include_str!("../../../e2e/operations_smoke.spec.ts");
        let payload = CommandCenterResponse {
            modules: operations_empty_module_summary_cards(),
            queue: Vec::new(),
            next_cursor: None,
        };

        assert!(operations_empty_production_account_is_safe(&payload));
        let empty_state = operations_empty_production_account_state();
        assert_eq!(empty_state.label, "No records");
        assert_eq!(empty_state.detail, "No work is waiting in this view.");
        assert_eq!(empty_state.next_step, "Refresh or switch queues.");
        assert!(operations_standard_state_copy_is_safe(empty_state));

        for module in payload.modules {
            assert_eq!(module.count, 0);
            assert_eq!(module.blockers, 0);
            assert_eq!(module_severity_label(module.blockers), "Clear");
            assert_eq!(blocker_label(module.blockers), "No blockers");
        }

        for forbidden in [
            "demo row",
            "sample row",
            "placeholder row",
            "fake customer",
            "fake load",
            "fake carrier",
            "/api/",
            "not_found",
            "missing_company_scope",
        ] {
            assert!(
                !empty_state
                    .detail
                    .to_ascii_lowercase()
                    .contains(&forbidden.to_ascii_lowercase()),
                "empty production copy leaked forbidden term {forbidden}"
            );
        }

        for required in [
            "Operations empty production account contract",
            "GET /api/operations/command-center?limit=75",
            "zero modules",
            "zero queue rows",
            "No records",
            "No work is waiting in this view.",
            "no demo data",
            "no placeholder records",
        ] {
            assert!(
                route_docs.contains(required),
                "missing Operations empty-account route doc {required}"
            );
        }

        for required_smoke in [
            "assertOperationsEmptyProductionAccount",
            "empty production account",
            "zero modules",
            "zero queue rows",
            "No records",
            "No work is waiting in this view.",
        ] {
            assert!(
                smoke.contains(required_smoke),
                "missing Operations empty-account smoke coverage {required_smoke}"
            );
        }
    }

    #[test]
    fn operations_large_data_scroll_interaction_contract_is_stable() {
        let source = include_str!("operations.rs");
        let styles = include_str!("../../styles.css");
        let smoke = include_str!("../../../e2e/operations_smoke.spec.ts");
        let route_docs = include_str!("../../../apiroutes.md");
        let payload = operations_large_data_contract_payload(120);

        assert_eq!(payload.queue.len(), 120);
        assert_eq!(payload.modules.len(), 7);
        assert_eq!(payload.next_cursor, Some(120));
        assert!(operations_large_data_contract_is_stable(
            &payload, "ops-075"
        ));
        assert_eq!(
            command_center_route(
                DEFAULT_SORT,
                "blocked",
                Some("loads"),
                &OperationsOwnershipFilters {
                    responsible_role: "dispatcher".to_string(),
                    assignment_state: "manual_assignment_required".to_string(),
                    assignment_source: "fallback_queue".to_string(),
                    blocked_state: "ownership_blocked".to_string(),
                },
                Some(120),
            ),
            "/api/operations/command-center?limit=75&sort=priority_desc&unresolved_blockers=true&module=loads&responsible_role=dispatcher&assignment_state=manual_assignment_required&assignment_source=fallback_queue&blocked_state=ownership_blocked&cursor=120"
        );

        for required in [
            "operations-table-scroll",
            "command-center-table",
            "command-center-row-selected",
            "command-center-cell",
            "compact_datetime",
            "operations_queue_tabs",
            "selected_item",
            "next_cursor",
        ] {
            assert!(
                source.contains(required),
                "missing high-volume Operations source contract {required}"
            );
        }

        for required_css in [
            ".operations-table-scroll",
            "overflow-x: auto",
            "overflow-y: auto",
            ".command-center-table",
            "min-width: 1180px",
            "table-layout: fixed",
            "position: sticky",
            "text-overflow: ellipsis",
            ".operations-inspector",
            "overflow-y: auto",
            "@media (max-width: 900px)",
            "grid-template-columns: 1fr",
        ] {
            assert!(
                styles.contains(required_css),
                "missing high-volume Operations CSS contract {required_css}"
            );
        }

        for required_smoke in [
            "assertOperationsLargeDataScrollContract",
            "large-data Operations scroll",
            "120",
            "ops-075",
            "route-owned horizontal scroll container",
            "selected row state",
            "next page",
        ] {
            assert!(
                smoke.contains(required_smoke),
                "missing high-volume Operations smoke contract {required_smoke}"
            );
        }

        for required_doc in [
            "Operations large-data scroll and interaction contract",
            "GET /api/operations/command-center?limit=75",
            "120 row",
            "route-owned horizontal scroll container",
            "sticky headers",
            "cell ellipsis",
            "selected-row state",
            "inspector selection",
            "queue tabs",
            "sort",
            "refresh",
            "next-page",
            "desktop",
            "narrow viewport",
        ] {
            assert!(
                route_docs.contains(required_doc),
                "missing high-volume Operations route doc {required_doc}"
            );
        }
    }

    #[test]
    fn operations_production_copy_cleanup_contract_is_documented_and_smoked() {
        let styles = include_str!("../../styles.css");
        let smoke = include_str!("../../../e2e/operations_smoke.spec.ts");
        let route_docs = include_str!("../../../apiroutes.md");
        let visual_contract = include_str!("../../../docs/operations-visual-contract.md");

        for required in [
            "Production Copy Cleanup Rules",
            "raw route names",
            "raw error codes",
            "internal enum names",
            "placeholder labels",
            "verbose helper copy",
            "engineering-only language",
            "plain-English labels",
            "technical details",
            "Operations, Search, Dashboard, Loads, New Load, Tasks, Load Boards, Tracking, EDI, Documents, Document Templates, Customers, Shippers, Assets, Carriers, and Locations",
        ] {
            assert!(
                visual_contract.contains(required),
                "missing Operations production copy contract text {required}"
            );
        }

        for required_css in [
            ".operations-technical-details",
            "font-size: 0.72rem",
            "color: var(--ops-text-muted)",
            "border: 1px solid var(--ops-border-quiet)",
            ".operations-technical-details summary",
            ".operations-technical-details code",
        ] {
            assert!(
                styles.contains(required_css),
                "missing Operations production copy CSS contract {required_css}"
            );
        }

        for required_smoke in [
            "expectProductionCopyContract",
            "technicalDetailsSelectors",
            "copyForbiddenPatterns",
            "raw route names",
            "raw error codes",
            "internal enum names",
            "placeholder labels",
            "verbose helper copy",
            "engineering-only language",
            "Operations production copy cleanup",
        ] {
            assert!(
                smoke.contains(required_smoke),
                "missing Operations production copy smoke coverage {required_smoke}"
            );
        }

        assert!(route_docs.contains("Operations production copy cleanup"));
        assert!(route_docs.contains("No backend route was added"));
        assert!(route_docs.contains("existing API routes are preserved unchanged"));
        assert!(route_docs.contains("/operations"));
        assert!(route_docs.contains("/loads/new"));
        assert!(route_docs.contains("/document-templates"));
    }

    #[test]
    fn operations_permission_regression_matrix_aligns_ui_surfaces() {
        let source = include_str!("operations.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let matrix = include_str!("../../../docs/operations-permission-regression-matrix.md");

        for required in [
            "Operations Permission Regression Matrix",
            "tables",
            "inspectors",
            "exports",
            "notifications",
            "audit fields",
            "private notes",
            "contact details",
            "precise coordinates",
            "margin",
            "cost",
            "override details",
            "destructive actions",
            "operator-safe errors",
            "cross-company isolation",
            "allowlist",
            "denylist",
        ] {
            assert!(
                matrix
                    .to_ascii_lowercase()
                    .contains(&required.to_ascii_lowercase()),
                "missing Operations permission regression matrix UI term {required}"
            );
        }

        for required_role in [
            "admin",
            "dispatcher",
            "tracking",
            "billing",
            "document owner",
            "manager",
            "customer-visible",
            "carrier-visible",
            "restricted",
        ] {
            assert!(
                matrix.contains(required_role),
                "missing Operations permission regression role {required_role}"
            );
        }

        for ui_contract in [
            "CommandCenterItem",
            "revenue_impact",
            "selected_item",
            "operations-inspector",
            "operations-table-scroll",
            "command-center-table",
            "Command center unavailable",
            "No selection",
        ] {
            assert!(
                source.contains(ui_contract),
                "missing Operations UI permission contract point {ui_contract}"
            );
        }

        assert!(route_docs.contains("Operations permission regression matrix"));
        assert!(route_docs.contains("docs/operations-permission-regression-matrix.md"));
        assert!(route_docs.contains("GET /api/operations/visibility-contract"));
    }
}
