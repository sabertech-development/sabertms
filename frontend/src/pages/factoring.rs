use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &[
    "Eligibility Queue",
    "Batch Builder",
    "Submitted",
    "Funded",
    "Rejected",
    "Paid",
];
const COLUMNS: &[&str] = &[
    "Batch",
    "Factor",
    "Customer",
    "Invoices",
    "Status",
    "Funding",
    "Invoice Amount",
    "Advance",
    "Reserve",
    "Documents",
];
const INSPECTOR: &[&str] = &[
    "Factor Configuration",
    "Eligible Invoices",
    "Submission Batch",
    "Document Packet",
    "Funding Status",
    "Rejection Reason",
    "Restricted Funding",
];
#[allow(dead_code)]
const PHASE5_ROUTE_ALIGNMENT_CLASS: &str = "phase5-finance-admin-route";

#[component]
pub fn FactoringPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Factoring", eyebrow: "Finance", primary_action: "Create Batch", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR, read_api_route: Some("/api/finance/factoring") }/> }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factoring_workspace_surfaces_submission_and_funding_views() {
        for required in [
            "Eligibility Queue",
            "Batch Builder",
            "Funded",
            "Rejected",
            "Paid",
            "Document Packet",
            "Funding Status",
            "Restricted Funding",
        ] {
            assert!(
                TABS.contains(&required)
                    || COLUMNS.contains(&required)
                    || INSPECTOR.contains(&required),
                "missing factoring workspace label {required}"
            );
        }
    }
}
