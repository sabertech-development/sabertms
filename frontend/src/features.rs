#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Feature {
    pub label: &'static str,
    pub path: &'static str,
    pub group: FeatureGroup,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FeatureGroup {
    Operations,
    Network,
    Finance,
    Admin,
    Support,
}

pub const FEATURES: [Feature; 31] = [
    Feature {
        label: "Command Center",
        path: "/operations",
        group: FeatureGroup::Operations,
    },
    Feature {
        label: "Search",
        path: "/search",
        group: FeatureGroup::Operations,
    },
    Feature {
        label: "Dashboard",
        path: "/dashboard",
        group: FeatureGroup::Operations,
    },
    Feature {
        label: "Loads",
        path: "/loads",
        group: FeatureGroup::Operations,
    },
    Feature {
        label: "Tasks",
        path: "/tasks",
        group: FeatureGroup::Operations,
    },
    Feature {
        label: "Load Boards",
        path: "/load-boards",
        group: FeatureGroup::Operations,
    },
    Feature {
        label: "Tracking",
        path: "/tracking",
        group: FeatureGroup::Operations,
    },
    Feature {
        label: "LTL Orders",
        path: "/ltl-orders",
        group: FeatureGroup::Operations,
    },
    Feature {
        label: "EDI / Tenders",
        path: "/edi",
        group: FeatureGroup::Operations,
    },
    Feature {
        label: "Customers",
        path: "/customers",
        group: FeatureGroup::Network,
    },
    Feature {
        label: "Shippers",
        path: "/shippers",
        group: FeatureGroup::Network,
    },
    Feature {
        label: "Assets",
        path: "/assets",
        group: FeatureGroup::Network,
    },
    Feature {
        label: "Carriers",
        path: "/carriers",
        group: FeatureGroup::Network,
    },
    Feature {
        label: "Locations",
        path: "/locations",
        group: FeatureGroup::Network,
    },
    Feature {
        label: "Rates",
        path: "/rates",
        group: FeatureGroup::Finance,
    },
    Feature {
        label: "Documents",
        path: "/documents",
        group: FeatureGroup::Operations,
    },
    Feature {
        label: "Doc Templates",
        path: "/document-templates",
        group: FeatureGroup::Operations,
    },
    Feature {
        label: "Reporting",
        path: "/reporting",
        group: FeatureGroup::Finance,
    },
    Feature {
        label: "Accounting",
        path: "/accounting",
        group: FeatureGroup::Finance,
    },
    Feature {
        label: "Factoring",
        path: "/factoring",
        group: FeatureGroup::Finance,
    },
    Feature {
        label: "Carrier Payments",
        path: "/carrier-payments",
        group: FeatureGroup::Finance,
    },
    Feature {
        label: "IFTA",
        path: "/ifta",
        group: FeatureGroup::Finance,
    },
    Feature {
        label: "Fuel",
        path: "/fuel",
        group: FeatureGroup::Finance,
    },
    Feature {
        label: "Settings",
        path: "/settings",
        group: FeatureGroup::Admin,
    },
    Feature {
        label: "Integrations",
        path: "/integrations",
        group: FeatureGroup::Admin,
    },
    Feature {
        label: "Compliance",
        path: "/compliance",
        group: FeatureGroup::Admin,
    },
    Feature {
        label: "Audit",
        path: "/audit",
        group: FeatureGroup::Admin,
    },
    Feature {
        label: "Search Quality",
        path: "/search-quality",
        group: FeatureGroup::Admin,
    },
    Feature {
        label: "Help",
        path: "/help",
        group: FeatureGroup::Support,
    },
    Feature {
        label: "Messages",
        path: "/messages",
        group: FeatureGroup::Support,
    },
    Feature {
        label: "Contact Log",
        path: "/contact-log",
        group: FeatureGroup::Support,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_ascend_level_feature_count() {
        assert_eq!(FEATURES.len(), 31);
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
}
