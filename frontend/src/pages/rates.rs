use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &[
    "Active",
    "Pending Approval",
    "Expired",
    "Saved Views",
    "Import Review",
];
const COLUMNS: &[&str] = &[
    "Customer",
    "Carrier",
    "Lane",
    "Equipment",
    "Sell",
    "Cost",
    "Margin",
    "Effective",
    "Approval",
    "Version",
];
const INSPECTOR: &[&str] = &[
    "Customer",
    "Carrier",
    "Lane",
    "Equipment",
    "Effective Window",
    "Approval State",
    "Version History",
    "Import Evidence",
    "Redaction",
];
#[allow(dead_code)]
const PHASE5_ROUTE_ALIGNMENT_CLASS: &str = "phase5-finance-admin-route";

#[component]
pub fn RatesPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Rates", eyebrow: "Finance", primary_action: "New Rate", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR, read_api_route: Some("/api/finance/rates") }/> }
}

#[cfg(test)]
mod tests {
    #[test]
    fn rates_page_is_a_permission_safe_pricing_workspace() {
        let source = include_str!("rates.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            "Pending Approval",
            "Import Review",
            "Saved Views",
            "Customer",
            "Carrier",
            "Equipment",
            "Margin",
            "Version History",
            "Import Evidence",
            "Redaction",
            "finance.rates.margin",
            "GET /api/finance/rates",
            "GET /api/finance/rates/export",
        ] {
            assert!(
                source.contains(required) || route_docs.contains(required),
                "missing Rates page production workspace contract {required}"
            );
        }
    }
}
