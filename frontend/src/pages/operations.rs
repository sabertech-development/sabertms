use gloo_net::http::Request;
use leptos::*;
use leptos_router::use_navigate;
use serde::{Deserialize, Serialize};
use wasm_bindgen_futures::spawn_local;

const COMMAND_CENTER_BASE_ROUTE: &str = "/api/operations/command-center?limit=75";
const COMMAND_CENTER_ROUTE: &str = COMMAND_CENTER_BASE_ROUTE;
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
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct OperationsPreferences {
    sort: String,
}

#[component]
pub fn OperationsPage() -> impl IntoView {
    let navigate = use_navigate();
    let data = create_rw_signal(None::<CommandCenterResponse>);
    let loading = create_rw_signal(true);
    let error = create_rw_signal(None::<String>);
    let sort = create_rw_signal(DEFAULT_SORT.to_string());
    let command_center_navigate = navigate.clone();
    let preferences_navigate = navigate.clone();

    create_effect(move |_| {
        loading.set(true);
        error.set(None);
        let active_sort = sort.get();
        let auth_navigate = command_center_navigate.clone();
        spawn_local(async move {
            match Request::get(&command_center_route_for_sort(&active_sort))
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
                <button class="primary-action" type="button">"Refresh"</button>
            </header>

            <section class="metric-grid">
                {move || data.get().map(|payload| payload.modules.into_iter().map(module_card).collect_view()).unwrap_or_else(|| view! { <div class="metric-card"><span>"Status"</span><strong>{if loading.get() { "Loading" } else { "Unavailable" }}</strong></div> }.into_view())}
            </section>

            <section class="feature-layout operations-layout-stable">
                <section class="work-area operations-work-area">
                    <nav class="queue-tabs operations-queue-tabs" aria-label="Operations queues">
                        {["All", "Blocked", "Due Soon", "Unassigned", "Revenue"].into_iter().enumerate().map(|(index, label)| view! {
                            <button type="button" class:active=move || index == 0>{label}</button>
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
                            <button type="button">"Columns"</button>
                            <button type="button">"Export"</button>
                        </div>
                    </div>
                    {move || command_center_table(loading.get(), error.get(), data.get().map(|payload| payload.queue))}
                </section>

                <aside class="inspector operations-inspector">
                    <div class="inspector-header">
                        <p class="eyebrow">"Inspector"</p>
                        <h2>"No selection"</h2>
                    </div>
                    <dl class="inspector-list">
                        <div><dt>"Route"</dt><dd>{COMMAND_CENTER_ROUTE}</dd></div>
                        <div><dt>"Scope"</dt><dd>"Company"</dd></div>
                        <div><dt>"Modules"</dt><dd>"Operations"</dd></div>
                        <div><dt>"Next Page"</dt><dd>{move || data.get().and_then(|payload| payload.next_cursor).map(|cursor| cursor.to_string()).unwrap_or_else(|| "-".to_string())}</dd></div>
                    </dl>
                </aside>
            </section>
        </section>
    }
}

fn command_center_route_for_sort(sort: &str) -> String {
    format!(
        "{COMMAND_CENTER_BASE_ROUTE}&sort={}",
        operations_sort_token(sort)
    )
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

fn module_card(module: CommandCenterModule) -> impl IntoView {
    view! {
        <div class="metric-card" data-module=module.module>
            <span>{module.label}</span>
            <strong>{module.count}</strong>
            <small>{format!("{} blockers", module.blockers)}</small>
        </div>
    }
}

fn command_center_table(
    loading: bool,
    error: Option<String>,
    queue: Option<Vec<CommandCenterItem>>,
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
            <table>
                <thead>
                    <tr>
                        <th>"Module"</th>
                        <th>"Work"</th>
                        <th>"Urgency"</th>
                        <th>"SLA"</th>
                        <th>"Severity"</th>
                        <th>"Owner"</th>
                        <th>"Due"</th>
                        <th>"Customer"</th>
                        <th>"Carrier"</th>
                        <th>"Priority"</th>
                        <th>"Revenue"</th>
                        <th>"Blocker"</th>
                        <th>"Next Action"</th>
                    </tr>
                </thead>
                <tbody>
                    {queue.into_iter().map(|item| view! {
                        <tr data-record-id=item.id data-module=item.module>
                            <td>{item.label}</td>
                            <td><a class="table-link" href=item.source_route>{item.title}</a><span class="muted-line">{item.status}</span></td>
                            <td>{operator_label(&item.urgency)}</td>
                            <td>{operator_label(&item.sla_risk)}</td>
                            <td>{operator_label(&item.severity)}</td>
                            <td>{item.assigned_owner}</td>
                            <td>{optional_text(item.due_time)}</td>
                            <td>{optional_text(item.customer)}</td>
                            <td>{optional_text(item.carrier)}</td>
                            <td>{operator_label(&item.customer_priority)}</td>
                            <td>{item.revenue_impact}</td>
                            <td>{operator_label(&item.blocking_state)}</td>
                            <td>{item.next_action}</td>
                        </tr>
                    }).collect_view()}
                </tbody>
            </table>
        </div>
    }.into_view()
}

fn optional_text(value: Option<String>) -> String {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "-".to_string())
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
            COMMAND_CENTER_ROUTE,
            "/api/operations/command-center?limit=75"
        );
    }

    #[test]
    fn command_center_sort_route_uses_supported_sort_token() {
        assert_eq!(
            command_center_route_for_sort("owner_asc"),
            "/api/operations/command-center?limit=75&sort=owner_asc"
        );
        assert_eq!(
            command_center_route_for_sort("bad_sort"),
            "/api/operations/command-center?limit=75&sort=priority_desc"
        );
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
    fn operations_visual_contract_guardrails_are_documented_and_styled() {
        let source = include_str!("operations.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let styles = include_str!("../../styles.css");
        let route_docs = include_str!("../../../apiroutes.md");
        let visual_contract = include_str!("../../../docs/operations-visual-contract.md");

        for required in [
            "dark, dense, professional operations visual language",
            "tables remain horizontally scrollable",
            "compact segmented tabs",
            "stable right inspector",
            "no cartoon-like tabs",
            "no oversized cards",
            "no placeholder rows",
            "no verbose instructional copy",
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
            "operations-queue-tabs",
            "operations-inspector",
            "operations-layout-stable",
            "operations-state-empty",
            "operations-state-error",
            "operations-state-loading",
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
        ] {
            assert!(
                !production_source.to_ascii_lowercase().contains(forbidden),
                "Operations source contains forbidden visual contract term {forbidden}"
            );
        }

        assert!(route_docs.contains("Operations visual contract guardrails"));
        assert!(route_docs.contains("docs/operations-visual-contract.md"));
        assert!(route_docs.contains("No new backend route"));
    }
}
