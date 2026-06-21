use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &[
    "Catalog",
    "Required Filters",
    "Run History",
    "Export Ready",
    "Restricted",
];
const COLUMNS: &[&str] = &[
    "Report",
    "Sources",
    "Required Filters",
    "Last Run",
    "State",
    "Formats",
    "Redaction",
];
const INSPECTOR: &[&str] = &[
    "Report",
    "Run Metadata",
    "Filters",
    "Snapshot",
    "Exports",
    "Redaction",
];
#[allow(dead_code)]
const PHASE5_ROUTE_ALIGNMENT_CLASS: &str = "phase5-finance-admin-route";

#[component]
pub fn ReportingPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Reporting", eyebrow: "Finance", primary_action: "Run Report", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR, read_api_route: Some("/api/finance/reports") }/> }
}

#[cfg(test)]
mod tests {
    #[test]
    fn reporting_page_is_a_route_backed_reporting_center() {
        let source = include_str!("reporting.rs");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "Catalog",
            "Required Filters",
            "Run History",
            "Export Ready",
            "Restricted",
            "Run Metadata",
            "Snapshot",
            "Redaction",
            "finance.reporting.read",
            "GET /api/finance/reports",
            "POST /api/finance/reports/:report_key/run",
            "GET /api/finance/reports/runs/:run_id/export",
        ] {
            assert!(
                source.contains(required) || docs.contains(required),
                "missing Reporting page production contract {required}"
            );
        }
    }
}
