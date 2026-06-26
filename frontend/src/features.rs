pub const SABERTECH_ADMIN_ACCESS_PERMISSION: &str = "sabertech.admin.access";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Feature {
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub browser_route: &'static str,
    pub group: FeatureGroup,
    pub library_group: FeatureLibraryGroup,
    pub customer_shell_visible: bool,
    pub feature_library_visible: bool,
    pub internal_admin_only: bool,
    pub required_permission: Option<&'static str>,
    pub required_admin_permission: Option<&'static str>,
    pub status: FeatureStatus,
    pub is_frozen: bool,
    pub is_customer_tms_candidate: bool,
    pub dependencies: &'static [&'static str],
    pub read_api_route: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FeatureGroup {
    CustomerShell,
    Operations,
    Network,
    Finance,
    Admin,
    Support,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FeatureLibraryGroup {
    CustomerShell,
    CoreOperations,
    FreightExpansion,
    Network,
    FinanceAdmin,
    Support,
    InternalAdmin,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FeatureStatus {
    Frozen,
    Production,
    V1,
    Planned,
    Experimental,
    Internal,
    Unknown,
}

pub const FEATURES: [Feature; 33] = [
    Feature {
        id: "tms_shell",
        label: "Saber TMS",
        description: "Clean customer-facing Saber TMS shell for ordinary authenticated users.",
        browser_route: "/tms",
        group: FeatureGroup::CustomerShell,
        library_group: FeatureLibraryGroup::CustomerShell,
        customer_shell_visible: true,
        feature_library_visible: false,
        internal_admin_only: false,
        required_permission: None,
        required_admin_permission: None,
        status: FeatureStatus::Frozen,
        is_frozen: true,
        is_customer_tms_candidate: true,
        dependencies: &[],
        read_api_route: Some("/api/auth/session"),
    },
    Feature {
        id: "operations_command_center",
        label: "Command Center",
        description: "Operations command center and tri-surface production controls.",
        browser_route: "/operations",
        group: FeatureGroup::Operations,
        library_group: FeatureLibraryGroup::CoreOperations,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: None,
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::Frozen,
        is_frozen: true,
        is_customer_tms_candidate: true,
        dependencies: &["dashboard", "loads", "tasks", "load_boards"],
        read_api_route: None,
    },
    Feature {
        id: "search",
        label: "Search",
        description: "Global search, saved views, search alerts, and quality feedback.",
        browser_route: "/search",
        group: FeatureGroup::Operations,
        library_group: FeatureLibraryGroup::CoreOperations,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: None,
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::Frozen,
        is_frozen: true,
        is_customer_tms_candidate: true,
        dependencies: &["loads", "customers", "carriers", "locations", "documents"],
        read_api_route: Some("/api/search"),
    },
    Feature {
        id: "dashboard",
        label: "Dashboard",
        description: "Command Center dashboard and operating summary surfaces.",
        browser_route: "/operations/dashboard",
        group: FeatureGroup::Operations,
        library_group: FeatureLibraryGroup::CoreOperations,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: None,
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::Frozen,
        is_frozen: true,
        is_customer_tms_candidate: true,
        dependencies: &["loads", "tasks", "tracking"],
        read_api_route: Some("/api/dashboard"),
    },
    Feature {
        id: "loads",
        label: "Loads",
        description:
            "Route-backed load workspace, detail, documents, tracking, and STLoads readiness.",
        browser_route: "/loads",
        group: FeatureGroup::Operations,
        library_group: FeatureLibraryGroup::CoreOperations,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: None,
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::Frozen,
        is_frozen: true,
        is_customer_tms_candidate: true,
        dependencies: &[
            "customers",
            "carriers",
            "locations",
            "documents",
            "tracking",
        ],
        read_api_route: Some("/api/loadboard/loads"),
    },
    Feature {
        id: "tasks",
        label: "Tasks",
        description: "Task queues, assignment, status, comments, activity, and workload controls.",
        browser_route: "/tasks",
        group: FeatureGroup::Operations,
        library_group: FeatureLibraryGroup::CoreOperations,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: None,
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::Frozen,
        is_frozen: true,
        is_customer_tms_candidate: true,
        dependencies: &["dashboard", "loads"],
        read_api_route: Some("/api/tasks"),
    },
    Feature {
        id: "load_boards",
        label: "Load Boards",
        description: "STLoads-focused posting, freshness, safety, approval, and response controls.",
        browser_route: "/load-boards",
        group: FeatureGroup::Operations,
        library_group: FeatureLibraryGroup::CoreOperations,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: None,
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::Frozen,
        is_frozen: true,
        is_customer_tms_candidate: true,
        dependencies: &["loads", "tracking"],
        read_api_route: Some("/api/loadboard/search"),
    },
    Feature {
        id: "tracking",
        label: "Tracking",
        description: "Tracking workspace, route events, exception states, and provider controls.",
        browser_route: "/tracking",
        group: FeatureGroup::Operations,
        library_group: FeatureLibraryGroup::CoreOperations,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: None,
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::V1,
        is_frozen: false,
        is_customer_tms_candidate: true,
        dependencies: &["loads"],
        read_api_route: Some("/api/loadboard/loads/tracking"),
    },
    Feature {
        id: "ltl_orders",
        label: "LTL Orders",
        description:
            "LTL order workflow, rating, claims, exceptions, billing, and closeout controls.",
        browser_route: "/ltl-orders",
        group: FeatureGroup::Operations,
        library_group: FeatureLibraryGroup::FreightExpansion,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: None,
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::Production,
        is_frozen: false,
        is_customer_tms_candidate: true,
        dependencies: &["documents", "tracking", "accounting"],
        read_api_route: Some("/api/ltl/orders"),
    },
    Feature {
        id: "edi_tenders",
        label: "EDI / Tenders",
        description:
            "EDI tender intake, mapping, acknowledgments, reprocessing, and partner controls.",
        browser_route: "/edi",
        group: FeatureGroup::Operations,
        library_group: FeatureLibraryGroup::FreightExpansion,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: None,
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::V1,
        is_frozen: false,
        is_customer_tms_candidate: true,
        dependencies: &["loads", "ltl_orders"],
        read_api_route: Some("/api/loadboard/loads/tenders"),
    },
    Feature {
        id: "documents",
        label: "Documents",
        description:
            "Document workspace, packet controls, scan state, and generated document workflows.",
        browser_route: "/documents",
        group: FeatureGroup::Operations,
        library_group: FeatureLibraryGroup::FreightExpansion,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: None,
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::Production,
        is_frozen: false,
        is_customer_tms_candidate: true,
        dependencies: &["loads"],
        read_api_route: Some("/api/documents"),
    },
    Feature {
        id: "document_templates",
        label: "Doc Templates",
        description: "Document template registry, governance, QA, print, and release controls.",
        browser_route: "/document-templates",
        group: FeatureGroup::Operations,
        library_group: FeatureLibraryGroup::FreightExpansion,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: None,
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::Production,
        is_frozen: false,
        is_customer_tms_candidate: true,
        dependencies: &["documents"],
        read_api_route: Some("/api/document-templates"),
    },
    Feature {
        id: "customers",
        label: "Customers",
        description:
            "Customer master data, preferences, controls, contacts, and operational rules.",
        browser_route: "/customers",
        group: FeatureGroup::Network,
        library_group: FeatureLibraryGroup::Network,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: None,
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::Production,
        is_frozen: false,
        is_customer_tms_candidate: true,
        dependencies: &[],
        read_api_route: Some("/api/customers"),
    },
    Feature {
        id: "shippers",
        label: "Shippers",
        description: "Shipper master data, restrictions, appointments, and facility controls.",
        browser_route: "/shippers",
        group: FeatureGroup::Network,
        library_group: FeatureLibraryGroup::Network,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: None,
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::Production,
        is_frozen: false,
        is_customer_tms_candidate: true,
        dependencies: &["customers", "locations"],
        read_api_route: Some("/api/shippers"),
    },
    Feature {
        id: "carriers",
        label: "Carriers",
        description:
            "Carrier profile, compliance, remittance, restrictions, and performance controls.",
        browser_route: "/carriers",
        group: FeatureGroup::Network,
        library_group: FeatureLibraryGroup::Network,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: None,
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::Production,
        is_frozen: false,
        is_customer_tms_candidate: true,
        dependencies: &[],
        read_api_route: Some("/api/carriers"),
    },
    Feature {
        id: "assets",
        label: "Assets",
        description:
            "Asset lifecycle, maintenance, assignments, telematics, and compliance controls.",
        browser_route: "/assets",
        group: FeatureGroup::Network,
        library_group: FeatureLibraryGroup::Network,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: None,
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::Production,
        is_frozen: false,
        is_customer_tms_candidate: true,
        dependencies: &["carriers"],
        read_api_route: Some("/api/assets"),
    },
    Feature {
        id: "locations",
        label: "Locations",
        description: "Location master data, appointments, yards, geocoding, and facility controls.",
        browser_route: "/locations",
        group: FeatureGroup::Network,
        library_group: FeatureLibraryGroup::Network,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: None,
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::Production,
        is_frozen: false,
        is_customer_tms_candidate: true,
        dependencies: &[],
        read_api_route: Some("/api/locations"),
    },
    Feature {
        id: "rates",
        label: "Rates",
        description: "Finance rate workspace and export controls.",
        browser_route: "/rates",
        group: FeatureGroup::Finance,
        library_group: FeatureLibraryGroup::FinanceAdmin,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: Some("finance.rates.read"),
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::V1,
        is_frozen: false,
        is_customer_tms_candidate: false,
        dependencies: &["customers"],
        read_api_route: Some("/api/finance/rates"),
    },
    Feature {
        id: "reporting",
        label: "Reporting",
        description: "Finance reporting workspace and report export controls.",
        browser_route: "/reporting",
        group: FeatureGroup::Finance,
        library_group: FeatureLibraryGroup::FinanceAdmin,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: Some("finance.reporting.read"),
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::V1,
        is_frozen: false,
        is_customer_tms_candidate: false,
        dependencies: &["accounting"],
        read_api_route: Some("/api/finance/reports"),
    },
    Feature {
        id: "accounting",
        label: "Accounting",
        description: "Accounting readiness, billing holds, invoices, and export controls.",
        browser_route: "/accounting",
        group: FeatureGroup::Finance,
        library_group: FeatureLibraryGroup::FinanceAdmin,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: Some("finance.accounting.read"),
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::V1,
        is_frozen: false,
        is_customer_tms_candidate: false,
        dependencies: &["loads", "ltl_orders"],
        read_api_route: Some("/api/finance/accounting"),
    },
    Feature {
        id: "factoring",
        label: "Factoring",
        description: "Factoring workflow, funding status, exceptions, and export controls.",
        browser_route: "/factoring",
        group: FeatureGroup::Finance,
        library_group: FeatureLibraryGroup::FinanceAdmin,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: Some("finance.factoring.read"),
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::V1,
        is_frozen: false,
        is_customer_tms_candidate: false,
        dependencies: &["accounting"],
        read_api_route: Some("/api/finance/factoring"),
    },
    Feature {
        id: "carrier_payments",
        label: "Carrier Payments",
        description: "Carrier payment holds, releases, approvals, and export controls.",
        browser_route: "/carrier-payments",
        group: FeatureGroup::Finance,
        library_group: FeatureLibraryGroup::FinanceAdmin,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: Some("finance.carrier_payments.read"),
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::V1,
        is_frozen: false,
        is_customer_tms_candidate: false,
        dependencies: &["carriers", "loads"],
        read_api_route: Some("/api/finance/carrier-payments"),
    },
    Feature {
        id: "ifta",
        label: "IFTA",
        description: "IFTA tax, jurisdiction, recalculation, close, and export controls.",
        browser_route: "/ifta",
        group: FeatureGroup::Finance,
        library_group: FeatureLibraryGroup::FinanceAdmin,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: Some("finance.ifta.read"),
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::V1,
        is_frozen: false,
        is_customer_tms_candidate: false,
        dependencies: &["fuel"],
        read_api_route: Some("/api/finance/ifta"),
    },
    Feature {
        id: "fuel",
        label: "Fuel",
        description: "Fuel import, reconciliation, restricted data, and export controls.",
        browser_route: "/fuel",
        group: FeatureGroup::Finance,
        library_group: FeatureLibraryGroup::FinanceAdmin,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: Some("finance.fuel.read"),
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::V1,
        is_frozen: false,
        is_customer_tms_candidate: false,
        dependencies: &["assets"],
        read_api_route: Some("/api/finance/fuel"),
    },
    Feature {
        id: "settings",
        label: "Settings",
        description: "Admin settings workspace and configuration controls.",
        browser_route: "/settings",
        group: FeatureGroup::Admin,
        library_group: FeatureLibraryGroup::FinanceAdmin,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: Some("admin.settings.read"),
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::Internal,
        is_frozen: false,
        is_customer_tms_candidate: false,
        dependencies: &[],
        read_api_route: Some("/api/admin/settings"),
    },
    Feature {
        id: "integrations",
        label: "Integrations",
        description: "Admin integration health, tests, events, and secret rotation controls.",
        browser_route: "/integrations",
        group: FeatureGroup::Admin,
        library_group: FeatureLibraryGroup::FinanceAdmin,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: Some("admin.integrations.read"),
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::Internal,
        is_frozen: false,
        is_customer_tms_candidate: false,
        dependencies: &[],
        read_api_route: Some("/api/admin/integrations"),
    },
    Feature {
        id: "compliance",
        label: "Compliance",
        description: "Admin compliance blockers, evidence, restricted data, and export controls.",
        browser_route: "/compliance",
        group: FeatureGroup::Admin,
        library_group: FeatureLibraryGroup::FinanceAdmin,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: Some("admin.compliance.read"),
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::Internal,
        is_frozen: false,
        is_customer_tms_candidate: false,
        dependencies: &[],
        read_api_route: Some("/api/admin/compliance"),
    },
    Feature {
        id: "audit",
        label: "Audit",
        description: "Admin audit alerts, restricted audit data, and export controls.",
        browser_route: "/audit",
        group: FeatureGroup::Admin,
        library_group: FeatureLibraryGroup::FinanceAdmin,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: Some("admin.audit.read"),
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::Internal,
        is_frozen: false,
        is_customer_tms_candidate: false,
        dependencies: &[],
        read_api_route: Some("/api/admin/audit"),
    },
    Feature {
        id: "search_quality",
        label: "Search Quality",
        description: "Admin search quality, reindex, recovery, and issue controls.",
        browser_route: "/search-quality",
        group: FeatureGroup::Admin,
        library_group: FeatureLibraryGroup::FinanceAdmin,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: Some("admin.search_quality.read"),
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::Internal,
        is_frozen: false,
        is_customer_tms_candidate: false,
        dependencies: &["search"],
        read_api_route: Some("/api/admin/search-quality"),
    },
    Feature {
        id: "help",
        label: "Help",
        description:
            "Help and support surface preserved for internal review before customer exposure.",
        browser_route: "/help",
        group: FeatureGroup::Support,
        library_group: FeatureLibraryGroup::Support,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: None,
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::Unknown,
        is_frozen: false,
        is_customer_tms_candidate: true,
        dependencies: &[],
        read_api_route: None,
    },
    Feature {
        id: "messages",
        label: "Messages",
        description: "Messages workspace preserved for future customer-safe enablement.",
        browser_route: "/messages",
        group: FeatureGroup::Support,
        library_group: FeatureLibraryGroup::Support,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: None,
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::Unknown,
        is_frozen: false,
        is_customer_tms_candidate: true,
        dependencies: &[],
        read_api_route: Some("/api/messages"),
    },
    Feature {
        id: "contact_log",
        label: "Contact Log",
        description: "Contact log workspace preserved for future customer-safe enablement.",
        browser_route: "/contact-log",
        group: FeatureGroup::Support,
        library_group: FeatureLibraryGroup::Support,
        customer_shell_visible: false,
        feature_library_visible: true,
        internal_admin_only: true,
        required_permission: None,
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::Unknown,
        is_frozen: false,
        is_customer_tms_candidate: true,
        dependencies: &[],
        read_api_route: Some("/api/contact-log"),
    },
    Feature {
        id: "saber_admin",
        label: "Saber Admin",
        description: "Standalone Saber Tech admin portal entry.",
        browser_route: "/saber-admin",
        group: FeatureGroup::Admin,
        library_group: FeatureLibraryGroup::InternalAdmin,
        customer_shell_visible: false,
        feature_library_visible: false,
        internal_admin_only: true,
        required_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        required_admin_permission: Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
        status: FeatureStatus::Internal,
        is_frozen: false,
        is_customer_tms_candidate: false,
        dependencies: &[],
        read_api_route: Some("/api/saber-admin/session"),
    },
];

fn permission_present(permissions: &[String], required: &str) -> bool {
    permissions
        .iter()
        .any(|permission| permission.trim().eq_ignore_ascii_case(required))
}

pub fn has_internal_admin_access(permissions: &[String]) -> bool {
    permission_present(permissions, SABERTECH_ADMIN_ACCESS_PERMISSION)
}

pub fn feature_visible(feature: &Feature, permissions: &[String]) -> bool {
    if feature.internal_admin_only {
        return feature
            .required_admin_permission
            .is_some_and(|required| permission_present(permissions, required));
    }

    feature
        .required_permission
        .is_none_or(|required| permission_present(permissions, required))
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

pub fn customer_shell_features() -> Vec<&'static Feature> {
    FEATURES
        .iter()
        .filter(|feature| feature.customer_shell_visible)
        .collect()
}

pub fn customer_tms_features_for_group(group: FeatureGroup) -> Vec<&'static Feature> {
    FEATURES
        .iter()
        .filter(|feature| {
            feature.group == group
                && feature.feature_library_visible
                && feature.browser_route != "/saber-admin"
        })
        .collect()
}

pub fn feature_library_features(permissions: &[String]) -> Vec<&'static Feature> {
    FEATURES
        .iter()
        .filter(|feature| feature.feature_library_visible && feature_visible(feature, permissions))
        .collect()
}

#[allow(dead_code)]
fn ordinary_product_surface_role_permissions() -> Vec<(&'static str, Vec<String>)> {
    vec![
        ("ordinary customer", vec![]),
        (
            "broker",
            vec!["loads.view".to_string(), "customers.view".to_string()],
        ),
        (
            "dispatcher",
            vec![
                "loads.view".to_string(),
                "tasks.view".to_string(),
                "tracking.view".to_string(),
            ],
        ),
        (
            "operator",
            vec![
                "loads.view".to_string(),
                "tasks.view".to_string(),
                "documents.view".to_string(),
            ],
        ),
        ("trial", vec!["trial.access".to_string()]),
        (
            "company admin",
            vec![
                "company.admin".to_string(),
                "admin.settings.read".to_string(),
                "search.admin".to_string(),
            ],
        ),
    ]
}

pub fn normalize_browser_path(path: &str) -> String {
    let without_query = path.split(['?', '#']).next().unwrap_or(path);
    if without_query.is_empty() {
        "/".to_string()
    } else {
        without_query.to_string()
    }
}

pub fn is_customer_shell_route(path: &str) -> bool {
    matches!(normalize_browser_path(path).as_str(), "/tms" | "/home")
}

impl Feature {
    pub fn matches_browser_path(self, path: &str) -> bool {
        let normalized = normalize_browser_path(path);
        normalized == self.browser_route
            || normalized
                .strip_prefix(self.browser_route)
                .is_some_and(|suffix| suffix.starts_with('/'))
    }
}

pub fn feature_for_browser_path(path: &str) -> Option<&'static Feature> {
    let normalized = normalize_browser_path(path);
    if normalized == "/dashboard"
        || normalized == "/operations/dashboard"
        || normalized
            .strip_prefix("/operations/dashboard")
            .is_some_and(|suffix| suffix.starts_with('/'))
    {
        return FEATURES.iter().find(|feature| feature.id == "dashboard");
    }

    let alias = match normalized.as_str() {
        "/network" => Some("/operations"),
        "/network/search" => Some("/search"),
        _ => None,
    };

    if let Some(alias) = alias {
        return FEATURES
            .iter()
            .filter(|feature| !matches!(feature.group, FeatureGroup::CustomerShell))
            .find(|feature| feature.matches_browser_path(alias));
    }

    FEATURES
        .iter()
        .filter(|feature| !matches!(feature.group, FeatureGroup::CustomerShell))
        .find(|feature| feature.matches_browser_path(&normalized))
}

#[cfg(test)]
mod tests {
    use super::*;

    const REQUIRED_PRODUCT_SURFACE_IDS: [&str; 32] = [
        "tms_shell",
        "operations_command_center",
        "search",
        "dashboard",
        "loads",
        "tasks",
        "load_boards",
        "tracking",
        "ltl_orders",
        "edi_tenders",
        "documents",
        "document_templates",
        "customers",
        "shippers",
        "carriers",
        "assets",
        "locations",
        "rates",
        "reporting",
        "accounting",
        "factoring",
        "carrier_payments",
        "ifta",
        "fuel",
        "settings",
        "integrations",
        "compliance",
        "audit",
        "search_quality",
        "help",
        "messages",
        "contact_log",
    ];

    #[test]
    fn includes_product_surface_feature_count_plus_admin_portal_entry() {
        assert_eq!(FEATURES.len(), 33);
    }

    #[test]
    fn product_surface_registry_declares_customer_and_library_visibility_fields() {
        let tms_shell = FEATURES
            .iter()
            .find(|feature| feature.id == "tms_shell")
            .expect("tms shell feature exists");

        assert_eq!(tms_shell.browser_route, "/tms");
        assert!(tms_shell.customer_shell_visible);
        assert!(!tms_shell.feature_library_visible);
        assert!(!tms_shell.internal_admin_only);
        assert_eq!(tms_shell.required_admin_permission, None);
        assert_eq!(tms_shell.status, FeatureStatus::Frozen);
        assert!(tms_shell.is_frozen);
        assert!(tms_shell.is_customer_tms_candidate);
        assert_eq!(tms_shell.dependencies, &[] as &[&str]);
    }

    #[test]
    fn product_surface_registry_contains_all_required_module_ids() {
        let ids: Vec<_> = FEATURES.iter().map(|feature| feature.id).collect();

        for module_id in REQUIRED_PRODUCT_SURFACE_IDS {
            assert!(
                ids.contains(&module_id),
                "feature registry must include module id {module_id}"
            );
        }
    }

    #[test]
    fn feature_heavy_modules_default_to_internal_feature_library_visibility() {
        for feature in FEATURES
            .iter()
            .filter(|feature| feature.id != "tms_shell" && feature.id != "saber_admin")
        {
            assert!(
                !feature.customer_shell_visible,
                "{} must not be customer visible by default",
                feature.id
            );
            assert!(
                feature.feature_library_visible,
                "{} must be preserved in Feature Library",
                feature.id
            );
            assert!(
                feature.internal_admin_only,
                "{} must be internal/admin only",
                feature.id
            );
            assert_eq!(
                feature.required_admin_permission,
                Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
                "{} must require internal admin access",
                feature.id
            );
        }
    }

    #[test]
    fn feature_registry_has_no_subscription_or_billing_gate_fields() {
        let source = include_str!("features.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        for forbidden in [
            "subscription_plan",
            "paid_tier",
            "billing_entitlement",
            "price",
            "upgrade_gate",
            "subscription_status",
        ] {
            assert!(
                !production_source.contains(forbidden),
                "product surface registry must not declare {forbidden}"
            );
        }
    }

    #[test]
    fn includes_core_paths() {
        let paths: Vec<_> = FEATURES
            .iter()
            .map(|feature| feature.browser_route)
            .collect();
        assert!(paths.contains(&"/loads"));
        assert!(paths.contains(&"/operations/dashboard"));
        assert!(paths.contains(&"/operations"));
        assert!(paths.contains(&"/edi"));
        assert!(paths.contains(&"/accounting"));
        assert!(paths.contains(&"/documents"));
        assert!(paths.contains(&"/contact-log"));
        assert!(paths.contains(&"/factoring"));
        assert!(paths.contains(&"/audit"));
        assert!(paths.contains(&"/search-quality"));
        assert!(paths.contains(&"/load-boards"));
        assert!(paths.contains(&"/tms"));
    }

    #[test]
    fn saber_admin_feature_is_hidden_without_explicit_internal_permission() {
        let admin = FEATURES
            .iter()
            .find(|feature| feature.browser_route == "/saber-admin")
            .expect("admin feature exists");

        assert_eq!(admin.label, "Saber Admin");
        assert_eq!(
            admin.required_permission,
            Some(SABERTECH_ADMIN_ACCESS_PERMISSION)
        );
        assert!(!feature_visible(admin, &[]));
        assert!(!feature_visible(admin, &["settings.admin".to_string()]));
        assert!(!feature_visible(admin, &["sabertech.admin".to_string()]));
        assert!(feature_visible(
            admin,
            &[SABERTECH_ADMIN_ACCESS_PERMISSION.to_string()]
        ));
    }

    #[test]
    fn ordinary_permissions_do_not_unlock_internal_feature_library_modules() {
        for permission in [
            "search.admin",
            "finance.accounting.read",
            "admin.settings.read",
            "loads.admin",
        ] {
            assert!(feature_library_features(&[permission.to_string()]).is_empty());
        }

        assert!(
            !feature_library_features(&[SABERTECH_ADMIN_ACCESS_PERMISSION.to_string()]).is_empty()
        );
    }

    #[test]
    fn product_surface_ordinary_role_permission_sets_do_not_unlock_feature_library() {
        for (role, permissions) in ordinary_product_surface_role_permissions() {
            assert!(
                !has_internal_admin_access(&permissions),
                "{role} must not receive internal Saber Tech admin access"
            );
            assert!(
                feature_library_features(&permissions).is_empty(),
                "{role} must not unlock Feature Library modules"
            );
            assert!(
                !permissions
                    .iter()
                    .any(|permission| permission == "sabertech.feature_library.access"),
                "{role} must not receive inactive feature library permissions"
            );
        }
    }

    #[test]
    fn feature_for_browser_path_matches_detail_routes_without_customer_shell_alias() {
        assert_eq!(
            feature_for_browser_path("/operations/dashboard").map(|feature| feature.id),
            Some("dashboard")
        );
        assert_eq!(
            feature_for_browser_path("/dashboard").map(|feature| feature.id),
            Some("dashboard")
        );
        assert_eq!(
            feature_for_browser_path("/loads/LD-1").map(|feature| feature.id),
            Some("loads")
        );
        assert_eq!(
            feature_for_browser_path("/accounting/invoices/INV-1").map(|feature| feature.id),
            Some("accounting")
        );
        assert!(feature_for_browser_path("/tms").is_none());
        assert!(is_customer_shell_route("/tms"));
        assert!(is_customer_shell_route("/home?from=login"));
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
                .find(|feature| feature.browser_route == path)
                .unwrap_or_else(|| panic!("missing feature {path}"));
            assert_eq!(
                feature.required_permission,
                Some(permission),
                "feature {path} must preserve its route permission contract"
            );
            assert_eq!(
                feature.required_admin_permission,
                Some(SABERTECH_ADMIN_ACCESS_PERMISSION),
                "feature {path} must also be hidden from customers"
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
            assert_eq!(feature.browser_route, browser_route);
            assert_eq!(
                feature.read_api_route,
                Some(read_api_route),
                "feature {label} must hydrate from a real read API"
            );
            assert!(
                feature.required_permission.is_some(),
                "feature {label} must preserve route permission metadata"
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
