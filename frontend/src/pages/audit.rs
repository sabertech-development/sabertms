use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &[
    "Search",
    "Events",
    "Subjects",
    "Timeline",
    "Security",
    "Integrations",
    "Exports",
];
const COLUMNS: &[&str] = &[
    "Module",
    "Actor",
    "Route",
    "Operation",
    "Subject",
    "Correlation",
    "Redaction",
    "Time",
];
const INSPECTOR: &[&str] = &[
    "Event",
    "Subject Timeline",
    "Immutable Order",
    "Before",
    "After",
    "Restricted Payload",
    "Export Controls",
];
const PRIMARY_ACTION: &str = "Export Audit";

#[component]
pub fn AuditPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Audit", eyebrow: "Admin", primary_action: PRIMARY_ACTION, tabs: TABS, columns: COLUMNS, inspector: INSPECTOR, read_api_route: Some("/api/admin/audit") }/> }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audit_workspace_surfaces_search_subject_timeline_redaction_and_export_controls() {
        for required in [
            "Search",
            "Events",
            "Subjects",
            "Timeline",
            "Exports",
            "Module",
            "Actor",
            "Route",
            "Operation",
            "Correlation",
            "Redaction",
            "Immutable Order",
            "Subject Timeline",
            "Restricted Payload",
            "Export Controls",
            "Export Audit",
        ] {
            assert!(
                TABS.contains(&required)
                    || COLUMNS.contains(&required)
                    || INSPECTOR.contains(&required)
                    || PRIMARY_ACTION == required,
                "missing Audit UI control {required}"
            );
        }
    }
}
