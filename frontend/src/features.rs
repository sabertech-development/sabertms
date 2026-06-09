#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Feature {
    pub label: &'static str,
    pub path: &'static str,
    pub group: FeatureGroup,
    pub required_permission: Option<&'static str>,
    pub read_api_route: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FeatureGroup {
    Operations,
    Network,
    Finance,
    Admin,
    Support,
}

pub const FEATURES: [Feature; 32] = [
    Feature {
        label: "Command Center",
        path: "/operations",
        group: FeatureGroup::Operations,
        required_permission: None,
        read_api_route: None,
    },
    Feature {
        label: "Search",
        path: "/search",
        group: FeatureGroup::Operations,
        required_permission: None,
        read_api_route: None,
    },
    Feature {
        label: "Dashboard",
        path: "/dashboard",
        group: FeatureGroup::Operations,
        required_permission: None,
        read_api_route: None,
    },
    Feature {
        label: "Loads",
        path: "/loads",
        group: FeatureGroup::Operations,
        required_permission: None,
        read_api_route: None,
    },
    Feature {
        label: "Tasks",
        path: "/tasks",
        group: FeatureGroup::Operations,
        required_permission: None,
        read_api_route: None,
    },
    Feature {
        label: "Load Boards",
        path: "/load-boards",
        group: FeatureGroup::Operations,
        required_permission: None,
        read_api_route: None,
    },
    Feature {
        label: "Tracking",
        path: "/tracking",
        group: FeatureGroup::Operations,
        required_permission: None,
        read_api_route: None,
    },
    Feature {
        label: "LTL Orders",
        path: "/ltl-orders",
        group: FeatureGroup::Operations,
        required_permission: None,
        read_api_route: None,
    },
    Feature {
        label: "EDI / Tenders",
        path: "/edi",
        group: FeatureGroup::Operations,
        required_permission: None,
        read_api_route: None,
    },
    Feature {
        label: "Customers",
        path: "/customers",
        group: FeatureGroup::Network,
        required_permission: None,
        read_api_route: None,
    },
    Feature {
        label: "Shippers",
        path: "/shippers",
        group: FeatureGroup::Network,
        required_permission: None,
        read_api_route: None,
    },
    Feature {
        label: "Assets",
        path: "/assets",
        group: FeatureGroup::Network,
        required_permission: None,
        read_api_route: None,
    },
    Feature {
        label: "Carriers",
        path: "/carriers",
        group: FeatureGroup::Network,
        required_permission: None,
        read_api_route: None,
    },
    Feature {
        label: "Locations",
        path: "/locations",
        group: FeatureGroup::Network,
        required_permission: None,
        read_api_route: None,
    },
    Feature {
        label: "Rates",
        path: "/rates",
        group: FeatureGroup::Finance,
        required_permission: Some("finance.rates.read"),
        read_api_route: Some("/api/finance/rates"),
    },
    Feature {
        label: "Documents",
        path: "/documents",
        group: FeatureGroup::Operations,
        required_permission: None,
        read_api_route: None,
    },
    Feature {
        label: "Doc Templates",
        path: "/document-templates",
        group: FeatureGroup::Operations,
        required_permission: None,
        read_api_route: None,
    },
    Feature {
        label: "Reporting",
        path: "/reporting",
        group: FeatureGroup::Finance,
        required_permission: Some("finance.reporting.read"),
        read_api_route: Some("/api/finance/reports"),
    },
    Feature {
        label: "Accounting",
        path: "/accounting",
        group: FeatureGroup::Finance,
        required_permission: Some("finance.accounting.read"),
        read_api_route: Some("/api/finance/accounting"),
    },
    Feature {
        label: "Factoring",
        path: "/factoring",
        group: FeatureGroup::Finance,
        required_permission: Some("finance.factoring.read"),
        read_api_route: Some("/api/finance/factoring"),
    },
    Feature {
        label: "Carrier Payments",
        path: "/carrier-payments",
        group: FeatureGroup::Finance,
        required_permission: Some("finance.carrier_payments.read"),
        read_api_route: Some("/api/finance/carrier-payments"),
    },
    Feature {
        label: "IFTA",
        path: "/ifta",
        group: FeatureGroup::Finance,
        required_permission: Some("finance.ifta.read"),
        read_api_route: Some("/api/finance/ifta"),
    },
    Feature {
        label: "Fuel",
        path: "/fuel",
        group: FeatureGroup::Finance,
        required_permission: Some("finance.fuel.read"),
        read_api_route: Some("/api/finance/fuel"),
    },
    Feature {
        label: "Settings",
        path: "/settings",
        group: FeatureGroup::Admin,
        required_permission: Some("admin.settings.read"),
        read_api_route: Some("/api/admin/settings"),
    },
    Feature {
        label: "Integrations",
        path: "/integrations",
        group: FeatureGroup::Admin,
        required_permission: Some("admin.integrations.read"),
        read_api_route: Some("/api/admin/integrations"),
    },
    Feature {
        label: "Compliance",
        path: "/compliance",
        group: FeatureGroup::Admin,
        required_permission: Some("admin.compliance.read"),
        read_api_route: Some("/api/admin/compliance"),
    },
    Feature {
        label: "Audit",
        path: "/audit",
        group: FeatureGroup::Admin,
        required_permission: Some("admin.audit.read"),
        read_api_route: Some("/api/admin/audit"),
    },
    Feature {
        label: "Search Quality",
        path: "/search-quality",
        group: FeatureGroup::Admin,
        required_permission: Some("admin.search_quality.read"),
        read_api_route: Some("/api/admin/search-quality"),
    },
    Feature {
        label: "Saber Admin",
        path: "/saber-admin",
        group: FeatureGroup::Admin,
        required_permission: Some("sabertech.admin.access"),
        read_api_route: Some("/api/saber-admin/session"),
    },
    Feature {
        label: "Help",
        path: "/help",
        group: FeatureGroup::Support,
        required_permission: None,
        read_api_route: None,
    },
    Feature {
        label: "Messages",
        path: "/messages",
        group: FeatureGroup::Support,
        required_permission: None,
        read_api_route: None,
    },
    Feature {
        label: "Contact Log",
        path: "/contact-log",
        group: FeatureGroup::Support,
        required_permission: None,
        read_api_route: None,
    },
];

pub fn feature_visible(feature: &Feature, permissions: &[String]) -> bool {
    feature.required_permission.is_none_or(|required| {
        permissions
            .iter()
            .any(|permission| permission.eq_ignore_ascii_case(required))
    })
}

pub fn visible_features_for_group(
    group: FeatureGroup,
    permissions: &[String],
) -> Vec<&'static Feature> {
    FEATURES
        .iter()
        .filter(|feature| feature.group == group && feature_visible(feature, permissions))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_ascend_level_feature_count() {
        assert_eq!(FEATURES.len(), 32);
    }

    #[test]
    fn includes_core_paths() {
        let paths: Vec<_> = FEATURES.iter().map(|feature| feature.path).collect();
        assert!(paths.contains(&"/loads"));
        assert!(paths.contains(&"/dashboard"));
        assert!(paths.contains(&"/operations"));
        assert!(paths.contains(&"/edi"));
        assert!(paths.contains(&"/accounting"));
        assert!(paths.contains(&"/documents"));
        assert!(paths.contains(&"/contact-log"));
        assert!(paths.contains(&"/factoring"));
        assert!(paths.contains(&"/audit"));
        assert!(paths.contains(&"/search-quality"));
        assert!(paths.contains(&"/load-boards"));
    }

    #[test]
    fn saber_admin_feature_is_hidden_without_explicit_internal_permission() {
        let admin = FEATURES
            .iter()
            .find(|feature| feature.path == "/saber-admin")
            .expect("admin feature exists");

        assert_eq!(admin.label, "Saber Admin");
        assert_eq!(admin.required_permission, Some("sabertech.admin.access"));
        assert!(!feature_visible(admin, &[]));
        assert!(!feature_visible(admin, &["settings.admin".to_string()]));
        assert!(!feature_visible(admin, &["sabertech.admin".to_string()]));
        assert!(feature_visible(
            admin,
            &["sabertech.admin.access".to_string()]
        ));
    }

    #[test]
    fn finance_and_admin_features_require_foundation_permissions_before_shipping() {
        let route_docs = include_str!("../../apiroutes.md");

        let required = [
            ("/rates", "finance.rates.read"),
            ("/reporting", "finance.reporting.read"),
            ("/accounting", "finance.accounting.read"),
            ("/factoring", "finance.factoring.read"),
            ("/carrier-payments", "finance.carrier_payments.read"),
            ("/ifta", "finance.ifta.read"),
            ("/fuel", "finance.fuel.read"),
            ("/settings", "admin.settings.read"),
            ("/integrations", "admin.integrations.read"),
            ("/compliance", "admin.compliance.read"),
            ("/audit", "admin.audit.read"),
            ("/search-quality", "admin.search_quality.read"),
        ];

        for (path, permission) in required {
            let feature = FEATURES
                .iter()
                .find(|feature| feature.path == path)
                .unwrap_or_else(|| panic!("missing feature {path}"));
            assert_eq!(
                feature.required_permission,
                Some(permission),
                "feature {path} must be permission gated"
            );
            assert!(
                route_docs.contains(path),
                "route docs must include browser route {path}"
            );
            assert!(
                route_docs.contains(permission),
                "route docs must include permission {permission}"
            );
        }
    }

    #[test]
    fn finance_and_admin_nav_items_are_real_permissioned_route_contracts() {
        let app_routes = include_str!("app.rs");
        let route_docs = include_str!("../../apiroutes.md");

        let required = [
            ("Rates", "/rates", "/api/finance/rates"),
            ("Reporting", "/reporting", "/api/finance/reports"),
            ("Accounting", "/accounting", "/api/finance/accounting"),
            ("Factoring", "/factoring", "/api/finance/factoring"),
            (
                "Carrier Payments",
                "/carrier-payments",
                "/api/finance/carrier-payments",
            ),
            ("IFTA", "/ifta", "/api/finance/ifta"),
            ("Fuel", "/fuel", "/api/finance/fuel"),
            ("Settings", "/settings", "/api/admin/settings"),
            ("Integrations", "/integrations", "/api/admin/integrations"),
            ("Compliance", "/compliance", "/api/admin/compliance"),
            ("Audit", "/audit", "/api/admin/audit"),
            (
                "Search Quality",
                "/search-quality",
                "/api/admin/search-quality",
            ),
        ];

        for (label, browser_route, read_api_route) in required {
            let feature = FEATURES
                .iter()
                .find(|feature| feature.label == label)
                .unwrap_or_else(|| panic!("missing nav feature {label}"));
            assert_eq!(feature.path, browser_route);
            assert_eq!(
                feature.read_api_route,
                Some(read_api_route),
                "feature {label} must hydrate from a real read API"
            );
            assert!(
                feature.required_permission.is_some(),
                "feature {label} must be hidden unless its permission is present"
            );
            assert!(
                app_routes.contains(&format!("path=\"{browser_route}\"")),
                "browser route {browser_route} must be hard-refresh/direct-url mounted"
            );
            assert!(
                route_docs.contains(read_api_route),
                "route docs must include read API {read_api_route}"
            );
        }
    }

    #[test]
    fn finance_and_admin_post_deploy_smoke_is_documented_repeatable_and_route_complete() {
        let smoke = include_str!("../../docs/finance-admin-post-deploy-smoke.md");
        let script = include_str!("../../scripts/finance-admin-post-deploy-smoke.ps1");
        let routes = include_str!("../../apiroutes.md");
        let smoke_lower = smoke.to_ascii_lowercase();
        let routes_lower = routes.to_ascii_lowercase();

        for required in [
            "Finance and Admin Post-Deploy Smoke",
            "FINANCE_ADMIN_SMOKE_BASE_URL",
            "FINANCE_ADMIN_SMOKE_EMAIL",
            "FINANCE_ADMIN_SMOKE_PASSWORD",
            "environment-provided credentials only",
            "allowed permission-gated 403",
            "header-only",
            "no demo data",
            "no raw route/debug text",
            "no blank page",
            "console panic",
            "failure triage",
            "GET /api/auth/session",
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
            "/search-quality",
        ] {
            assert!(
                smoke_lower.contains(&required.to_ascii_lowercase())
                    || routes_lower.contains(&required.to_ascii_lowercase()),
                "missing Finance/Admin post-deploy smoke coverage text {required}"
            );
        }

        for required in [
            "Finance/Admin post-deploy smoke contract passed.",
            "docs/finance-admin-post-deploy-smoke.md",
            "apiroutes.md",
            "FINANCE_ADMIN_SMOKE_BASE_URL",
            "FINANCE_ADMIN_SMOKE_EMAIL",
            "FINANCE_ADMIN_SMOKE_PASSWORD",
            "GET /api/auth/session",
            "GET /api/finance/rates",
            "GET /api/finance/reports",
            "GET /api/finance/accounting",
            "GET /api/finance/factoring",
            "GET /api/finance/carrier-payments",
            "GET /api/finance/ifta",
            "GET /api/finance/fuel",
            "GET /api/admin/settings",
            "GET /api/admin/integrations",
            "GET /api/admin/compliance",
            "GET /api/admin/audit",
            "GET /api/admin/search-quality",
            "GET /api/finance/rates/export",
            "GET /api/finance/accounting/export",
            "GET /api/finance/factoring/export",
            "GET /api/finance/carrier-payments/export",
            "GET /api/finance/fuel/export",
            "GET /api/admin/search-quality/export",
            "POST /api/admin/audit/export",
            "POST /api/admin/compliance/evidence/export",
            "Invoke-WebRequest",
            "WebRequestSession",
            "ExpectedStatus @(200, 204, 403)",
        ] {
            assert!(
                script.contains(required),
                "missing Finance/Admin smoke script check {required}"
            );
        }

        assert!(routes.contains("Finance/Admin post-deploy smoke coverage"));
        assert!(routes.contains("scripts/finance-admin-post-deploy-smoke.ps1"));
    }
}
