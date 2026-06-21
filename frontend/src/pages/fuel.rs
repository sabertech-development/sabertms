use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &[
    "Transactions",
    "Import Validation",
    "Unmatched",
    "Duplicates",
    "IFTA Ready",
    "Exports",
];
const COLUMNS: &[&str] = &[
    "Transaction",
    "Unit",
    "Driver",
    "Load",
    "Jurisdiction",
    "Gallons",
    "Amount",
    "Status",
];
const INSPECTOR: &[&str] = &[
    "Transaction",
    "Fuel Card",
    "Receipt",
    "Unit Match",
    "Driver",
    "Load Match",
    "IFTA Handoff",
    "Corrections",
    "Blockers",
];
const PRIMARY_ACTION: &str = "Import";
#[allow(dead_code)]
const PHASE5_ROUTE_ALIGNMENT_CLASS: &str = "phase5-finance-admin-route";

#[component]
pub fn FuelPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Fuel", eyebrow: "Finance", primary_action: PRIMARY_ACTION, tabs: TABS, columns: COLUMNS, inspector: INSPECTOR, read_api_route: Some("/api/finance/fuel") }/> }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fuel_workspace_surfaces_import_matching_and_ifta_controls() {
        for required in [
            "Transactions",
            "Import Validation",
            "Unmatched",
            "Duplicates",
            "IFTA Ready",
            "Fuel Card",
            "Unit Match",
            "Load Match",
            "IFTA Handoff",
            "Corrections",
            "Blockers",
            "Import",
        ] {
            assert!(
                TABS.contains(&required)
                    || COLUMNS.contains(&required)
                    || INSPECTOR.contains(&required)
                    || PRIMARY_ACTION == required,
                "missing Fuel UI control {required}"
            );
        }
    }
}
