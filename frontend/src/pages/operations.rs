use gloo_net::http::Request;
use leptos::*;
use leptos_router::use_navigate;
use serde::{Deserialize, Serialize};
use wasm_bindgen_futures::spawn_local;

const COMMAND_CENTER_BASE_ROUTE: &str = "/api/operations/command-center?limit=75";
const OPERATIONS_PREFERENCES_ROUTE: &str = "/api/operations/preferences";
const DEFAULT_SORT: &str = "priority_desc";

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
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct OperationsPreferences {
    sort: String,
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
    let command_center_navigate = navigate.clone();
    let preferences_navigate = navigate.clone();

    create_effect(move |_| {
        loading.set(true);
        error.set(None);
        let active_sort = sort.get();
        let active_queue = active_queue.get();
        let active_module = active_module.get();
        let ownership_filters = ownership_filters.get();
        let _refresh_version = refresh_version.get();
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
                        Ok(payload) => data.set(Some(payload)),
                        Err(_) => error.set(Some("Command center unavailable".to_string())),
                    }
                }
                Ok(response) => {
                    if matches!(response.status(), 401 | 403) {
                        auth_navigate("/login", Default::default());
                    } else {
                        error.set(Some("Command center unavailable".to_string()));
                    }
                }
                Err(_) => error.set(Some("Command center unavailable".to_string())),
            }
            loading.set(false);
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

    view! {
        <section class="feature-page operations-visual-contract">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>"Command Center"</h1>
                </div>
                <button
                    class="primary-action"
                    type="button"
                    on:click=move |_| refresh_version.update(|version| *version = version.saturating_add(1))
                >
                    "Refresh"
                </button>
            </header>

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
                                on:change=move |event| {
                                    let selected = operations_sort_token(&event_target_value(&event)).to_string();
                                    sort.set(selected.clone());
                                    spawn_local(async move {
                                        let payload = OperationsPreferences { sort: selected };
                                        if let Ok(request) = Request::put(OPERATIONS_PREFERENCES_ROUTE).json(&payload) {
                                            let _ = request.send().await;
                                        }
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
                    {move || operations_inspector(selected_item.get(), data.get().and_then(|payload| payload.next_cursor))}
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

fn operations_queue_tabs() -> [OperationsQueueTab; 5] {
    [
        OperationsQueueTab {
            token: "all",
            label: "All",
            sort_token: None,
        },
        OperationsQueueTab {
            token: "blocked",
            label: "Blocked",
            sort_token: None,
        },
        OperationsQueueTab {
            token: "due_soon",
            label: "Due Soon",
            sort_token: Some("due_asc"),
        },
        OperationsQueueTab {
            token: "unassigned",
            label: "Unassigned",
            sort_token: Some("owner_asc"),
        },
        OperationsQueueTab {
            token: "revenue",
            label: "Revenue",
            sort_token: Some("revenue_desc"),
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
        "blocked" => route.push_str("&unresolved_blockers=true"),
        "due_soon" => route.push_str("&due_window=due_soon"),
        "unassigned" => route.push_str("&owner=unassigned"),
        "revenue" => route = format!("{COMMAND_CENTER_BASE_ROUTE}&sort=revenue_desc"),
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

fn command_center_table(
    loading: bool,
    error: Option<String>,
    queue: Option<Vec<CommandCenterItem>>,
    selected_item: RwSignal<Option<CommandCenterItem>>,
) -> impl IntoView {
    if loading {
        return view! { <div class="preview-message operations-state-loading">"Loading"</div> }
            .into_view();
    }
    if let Some(message) = error {
        return view! { <div class="search-alert operations-state-error">{message}</div> }
            .into_view();
    }
    let queue = queue.unwrap_or_default();
    if queue.is_empty() {
        return view! { <div class="preview-message operations-state-empty">"No work returned"</div> }.into_view();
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
                        let selected_record_id = item.id.clone();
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
                                data-record-id=record_id
                                data-module=module.clone()
                                tabindex="0"
                                aria-selected=move || selected_item.get().as_ref().map(|selected| selected.id.as_str()) == Some(selected_record_id.as_str())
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

fn operations_inspector(selected: Option<CommandCenterItem>, next_cursor: Option<i64>) -> View {
    if let Some(item) = selected {
        let status = operator_label(&item.status);
        let urgency = operator_label(&item.urgency);
        let sla = operator_label(&item.sla_risk);
        let priority = operator_label(&item.customer_priority);
        let blocker = operator_label(&item.blocking_state);
        let due = optional_text(item.due_time);
        let customer = optional_text(item.customer);
        let carrier = optional_text(item.carrier);
        let ownership_detail = ownership_detail_label(
            &item.responsible_role,
            &item.assignment_state,
            &item.assignment_source,
            &item.blocked_state,
        );

        return view! {
            <div class="operations-inspector-active">
                <div class="inspector-header">
                    <p class="eyebrow">"Inspector"</p>
                    <h2>{item.title}</h2>
                </div>
                <dl class="inspector-list">
                    <div><dt>"Module"</dt><dd>{item.label}</dd></div>
                    <div><dt>"Customer"</dt><dd>{customer}</dd></div>
                    <div><dt>"Carrier"</dt><dd>{carrier}</dd></div>
                    <div><dt>"Owner"</dt><dd>{item.assigned_owner}</dd></div>
                    <div><dt>"Ownership"</dt><dd>{ownership_detail}</dd></div>
                    <div><dt>"Due"</dt><dd>{compact_datetime(&due)}</dd></div>
                    <div><dt>"Status"</dt><dd>{status}</dd></div>
                    <div><dt>"Urgency"</dt><dd>{urgency}</dd></div>
                    <div><dt>"SLA"</dt><dd>{sla}</dd></div>
                    <div><dt>"Priority"</dt><dd>{priority}</dd></div>
                    <div><dt>"Blocker"</dt><dd>{blocker}</dd></div>
                    <div><dt>"Next Action"</dt><dd>{item.next_action}</dd></div>
                </dl>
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
                "due_soon",
                None,
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=priority_desc&due_window=due_soon"
        );
        assert_eq!(
            command_center_route(
                DEFAULT_SORT,
                "unassigned",
                Some("loads"),
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=priority_desc&owner=unassigned&module=loads"
        );
        assert_eq!(
            command_center_route(
                DEFAULT_SORT,
                "revenue",
                None,
                &OperationsOwnershipFilters::default(),
                None,
            ),
            "/api/operations/command-center?limit=75&sort=revenue_desc"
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
    fn operations_visual_contract_guardrails_are_documented_and_styled() {
        let source = include_str!("operations.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let styles = include_str!("../../styles.css");
        let route_docs = include_str!("../../../apiroutes.md");
        let visual_contract = include_str!("../../../docs/operations-visual-contract.md");

        for required in [
            "dark, dense, professional operations visual language",
            "tables remain horizontally scrollable",
            "compact horizontal KPI strip",
            "compact segmented tabs",
            "stable right inspector",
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
            "command-center-cell",
        ] {
            assert!(
                source.contains(required_class) || styles.contains(required_class),
                "missing Operations visual state class {required_class}"
            );
        }

        for required_css in [
            ".operations-table-scroll",
            "overflow-x: auto",
            "min-width: 1180px",
            "text-overflow: ellipsis",
            ".operations-kpi-strip",
            ".operations-module-kpi",
            "repeat(auto-fit, minmax(148px, 1fr))",
            ".command-center-table tr[aria-selected=\"true\"] td",
            ".operations-queue-tabs button",
            "border-radius: 0",
            ".operations-inspector",
            "min-height: 0",
            "overflow-y: auto",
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
        assert!(route_docs.contains("docs/operations-visual-contract.md"));
        assert!(route_docs.contains("No new backend route"));
        assert!(route_docs.contains("compact horizontal KPI strip"));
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
