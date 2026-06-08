use crate::features::{visible_features_for_group, FeatureGroup};
use gloo_net::http::Request;
use leptos::*;
use leptos_router::*;
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;

const GROUPS: [FeatureGroup; 5] = [
    FeatureGroup::Operations,
    FeatureGroup::Network,
    FeatureGroup::Finance,
    FeatureGroup::Admin,
    FeatureGroup::Support,
];

fn group_label(group: FeatureGroup) -> &'static str {
    match group {
        FeatureGroup::Operations => "Operations",
        FeatureGroup::Network => "Network",
        FeatureGroup::Finance => "Finance",
        FeatureGroup::Admin => "Admin",
        FeatureGroup::Support => "Support",
    }
}

fn module_code(label: &str) -> &'static str {
    match label {
        "Command Center" => "OC",
        "Search" => "SE",
        "Dashboard" => "DB",
        "Loads" => "LD",
        "Tasks" => "TK",
        "Load Boards" => "LB",
        "Tracking" => "TR",
        "LTL Orders" => "LT",
        "EDI / Tenders" => "ED",
        "Documents" => "DO",
        "Doc Templates" => "DT",
        "Customers" => "CU",
        "Shippers" => "SH",
        "Assets" => "AS",
        "Carriers" => "CA",
        "Locations" => "LO",
        "Rates" => "RA",
        "Reporting" => "RP",
        "Accounting" => "AR",
        "Factoring" => "FA",
        "Carrier Payments" => "CP",
        "IFTA" => "IF",
        "Fuel" => "FU",
        "Settings" => "ST",
        "Integrations" => "IN",
        "Compliance" => "CO",
        "Audit" => "AU",
        "Search Quality" => "SQ",
        "Saber Admin" => "SA",
        "Help" => "HE",
        "Messages" => "MS",
        "Contact Log" => "CL",
        _ => "--",
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct NavBadgeSource {
    route: &'static str,
    count_field: &'static str,
    empty_label: &'static str,
    description: &'static str,
}

fn nav_badge_source(label: &str) -> Option<NavBadgeSource> {
    match label {
        "Accounting" => Some(NavBadgeSource {
            route: "/api/finance/accounting",
            count_field: "billing_hold_count",
            empty_label: "0",
            description: "Billing holds",
        }),
        "Carrier Payments" => Some(NavBadgeSource {
            route: "/api/finance/carrier-payments",
            count_field: "payment_hold_count",
            empty_label: "0",
            description: "Payment holds",
        }),
        "Integrations" => Some(NavBadgeSource {
            route: "/api/admin/integrations",
            count_field: "failure_count",
            empty_label: "0",
            description: "Integration failures",
        }),
        "Compliance" => Some(NavBadgeSource {
            route: "/api/admin/compliance",
            count_field: "blocker_count",
            empty_label: "0",
            description: "Compliance blockers",
        }),
        "Audit" => Some(NavBadgeSource {
            route: "/api/admin/audit",
            count_field: "alert_count",
            empty_label: "0",
            description: "Audit alerts",
        }),
        "Search Quality" => Some(NavBadgeSource {
            route: "/api/admin/search-quality",
            count_field: "open_issue_count",
            empty_label: "0",
            description: "Search-quality issues",
        }),
        _ => None,
    }
}

fn has_badge(label: &str) -> bool {
    nav_badge_source(label).is_some()
}

fn rail_company_label(company_name: Option<&str>) -> String {
    company_name
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("Workspace")
        .to_string()
}

#[derive(Clone, Debug, Deserialize)]
struct SessionResponse {
    authenticated: bool,
    user: Option<SessionUser>,
}

#[derive(Clone, Debug, Deserialize)]
struct SessionUser {
    company_name: Option<String>,
    #[serde(default)]
    permissions: Vec<String>,
}

#[component]
pub fn SideNav() -> impl IntoView {
    let company_name = create_rw_signal(None::<String>);
    let permissions = create_rw_signal(Vec::<String>::new());

    create_effect(move |_| {
        spawn_local(async move {
            let Ok(response) = Request::get("/api/auth/session").send().await else {
                return;
            };
            if !response.ok() {
                return;
            }
            let Ok(session) = response.json::<SessionResponse>().await else {
                return;
            };
            if session.authenticated {
                if let Some(user) = session.user {
                    company_name.set(user.company_name);
                    permissions.set(user.permissions);
                }
            }
        });
    });

    view! {
        <aside class="side-nav">
            <div class="brand">
                <div class="brand-mark">"ST"</div>
                <div>
                    <strong>{move || rail_company_label(company_name.get().as_deref())}</strong>
                    <span><i></i>"Operations"</span>
                </div>
            </div>
            {GROUPS.into_iter().map(|group| view! {
                <section class="nav-group">
                    <div class="nav-group-heading">
                        <p>{group_label(group)}</p>
                    </div>
                    {move || visible_features_for_group(group, &permissions.get()).into_iter().map(|feature| view! {
                        <A href=feature.path active_class="active">
                            <span class="module-code">{module_code(feature.label)}</span>
                            <span class="nav-label">{feature.label}</span>
                            {nav_badge_source(feature.label).map(|source| view! {
                                <span class="nav-badge" title=source.description data-route=source.route data-count-field=source.count_field>{source.empty_label}</span>
                            })}
                        </A>
                    }).collect_view()}
                </section>
            }).collect_view()}
        </aside>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn group_labels_are_concise() {
        assert_eq!(group_label(FeatureGroup::Operations), "Operations");
        assert_eq!(group_label(FeatureGroup::Finance), "Finance");
    }

    #[test]
    fn module_codes_are_short() {
        assert_eq!(module_code("Loads"), "LD");
        assert_eq!(module_code("Command Center"), "OC");
        assert_eq!(module_code("Accounting"), "AR");
        assert_eq!(module_code("Contact Log"), "CL");
        assert_eq!(module_code("Search Quality"), "SQ");
        assert_eq!(module_code("Saber Admin"), "SA");
    }

    #[test]
    fn badges_are_reserved_for_count_driven_modules() {
        let route_docs = include_str!("../../apiroutes.md");

        assert!(nav_badge_source("Compliance").is_some());
        assert!(nav_badge_source("Audit").is_some());
        assert!(nav_badge_source("Search Quality").is_some());
        assert!(nav_badge_source("Carrier Payments").is_some());
        assert!(nav_badge_source("Accounting").is_some());
        assert!(nav_badge_source("Integrations").is_some());
        assert!(nav_badge_source("Tasks").is_none());
        assert!(nav_badge_source("Messages").is_none());
        assert!(nav_badge_source("Loads").is_none());

        for label in [
            "Compliance",
            "Audit",
            "Search Quality",
            "Carrier Payments",
            "Accounting",
            "Integrations",
        ] {
            let source = nav_badge_source(label).expect("route-backed badge source");
            assert!(
                route_docs.contains(source.route),
                "badge source route {} for {label} must be documented",
                source.route
            );
            assert!(
                !source.count_field.trim().is_empty(),
                "badge source for {label} must name a response count field"
            );
        }
    }

    #[test]
    fn company_label_uses_session_company_with_workspace_fallback() {
        assert_eq!(
            rail_company_label(Some(" Saber Logistics ")),
            "Saber Logistics"
        );
        assert_eq!(rail_company_label(Some("")), "Workspace");
        assert_eq!(rail_company_label(None), "Workspace");
    }
}
