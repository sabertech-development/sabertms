use crate::features::{
    has_internal_admin_access, Feature, FeatureLibraryGroup, FeatureStatus, FEATURES,
};
use gloo_net::http::Request;
use leptos::*;
use leptos_router::*;
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;

const FEATURE_LIBRARY_SESSION_ROUTE: &str = "/api/auth/session";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FeatureLibraryAccessState {
    Loading,
    LoginRequired,
    Denied,
    Allowed,
}

#[derive(Clone, Debug, Deserialize)]
struct FeatureLibrarySessionResponse {
    authenticated: bool,
    #[serde(default)]
    user: Option<FeatureLibrarySessionUser>,
}

#[derive(Clone, Debug, Deserialize)]
struct FeatureLibrarySessionUser {
    #[serde(default)]
    permissions: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct FeatureLibraryItem {
    label: &'static str,
    browser_route: &'static str,
    status: &'static str,
    admin_only: bool,
    customer_enabled: bool,
    description: &'static str,
    open_href: Option<&'static str>,
    read_api_route: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct FeatureLibraryGroupView {
    heading: &'static str,
    items: Vec<FeatureLibraryItem>,
}

fn feature_library_access_state(
    authenticated: bool,
    permissions: &[String],
) -> FeatureLibraryAccessState {
    if !authenticated {
        return FeatureLibraryAccessState::LoginRequired;
    }

    if has_internal_admin_access(permissions) {
        FeatureLibraryAccessState::Allowed
    } else {
        FeatureLibraryAccessState::Denied
    }
}

fn feature_library_group_order() -> &'static [FeatureLibraryGroup] {
    &[
        FeatureLibraryGroup::CoreOperations,
        FeatureLibraryGroup::FreightExpansion,
        FeatureLibraryGroup::Network,
        FeatureLibraryGroup::FinanceAdmin,
        FeatureLibraryGroup::Support,
    ]
}

fn feature_library_group_heading(group: FeatureLibraryGroup) -> &'static str {
    match group {
        FeatureLibraryGroup::CoreOperations => "Core Operations Library",
        FeatureLibraryGroup::FreightExpansion => "Freight Expansion Library",
        FeatureLibraryGroup::Network => "Network Library",
        FeatureLibraryGroup::FinanceAdmin => "Finance/Admin Library",
        FeatureLibraryGroup::Support => "Support Library",
        FeatureLibraryGroup::CustomerShell | FeatureLibraryGroup::InternalAdmin => "Internal",
    }
}

fn feature_status_label(status: FeatureStatus) -> &'static str {
    match status {
        FeatureStatus::Frozen => "Frozen",
        FeatureStatus::Production => "Production",
        FeatureStatus::V1 => "V1",
        FeatureStatus::Planned => "Planned",
        FeatureStatus::Experimental => "Experimental",
        FeatureStatus::Internal => "Internal",
        FeatureStatus::Unknown => "Unknown",
    }
}

fn feature_library_item(feature: &'static Feature) -> FeatureLibraryItem {
    FeatureLibraryItem {
        label: feature.label,
        browser_route: feature.browser_route,
        status: feature_status_label(feature.status),
        admin_only: feature.internal_admin_only,
        customer_enabled: feature.customer_shell_visible,
        description: feature.description,
        open_href: Some(feature.browser_route),
        read_api_route: feature.read_api_route,
    }
}

fn feature_library_groups() -> Vec<FeatureLibraryGroupView> {
    let features = FEATURES
        .iter()
        .filter(|feature| feature.feature_library_visible)
        .collect::<Vec<_>>();

    feature_library_group_order()
        .iter()
        .filter_map(|group| {
            let items = features
                .iter()
                .filter(|feature| feature.library_group == *group)
                .map(|feature| feature_library_item(feature))
                .collect::<Vec<_>>();

            (!items.is_empty()).then_some(FeatureLibraryGroupView {
                heading: feature_library_group_heading(*group),
                items,
            })
        })
        .collect()
}

#[component]
pub fn FeatureLibraryPage() -> impl IntoView {
    let navigate = use_navigate();
    let access_state = create_rw_signal(FeatureLibraryAccessState::Loading);
    let permissions = create_rw_signal(Vec::<String>::new());

    create_effect(move |_| {
        let navigate = navigate.clone();
        spawn_local(async move {
            let Ok(response) = Request::get(FEATURE_LIBRARY_SESSION_ROUTE).send().await else {
                access_state.set(FeatureLibraryAccessState::Denied);
                return;
            };
            if !response.ok() {
                access_state.set(FeatureLibraryAccessState::Denied);
                return;
            }
            let Ok(session) = response.json::<FeatureLibrarySessionResponse>().await else {
                access_state.set(FeatureLibraryAccessState::Denied);
                return;
            };

            let session_permissions = session
                .user
                .map(|user| user.permissions)
                .unwrap_or_default();
            let state = feature_library_access_state(session.authenticated, &session_permissions);
            if state == FeatureLibraryAccessState::LoginRequired {
                navigate("/saber-admin/login", Default::default());
                return;
            }
            permissions.set(session_permissions);
            access_state.set(state);
        });
    });

    view! {
        <section class="feature-page feature-library-page">
            {move || match access_state.get() {
                FeatureLibraryAccessState::Loading => view! {
                    <div class="feature-library-state" aria-label="Opening Feature Library">
                        <span>"Opening Feature Library"</span>
                    </div>
                }.into_view(),
                FeatureLibraryAccessState::LoginRequired => view! {
                    <div class="feature-library-state" aria-label="Opening Feature Library">
                        <span>"Opening Feature Library"</span>
                    </div>
                }.into_view(),
                FeatureLibraryAccessState::Denied => view! {
                    <div class="feature-library-state" data-state="denied">
                        <strong>"Feature Library unavailable"</strong>
                        <span>"This workspace is reserved for Saber Tech administrators."</span>
                    </div>
                }.into_view(),
                FeatureLibraryAccessState::Allowed => {
                    let groups = feature_library_groups();
                    view! {
                        <>
                            <header class="feature-library-header">
                                <div>
                                    <p class="eyebrow">"Saber Tech"</p>
                                    <h1>"Saber Feature Library"</h1>
                                </div>
                                <A href="/saber-admin" class="secondary-action">"Admin Home"</A>
                            </header>
                            <div class="feature-library-grid">
                                {groups.into_iter().map(|group| view! {
                                    <section class="feature-library-group">
                                        <div class="feature-library-group-heading">
                                            <h2>{group.heading}</h2>
                                            <span>{group.items.len().to_string()}</span>
                                        </div>
                                        <div class="feature-library-items">
                                            {group.items.into_iter().map(|item| view! {
                                                <article class="feature-library-item">
                                                    <div>
                                                        <strong>{item.label}</strong>
                                                        <span>{item.description}</span>
                                                    </div>
                                                    <dl>
                                                        <div>
                                                            <dt>"Route"</dt>
                                                            <dd>{item.browser_route}</dd>
                                                        </div>
                                                        <div>
                                                            <dt>"Status"</dt>
                                                            <dd>{item.status}</dd>
                                                        </div>
                                                        <div>
                                                            <dt>"Admin"</dt>
                                                            <dd>{if item.admin_only { "Yes" } else { "No" }}</dd>
                                                        </div>
                                                        <div>
                                                            <dt>"Customer"</dt>
                                                            <dd>{if item.customer_enabled { "Enabled" } else { "Hidden" }}</dd>
                                                        </div>
                                                    </dl>
                                                    {item.open_href.map(|href| view! {
                                                        <A href=href class="secondary-action feature-library-open">"Open"</A>
                                                    })}
                                                </article>
                                            }).collect_view()}
                                        </div>
                                    </section>
                                }).collect_view()}
                            </div>
                        </>
                    }.into_view()
                }
            }}
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::SABERTECH_ADMIN_ACCESS_PERMISSION;

    #[test]
    fn feature_library_access_requires_sabertech_admin_permission() {
        assert_eq!(
            feature_library_access_state(false, &[]),
            FeatureLibraryAccessState::LoginRequired
        );
        assert_eq!(
            feature_library_access_state(true, &[]),
            FeatureLibraryAccessState::Denied
        );
        assert_eq!(
            feature_library_access_state(true, &["search.admin".to_string()]),
            FeatureLibraryAccessState::Denied
        );
        assert_eq!(
            feature_library_access_state(true, &[SABERTECH_ADMIN_ACCESS_PERMISSION.to_string()]),
            FeatureLibraryAccessState::Allowed
        );
    }

    #[test]
    fn feature_library_inventory_is_ungated_after_admin_access_gate() {
        let groups = feature_library_groups();
        let labels: Vec<_> = groups
            .iter()
            .flat_map(|group| group.items.iter().map(|item| item.label))
            .collect();

        assert!(labels.contains(&"Command Center"));
        assert!(labels.contains(&"Loads"));
        assert!(labels.contains(&"LTL Orders"));
        assert!(labels.contains(&"Accounting"));
        assert!(labels.contains(&"Contact Log"));
    }

    #[test]
    fn feature_library_groups_are_complete_for_admin_build_testing() {
        let groups = feature_library_groups();
        let headings: Vec<_> = groups.iter().map(|group| group.heading).collect();

        assert_eq!(
            headings,
            vec![
                "Core Operations Library",
                "Freight Expansion Library",
                "Network Library",
                "Finance/Admin Library",
                "Support Library",
            ]
        );

        let labels: Vec<_> = groups
            .iter()
            .flat_map(|group| group.items.iter().map(|item| item.label))
            .collect();
        for required in [
            "Command Center",
            "Search",
            "Dashboard",
            "Loads",
            "Tasks",
            "Load Boards",
            "Tracking",
            "LTL Orders",
            "EDI / Tenders",
            "Documents",
            "Doc Templates",
            "Customers",
            "Shippers",
            "Carriers",
            "Assets",
            "Locations",
            "Rates",
            "Reporting",
            "Accounting",
            "Factoring",
            "Carrier Payments",
            "IFTA",
            "Fuel",
            "Settings",
            "Integrations",
            "Compliance",
            "Audit",
            "Search Quality",
            "Help",
            "Messages",
            "Contact Log",
        ] {
            assert!(labels.contains(&required), "missing {required}");
        }
    }

    #[test]
    fn feature_library_links_open_only_authorized_mounted_routes() {
        let groups = feature_library_groups();
        let items: Vec<_> = groups.iter().flat_map(|group| group.items.iter()).collect();

        assert!(items.iter().all(|item| item.open_href.is_some()));
        assert!(items.iter().all(|item| item.admin_only));
        assert!(items.iter().all(|item| !item.customer_enabled));
        assert!(items.iter().any(|item| item.open_href == Some("/loads")));
        assert!(items
            .iter()
            .any(|item| item.read_api_route == Some("/api/search")));

        assert_eq!(
            feature_library_access_state(true, &[]),
            FeatureLibraryAccessState::Denied
        );
        assert!(!feature_library_groups().is_empty());
    }

    #[test]
    fn product_surface_feature_library_inventory_matches_mounted_internal_routes() {
        let app_routes = include_str!("../app.rs");
        let groups = feature_library_groups();

        for item in groups.iter().flat_map(|group| group.items.iter()) {
            let href = item.open_href.expect("feature library item has href");
            assert!(
                app_routes.contains(&format!("path=\"{href}\"")),
                "{href} must stay mounted for internal admin direct access"
            );
        }
    }

    #[test]
    fn product_surface_docs_cover_customer_and_feature_library_boundary() {
        let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("repo root");
        let tms_docs = std::fs::read_to_string(repo_root.join("docs/tms-shell.md"))
            .expect("read tms shell docs");
        let library_docs = std::fs::read_to_string(repo_root.join("docs/feature-library.md"))
            .expect("read feature library docs");
        let routes =
            std::fs::read_to_string(repo_root.join("apiroutes.md")).expect("read api routes");
        let combined = format!("{tms_docs}\n{library_docs}\n{routes}").to_ascii_lowercase();

        for required_route_doc in [
            "Product surface Batch 02 route contract",
            "Product surface Batch 03 route contract",
            "/saber-admin/feature-library",
            "scripts/product-surface-separation-smoke.ps1",
            "Feature Library access is internal/admin only",
        ] {
            assert!(
                routes.contains(required_route_doc),
                "apiroutes.md missing {required_route_doc}"
            );
        }

        for required in [
            "broad module set is preserved as the saber feature library",
            "modules are also the saber tms of record",
            "customer access now uses the enterprise tms shell",
            "no subscription gating exists in this pass",
            "no plan tiers exist in this pass",
            "feature library access is internal/admin only",
            "backend permissions remain authoritative",
            "feature library itself is not customer-visible",
            "customer users see the tms product rail",
            "backend api boundary checks",
            "ordinary customer, broker, dispatcher, operator, trial, and company roles do not receive sabertech.admin.access",
            "authenticated normal users opening / redirect to /tms",
            "unknown customer routes redirect safely to /tms",
            "expired or revoked sessions redirect safely to /login or /saber-admin/login",
            "help, settings, integrations, compliance, audit, and search quality are part of the tms product rail",
            "mobile, collapsed, drawer, keyboard, overflow, cached, and history-restored navigation must keep feature library and saber admin hidden",
            "redirects do not preserve next, redirect, return_to, hash, or unsafe query values",
            "admin launch-as-customer and impersonation boundary",
            "product route regression",
            "final product-surface acceptance sweep",
            "build load / new load",
            "push to stloads",
            "/saber-admin/feature-library",
        ] {
            assert!(combined.contains(required), "missing docs phrase {required}");
        }

        for forbidden in [
            "feature modules were deleted",
            "customer-enabled by default",
            "paid tier",
        ] {
            assert!(
                !combined.contains(forbidden),
                "forbidden docs phrase {forbidden}"
            );
        }
    }

    #[test]
    fn product_surface_smoke_contract_is_environment_driven_and_safe() {
        let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("repo root");
        let script =
            std::fs::read_to_string(repo_root.join("scripts/product-surface-separation-smoke.ps1"))
                .expect("read product surface smoke script");
        let docs = std::fs::read_to_string(repo_root.join("docs/feature-library.md"))
            .expect("read feature library docs");
        let combined = format!("{script}\n{docs}");

        for required in [
            "PRODUCT_SURFACE_BASE_URL",
            "PRODUCT_SURFACE_CUSTOMER_EMAIL",
            "PRODUCT_SURFACE_ADMIN_EMAIL",
            "/tms",
            "/operations",
            "/loads/new",
            "/",
            "/saber-admin/login",
            "/saber-admin/feature-library",
            "GET /api/auth/session",
            "GET /api/dashboard",
            "GET /api/dashboard?section=summary",
            "GET /api/search",
            "GET /api/loadboard/loads",
            "GET /api/finance/accounting",
            "GET /api/finance/rates",
            "GET /api/admin/settings",
            "GET /api/saber-admin/leads",
            "enterprise TMS rail",
            "New Load",
            "Feature Library remains admin-only",
            "unknown customer routes redirect safely",
            "authenticated root redirects to /tms",
            "expired sessions redirect safely",
            "mobile navigation",
            "collapsed navigation",
            "cached history",
            "preserve the customer TMS rail",
            "no unsafe next redirect return_to hash query preservation",
            "no placeholder modules",
            "no fake rows",
            "no auth loop",
            "no secrets",
            "environment variables",
        ] {
            assert!(
                combined.contains(required),
                "missing smoke phrase {required}"
            );
        }

        for forbidden in [
            "password = ",
            "token = ",
            "ibmcloud",
            "docker build",
            "git push",
        ] {
            assert!(
                !combined.to_ascii_lowercase().contains(forbidden),
                "smoke script must not contain {forbidden}"
            );
        }
    }
}
