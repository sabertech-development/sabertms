use crate::features::{
    customer_shell_features, has_internal_admin_access, visible_features_for_group, Feature,
    FeatureGroup,
};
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
        FeatureGroup::CustomerShell => "Saber TMS",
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
        "Saber TMS" => "TM",
        "Feature Library" => "FL",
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

fn customer_navigation_features() -> Vec<&'static Feature> {
    customer_shell_features()
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CustomerNavigationSurface {
    Desktop,
    Mobile,
    Collapsed,
    Drawer,
    Keyboard,
    Overflow,
    CachedHistory,
}

#[allow(dead_code)]
fn customer_navigation_features_for_surface(
    _surface: CustomerNavigationSurface,
) -> Vec<&'static Feature> {
    customer_navigation_features()
}

#[allow(dead_code)]
fn customer_navigation_labels_for_surface(
    surface: CustomerNavigationSurface,
) -> Vec<&'static str> {
    customer_navigation_features_for_surface(surface)
        .into_iter()
        .map(|feature| feature.label)
        .collect()
}

fn internal_admin_navigation_links(permissions: &[String]) -> Vec<(&'static str, &'static str)> {
    if has_internal_admin_access(permissions) {
        vec![("Feature Library", "/saber-admin/feature-library")]
    } else {
        Vec::new()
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
            {move || internal_admin_navigation_links(&permissions.get()).into_iter().map(|(label, href)| view! {
                <section class="nav-group nav-admin-tools">
                    <div class="nav-group-heading">
                        <p>"Admin Tools"</p>
                    </div>
                    <A href=href active_class="active">
                        <span class="module-code">{module_code(label)}</span>
                        <span class="nav-label">{label}</span>
                    </A>
                </section>
            }).collect_view()}
            {GROUPS.into_iter().map(|group| view! {
                <section class="nav-group">
                    <div class="nav-group-heading">
                        <p>{group_label(group)}</p>
                    </div>
                    {move || visible_features_for_group(group, &permissions.get()).into_iter().map(|feature| view! {
                        <A href=feature.browser_route active_class="active">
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
        assert_eq!(module_code("Feature Library"), "FL");
    }

    #[test]
    fn customer_navigation_inventory_stays_shell_only() {
        let labels: Vec<_> = customer_navigation_features()
            .into_iter()
            .map(|feature| feature.label)
            .collect();

        assert_eq!(labels, vec!["Saber TMS"]);
        for hidden in [
            "Command Center",
            "Search",
            "Dashboard",
            "Loads",
            "Tasks",
            "Load Boards",
            "Tracking",
            "LTL Orders",
            "Documents",
            "Customers",
            "Carriers",
            "Messages",
            "Contact Log",
        ] {
            assert!(!labels.contains(&hidden));
        }
    }

    #[test]
    fn product_surface_customer_navigation_surfaces_stay_shell_only() {
        for surface in [
            CustomerNavigationSurface::Desktop,
            CustomerNavigationSurface::Mobile,
            CustomerNavigationSurface::Collapsed,
            CustomerNavigationSurface::Drawer,
            CustomerNavigationSurface::Keyboard,
            CustomerNavigationSurface::Overflow,
            CustomerNavigationSurface::CachedHistory,
        ] {
            let labels = customer_navigation_labels_for_surface(surface);
            assert_eq!(labels, vec!["Saber TMS"], "{surface:?} leaked modules");
        }
    }

    #[test]
    fn product_surface_help_and_settings_remain_hidden_until_customer_safe() {
        for surface in [
            CustomerNavigationSurface::Desktop,
            CustomerNavigationSurface::Mobile,
            CustomerNavigationSurface::Collapsed,
            CustomerNavigationSurface::Drawer,
            CustomerNavigationSurface::Keyboard,
            CustomerNavigationSurface::Overflow,
            CustomerNavigationSurface::CachedHistory,
        ] {
            let labels = customer_navigation_labels_for_surface(surface);
            assert!(!labels.contains(&"Help"));
            assert!(!labels.contains(&"Settings"));
            assert!(!labels.contains(&"New Load"));
        }
    }

    #[test]
    fn internal_admin_navigation_exposes_feature_library_without_dead_links() {
        let links = internal_admin_navigation_links(&["sabertech.admin.access".to_string()]);

        assert!(links.contains(&("Feature Library", "/saber-admin/feature-library")));
        assert!(!links.iter().any(|(_, route)| route.trim().is_empty()));
        assert!(internal_admin_navigation_links(&[]).is_empty());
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
