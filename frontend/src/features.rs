#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Feature {
    pub label: &'static str,
    pub path: &'static str,
    pub group: FeatureGroup,
    pub required_permission: Option<&'static str>,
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
    },
    Feature {
        label: "Search",
        path: "/search",
        group: FeatureGroup::Operations,
        required_permission: None,
    },
    Feature {
        label: "Dashboard",
        path: "/dashboard",
        group: FeatureGroup::Operations,
        required_permission: None,
    },
    Feature {
        label: "Loads",
        path: "/loads",
        group: FeatureGroup::Operations,
        required_permission: None,
    },
    Feature {
        label: "Tasks",
        path: "/tasks",
        group: FeatureGroup::Operations,
        required_permission: None,
    },
    Feature {
        label: "Load Boards",
        path: "/load-boards",
        group: FeatureGroup::Operations,
        required_permission: None,
    },
    Feature {
        label: "Tracking",
        path: "/tracking",
        group: FeatureGroup::Operations,
        required_permission: None,
    },
    Feature {
        label: "LTL Orders",
        path: "/ltl-orders",
        group: FeatureGroup::Operations,
        required_permission: None,
    },
    Feature {
        label: "EDI / Tenders",
        path: "/edi",
        group: FeatureGroup::Operations,
        required_permission: None,
    },
    Feature {
        label: "Customers",
        path: "/customers",
        group: FeatureGroup::Network,
        required_permission: None,
    },
    Feature {
        label: "Shippers",
        path: "/shippers",
        group: FeatureGroup::Network,
        required_permission: None,
    },
    Feature {
        label: "Assets",
        path: "/assets",
        group: FeatureGroup::Network,
        required_permission: None,
    },
    Feature {
        label: "Carriers",
        path: "/carriers",
        group: FeatureGroup::Network,
        required_permission: None,
    },
    Feature {
        label: "Locations",
        path: "/locations",
        group: FeatureGroup::Network,
        required_permission: None,
    },
    Feature {
        label: "Rates",
        path: "/rates",
        group: FeatureGroup::Finance,
        required_permission: Some("finance.foundation.read"),
    },
    Feature {
        label: "Documents",
        path: "/documents",
        group: FeatureGroup::Operations,
        required_permission: None,
    },
    Feature {
        label: "Doc Templates",
        path: "/document-templates",
        group: FeatureGroup::Operations,
        required_permission: None,
    },
    Feature {
        label: "Reporting",
        path: "/reporting",
        group: FeatureGroup::Finance,
        required_permission: Some("finance.foundation.read"),
    },
    Feature {
        label: "Accounting",
        path: "/accounting",
        group: FeatureGroup::Finance,
        required_permission: Some("finance.foundation.read"),
    },
    Feature {
        label: "Factoring",
        path: "/factoring",
        group: FeatureGroup::Finance,
        required_permission: Some("finance.foundation.read"),
    },
    Feature {
        label: "Carrier Payments",
        path: "/carrier-payments",
        group: FeatureGroup::Finance,
        required_permission: Some("finance.foundation.read"),
    },
    Feature {
        label: "IFTA",
        path: "/ifta",
        group: FeatureGroup::Finance,
        required_permission: Some("finance.foundation.read"),
    },
    Feature {
        label: "Fuel",
        path: "/fuel",
        group: FeatureGroup::Finance,
        required_permission: Some("finance.foundation.read"),
    },
    Feature {
        label: "Settings",
        path: "/settings",
        group: FeatureGroup::Admin,
        required_permission: Some("admin.foundation.read"),
    },
    Feature {
        label: "Integrations",
        path: "/integrations",
        group: FeatureGroup::Admin,
        required_permission: Some("admin.foundation.read"),
    },
    Feature {
        label: "Compliance",
        path: "/compliance",
        group: FeatureGroup::Admin,
        required_permission: Some("admin.foundation.read"),
    },
    Feature {
        label: "Audit",
        path: "/audit",
        group: FeatureGroup::Admin,
        required_permission: Some("admin.foundation.read"),
    },
    Feature {
        label: "Search Quality",
        path: "/search-quality",
        group: FeatureGroup::Admin,
        required_permission: Some("admin.foundation.read"),
    },
    Feature {
        label: "Saber Admin",
        path: "/saber-admin",
        group: FeatureGroup::Admin,
        required_permission: Some("sabertech.admin.access"),
    },
    Feature {
        label: "Help",
        path: "/help",
        group: FeatureGroup::Support,
        required_permission: None,
    },
    Feature {
        label: "Messages",
        path: "/messages",
        group: FeatureGroup::Support,
        required_permission: None,
    },
    Feature {
        label: "Contact Log",
        path: "/contact-log",
        group: FeatureGroup::Support,
        required_permission: None,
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
            ("/rates", "finance.foundation.read"),
            ("/reporting", "finance.foundation.read"),
            ("/accounting", "finance.foundation.read"),
            ("/factoring", "finance.foundation.read"),
            ("/carrier-payments", "finance.foundation.read"),
            ("/ifta", "finance.foundation.read"),
            ("/fuel", "finance.foundation.read"),
            ("/settings", "admin.foundation.read"),
            ("/integrations", "admin.foundation.read"),
            ("/compliance", "admin.foundation.read"),
            ("/audit", "admin.foundation.read"),
            ("/search-quality", "admin.foundation.read"),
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
}
