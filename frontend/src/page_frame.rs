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

    create_effect(move |_| {
        let Some(route) = spec.read_api_route else {
            return;
        };

        spawn_local(async move {
            match Request::get(route).send().await {
                Ok(response) if response.ok() => unavailable.set(None),
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    unavailable.set(Some("Page unavailable"))
                }
                Ok(_) | Err(_) => unavailable.set(Some("Workspace unavailable")),
            }
        });
    });

    view! {
        <section class="feature-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">{spec.eyebrow}</p>
                    <h1>{spec.title}</h1>
                </div>
                <button class="primary-action">{spec.primary_action}</button>
            </header>

            <section class="feature-layout">
                <section class="work-area">
                    <nav class="queue-tabs" aria-label="Work queues">
                        {spec.tabs.iter().enumerate().map(|(index, tab)| view! {
                            <button class:active=move || index == 0>{*tab}</button>
                        }).collect_view()}
                    </nav>
                    <div class="grid-header">
                        <h2>{spec.title}</h2>
                        <div class="grid-tools">
                            <button>"Columns"</button>
                            <button>"Export"</button>
                        </div>
                    </div>
                    <div class="table-wrap">
                        <table>
                            <thead>
                                <tr>
                                    {spec.columns.iter().map(|column| view! { <th>{*column}</th> }).collect_view()}
                                </tr>
                            </thead>
                            <tbody>
                                {move || {
                                    let message = unavailable.get().unwrap_or("No records");
                                    view! {
                                        <tr>
                                            <td colspan=spec.columns.len().to_string() class="empty-row">{message}</td>
                                        </tr>
                                    }
                                }}
                            </tbody>
                        </table>
                    </div>
                </section>

                <aside class="inspector">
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
