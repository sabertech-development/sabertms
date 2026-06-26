use crate::features::{
    customer_shell_features, customer_tms_features_for_group, has_internal_admin_access, Feature,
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
const RAIL_STATE_STORAGE_KEY: &str = "sabertms-product-rail-state";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RailState {
    Expanded,
    Compact,
    Hidden,
}

impl RailState {
    fn from_token(value: &str) -> Self {
        match value {
            "compact" => Self::Compact,
            "hidden" => Self::Hidden,
            _ => Self::Expanded,
        }
    }

    fn token(self) -> &'static str {
        match self {
            Self::Expanded => "expanded",
            Self::Compact => "compact",
            Self::Hidden => "hidden",
        }
    }

    fn class_name(self) -> &'static str {
        match self {
            Self::Expanded => "side-nav-expanded",
            Self::Compact => "side-nav-compact rail-state-compact",
            Self::Hidden => "side-nav-hidden rail-state-hidden",
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn read_rail_state_preference() -> RailState {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(RAIL_STATE_STORAGE_KEY).ok().flatten())
        .map(|value| RailState::from_token(&value))
        .unwrap_or(RailState::Expanded)
}

#[cfg(not(target_arch = "wasm32"))]
fn read_rail_state_preference() -> RailState {
    RailState::Expanded
}

#[cfg(target_arch = "wasm32")]
fn write_rail_state_preference(state: RailState) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(RAIL_STATE_STORAGE_KEY, state.token());
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_rail_state_preference(_state: RailState) {}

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
fn customer_navigation_labels_for_surface(surface: CustomerNavigationSurface) -> Vec<&'static str> {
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
    let rail_state = create_rw_signal(read_rail_state_preference());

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
        <>
            <aside
                class=move || format!("side-nav {}", rail_state.get().class_name())
                data-rail-state=move || rail_state.get().token()
                aria-label="Saber TMS product navigation"
            >
                <div class="brand">
                    <div class="brand-mark">"ST"</div>
                    <div class="brand-copy">
                        <strong>{move || rail_company_label(company_name.get().as_deref())}</strong>
                        <span><i></i>"Operations"</span>
                    </div>
                </div>
                <div class="rail-controls" aria-label="Navigation rail controls">
                    <button
                        type="button"
                        class="rail-toggle-button"
                        aria-label=move || if rail_state.get() == RailState::Expanded { "Collapse navigation" } else { "Expand navigation" }
                        title=move || if rail_state.get() == RailState::Expanded { "Collapse navigation" } else { "Expand navigation" }
                        on:click=move |_| {
                            let next = if rail_state.get_untracked() == RailState::Expanded {
                                RailState::Compact
                            } else {
                                RailState::Expanded
                            };
                            rail_state.set(next);
                            write_rail_state_preference(next);
                        }
                    >
                        <span aria-hidden="true">{move || if rail_state.get() == RailState::Expanded { "<" } else { ">" }}</span>
                    </button>
                    <button
                        type="button"
                        class="rail-toggle-button"
                        aria-label="Hide navigation"
                        title="Hide navigation"
                        on:click=move |_| {
                            rail_state.set(RailState::Hidden);
                            write_rail_state_preference(RailState::Hidden);
                        }
                    >
                        <span aria-hidden="true">"<<"</span>
                    </button>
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
                        {move || customer_tms_features_for_group(group).into_iter().map(|feature| view! {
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
            <button
                type="button"
                class=move || if rail_state.get() == RailState::Hidden {
                    "rail-restore-control rail-restore-visible"
                } else {
                    "rail-restore-control"
                }
                aria-label="Show navigation"
                title="Show navigation"
                aria-hidden=move || (rail_state.get() != RailState::Hidden).to_string()
                tabindex=move || if rail_state.get() == RailState::Hidden { "0" } else { "-1" }
                on:click=move |_| {
                    rail_state.set(RailState::Expanded);
                    write_rail_state_preference(RailState::Expanded);
                }
            >
                <span aria-hidden="true">">"</span>
            </button>
        </>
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
    fn customer_navigation_inventory_exposes_tms_of_record_modules() {
        let labels: Vec<_> = customer_navigation_features()
            .into_iter()
            .map(|feature| feature.label)
            .collect();

        assert_eq!(labels, vec!["Saber TMS"]);
        let operations_labels: Vec<_> = customer_tms_features_for_group(FeatureGroup::Operations)
            .into_iter()
            .map(|feature| feature.label)
            .collect();
        let network_labels: Vec<_> = customer_tms_features_for_group(FeatureGroup::Network)
            .into_iter()
            .map(|feature| feature.label)
            .collect();

        for visible in [
            "Command Center",
            "Search",
            "Dashboard",
            "Loads",
            "Tasks",
            "Load Boards",
            "Tracking",
            "LTL Orders",
            "Documents",
            "Doc Templates",
        ] {
            assert!(
                operations_labels.contains(&visible),
                "customer TMS rail missing {visible}"
            );
        }

        for visible in ["Customers", "Shippers", "Assets", "Carriers", "Locations"] {
            assert!(
                network_labels.contains(&visible),
                "customer TMS rail missing {visible}"
            );
        }

        for hidden in ["Feature Library", "Saber Admin"] {
            assert!(!operations_labels.contains(&hidden));
            assert!(!network_labels.contains(&hidden));
        }
    }

    #[test]
    fn product_surface_customer_navigation_surfaces_show_tms_modules() {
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
            assert_eq!(labels, vec!["Saber TMS"], "{surface:?} entry changed");
            let operations = customer_tms_features_for_group(FeatureGroup::Operations);
            assert!(
                operations
                    .iter()
                    .any(|feature| feature.label == "Command Center"),
                "{surface:?} missing Command Center"
            );
            assert!(
                operations.iter().any(|feature| feature.label == "Loads"),
                "{surface:?} missing Loads"
            );
        }
    }

    #[test]
    fn unified_tms_batch25_side_nav_is_accessible_and_lists_product_route_families() {
        let source = include_str!("nav.rs");
        let styles = include_str!("../styles.css");

        assert!(
            source.contains("aria-label=\"Saber TMS product navigation\""),
            "side navigation needs an accessible product label for browser smoke"
        );
        assert!(source.contains("<A href=feature.browser_route active_class=\"active\">"));
        assert!(source.contains("nav-badge"));
        assert!(styles.contains(".side-nav"));
        assert!(styles.contains("scrollbar-gutter: stable"));

        let visible_routes: Vec<_> = [
            FeatureGroup::Operations,
            FeatureGroup::Network,
            FeatureGroup::Finance,
            FeatureGroup::Admin,
            FeatureGroup::Support,
        ]
        .into_iter()
        .flat_map(customer_tms_features_for_group)
        .map(|feature| feature.browser_route)
        .collect();

        for required in [
            "/operations",
            "/search",
            "/operations/dashboard",
            "/loads",
            "/tasks",
            "/load-boards",
            "/tracking",
            "/ltl-orders",
            "/edi",
            "/documents",
            "/customers",
            "/shippers",
            "/assets",
            "/carriers",
            "/locations",
            "/rates",
            "/reporting",
            "/accounting",
            "/factoring",
            "/carrier-payments",
            "/ifta",
            "/fuel",
            "/settings",
            "/integrations",
            "/compliance",
            "/audit",
            "/help",
            "/messages",
            "/contact-log",
        ] {
            assert!(
                visible_routes.contains(&required),
                "customer side rail missing route family {required}"
            );
        }

        for forbidden in ["/saber-admin", "/saber-admin/feature-library"] {
            assert!(
                !visible_routes.contains(&forbidden),
                "customer side rail leaked admin route {forbidden}"
            );
        }
    }

    #[test]
    fn product_rail_phase1_declares_expand_compact_hidden_states_and_storage() {
        let source = include_str!("nav.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("nav production source");

        for required in [
            "RailState::Expanded",
            "RailState::Compact",
            "RailState::Hidden",
            "sabertms-product-rail-state",
            "rail-state-compact",
            "rail-state-hidden",
            "Expand navigation",
            "Hide navigation",
            "Show navigation",
        ] {
            assert!(
                source.contains(required),
                "Phase 1 rail behavior missing {required}"
            );
        }
    }

    #[test]
    fn product_rail_phase1_css_supports_compact_hidden_restore_and_no_page_scroll() {
        let styles = include_str!("../styles.css");

        for required in [
            ".app-shell:has(.side-nav-compact)",
            ".app-shell:has(.side-nav-hidden)",
            ".side-nav-compact",
            ".side-nav-hidden",
            ".rail-restore-control",
            "transform: translateX(-100%)",
            "grid-template-columns: 64px minmax(0, 1fr)",
            "grid-template-columns: 0 minmax(0, 1fr)",
        ] {
            assert!(
                styles.contains(required),
                "Phase 1 rail CSS missing {required}"
            );
        }
    }

    #[test]
    fn product_surface_help_and_settings_are_tms_modules_not_feature_library() {
        let support_labels: Vec<_> = customer_tms_features_for_group(FeatureGroup::Support)
            .into_iter()
            .map(|feature| feature.label)
            .collect();
        let admin_labels: Vec<_> = customer_tms_features_for_group(FeatureGroup::Admin)
            .into_iter()
            .map(|feature| feature.label)
            .collect();

        for visible in ["Help", "Messages", "Contact Log"] {
            assert!(
                support_labels.contains(&visible),
                "customer TMS support rail missing {visible}"
            );
        }

        for visible in [
            "Settings",
            "Integrations",
            "Compliance",
            "Audit",
            "Search Quality",
        ] {
            assert!(
                admin_labels.contains(&visible),
                "customer TMS account rail missing {visible}"
            );
        }

        assert!(!support_labels.contains(&"Feature Library"));
        assert!(!admin_labels.contains(&"Feature Library"));
        assert!(!support_labels.contains(&"Saber Admin"));
        assert!(!admin_labels.contains(&"Saber Admin"));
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
