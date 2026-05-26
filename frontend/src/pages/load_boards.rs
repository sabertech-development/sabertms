use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_params_map};
use serde::{Deserialize, Serialize};
use wasm_bindgen_futures::spawn_local;

const LOAD_BOARDS_ROUTE: &str = "/api/loadboard/loads?archive_scope=all&limit=75&sort=stloads_desc";
const STLOADS_WEBHOOK_EVENTS_ROUTE: &str = "/api/loadboard/stloads/events?limit=75";
const LOAD_BOARDS_SESSION_ROUTE: &str = "/api/auth/session";
const LOAD_BOARD_CREATE_TASK_ROUTE: &str = "/api/dashboard/actions/create-task";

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
    permissions: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct StloadsWebhookEventsResponse {
    events: Vec<StloadsWebhookEvent>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct StloadsWebhookEvent {
    id: String,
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
    event_type: String,
    category: String,
    actor_email: Option<String>,
    event_data: serde_json::Value,
    backend_timestamp: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct LoadBoardLoad {
    id: String,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadBoardView {
    All,
    NeedsAction,
    PostingQueue,
    SyncErrors,
    WebhookEvents,
    Posted,
    Booked,
    Failed,
    Closed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadBoardOperatorAction {
    Push,
    Withdraw,
    Close,
    Requeue,
}

impl LoadBoardOperatorAction {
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

impl LoadBoardView {
    fn all() -> [Self; 9] {
        [
            Self::All,
            Self::NeedsAction,
            Self::PostingQueue,
            Self::SyncErrors,
            Self::WebhookEvents,
            Self::Posted,
            Self::Booked,
            Self::Failed,
            Self::Closed,
        ]
    }

    fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::NeedsAction => "Needs Action",
            Self::PostingQueue => "Posting Queue",
            Self::SyncErrors => "Sync Errors",
            Self::WebhookEvents => "Webhook Events",
            Self::Posted => "Posted",
            Self::Booked => "Booked",
            Self::Failed => "Failed",
            Self::Closed => "Closed",
        }
    }

    fn includes(self, load: &LoadBoardLoad) -> bool {
        let state = normalized_board_state(load.stloads_state.as_deref(), &load.status);
        match self {
            Self::All => true,
            Self::NeedsAction => load_board_needs_action(load),
            Self::PostingQueue => load_board_in_posting_queue(load),
            Self::SyncErrors => load_board_has_sync_error(load),
            Self::WebhookEvents => false,
            Self::Posted => state == "posted",
            Self::Booked => state == "booked",
            Self::Failed => state == "failed",
            Self::Closed => state == "closed" || state == "withdrawn",
        }
    }
}

#[component]
pub fn LoadBoardsPage() -> impl IntoView {
    let navigate = use_navigate();
    let loads = create_rw_signal(Vec::<LoadBoardLoad>::new());
    let webhook_events = create_rw_signal(Vec::<StloadsWebhookEvent>::new());
    let selected_events = create_rw_signal(Vec::<LoadBoardEvent>::new());
    let permissions = create_rw_signal(Vec::<String>::new());
    let selected_id = create_rw_signal(None::<String>);
    let selected_view = create_rw_signal(LoadBoardView::All);
    let loading = create_rw_signal(true);
    let webhook_loading = create_rw_signal(true);
    let error = create_rw_signal(None::<String>);
    let webhook_error = create_rw_signal(None::<String>);
    let selected_events_error = create_rw_signal(None::<String>);
    let action_message = create_rw_signal(None::<String>);
    let next_cursor = create_rw_signal(None::<usize>);
    let refresh_tick = create_rw_signal(0usize);
    let auth_navigate = navigate.clone();

    create_effect(move |_| {
        spawn_local(async move {
            if let Ok(response) = Request::get(LOAD_BOARDS_SESSION_ROUTE).send().await {
                if response.ok() {
                    if let Ok(session) = response.json::<LoadBoardSessionResponse>().await {
                        if let Some(user) = session.user {
                            permissions.set(user.permissions);
                        }
                    }
                }
            }
        });
    });

    create_effect(move |_| {
        refresh_tick.get();
        loading.set(true);
        error.set(None);
        let auth_navigate = auth_navigate.clone();
        spawn_local(async move {
            match Request::get(LOAD_BOARDS_ROUTE).send().await {
                Ok(response) if response.ok() => {
                    match response.json::<LoadBoardListResponse>().await {
                        Ok(payload) => {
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
                        }
                        Err(_) => error.set(Some("Load board records unavailable".to_string())),
                    }
                }
                Ok(response) => {
                    if response.status() == 401 || response.status() == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        error.set(Some("Load board records unavailable".to_string()));
                    }
                }
                Err(_) => error.set(Some("Load board records unavailable".to_string())),
            }
            loading.set(false);
        });
    });

    let selected_events_auth_navigate = navigate.clone();
    create_effect(move |_| {
        let selected = selected_id.get();
        selected_events.set(Vec::new());
        selected_events_error.set(None);
        let Some(load_id) = selected else {
            return;
        };
        let selected_events_auth_navigate = selected_events_auth_navigate.clone();
        spawn_local(async move {
            let route = format!("/api/loadboard/loads/{load_id}/events?category=stloads");
            match Request::get(&route).send().await {
                Ok(response) if response.ok() => {
                    match response.json::<LoadEventsResponse>().await {
                        Ok(payload) => selected_events.set(payload.events),
                        Err(_) => {
                            selected_events_error.set(Some("Event history unavailable".to_string()))
                        }
                    }
                }
                Ok(response) => {
                    if response.status() == 401 || response.status() == 403 {
                        selected_events_auth_navigate("/login", Default::default());
                    } else {
                        selected_events_error.set(Some("Event history unavailable".to_string()));
                    }
                }
                Err(_) => selected_events_error.set(Some("Event history unavailable".to_string())),
            }
        });
    });

    let webhook_auth_navigate = navigate.clone();
    create_effect(move |_| {
        refresh_tick.get();
        webhook_loading.set(true);
        webhook_error.set(None);
        let webhook_auth_navigate = webhook_auth_navigate.clone();
        spawn_local(async move {
            match Request::get(STLOADS_WEBHOOK_EVENTS_ROUTE).send().await {
                Ok(response) if response.ok() => {
                    match response.json::<StloadsWebhookEventsResponse>().await {
                        Ok(payload) => webhook_events.set(payload.events),
                        Err(_) => webhook_error.set(Some("Webhook events unavailable".to_string())),
                    }
                }
                Ok(response) => {
                    if response.status() == 401 || response.status() == 403 {
                        webhook_auth_navigate("/login", Default::default());
                    } else {
                        webhook_error.set(Some("Webhook events unavailable".to_string()));
                    }
                }
                Err(_) => webhook_error.set(Some("Webhook events unavailable".to_string())),
            }
            webhook_loading.set(false);
        });
    });

    let visible_loads = create_memo(move |_| {
        let current = selected_view.get();
        loads
            .get()
            .into_iter()
            .filter(|load| current.includes(load))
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
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>"Load Boards"</h1>
                </div>
                <div class="loadboards-header-actions">
                    <button type="button" on:click=move |_| refresh_tick.update(|tick| *tick += 1)>"Refresh"</button>
                    <a class="primary-action" href="/loads/new">"New Load"</a>
                </div>
            </header>

            <section class="loadboards-overview" aria-label="Load board overview">
                {move || load_board_metrics(loads.get()).into_iter().map(|metric| view! {
                    <div class=metric.class_name>
                        <span>{metric.label}</span>
                        <strong>{metric.value}</strong>
                    </div>
                }).collect_view()}
            </section>

            {move || error.get().map(|message| view! { <div class="loadboards-alert">{message}</div> })}

            <section class="loadboards-layout">
                <section class="loadboards-panel">
                    <nav class="loadboards-tabs" aria-label="Load board views">
                        {LoadBoardView::all().into_iter().map(|view_id| {
                            let count = if view_id == LoadBoardView::WebhookEvents {
                                webhook_events.get().len()
                            } else {
                                loads.get().iter().filter(|load| view_id.includes(load)).count()
                            };
                            view! {
                                <button
                                    type="button"
                                    class:active=move || selected_view.get() == view_id
                                    on:click=move |_| selected_view.set(view_id)
                                >
                                    <span>{view_id.label()}</span>
                                    <strong>{count}</strong>
                                </button>
                            }
                        }).collect_view()}
                    </nav>

                    <div class="loadboards-panel-header">
                        <h2>{move || selected_view.get().label()}</h2>
                        <span>{move || if selected_view.get() == LoadBoardView::WebhookEvents {
                            load_board_webhook_page_state(webhook_loading.get(), webhook_events.get().len())
                        } else {
                            load_board_page_state(loading.get(), visible_loads.get().len(), next_cursor.get())
                        }}</span>
                    </div>

                    {move || if selected_view.get() == LoadBoardView::WebhookEvents {
                        load_board_webhook_events_table(
                            webhook_loading.get(),
                            webhook_events.get(),
                            webhook_error.get(),
                            permissions.get(),
                            action_message,
                            refresh_tick,
                        )
                    } else {
                        view! {
                            <div class="loadboards-table-scroll">
                                <table class="loadboards-table">
                                    <thead>
                                        <tr>
                                            <th>"Load"</th>
                                            <th>"Status"</th>
                                            <th>"Customer"</th>
                                            <th>"Lane"</th>
                                            <th>"Schedule"</th>
                                            <th>"Equipment"</th>
                                            <th>"Carrier"</th>
                                            <th>"Rate"</th>
                                            <th>"Board Action"</th>
                                            <th>"Triggered By"</th>
                                            <th>"Result"</th>
                                            <th>"Last Sync"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {move || load_board_rows(
                                            loading.get(),
                                            visible_loads.get(),
                                            selected_id.get(),
                                            selected_id,
                                        )}
                                    </tbody>
                                </table>
                            </div>
                        }.into_view()
                    }}
                </section>

                <aside class="loadboards-inspector" aria-label="Load board inspector">
                    {move || load_board_inspector(
                        selected_load.get(),
                        selected_events.get(),
                        selected_events_error.get(),
                        permissions.get(),
                        action_message,
                        refresh_tick,
                    )}
                </aside>
            </section>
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
    selected_id: Option<String>,
    selected_id_signal: RwSignal<Option<String>>,
) -> View {
    if loading {
        return view! {
            <tr>
                <td colspan="12" class="loadboards-table-state">"Loading"</td>
            </tr>
        }
        .into_view();
    }

    if rows.is_empty() {
        return view! {
            <tr>
                <td colspan="12" class="loadboards-table-state">
                    <div class="loadboards-empty-state">
                        <strong>"No load board records"</strong>
                        <span>"Records appear here after Saber loads are queued, posted, booked, withdrawn, or closed on STLoads."</span>
                    </div>
                </td>
            </tr>
        }
        .into_view();
    }

    rows.into_iter()
        .map(|load| {
            let row_id = load.id.clone();
            let selected = selected_id.as_ref().is_some_and(|id| id == &load.id);
            view! {
                <tr
                    class:loadboards-row-selected=move || selected
                    tabindex="0"
                    on:click=move |_| selected_id_signal.set(Some(row_id.clone()))
                >
                    <td><a href=format!("/loads/{}", load.id.clone())>{load.load_number.clone()}</a></td>
                    <td><span class=load_board_status_class(&load)>{load_board_status_label(&load)}</span></td>
                    <td>{display_value(load.customer.as_deref())}</td>
                    <td>{format!("{} -> {}", display_value(load.origin.as_deref()), display_value(load.destination.as_deref()))}</td>
                    <td>{load_board_schedule(&load)}</td>
                    <td>{display_value(load.equipment_requirements.as_deref())}</td>
                    <td>{display_value(load.carrier.as_deref())}</td>
                    <td>{rate_visibility_label(load.rate.as_deref())}</td>
                    <td>{load_board_action_state(&load)}</td>
                    <td>{display_value(load.owner.as_deref())}</td>
                    <td>{load_board_result_message(&load)}</td>
                    <td>{compact_timestamp(&load.updated_at)}</td>
                </tr>
            }
        })
        .collect_view()
        .into_view()
}

fn load_board_webhook_events_table(
    loading: bool,
    rows: Vec<StloadsWebhookEvent>,
    error: Option<String>,
    permissions: Vec<String>,
    action_message: RwSignal<Option<String>>,
    refresh_tick: RwSignal<usize>,
) -> View {
    view! {
        <div class="loadboards-table-scroll">
            <table class="loadboards-table loadboards-webhook-table">
                <thead>
                    <tr>
                        <th>"Received"</th>
                        <th>"Event"</th>
                        <th>"Result"</th>
                        <th>"Load"</th>
                        <th>"STLoads Record"</th>
                        <th>"Task"</th>
                        <th>"Retry"</th>
                        <th>"Message"</th>
                    </tr>
                </thead>
                <tbody>
                    {load_board_webhook_event_rows(
                        loading,
                        rows,
                        error,
                        permissions,
                        action_message,
                        refresh_tick,
                    )}
                </tbody>
            </table>
        </div>
    }
    .into_view()
}

fn load_board_webhook_event_rows(
    loading: bool,
    rows: Vec<StloadsWebhookEvent>,
    error: Option<String>,
    permissions: Vec<String>,
    action_message: RwSignal<Option<String>>,
    refresh_tick: RwSignal<usize>,
) -> View {
    if loading {
        return view! {
            <tr>
                <td colspan="8" class="loadboards-table-state">"Loading"</td>
            </tr>
        }
        .into_view();
    }

    if let Some(message) = error {
        return view! {
            <tr>
                <td colspan="8" class="loadboards-table-state">{message}</td>
            </tr>
        }
        .into_view();
    }

    if rows.is_empty() {
        return view! {
            <tr>
                <td colspan="8" class="loadboards-table-state">
                    <div class="loadboards-empty-state">
                        <strong>"No webhook events"</strong>
                        <span>"STLoads booked, cancelled, closed, message, status, rate, and document updates appear here after they are received."</span>
                    </div>
                </td>
            </tr>
        }
        .into_view();
    }

    rows.into_iter()
        .map(|event| {
            let can_retry = load_board_webhook_event_can_retry(&event);
            let task_enabled = load_board_can_create_follow_up_task(&permissions);
            let retry_event = event.clone();
            let task_event = event.clone();
            let task_permissions = permissions.clone();
            view! {
                <tr>
                    <td>{compact_timestamp(&event.received_at)}</td>
                    <td><span class=load_board_webhook_status_class(&event.status)>{event.status.clone()}</span></td>
                    <td>{event.result.clone()}</td>
                    <td><a href=format!("/loads/{}", event.load_id.clone())>{event.load_number.clone()}</a></td>
                    <td>{load_board_remote_record_link(event.remote_record_id.as_deref())}</td>
                    <td>{load_board_webhook_follow_up_task_button(
                        task_event,
                        task_enabled,
                        task_permissions,
                        action_message,
                    )}</td>
                    <td>
                        <button
                            type="button"
                            class="loadboards-inline-action"
                            disabled=!can_retry
                            on:click=move |_| {
                                if !can_retry {
                                    return;
                                }
                                let event = retry_event.clone();
                                spawn_local(async move {
                                    action_message.set(Some("Retrying STLoads sync".to_string()));
                                    let route = format!("/api/loadboard/stloads/errors/{}/retry", event.id);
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
                                            _ => action_message.set(Some("STLoads sync retry failed".to_string())),
                                        },
                                        Err(_) => action_message.set(Some("STLoads sync retry failed".to_string())),
                                    }
                                });
                            }
                        >{load_board_webhook_retry_state(&event)}</button>
                    </td>
                    <td>{event.message.clone()}</td>
                </tr>
            }
        })
        .collect_view()
        .into_view()
}

fn load_board_inspector(
    load: Option<LoadBoardLoad>,
    events: Vec<LoadBoardEvent>,
    events_error: Option<String>,
    permissions: Vec<String>,
    action_message: RwSignal<Option<String>>,
    refresh_tick: RwSignal<usize>,
) -> View {
    let Some(load) = load else {
        return view! {
            <div class="loadboards-inspector-empty">
                <p class="eyebrow">"Inspector"</p>
                <h2>"No selection"</h2>
                <span>"Select a load board record."</span>
            </div>
        }
        .into_view();
    };

    let next_action = load_board_next_action(&load);
    let last_request = load_board_last_request(&events);
    let last_response = load_board_last_response(&events);
    let stloads_record_route = load_board_stloads_record_route(&events);
    view! {
        <div class="loadboards-inspector-shell">
            <div class="loadboards-inspector-header">
                <p class="eyebrow">"Inspector"</p>
                <h2>{load.load_number.clone()}</h2>
                <span class=load_board_status_class(&load)>{load_board_status_label(&load)}</span>
            </div>
            <div class="loadboards-inspector-actions">
                <a href=format!("/loads/{}", load.id)>"Open Load"</a>
                <a href=load_board_related_tasks_route(&load)>"Related Tasks"</a>
                <a href=stloads_record_route target="_blank" rel="noreferrer">"Open STLoads"</a>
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
                    )
                }).collect_view()}
            </div>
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
                <div><dt>"Rate"</dt><dd>{rate_visibility_label(load.rate.as_deref())}</dd></div>
                <div><dt>"Documents"</dt><dd>{readiness_label(load.documents.as_deref())}</dd></div>
                <div><dt>"Tracking"</dt><dd>{readiness_label(load.tracking.as_deref())}</dd></div>
                <div><dt>"Margin"</dt><dd>{margin_label(load.margin.as_deref())}</dd></div>
                <div><dt>"Owner"</dt><dd>{display_value(load.owner.as_deref())}</dd></div>
                <div><dt>"Next"</dt><dd>{next_action}</dd></div>
                <div><dt>"Readiness"</dt><dd>{publish_readiness_summary(&load)}</dd></div>
                <div><dt>"Sync Error"</dt><dd>{sync_error_reason(&load)}</dd></div>
                <div><dt>"Last Request"</dt><dd>{last_request}</dd></div>
                <div><dt>"Last Response"</dt><dd>{last_response}</dd></div>
                <div><dt>"Retry"</dt><dd>{sync_error_retry_state(&load)}</dd></div>
                <div><dt>"Resolution"</dt><dd>{sync_error_resolution_state(&load)}</dd></div>
            </dl>
            <div class="loadboards-inspector-section">
                <h3>"STLoads Event Timeline"</h3>
                {load_board_event_timeline(events.clone(), events_error.clone())}
            </div>
            <div class="loadboards-inspector-section">
                <h3>"Retry History"</h3>
                {load_board_retry_history(&events)}
            </div>
            <div class="loadboards-inspector-section">
                <h3>"Audit Trail"</h3>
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

fn load_board_event_timeline(events: Vec<LoadBoardEvent>, error: Option<String>) -> View {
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
        >"Create Task"</button>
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
        >"Create"</button>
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
        || events.iter().any(load_board_event_is_carrier_response)
}

fn load_board_webhook_follow_up_task_available(event: &StloadsWebhookEvent) -> bool {
    let status = event.status.to_ascii_lowercase();
    let result = event.result.to_ascii_lowercase();
    status.contains("carrier")
        || result.contains("review")
        || result.contains("failed")
        || event.message.to_ascii_lowercase().contains("missing")
}

fn load_board_follow_up_reason_for_load(
    load: &LoadBoardLoad,
    events: &[LoadBoardEvent],
) -> &'static str {
    if events.iter().any(load_board_event_is_carrier_response) {
        "Carrier response needs review"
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

fn load_board_operator_action_button(
    action: LoadBoardOperatorAction,
    load: &LoadBoardLoad,
    permissions: &[String],
    action_message: RwSignal<Option<String>>,
    refresh_tick: RwSignal<usize>,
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
                spawn_local(async move {
                    action_message.set(Some(format!("Queueing {}", action.label())));
                    let route = action.route(&load.id);
                    let idempotency_key = load_board_action_idempotency_key(&load, action);
                    let request = Request::post(&route)
                        .header("x-sabertms-csrf", "loads.v1")
                        .header("idempotency-key", &idempotency_key)
                        .send()
                        .await;
                    match request {
                        Ok(response) if response.ok() => {
                            action_message.set(Some(action.success_message().to_string()));
                            refresh_tick.update(|tick| *tick += 1);
                        }
                        Ok(_) | Err(_) => {
                            action_message.set(Some(format!("{} failed", action.label())));
                        }
                    }
                });
            }
        >{action.label()}</button>
    }
    .into_view()
}

fn load_board_action_enabled(
    action: LoadBoardOperatorAction,
    load: &LoadBoardLoad,
    permissions: &[String],
) -> bool {
    load_board_has_stloads_permission(permissions)
        && matches!(
            load_board_action_disabled_reason(action, load, permissions).as_str(),
            "Ready"
        )
}

fn load_board_action_disabled_reason(
    action: LoadBoardOperatorAction,
    load: &LoadBoardLoad,
    permissions: &[String],
) -> String {
    if !load_board_has_stloads_permission(permissions) {
        return "Not permitted".to_string();
    }
    let state = normalized_board_state(load.stloads_state.as_deref(), &load.status);
    match action {
        LoadBoardOperatorAction::Push => load_board_push_disabled_reason(load, permissions),
        LoadBoardOperatorAction::Withdraw => match state {
            "queued" | "posted" => "Ready".to_string(),
            "booked" => "Booked loads cannot be withdrawn here".to_string(),
            "withdrawn" => "Already withdrawn".to_string(),
            "closed" => "Closed".to_string(),
            _ => "Not posted".to_string(),
        },
        LoadBoardOperatorAction::Close => match state {
            "posted" | "booked" => "Ready".to_string(),
            "closed" => "Already closed".to_string(),
            "withdrawn" => "Withdrawn".to_string(),
            _ => "Not posted".to_string(),
        },
        LoadBoardOperatorAction::Requeue => match state {
            "failed" | "withdrawn" => "Ready".to_string(),
            "queued" => "Already queued".to_string(),
            "posted" | "booked" => "Already posted".to_string(),
            _ => "No failed handoff".to_string(),
        },
    }
}

fn load_board_can_push_to_stloads(load: &LoadBoardLoad, permissions: &[String]) -> bool {
    load_board_action_enabled(LoadBoardOperatorAction::Push, load, permissions)
}

fn load_board_has_stloads_permission(permissions: &[String]) -> bool {
    load_board_has_permission(
        permissions,
        &["loads.stloads", "loads.admin", "search.loads", "search.admin"],
    )
}

fn load_board_has_permission(permissions: &[String], allowed: &[&str]) -> bool {
    permissions
        .iter()
        .map(|permission| permission.trim())
        .any(|permission| allowed.iter().any(|allowed| permission == *allowed))
}

fn load_board_push_disabled_reason(load: &LoadBoardLoad, permissions: &[String]) -> String {
    if !load_board_has_stloads_permission(permissions) {
        return "Not permitted".to_string();
    }
    let issues = publish_readiness_issues(load);
    if !issues.is_empty() {
        return issues.join(", ");
    }
    match normalized_board_state(load.stloads_state.as_deref(), &load.status) {
        "ready" | "not_posted" => "Ready".to_string(),
        "queued" => "Already queued".to_string(),
        "posted" | "booked" => "Already posted".to_string(),
        "closed" | "withdrawn" => "Closed".to_string(),
        "failed" => "Use retry".to_string(),
        _ => "Not eligible".to_string(),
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
    permissions
        .iter()
        .map(|permission| permission.trim())
        .any(|permission| matches!(permission, "loads.admin" | "search.admin"))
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
    let event_type = event.event_type.replace('_', " ");
    let mut chars = event_type.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
        None => "Event".to_string(),
    }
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
        .map(|value| value.replace('_', " "))
        .unwrap_or_else(|| "Recorded".to_string())
}

#[derive(Clone)]
struct LoadBoardMetric {
    label: &'static str,
    value: String,
    class_name: &'static str,
}

fn load_board_metrics(loads: Vec<LoadBoardLoad>) -> Vec<LoadBoardMetric> {
    vec![
        LoadBoardMetric {
            label: "Posted",
            value: loads
                .iter()
                .filter(|load| board_state_is(load, "posted"))
                .count()
                .to_string(),
            class_name: "loadboards-metric",
        },
        LoadBoardMetric {
            label: "Queued",
            value: loads
                .iter()
                .filter(|load| board_state_is(load, "queued"))
                .count()
                .to_string(),
            class_name: "loadboards-metric",
        },
        LoadBoardMetric {
            label: "Booked",
            value: loads
                .iter()
                .filter(|load| board_state_is(load, "booked"))
                .count()
                .to_string(),
            class_name: "loadboards-metric",
        },
        LoadBoardMetric {
            label: "Needs Action",
            value: loads
                .iter()
                .filter(|load| load_board_needs_action(load))
                .count()
                .to_string(),
            class_name: "loadboards-metric loadboards-metric-attention",
        },
        LoadBoardMetric {
            label: "Failed",
            value: loads
                .iter()
                .filter(|load| board_state_is(load, "failed"))
                .count()
                .to_string(),
            class_name: "loadboards-metric loadboards-metric-risk",
        },
        LoadBoardMetric {
            label: "Withdrawn",
            value: loads
                .iter()
                .filter(|load| board_state_is(load, "withdrawn"))
                .count()
                .to_string(),
            class_name: "loadboards-metric",
        },
        LoadBoardMetric {
            label: "Closed",
            value: loads
                .iter()
                .filter(|load| board_state_is(load, "closed"))
                .count()
                .to_string(),
            class_name: "loadboards-metric",
        },
        LoadBoardMetric {
            label: "Sync Health",
            value: load_board_sync_health(&loads),
            class_name: load_board_sync_health_class(&loads),
        },
        LoadBoardMetric {
            label: "Last STLoads",
            value: load_board_last_success(&loads),
            class_name: "loadboards-metric",
        },
    ]
}

fn load_board_sync_health(loads: &[LoadBoardLoad]) -> String {
    if loads.iter().any(|load| board_state_is(load, "failed")) {
        "Needs attention".to_string()
    } else if loads.iter().any(|load| {
        ["queued", "posted", "booked", "withdrawn", "closed"]
            .iter()
            .any(|state| board_state_is(load, state))
    }) {
        "Connected".to_string()
    } else {
        "No activity".to_string()
    }
}

fn load_board_sync_health_class(loads: &[LoadBoardLoad]) -> &'static str {
    if loads.iter().any(|load| board_state_is(load, "failed")) {
        "loadboards-metric loadboards-metric-risk"
    } else {
        "loadboards-metric"
    }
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
    } else if state.contains("queue") || state.contains("waiting") {
        "queued"
    } else if state.contains("book") || state.contains("covered") {
        "booked"
    } else if state.contains("withdraw") {
        "withdrawn"
    } else if state.contains("close") || state.contains("deliver") || state.contains("cancel") {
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
    } else if state.contains("credential") || state.contains("auth") {
        "Connection credentials need review"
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
    } else if state.contains("credential") || state.contains("auth") || state.contains("validation")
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
    let mut issues = Vec::new();

    if load.customer.as_deref().is_none_or_blank() {
        issues.push("Add customer");
    }
    if load.origin.as_deref().is_none_or_blank() || load.destination.as_deref().is_none_or_blank() {
        issues.push("Complete lane");
    }
    if load.rate.as_deref().is_none_or_blank() {
        issues.push("Add rate");
    }
    if load.equipment_requirements.as_deref().is_none_or_blank() {
        issues.push("Add equipment");
    }
    if load.customer_contact.as_deref().is_none_or_blank()
        && load.carrier_contact.as_deref().is_none_or_blank()
    {
        issues.push("Add contact");
    }
    if load.documents.as_deref().is_none_or_blank()
        || readiness_label(load.documents.as_deref()) == "Needs review"
    {
        issues.push("Review documents");
    }
    if normalized_board_state(load.stloads_state.as_deref(), &load.status) == "failed" {
        issues.push("Review STLoads failure");
    }

    issues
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
    visible_count: usize,
    next_cursor: Option<usize>,
) -> String {
    if loading {
        "Loading".to_string()
    } else if visible_count == 0 {
        "No records".to_string()
    } else if next_cursor.is_some() {
        format!("{visible_count} shown")
    } else {
        format!("{visible_count} records")
    }
}

fn load_board_webhook_page_state(loading: bool, count: usize) -> String {
    if loading {
        "Loading".to_string()
    } else {
        format!("{count} events")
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

fn load_board_webhook_event_can_retry(event: &StloadsWebhookEvent) -> bool {
    event.result.eq_ignore_ascii_case("needs review")
        || event.result.to_ascii_lowercase().contains("held")
        || event.message.to_ascii_lowercase().contains("retry")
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

fn margin_label(margin: Option<&str>) -> String {
    margin
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|_| "Ready".to_string())
        .unwrap_or_else(|| "Not posted".to_string())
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

    fn load_with_state(stloads_state: Option<&str>) -> LoadBoardLoad {
        LoadBoardLoad {
            id: "load-1".to_string(),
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
    fn load_board_metrics_count_operator_states() {
        let metrics = load_board_metrics(vec![
            load_with_state(Some("posted")),
            load_with_state(Some("queued")),
            load_with_state(Some("failed")),
        ]);

        assert_eq!(metric_value(&metrics, "Posted"), "1");
        assert_eq!(metric_value(&metrics, "Queued"), "1");
        assert_eq!(metric_value(&metrics, "Failed"), "1");
        assert_eq!(metric_value(&metrics, "Sync Health"), "Needs attention");
        assert!(LoadBoardView::PostingQueue.includes(&load_with_state(Some("queued"))));
        assert!(LoadBoardView::PostingQueue.includes(&load_with_state(Some("failed"))));
        assert!(LoadBoardView::SyncErrors.includes(&load_with_state(Some("failed"))));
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
        assert!(issues.contains(&"Add rate"));
        assert!(issues.contains(&"Add equipment"));
        assert!(issues.contains(&"Add contact"));
        assert!(issues.contains(&"Review documents"));
    }

    #[test]
    fn sync_error_view_uses_plain_english_reasons() {
        let rejected = load_with_state(Some("provider_rejected"));
        let credential = load_with_state(Some("credential_error"));
        let timeout = load_with_state(Some("network_timeout"));

        assert_eq!(sync_error_reason(&rejected), "STLoads rejected the handoff");
        assert_eq!(
            sync_error_reason(&credential),
            "Connection credentials need review"
        );
        assert_eq!(sync_error_reason(&timeout), "STLoads connection failed");
        assert_eq!(sync_error_retry_state(&credential), "Fix required first");
        assert_eq!(sync_error_resolution_state(&timeout), "Open");
    }

    #[test]
    fn webhook_events_view_uses_plain_english_event_states() {
        let event = StloadsWebhookEvent {
            id: "event-1".to_string(),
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
        assert_eq!(load_board_webhook_page_state(false, 1), "1 events");
    }

    #[test]
    fn webhook_events_view_marks_reviewable_failures() {
        let event = StloadsWebhookEvent {
            id: "event-2".to_string(),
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
                event_type: "stloads_push_queued".to_string(),
                category: "stloads".to_string(),
                actor_email: Some("ops@saber.test".to_string()),
                event_data: serde_json::json!({"push_status": "queued", "provider_response_body": "hidden"}),
                backend_timestamp: "2026-05-25T10:00:00Z".to_string(),
            },
            LoadBoardEvent {
                id: "event-2".to_string(),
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
            "Stloads push queued at 2026-05-25 10:00"
        );
        assert_eq!(
            load_board_last_response(&events),
            "booked at 2026-05-25 10:05"
        );
    }

    #[test]
    fn technical_detail_panel_is_admin_only_and_redacts_metadata() {
        let events = vec![LoadBoardEvent {
            id: "event-1".to_string(),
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

    fn metric_value(metrics: &[LoadBoardMetric], label: &str) -> String {
        metrics
            .iter()
            .find(|metric| metric.label == label)
            .map(|metric| metric.value.clone())
            .unwrap()
    }
}
