use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &[
    "Policies",
    "Evidence",
    "Legal Holds",
    "Retention",
    "Documents",
    "Safety",
    "Exceptions",
    "Exports",
];
const COLUMNS: &[&str] = &[
    "Policy",
    "Type",
    "Status",
    "Retention",
    "Legal Hold",
    "Evidence",
    "Updated",
];
const INSPECTOR: &[&str] = &[
    "Policy",
    "Evidence Queue",
    "Legal Hold",
    "Retention",
    "Document Policy",
    "Safety Policy",
    "Exception Tracking",
    "Restricted Evidence",
    "Export Controls",
    "Audit",
];
const PRIMARY_ACTION: &str = "Export Evidence";
#[allow(dead_code)]
const PHASE5_ROUTE_ALIGNMENT_CLASS: &str = "phase5-finance-admin-route";

#[component]
pub fn CompliancePage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Compliance", eyebrow: "Admin", primary_action: PRIMARY_ACTION, tabs: TABS, columns: COLUMNS, inspector: INSPECTOR, read_api_route: Some("/api/admin/compliance") }/> }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compliance_workspace_surfaces_policy_evidence_hold_and_export_controls() {
        for required in [
            "Policies",
            "Evidence",
            "Legal Holds",
            "Retention",
            "Documents",
            "Safety",
            "Exceptions",
            "Evidence Queue",
            "Restricted Evidence",
            "Export Controls",
            "Export Evidence",
        ] {
            assert!(
                TABS.contains(&required)
                    || COLUMNS.contains(&required)
                    || INSPECTOR.contains(&required)
                    || PRIMARY_ACTION == required,
                "missing Compliance UI control {required}"
            );
        }
    }
}
