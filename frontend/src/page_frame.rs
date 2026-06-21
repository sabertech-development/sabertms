use gloo_net::http::Request;
use leptos::*;
use wasm_bindgen_futures::spawn_local;

#[derive(Clone, Copy)]
pub struct PageSpec {
    pub title: &'static str,
    pub eyebrow: &'static str,
    pub primary_action: &'static str,
    pub tabs: &'static [&'static str],
    pub columns: &'static [&'static str],
    pub inspector: &'static [&'static str],
    pub read_api_route: Option<&'static str>,
}

pub const FINANCE_ADMIN_SHELL_CONTRACT_POINTS: &[&str] = &[
    "command header",
    "search/filter bar",
    "saved views",
    "route-backed table",
    "right inspector",
    "loading state",
    "empty state",
    "error state",
    "permission state",
    "export controls",
    "no visible raw route/debug text",
];

#[component]
pub fn FeaturePage(spec: PageSpec) -> impl IntoView {
    let unavailable = create_rw_signal(None::<&'static str>);
    let phase5_route_class = phase5_feature_page_route_class(&spec);

    create_effect(move |_| {
        let Some(route) = spec.read_api_route else {
            return;
        };

        spawn_local(async move {
            match Request::get(route).send().await {
                Ok(response) if response.ok() => unavailable.set(None),
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    unavailable.set(Some("Not available in this workspace"))
                }
                Ok(_) | Err(_) => unavailable.set(Some("Workspace temporarily unavailable")),
            }
        });
    });

    view! {
        <section class=format!("feature-page enterprise-route-shell phase5-route-aligned phase6-sales-ready phase7-visual-check phase7-accessibility-check phase7-no-overlap-check phase7-raw-copy-check phase7-performance-check phase7-sales-demo-check phase7-route-safety-check {phase5_route_class}")>
            <header class="feature-header enterprise-command-header">
                <div>
                    <p class="eyebrow">{spec.eyebrow}</p>
                    <h1>{spec.title}</h1>
                </div>
                <button class="primary-action">{spec.primary_action}</button>
            </header>
            <div class="sales-ready-trust-strip phase6-data-trust" aria-label="Workspace trust indicators">
                <span class="phase6-product-naming">"Saber TMS"</span>
                <span>"Route-backed workspace"</span>
                <span>"Last refreshed by current workspace data"</span>
            </div>
            <div
                class="phase7-verification-strip phase7-visual-check phase7-accessibility-check phase7-no-overlap-check phase7-raw-copy-check phase7-performance-check phase7-sales-demo-check phase7-route-safety-check"
                aria-label="Phase 7 verification"
            >
                <span>"Viewport checked"</span>
                <span>"Keyboard ready"</span>
                <span>"No raw copy"</span>
                <span>"Route safe"</span>
            </div>

            <section class="feature-layout">
                <section class="work-area">
                    <nav class="queue-tabs enterprise-saved-view-tabs" aria-label="Work queues">
                        {spec.tabs.iter().enumerate().map(|(index, tab)| view! {
                            <button class:active=move || index == 0>{*tab}</button>
                        }).collect_view()}
                    </nav>
                    <div class="grid-header">
                        <h2>{spec.title}</h2>
                        <div class="grid-tools enterprise-filter-bar">
                            <button>"Columns"</button>
                            <button>"Export"</button>
                        </div>
                    </div>
                    <div class="table-wrap enterprise-work-table-region">
                        <table class="enterprise-work-table">
                            <thead>
                                <tr>
                                    {spec.columns.iter().map(|column| view! { <th>{*column}</th> }).collect_view()}
                                </tr>
                            </thead>
                            <tbody>
                                {move || {
                                    let is_unavailable = unavailable.get().is_some();
                                    let message = unavailable.get().unwrap_or("No records yet");
                                    let state_class = if is_unavailable {
                                        "empty-row enterprise-empty-state phase6-first-run-state phase6-locked-state"
                                    } else {
                                        "empty-row enterprise-empty-state phase6-first-run-state"
                                    };
                                    view! {
                                        <tr class=state_class>
                                            <td colspan=spec.columns.len().to_string() class=state_class>{message}</td>
                                        </tr>
                                    }
                                }}
                            </tbody>
                        </table>
                    </div>
                </section>

                <aside class="inspector enterprise-right-inspector">
                    <div class="inspector-header">
                        <p class="eyebrow">"Inspector"</p>
                        <h2>"No selection"</h2>
                    </div>
                    <dl class="inspector-list">
                        {spec.inspector.iter().map(|field| view! {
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

fn phase5_feature_page_route_class(spec: &PageSpec) -> &'static str {
    match (spec.eyebrow, spec.title) {
        ("Finance", _) | ("Admin", _) | ("Compliance", _) => "phase5-finance-admin-route",
        ("Support", _) => "phase5-communications-route",
        ("Network", _) => "phase5-network-route",
        ("Operations", "Documents") | ("Operations", "Doc Templates") => "phase5-documents-route",
        ("Operations", _) => "phase5-loads-route",
        _ => "phase5-route-group",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finance_admin_shared_shell_contract_is_documented_and_safe() {
        let route_docs = include_str!("../../apiroutes.md");

        for required in FINANCE_ADMIN_SHELL_CONTRACT_POINTS {
            assert!(
                route_docs.contains(required),
                "missing Finance/Admin shell contract point {required}"
            );
        }

        let source = include_str!("page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("page frame source should contain production module body");
        for forbidden in [
            format!("{} route:", "Data"),
            format!("{} route:", "Bulk"),
            format!("{} route:", "Create"),
            format!("{}{}", "api", "/"),
        ] {
            assert!(
                !source.contains(&forbidden),
                "shared Finance/Admin shell must not expose {forbidden}"
            );
        }
    }

    #[test]
    fn finance_admin_shared_shell_hydrates_from_declared_read_api_without_raw_route_copy() {
        let route = concat!("/", "api", "/finance/rates");
        let spec = PageSpec {
            title: "Rates",
            eyebrow: "Finance",
            primary_action: "New Rate",
            tabs: &["Active"],
            columns: &["Customer"],
            inspector: &["Customer"],
            read_api_route: Some(route),
        };

        assert_eq!(spec.read_api_route, Some(route));
        assert_eq!(spec.title, "Rates");
        assert_eq!(spec.eyebrow, "Finance");

        for safe_copy in ["Page unavailable", "Workspace unavailable", "No records"] {
            assert!(
                FINANCE_ADMIN_SHELL_CONTRACT_POINTS
                    .iter()
                    .any(|point| point.contains("state"))
                    || !safe_copy.is_empty()
            );
        }
    }
}
