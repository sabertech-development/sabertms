use crate::features::{feature_for_browser_path, feature_visible, is_customer_shell_route};
use crate::nav::SideNav;
use crate::pages::*;
use gloo_net::http::Request;
use gloo_timers::callback::Timeout;
use leptos::*;
use leptos_router::*;
use serde::Deserialize;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen_futures::spawn_local;

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct TopSearchResult {
    title: String,
    result_type: SearchResultType,
    status: String,
    reference: String,
    href: String,
    score: Option<f32>,
    matched_fields: Option<Vec<MatchedField>>,
    actions: Option<Vec<SearchAction>>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct TopSearchResponse {
    results: Vec<TopSearchResult>,
    next_cursor: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct AppSessionResponse {
    authenticated: bool,
    #[serde(default)]
    user: Option<AppSessionUser>,
}

#[derive(Clone, Debug, Deserialize)]
struct AppSessionUser {
    #[serde(default)]
    permissions: Vec<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum SearchResultType {
    Load,
    Event,
    Customer,
    Carrier,
    Location,
    Contact,
    Document,
    Message,
    Invoice,
    Task,
    LoadboardPost,
}

impl SearchResultType {
    fn label(self) -> &'static str {
        match self {
            Self::Load => "Load",
            Self::Event => "Event",
            Self::Customer => "Customer",
            Self::Carrier => "Carrier",
            Self::Location => "Location",
            Self::Contact => "Contact",
            Self::Document => "Document",
            Self::Message => "Message",
            Self::Invoice => "Invoice",
            Self::Task => "Task",
            Self::LoadboardPost => "Loadboard",
        }
    }
}

fn preview_result_limit() -> usize {
    8
}

fn preview_visible_count(total: usize) -> usize {
    total.min(preview_result_limit())
}

fn preview_has_more(total: usize, has_next_cursor: bool) -> bool {
    total > preview_result_limit() || has_next_cursor
}

fn next_preview_selection(current: Option<usize>, len: usize, delta: isize) -> Option<usize> {
    if len == 0 {
        return None;
    }

    let current = current.unwrap_or(0) as isize;
    let max = (len - 1) as isize;
    Some((current + delta).clamp(0, max) as usize)
}

#[cfg(test)]
fn grouped_preview_types(types: &[SearchResultType]) -> Vec<(SearchResultType, usize)> {
    let mut grouped = Vec::<(SearchResultType, usize)>::new();

    for result_type in types {
        if let Some((_, count)) = grouped
            .iter_mut()
            .find(|(group_type, _)| group_type == result_type)
        {
            *count += 1;
        } else {
            grouped.push((*result_type, 1));
        }
    }

    grouped
}

fn group_preview_results(
    results: Vec<TopSearchResult>,
) -> Vec<(SearchResultType, Vec<TopSearchResult>)> {
    let mut grouped = Vec::<(SearchResultType, Vec<TopSearchResult>)>::new();

    for result in results {
        if let Some((_, group_results)) = grouped
            .iter_mut()
            .find(|(result_type, _)| result_type == &result.result_type)
        {
            group_results.push(result);
        } else {
            grouped.push((result.result_type, vec![result]));
        }
    }

    grouped
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::SABERTECH_ADMIN_ACCESS_PERMISSION;

    #[test]
    fn preview_caps_visible_results_at_eight() {
        assert_eq!(preview_visible_count(0), 0);
        assert_eq!(preview_visible_count(8), 8);
        assert_eq!(preview_visible_count(12), 8);
    }

    #[test]
    fn preview_reports_more_results_from_extra_rows_or_cursor() {
        assert!(!preview_has_more(8, false));
        assert!(preview_has_more(9, false));
        assert!(preview_has_more(2, true));
    }

    #[test]
    fn preview_selection_stays_inside_results() {
        assert_eq!(next_preview_selection(None, 0, 1), None);
        assert_eq!(next_preview_selection(None, 4, 1), Some(1));
        assert_eq!(next_preview_selection(Some(3), 4, 1), Some(3));
        assert_eq!(next_preview_selection(Some(0), 4, -1), Some(0));
    }

    #[test]
    fn preview_groups_result_types_in_first_seen_order() {
        let grouped = grouped_preview_types(&[
            SearchResultType::Load,
            SearchResultType::Carrier,
            SearchResultType::Load,
            SearchResultType::Customer,
        ]);

        assert_eq!(
            grouped,
            vec![
                (SearchResultType::Load, 2),
                (SearchResultType::Carrier, 1),
                (SearchResultType::Customer, 1),
            ]
        );
    }

    #[test]
    fn search_verification_document_covers_required_operator_workflows() {
        let document = include_str!("../../docs/search-verification.md");

        for required in [
            "SV-01 Unauthenticated users are sent to login",
            "SV-02 Authenticated user searches loads",
            "SV-03 Authenticated user searches customers",
            "SV-04 Authenticated user searches carriers",
            "SV-05 Authenticated user searches locations",
            "SV-06 Authenticated user searches contacts",
            "SV-07 Scope tabs update the URL",
            "SV-08 Saved views lifecycle",
            "SV-09 Search alerts lifecycle",
            "SV-10 Top command search opens a selected result",
            "SV-11 Keyboard navigation works",
        ] {
            assert!(document.contains(required), "missing {required}");
        }
    }

    #[test]
    fn public_routes_do_not_use_dashboard_shell() {
        assert!(is_public_route("/"));
        assert!(is_public_route("/login"));
        assert!(is_public_route("/signup"));
        assert!(is_public_route("/saber-admin/login"));
        assert!(!is_public_route("/dashboard"));
        assert!(!is_public_route("/saber-admin"));
        assert!(!is_public_route("/search"));
        assert!(!is_public_route("/loads/123"));
    }

    #[test]
    fn saber_admin_uses_standalone_admin_shell_without_tms_navigation() {
        assert_eq!(
            browser_shell_kind("/saber-admin"),
            BrowserShellKind::SaberAdmin
        );
        assert_eq!(
            browser_shell_kind("/saber-admin?status=new"),
            BrowserShellKind::SaberAdmin
        );
        assert_eq!(browser_shell_kind("/settings"), BrowserShellKind::TmsApp);
        assert_eq!(
            browser_shell_kind("/integrations"),
            BrowserShellKind::TmsApp
        );
        assert_eq!(browser_shell_kind("/audit"), BrowserShellKind::TmsApp);
    }

    #[test]
    fn saber_admin_shell_policy_excludes_tms_chrome_and_preserves_tms_launch_link() {
        let admin_policy = browser_shell_policy("/saber-admin/leads/abc123");
        assert_eq!(admin_policy.kind, BrowserShellKind::SaberAdmin);
        assert!(!admin_policy.renders_side_nav);
        assert!(!admin_policy.renders_top_command);
        assert!(!admin_policy.renders_new_load_action);
        assert!(admin_policy.accepts_tms_launch_link);
        assert_eq!(admin_policy.auth_redirect, "/saber-admin/login");

        let tms_policy = browser_shell_policy("/dashboard");
        assert_eq!(tms_policy.kind, BrowserShellKind::TmsApp);
        assert!(tms_policy.renders_side_nav);
        assert!(tms_policy.renders_top_command);
        assert!(tms_policy.renders_new_load_action);
        assert_eq!(tms_policy.auth_redirect, "/login");
    }

    #[test]
    fn saber_admin_feature_library_route_uses_standalone_admin_shell() {
        let source = include_str!("app.rs");
        let policy = browser_shell_policy("/saber-admin/feature-library");

        assert_eq!(policy.kind, BrowserShellKind::SaberAdmin);
        assert!(!policy.renders_side_nav);
        assert!(!policy.renders_top_command);
        assert_eq!(policy.auth_redirect, "/saber-admin/login");
        assert!(source.contains("path=\"/saber-admin/feature-library\""));
        assert!(source.contains("feature_library::FeatureLibraryPage"));
    }

    #[test]
    fn customer_tms_routes_render_enterprise_feature_chrome() {
        let tms_policy = browser_shell_policy("/tms");
        assert_eq!(tms_policy.kind, BrowserShellKind::TmsApp);
        assert!(tms_policy.renders_side_nav);
        assert!(tms_policy.renders_top_command);
        assert!(tms_policy.renders_new_load_action);
        assert_eq!(protected_auth_redirect_target("/tms"), "/login");

        let home_policy = browser_shell_policy("/home");
        assert_eq!(home_policy.kind, BrowserShellKind::TmsApp);
        assert!(home_policy.renders_side_nav);
        assert!(home_policy.renders_top_command);
        assert!(home_policy.renders_new_load_action);
    }

    #[test]
    fn customer_access_uses_tms_of_record_not_admin_feature_library() {
        let source = include_str!("app.rs");

        assert!(source.contains("fn TmsProductShell"));
        assert!(source.contains("<Route path=\"/tms\" view=tms_shell::TmsShellPage/>"));
        assert!(source.contains("<Route path=\"/home\" view=tms_shell::TmsShellPage/>"));
        assert!(source.contains("<SideNav/>"));
        assert!(source.contains("<TopCommand/>"));
        assert_eq!(
            tms_route_decision("/operations", &[]),
            TmsRouteDecision::RedirectToCustomerShell
        );
        assert_eq!(
            tms_route_decision(
                "/operations",
                &[SABERTECH_ADMIN_ACCESS_PERMISSION.to_string()]
            ),
            TmsRouteDecision::ProductFeature
        );
        assert_eq!(
            tms_route_decision("/operations", &["search.admin".to_string()]),
            TmsRouteDecision::RedirectToCustomerShell
        );
        assert_eq!(
            tms_route_decision("/operations", &["operations.admin".to_string()]),
            TmsRouteDecision::RedirectToCustomerShell
        );
        assert_eq!(
            tms_route_decision("/saber-admin/feature-library", &[]),
            TmsRouteDecision::RedirectToCustomerShell
        );
    }

    #[test]
    fn unified_tms_batch25_product_shell_has_working_actions_and_scroll_polish() {
        let source = include_str!("app.rs");
        let styles = include_str!("../styles.css");
        let product_shell = source
            .rsplit("fn TmsProductShell")
            .next()
            .expect("TmsProductShell source");
        let top_command = source
            .rsplit("fn TopCommand")
            .next()
            .expect("TopCommand source");

        for required in [
            "<main class=\"app-shell\">",
            "<SideNav/>",
            "<TopCommand/>",
            "<Route path=\"/tms\" view=tms_shell::TmsShellPage/>",
            "<Route path=\"/home\" view=tms_shell::TmsShellPage/>",
            "<Route path=\"/loads/new\" view=loads::NewLoadPage/>",
        ] {
            assert!(
                product_shell.contains(required),
                "shared TMS shell missing {required}"
            );
        }

        assert!(
            product_shell.contains("<Route path=\"/operations\" view=operations::OperationsPage/>")
        );
        assert!(
            top_command.contains("let refresh_current_route"),
            "Refresh needs a real customer-safe action"
        );
        assert!(top_command.contains("on:click=refresh_current_route"));
        assert!(top_command.contains("type=\"button\""));
        assert!(top_command.contains("top_new_load_navigate(\"/loads/new\""));

        for required in [
            ".app-shell",
            "height: 100vh",
            "overflow: hidden",
            ".app-main",
            "min-height: 0",
            "overflow: auto",
            ".side-nav",
            "scrollbar-gutter: stable",
            ".top-command",
            "@media (max-width: 1120px)",
            "@media (max-width: 640px)",
        ] {
            assert!(
                styles.contains(required),
                "Batch 25 shared shell style contract missing {required}"
            );
        }
    }

    #[test]
    fn unified_tms_batch25_route_docs_cover_browser_smoke_inventory() {
        let routes = include_str!("../../apiroutes.md");

        assert!(routes.contains("Unified Batch 25 professional shell/browser smoke route contract"));
        for required in [
            "/tms",
            "/home",
            "/loads",
            "/loads/new",
            "GET /api/auth/session",
            "GET /api/search",
            "GET /api/operations/command-center",
            "working `Refresh`",
            "working `New Load`",
            "desktop, tablet, and mobile",
            "Legacy unmounted readiness-preview actions are visibly disabled",
        ] {
            assert!(
                routes.contains(required),
                "Batch 25 route docs missing {required}"
            );
        }
    }

    #[test]
    fn unified_tms_batch26_frontend_acceptance_gate_is_customer_safe_and_open_for_review() {
        let source = include_str!("app.rs");
        let nav_source = include_str!("nav.rs");
        let shell_source = include_str!("pages/tms_shell.rs");
        let routes = include_str!("../../apiroutes.md");
        let product_shell = source
            .rsplit("fn TmsProductShell")
            .next()
            .expect("TmsProductShell source")
            .split("fn TopCommand")
            .next()
            .expect("product shell section");
        let top_command = source
            .rsplit("fn TopCommand")
            .next()
            .expect("TopCommand source");

        assert!(routes.contains("Unified Batch 26 final acceptance gate route inventory"));
        assert!(product_shell.contains("<SideNav/>"));
        assert!(product_shell.contains("<TopCommand/>"));
        assert!(product_shell.contains("<Route path=\"/tms\" view=tms_shell::TmsShellPage/>"));
        assert!(product_shell.contains("<Route path=\"/home\" view=tms_shell::TmsShellPage/>"));
        assert!(top_command.contains("top_new_load_navigate(\"/loads/new\""));
        assert!(top_command.contains("let refresh_current_route"));

        for route in [
            "/operations/dashboard",
            "/dashboard",
            "/operations",
            "/search",
            "/search-quality",
            "/loads",
            "/loads/new",
            "/loads/:load_id",
            "/tasks",
            "/tasks/:task_id",
            "/load-boards",
            "/load-boards/:post_id",
            "/tracking",
            "/ltl-orders",
            "/ltl-orders/:order_id",
            "/ltl-orders/new",
            "/edi",
            "/customers",
            "/customers/:customer_id",
            "/shippers",
            "/assets",
            "/assets/:asset_id/maintenance",
            "/assets/:asset_id/shop-appointments",
            "/assets/:asset_id/assignments",
            "/carriers",
            "/carriers/:carrier_id/performance",
            "/carriers/:carrier_id",
            "/locations",
            "/locations/:location_id",
            "/rates",
            "/documents",
            "/documents/:document_id",
            "/document-templates",
            "/reporting",
            "/accounting",
            "/accounting/invoices/:invoice_id",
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
            "/messages/:message_id",
            "/contact-log",
            "/contact-log/:contact_id",
        ] {
            assert!(
                product_shell.contains(&format!("path=\"{route}\"")),
                "product shell missing route {route}"
            );
            assert!(routes.contains(route), "route docs missing {route}");
        }

        for forbidden in [
            "stripe",
            "checkout",
            "price id",
            "secret",
            "upgrade",
            "Feature Library",
            "provider internals",
            "raw STLoads",
            "IBM",
            "Docker",
            "git push",
            "deploy",
        ] {
            let lowered_product = product_shell.to_ascii_lowercase();
            assert!(
                !lowered_product.contains(&forbidden.to_ascii_lowercase()),
                "product shell leaked {forbidden}"
            );
        }

        assert!(nav_source.contains("customer_tms_features_for_group(group)"));
        assert!(shell_source.contains("open_for_review: true"));
        assert!(shell_source.contains("unified_tms_future_gating_keys"));
        assert!(shell_source.contains("starter_broker_readiness_ready"));
        assert!(shell_source.contains("starter_load_create_action_disabled"));
        assert!(shell_source.contains("unified_tms_packet_export_disabled"));
        assert!(shell_source.contains("starter_place_autocomplete_route"));
        assert!(shell_source.contains("starter_place_distance_route"));
        assert!(shell_source.contains("starter_legal_freight_packet_documents"));
        assert_eq!(
            tms_route_decision("/saber-admin/feature-library", &[]),
            TmsRouteDecision::RedirectToCustomerShell
        );
        assert_eq!(
            tms_route_decision("/stripe/checkout", &[]),
            TmsRouteDecision::RedirectToCustomerShell
        );
        assert_eq!(
            tms_route_decision("/ibm/deploy", &[]),
            TmsRouteDecision::RedirectToCustomerShell
        );
    }

    #[test]
    fn tms_route_guard_declares_customer_entry_and_product_feature_decisions() {
        assert_eq!(
            tms_route_decision("/tms", &[]),
            TmsRouteDecision::CustomerShell
        );
        assert_eq!(
            tms_route_decision("/home?from=login", &[]),
            TmsRouteDecision::CustomerShell
        );
        assert_eq!(
            tms_route_decision("/dashboard", &[]),
            TmsRouteDecision::ProductFeature
        );
        assert_eq!(
            tms_route_decision("/operations/dashboard", &[]),
            TmsRouteDecision::ProductFeature
        );
        assert_eq!(
            tms_route_decision("/loads/LD-1001", &[]),
            TmsRouteDecision::ProductFeature
        );
        assert_eq!(
            tms_route_decision("/loads", &[SABERTECH_ADMIN_ACCESS_PERMISSION.to_string()]),
            TmsRouteDecision::ProductFeature
        );
        assert_eq!(
            tms_route_decision(
                "/loads/LD-1001",
                &[SABERTECH_ADMIN_ACCESS_PERMISSION.to_string()]
            ),
            TmsRouteDecision::ProductFeature
        );
    }

    #[test]
    fn current_non_bootstrap_admin_accounts_can_access_customer_shell() {
        for (account, permissions) in current_non_bootstrap_admin_account_permissions() {
            assert_eq!(
                customer_shell_access_decision(true, &permissions),
                CustomerShellAccessDecision::Allowed,
                "{account} must be allowed into the customer shell"
            );
            assert_eq!(
                tms_route_decision("/tms", &permissions),
                TmsRouteDecision::CustomerShell,
                "{account} must resolve /tms to the clean customer shell"
            );
            assert_eq!(
                tms_route_decision("/home", &permissions),
                TmsRouteDecision::CustomerShell,
                "{account} must resolve /home to the clean customer shell"
            );
        }

        assert_eq!(
            customer_shell_access_decision(false, &[]),
            CustomerShellAccessDecision::LoginRequired
        );
        assert_eq!(post_auth_redirect_target("/login"), "/tms");
        assert_eq!(post_auth_redirect_target("/signup"), "/tms");
        assert_eq!(
            post_auth_redirect_target("/saber-admin/login"),
            "/saber-admin"
        );
    }

    #[test]
    fn product_surface_boundary_opens_tms_routes_for_customer_access() {
        let admin_permissions = [SABERTECH_ADMIN_ACCESS_PERMISSION.to_string()];

        assert_eq!(
            tms_route_decision("/operations", &[]),
            TmsRouteDecision::RedirectToCustomerShell,
            "normal users must not trigger Operations-only API calls"
        );

        for route in [
            "/search",
            "/search-quality",
            "/operations/dashboard",
            "/dashboard",
            "/loads",
            "/loads/LD-1001",
            "/tasks",
            "/tasks/TK-1001",
            "/load-boards",
            "/load-boards/LB-1001",
            "/tracking",
            "/ltl-orders",
            "/ltl-orders/LTL-1001",
            "/ltl-orders/new",
            "/edi",
            "/documents",
            "/documents/DOC-1001",
            "/document-templates",
            "/customers",
            "/customers/CUS-1001",
            "/shippers",
            "/carriers",
            "/carriers/CAR-1001",
            "/assets",
            "/assets/AST-1001/maintenance",
            "/locations",
            "/locations/LOC-1001",
            "/rates",
            "/reporting",
            "/accounting",
            "/accounting/invoices/INV-1001",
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
            "/messages/MSG-1001",
            "/contact-log",
            "/contact-log/CON-1001",
        ] {
            assert_eq!(
                tms_route_decision(route, &admin_permissions),
                TmsRouteDecision::ProductFeature,
                "admin deep link {route} must stay available for build and test"
            );
            assert_eq!(
                tms_route_decision(route, &[]),
                TmsRouteDecision::ProductFeature,
                "normal users must open TMS-of-record route {route}"
            );
        }
    }

    #[test]
    fn unified_tms_product_registry_keeps_feature_library_admin_only_for_normal_users() {
        let admin_permissions = [SABERTECH_ADMIN_ACCESS_PERMISSION.to_string()];

        assert_eq!(
            tms_route_decision("/tms", &[]),
            TmsRouteDecision::CustomerShell
        );
        assert_eq!(
            customer_shell_access_decision(false, &[]),
            CustomerShellAccessDecision::LoginRequired
        );
        assert_eq!(
            customer_shell_access_decision(true, &[]),
            CustomerShellAccessDecision::Allowed
        );

        for route in [
            "/operations/dashboard",
            "/dashboard",
            "/loads",
            "/loads/LD-1001",
            "/load-boards",
            "/documents",
            "/tasks",
            "/settings",
            "/integrations",
            "/audit",
        ] {
            assert_eq!(
                tms_route_decision(route, &[]),
                TmsRouteDecision::ProductFeature,
                "normal users must access TMS-of-record route {route}"
            );
            assert_eq!(
                tms_route_decision(route, &admin_permissions),
                TmsRouteDecision::ProductFeature,
                "internal admins must retain build/test access to {route}"
            );
        }
        assert_eq!(
            browser_shell_kind("/saber-admin/feature-library"),
            BrowserShellKind::SaberAdmin
        );
        assert_eq!(
            protected_auth_redirect_target("/saber-admin/feature-library"),
            "/saber-admin/login"
        );
    }

    #[test]
    fn product_surface_unknown_root_and_session_expiry_routes_are_customer_safe() {
        assert_eq!(authenticated_root_redirect_target(true), Some("/tms"));
        assert_eq!(authenticated_root_redirect_target(false), None);
        assert_eq!(tms_session_failure_redirect("/tms"), "/login");
        assert_eq!(tms_session_failure_redirect("/loads"), "/login");
        assert_eq!(
            tms_session_failure_redirect("/saber-admin/feature-library"),
            "/saber-admin/login"
        );

        assert_eq!(
            tms_route_decision("/unknown-route", &[]),
            TmsRouteDecision::RedirectToCustomerShell
        );
        assert_eq!(
            tms_route_decision(
                "/unknown-route?next=/loads#hidden",
                &[SABERTECH_ADMIN_ACCESS_PERMISSION.to_string()]
            ),
            TmsRouteDecision::RedirectToCustomerShell
        );
    }

    #[test]
    fn product_surface_loading_and_redirect_targets_do_not_leak_hidden_modules() {
        let loading_copy = tms_route_gate_copy();
        assert_eq!(loading_copy, "Opening Saber TMS");
        for forbidden in [
            "Operations",
            "Network",
            "Finance",
            "Admin",
            "New Load",
            "Search",
            "Dashboard",
            "Loads",
            "Tasks",
            "/api/",
            "sabertech.admin.access",
        ] {
            assert!(
                !loading_copy.contains(forbidden),
                "route gate copy leaked {forbidden}"
            );
        }

        for requested in [
            "/login?next=/loads",
            "/login?redirect=https://evil.example",
            "/signup?return_to=/dashboard#hidden",
        ] {
            assert_eq!(post_auth_redirect_target(requested), "/tms");
        }
        assert_eq!(
            post_auth_redirect_target("/saber-admin/login"),
            "/saber-admin"
        );
        assert_eq!(
            post_auth_redirect_target("/saber-admin/login?next=/loads"),
            "/saber-admin"
        );
    }

    #[test]
    fn unified_tms_batch24_keeps_product_routes_open_and_blocks_internal_browser_surfaces() {
        for route in [
            "/dashboard",
            "/loads",
            "/loads/LD-1001",
            "/load-boards",
            "/documents",
            "/tasks",
            "/settings",
            "/integrations",
            "/compliance",
            "/audit",
        ] {
            assert_eq!(
                tms_route_decision(route, &[]),
                TmsRouteDecision::ProductFeature,
                "{route} must remain open in the customer TMS product shell"
            );
        }

        for internal_route in [
            "/saber-admin",
            "/saber-admin/feature-library",
            "/admin/provider-webhook",
            "/provider/stloads/raw",
            "/webhooks/stloads",
            "/api/loadboard/stloads/events/raw",
            "/sql",
            "/stripe/checkout",
            "/ibm/deploy",
            "/docker/build",
        ] {
            assert_eq!(
                tms_route_decision(internal_route, &[]),
                TmsRouteDecision::RedirectToCustomerShell,
                "{internal_route} must not render as a customer product feature"
            );
        }

        assert_eq!(
            browser_shell_kind("/saber-admin/feature-library"),
            BrowserShellKind::SaberAdmin
        );
        assert_eq!(
            protected_auth_redirect_target("/saber-admin/feature-library"),
            "/saber-admin/login"
        );
        assert_eq!(tms_route_gate_copy(), "Opening Saber TMS");
    }

    #[test]
    fn protected_browser_routes_redirect_to_login_without_open_redirects() {
        assert_eq!(protected_auth_redirect_target("/dashboard"), "/login");
        assert_eq!(protected_auth_redirect_target("/search?q=SBR"), "/login");
        assert_eq!(
            protected_auth_redirect_target("/saber-admin"),
            "/saber-admin/login"
        );
        assert_eq!(
            protected_auth_redirect_target("//evil.example/login"),
            "/login"
        );
    }

    fn current_non_bootstrap_admin_account_permissions() -> Vec<(&'static str, Vec<String>)> {
        vec![
            ("plain customer account", vec![]),
            (
                "search operator account",
                vec![
                    "search.read".to_string(),
                    "search.loads".to_string(),
                    "search.network".to_string(),
                    "search.documents".to_string(),
                ],
            ),
            (
                "search accounting account",
                vec!["search.read".to_string(), "search.accounting".to_string()],
            ),
            (
                "legacy search admin trial account",
                vec![
                    "search.read".to_string(),
                    "search.loads".to_string(),
                    "search.network".to_string(),
                    "search.documents".to_string(),
                    "search.accounting".to_string(),
                    "search.admin".to_string(),
                    "documents.admin".to_string(),
                    "admin.settings.read".to_string(),
                    "finance.accounting.read".to_string(),
                    "sabertech.audit.read".to_string(),
                ],
            ),
            (
                "ltl admin account",
                vec![
                    "ltl.orders.view".to_string(),
                    "ltl.orders.edit".to_string(),
                    "ltl.orders.admin".to_string(),
                ],
            ),
            (
                "company admin account",
                vec![
                    "company.admin".to_string(),
                    "admin.settings.read".to_string(),
                ],
            ),
            (
                "finance admin-like account",
                vec![
                    "finance.rates.read".to_string(),
                    "finance.accounting.read".to_string(),
                    "finance.carrier_payments.read".to_string(),
                ],
            ),
        ]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BrowserShellKind {
    Public,
    SaberAdmin,
    TmsApp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BrowserShellPolicy {
    kind: BrowserShellKind,
    renders_side_nav: bool,
    renders_top_command: bool,
    renders_new_load_action: bool,
    accepts_tms_launch_link: bool,
    auth_redirect: &'static str,
}

fn browser_shell_kind(path: &str) -> BrowserShellKind {
    let path = path.split('?').next().unwrap_or(path);
    if matches!(path, "/" | "/login" | "/signup" | "/saber-admin/login") {
        BrowserShellKind::Public
    } else if path == "/saber-admin" || path.starts_with("/saber-admin/") {
        BrowserShellKind::SaberAdmin
    } else {
        BrowserShellKind::TmsApp
    }
}

fn browser_shell_policy(path: &str) -> BrowserShellPolicy {
    match browser_shell_kind(path) {
        BrowserShellKind::Public => BrowserShellPolicy {
            kind: BrowserShellKind::Public,
            renders_side_nav: false,
            renders_top_command: false,
            renders_new_load_action: false,
            accepts_tms_launch_link: false,
            auth_redirect: "/login",
        },
        BrowserShellKind::SaberAdmin => BrowserShellPolicy {
            kind: BrowserShellKind::SaberAdmin,
            renders_side_nav: false,
            renders_top_command: false,
            renders_new_load_action: false,
            accepts_tms_launch_link: true,
            auth_redirect: "/saber-admin/login",
        },
        BrowserShellKind::TmsApp => BrowserShellPolicy {
            kind: BrowserShellKind::TmsApp,
            renders_side_nav: true,
            renders_top_command: true,
            renders_new_load_action: true,
            accepts_tms_launch_link: false,
            auth_redirect: "/login",
        },
    }
}

fn is_public_route(path: &str) -> bool {
    browser_shell_kind(path) == BrowserShellKind::Public
}

fn protected_auth_redirect_target(path: &str) -> &'static str {
    browser_shell_policy(path).auth_redirect
}

fn tms_session_failure_redirect(path: &str) -> &'static str {
    protected_auth_redirect_target(path)
}

fn authenticated_root_redirect_target(authenticated: bool) -> Option<&'static str> {
    authenticated.then_some("/tms")
}

fn post_auth_redirect_target(path: &str) -> &'static str {
    if path.split(['?', '#']).next().unwrap_or(path) == "/saber-admin/login" {
        "/saber-admin"
    } else {
        "/tms"
    }
}

fn tms_route_gate_copy() -> &'static str {
    "Opening Saber TMS"
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CustomerShellAccessDecision {
    Allowed,
    LoginRequired,
}

fn customer_shell_access_decision(
    authenticated: bool,
    _permissions: &[String],
) -> CustomerShellAccessDecision {
    if authenticated {
        CustomerShellAccessDecision::Allowed
    } else {
        CustomerShellAccessDecision::LoginRequired
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TmsRouteDecision {
    CustomerShell,
    ProductFeature,
    RedirectToCustomerShell,
}

fn tms_route_decision(path: &str, permissions: &[String]) -> TmsRouteDecision {
    if path
        .split('?')
        .next()
        .unwrap_or(path)
        .starts_with("/saber-admin")
    {
        return TmsRouteDecision::RedirectToCustomerShell;
    }

    if is_customer_shell_route(path) {
        return TmsRouteDecision::CustomerShell;
    }

    if let Some(feature) = feature_for_browser_path(path) {
        if feature.id == "operations_command_center" && !feature_visible(feature, permissions) {
            return TmsRouteDecision::RedirectToCustomerShell;
        }
        return TmsRouteDecision::ProductFeature;
    }

    TmsRouteDecision::RedirectToCustomerShell
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct MatchedField {
    label: String,
    value: String,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct SearchAction {
    label: String,
    href: String,
    method: String,
    permission: Option<String>,
    kind: String,
}

#[component]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <ShellRoutes/>
        </Router>
    }
}

#[component]
fn ShellRoutes() -> impl IntoView {
    let location = use_location();
    let navigate = use_navigate();

    create_effect(move |_| {
        let path = location.pathname.get();
        if is_public_route(&path) && path != "/" {
            return;
        }

        let navigate = navigate.clone();
        spawn_local(async move {
            let Ok(response) = Request::get("/api/auth/session").send().await else {
                return;
            };
            if !response.ok() {
                return;
            }
            let Ok(session) = response.json::<AppSessionResponse>().await else {
                return;
            };
            if path == "/" {
                if let Some(target) = authenticated_root_redirect_target(session.authenticated) {
                    navigate(target, Default::default());
                }
                return;
            }

            if !session.authenticated {
                navigate(protected_auth_redirect_target(&path), Default::default());
            }
        });
    });

    view! {
        {move || {
            match browser_shell_kind(&location.pathname.get()) {
                BrowserShellKind::Public => {
                view! {
                    <main class="auth-shell">
                        <Routes>
                            <Route path="/" view=splash::SplashPage/>
                            <Route path="/login" view=login::LoginPage/>
                            <Route path="/signup" view=login::LoginPage/>
                            <Route path="/saber-admin/login" view=login::LoginPage/>
                        </Routes>
                    </main>
                }
                .into_view()
                }
                BrowserShellKind::SaberAdmin => {
                view! {
                    <main class="saber-admin-standalone-shell">
                        <Routes>
                            <Route path="/saber-admin" view=admin::SaberAdminPage/>
                            <Route path="/saber-admin/feature-library" view=feature_library::FeatureLibraryPage/>
                            <Route path="/saber-admin/*any" view=admin::SaberAdminPage/>
                        </Routes>
                    </main>
                }
                .into_view()
                }
                BrowserShellKind::TmsApp => {
                view! {
                    <TmsProtectedShell/>
                }
                .into_view()
                }
            }
        }}
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct TmsRouteSession {
    path: String,
    permissions: Vec<String>,
}

#[component]
fn TmsProtectedShell() -> impl IntoView {
    let location = use_location();
    let navigate = use_navigate();
    let route_session = create_rw_signal(None::<TmsRouteSession>);

    create_effect(move |_| {
        let requested_path = location.pathname.get();
        route_session.set(None);
        let navigate = navigate.clone();

        spawn_local(async move {
            let Ok(response) = Request::get("/api/auth/session").send().await else {
                return;
            };
            if !response.ok() {
                return;
            }
            let Ok(session) = response.json::<AppSessionResponse>().await else {
                return;
            };
            if !session.authenticated {
                navigate(
                    protected_auth_redirect_target(&requested_path),
                    Default::default(),
                );
                return;
            }

            let permissions = session
                .user
                .map(|user| user.permissions)
                .unwrap_or_default();
            if is_customer_shell_route(&requested_path) {
                match customer_shell_access_decision(session.authenticated, &permissions) {
                    CustomerShellAccessDecision::Allowed => {
                        route_session.set(Some(TmsRouteSession {
                            path: requested_path,
                            permissions,
                        }));
                    }
                    CustomerShellAccessDecision::LoginRequired => {
                        navigate("/login", Default::default());
                    }
                }
                return;
            }

            match tms_route_decision(&requested_path, &permissions) {
                TmsRouteDecision::CustomerShell | TmsRouteDecision::ProductFeature => {
                    route_session.set(Some(TmsRouteSession {
                        path: requested_path,
                        permissions,
                    }));
                }
                TmsRouteDecision::RedirectToCustomerShell => {
                    navigate("/tms", Default::default());
                }
            }
        });
    });

    view! {
        {move || {
            let current_path = location.pathname.get();
            let Some(session) = route_session.get() else {
                return view! {
                    <main class="tms-route-gate" aria-label=tms_route_gate_copy()>
                        <span>{tms_route_gate_copy()}</span>
                    </main>
                }
                .into_view();
            };

            if session.path != current_path {
                return view! {
                    <main class="tms-route-gate" aria-label=tms_route_gate_copy()>
                        <span>{tms_route_gate_copy()}</span>
                    </main>
                }
                .into_view();
            }

            match tms_route_decision(&current_path, &session.permissions) {
                TmsRouteDecision::CustomerShell => view! {
                    <TmsProductShell/>
                }
                .into_view(),
                TmsRouteDecision::ProductFeature => view! {
                    <TmsProductShell/>
                }
                .into_view(),
                TmsRouteDecision::RedirectToCustomerShell => view! {
                    <main class="tms-route-gate" aria-label=tms_route_gate_copy()>
                        <span>{tms_route_gate_copy()}</span>
                    </main>
                }
                .into_view(),
            }
        }}
    }
}

#[component]
fn TmsProductShell() -> impl IntoView {
    view! {
        <main class="app-shell">
            <SideNav/>
            <section class="app-main">
                <TopCommand/>
                <Routes>
                    <Route path="/tms" view=tms_shell::TmsShellPage/>
                    <Route path="/home" view=tms_shell::TmsShellPage/>
                    <Route path="/operations/dashboard" view=dashboard::DashboardPage/>
                    <Route path="/dashboard" view=dashboard::DashboardPage/>
                    <Route path="/operations" view=operations::OperationsPage/>
                    <Route path="/network" view=operations::OperationsPage/>
                    <Route path="/search" view=search::SearchPage/>
                    <Route path="/network/search" view=search::SearchPage/>
                    <Route path="/search-quality" view=search_quality::SearchQualityPage/>
                    <Route path="/loads" view=loads::LoadsPage/>
                    <Route path="/loads/new" view=loads::NewLoadPage/>
                    <Route path="/loads/:load_id" view=loads::LoadDetailPage/>
                    <Route path="/tasks" view=tasks::TasksPage/>
                    <Route path="/tasks/:task_id" view=tasks::TaskDetailPage/>
                    <Route path="/load-boards" view=load_boards::LoadBoardsPage/>
                    <Route path="/load-boards/:post_id" view=load_boards::LoadBoardDetailPage/>
                    <Route path="/tracking" view=tracking::TrackingPage/>
                    <Route path="/ltl-orders" view=ltl_orders::LtlOrdersPage/>
                    <Route path="/ltl-orders/:order_id" view=ltl_orders::LtlOrderDetailPage/>
                    <Route path="/ltl-orders/new" view=ltl_orders::LtlOrderIntakePage/>
                    <Route path="/edi" view=edi::EdiPage/>
                    <Route path="/customers" view=customers::CustomersPage/>
                    <Route path="/customers/:customer_id" view=customers::CustomerDetailPage/>
                    <Route path="/shippers" view=shippers::ShippersPage/>
                    <Route path="/assets" view=assets::AssetsPage/>
                    <Route path="/assets/:asset_id/maintenance" view=assets::AssetMaintenancePage/>
                    <Route path="/assets/:asset_id/shop-appointments" view=assets::AssetShopAppointmentsPage/>
                    <Route path="/assets/:asset_id/assignments" view=assets::AssetAssignmentsPage/>
                    <Route path="/carriers" view=carriers::CarriersPage/>
                    <Route path="/carriers/:carrier_id/performance" view=carriers::CarrierPerformancePage/>
                    <Route path="/carriers/:carrier_id" view=carriers::CarrierDetailPage/>
                    <Route path="/locations" view=locations::LocationsPage/>
                    <Route path="/locations/:location_id" view=locations::LocationDetailPage/>
                    <Route path="/rates" view=rates::RatesPage/>
                    <Route path="/documents" view=documents::DocumentsPage/>
                    <Route path="/documents/:document_id" view=documents::DocumentDetailPage/>
                    <Route path="/document-templates" view=document_templates::DocumentTemplatesPage/>
                    <Route path="/reporting" view=reporting::ReportingPage/>
                    <Route path="/accounting" view=accounting::AccountingPage/>
                    <Route path="/accounting/invoices/:invoice_id" view=accounting::InvoiceDetailPage/>
                    <Route path="/factoring" view=factoring::FactoringPage/>
                    <Route path="/carrier-payments" view=carrier_payments::CarrierPaymentsPage/>
                    <Route path="/ifta" view=ifta::IftaPage/>
                    <Route path="/fuel" view=fuel::FuelPage/>
                    <Route path="/settings" view=settings::SettingsPage/>
                    <Route path="/integrations" view=integrations::IntegrationsPage/>
                    <Route path="/compliance" view=compliance::CompliancePage/>
                    <Route path="/audit" view=audit::AuditPage/>
                    <Route path="/help" view=help::HelpPage/>
                    <Route path="/help/problems" view=help::HelpPage/>
                    <Route path="/help/problems/:problem_id" view=help::HelpPage/>
                    <Route path="/help/requests/:request_id" view=help::HelpPage/>
                    <Route path="/help/status" view=help::HelpPage/>
                    <Route path="/messages" view=messages::MessagesPage/>
                    <Route path="/messages/:message_id" view=messages::MessageDetailPage/>
                    <Route path="/contact-log" view=contact_log::ContactLogPage/>
                    <Route path="/contact-log/:contact_id" view=contact_log::ContactDetailPage/>
                </Routes>
            </section>
        </main>
    }
}

#[component]
fn TopCommand() -> impl IntoView {
    let navigate = use_navigate();
    let top_new_load_navigate = navigate.clone();
    let location = use_location();
    let global_query = create_rw_signal(String::new());
    let preview_results = create_rw_signal(Vec::<TopSearchResult>::new());
    let preview_loading = create_rw_signal(false);
    let preview_error = create_rw_signal(None::<String>);
    let preview_open = create_rw_signal(false);
    let preview_has_more_results = create_rw_signal(false);
    let preview_request_token = create_rw_signal(0_u64);
    let selected_index = create_rw_signal(None::<usize>);
    let debounce_handle = Rc::new(RefCell::new(None::<Timeout>));
    let auth_navigate = navigate.clone();

    create_effect(move |_| {
        let _ = location.pathname.get();
        preview_open.set(false);
        selected_index.set(None);
    });

    let refresh_current_route = move |_| {
        if let Some(window) = web_sys::window() {
            let _ = window.location().reload();
        }
    };

    let fetch_preview = Rc::new(move |term: String, request_token: u64| {
        let trimmed = term.trim().to_string();

        if trimmed.chars().count() < 2 {
            preview_results.set(Vec::new());
            preview_loading.set(false);
            preview_error.set(None);
            preview_has_more_results.set(false);
            selected_index.set(None);
            return;
        }

        preview_loading.set(true);
        preview_error.set(None);
        let auth_navigate = auth_navigate.clone();

        spawn_local(async move {
            let url = format!(
                "/api/search?q={}&limit={}",
                urlencoding::encode(&trimmed),
                preview_result_limit() + 1
            );
            let response = Request::get(&url).send().await;

            if preview_request_token.get_untracked() != request_token
                || global_query.get_untracked().trim() != trimmed
            {
                return;
            }

            match response {
                Ok(response) if response.ok() => match response.json::<TopSearchResponse>().await {
                    Ok(search_response) => {
                        let mut results = search_response.results;
                        preview_has_more_results.set(preview_has_more(
                            results.len(),
                            search_response.next_cursor.is_some(),
                        ));
                        results.truncate(preview_visible_count(results.len()));
                        selected_index.set((!results.is_empty()).then_some(0));
                        preview_results.set(results);
                    }
                    Err(error) => {
                        let _ = error;
                        preview_results.set(Vec::new());
                        preview_has_more_results.set(false);
                        selected_index.set(None);
                        preview_error.set(Some("Search unavailable".to_string()));
                    }
                },
                Ok(response) => {
                    let status = response.status();
                    preview_results.set(Vec::new());
                    preview_has_more_results.set(false);
                    selected_index.set(None);
                    if status == 401 || status == 403 {
                        preview_open.set(false);
                        auth_navigate("/login", Default::default());
                    } else {
                        let _ = status;
                        preview_error.set(Some("Search unavailable".to_string()));
                    }
                }
                Err(error) => {
                    let _ = error;
                    preview_results.set(Vec::new());
                    preview_has_more_results.set(false);
                    selected_index.set(None);
                    preview_error.set(Some("Search unavailable".to_string()));
                }
            }

            preview_loading.set(false);
        });
    });

    let submit_navigate = navigate.clone();
    let on_submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let selected = selected_index.get_untracked();
        let results = preview_results.get_untracked();

        if let Some(result) = selected.and_then(|index| results.get(index).cloned()) {
            preview_open.set(false);
            submit_navigate(&result.href, Default::default());
        } else {
            let query = global_query.get_untracked();
            let trimmed = query.trim();
            if !trimmed.is_empty() {
                preview_open.set(false);
                let destination = format!("/search?q={}", urlencoding::encode(trimmed));
                submit_navigate(&destination, Default::default());
            }
        }
    };

    let preview_navigate = navigate.clone();

    view! {
        <header class="top-command">
            <form class="global-search" aria-label="Global command search" on:submit=on_submit>
                <label>
                    <span>"Search"</span>
                    <input
                        type="search"
                        placeholder="Load, carrier, customer, location"
                        prop:value=move || global_query.get()
                        on:focus=move |_| {
                            if global_query.get_untracked().trim().chars().count() >= 2 {
                                preview_open.set(true);
                            }
                        }
                        on:input=move |event| {
                            let value = event_target_value(&event);
                            let trimmed_len = value.trim().chars().count();
                            global_query.set(value.clone());
                            preview_open.set(trimmed_len >= 2);
                            preview_request_token.update(|token| *token += 1);
                            let request_token = preview_request_token.get_untracked();

                            if let Some(handle) = debounce_handle.borrow_mut().take() {
                                handle.cancel();
                            }

                            if trimmed_len < 2 {
                                preview_results.set(Vec::new());
                                preview_loading.set(false);
                                preview_error.set(None);
                                preview_has_more_results.set(false);
                                selected_index.set(None);
                                return;
                            }

                            let fetch_preview = fetch_preview.clone();
                            *debounce_handle.borrow_mut() = Some(Timeout::new(250, move || {
                                fetch_preview(value, request_token);
                            }));
                        }
                        on:keydown=move |event| {
                            let results_len = preview_results.get_untracked().len();
                            match event.key().as_str() {
                                "ArrowDown" if results_len > 0 => {
                                    event.prevent_default();
                                    selected_index.set(next_preview_selection(selected_index.get_untracked(), results_len, 1));
                                }
                                "ArrowUp" if results_len > 0 => {
                                    event.prevent_default();
                                    selected_index.set(next_preview_selection(selected_index.get_untracked(), results_len, -1));
                                }
                                "Enter" if event.shift_key() => {
                                    event.prevent_default();
                                    let query = global_query.get_untracked();
                                    let trimmed = query.trim();
                                    if !trimmed.is_empty() {
                                        preview_open.set(false);
                                        let destination = format!("/search?q={}", urlencoding::encode(trimmed));
                                        navigate(&destination, Default::default());
                                    }
                                }
                                "Escape" => {
                                    preview_open.set(false);
                                    selected_index.set(None);
                                }
                                _ => {}
                            }
                        }
                    />
                </label>
                {move || {
                    let show_preview = preview_open.get() && global_query.get().trim().chars().count() >= 2;
                    let preview_navigate = preview_navigate.clone();

                    show_preview.then(move || view! {
                        <div class="global-search-preview" aria-live="polite" aria-label="Global search results">
                            <div class="preview-header">
                                <span>{move || if preview_loading.get() { "Searching" } else { "Top matches" }}</span>
                                {move || {
                                    let preview_navigate = preview_navigate.clone();
                                    preview_has_more_results.get().then(move || view! {
                                        <button type="button" on:click=move |_| {
                                            let query = global_query.get_untracked();
                                            let trimmed = query.trim();
                                            if !trimmed.is_empty() {
                                                preview_open.set(false);
                                                let destination = format!("/search?q={}", urlencoding::encode(trimmed));
                                                preview_navigate(&destination, Default::default());
                                            }
                                        }>"View all"</button>
                                    })
                                }}
                            </div>
                            {move || preview_error.get().map(|message| view! {
                                <div class="preview-message">{message}</div>
                            })}
                            {move || {
                                if preview_loading.get() && preview_results.get().is_empty() {
                                    view! { <div class="preview-message">"Searching"</div> }.into_view()
                                } else if preview_results.get().is_empty() && preview_error.get().is_none() {
                                    view! { <div class="preview-message">"No matching records"</div> }.into_view()
                                } else {
                                    group_preview_results(preview_results.get())
                                        .into_iter()
                                        .map(|(result_type, group_results)| {
                                            view! {
                                                <section class="preview-group">
                                                    <p>{result_type.label()}</p>
                                                    {group_results.into_iter().map(|result| {
                                                        let result_href = result.href.clone();
                                                        let result_title = result.title.clone();
                                                        let flat_index = preview_results
                                                            .get_untracked()
                                                            .iter()
                                                            .position(|item| item.href == result_href && item.title == result_title)
                                                            .unwrap_or(0);
                                                        view! {
                                                            <a
                                                                class:active-preview=move || selected_index.get() == Some(flat_index)
                                                                href=result_href
                                                                on:mouseenter=move |_| selected_index.set(Some(flat_index))
                                                                on:click=move |_| preview_open.set(false)
                                                            >
                                                                <strong>{result.title}</strong>
                                                                <span>{format!("{} | {}", result.status, result.reference)}</span>
                                                            </a>
                                                        }
                                                    }).collect_view()}
                                                </section>
                                            }
                                        })
                                        .collect_view()
                                        .into_view()
                                }
                            }}
                        </div>
                    })
                }}
            </form>
            <div class="top-brand-banner" aria-label="Saber TMS">
                <span>"SABER TMS"</span>
            </div>
            <div class="top-actions">
                <button type="button" on:click=refresh_current_route>"Refresh"</button>
                <button
                    class="primary-action"
                    type="button"
                    on:click=move |_| top_new_load_navigate("/loads/new", Default::default())
                >
                    "New Load"
                </button>
            </div>
        </header>
    }
}
