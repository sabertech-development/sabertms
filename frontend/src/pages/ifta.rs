use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &[
    "Periods",
    "Jurisdictions",
    "Exceptions",
    "Evidence",
    "Closed",
    "Exports",
];
const COLUMNS: &[&str] = &[
    "Period",
    "Jurisdiction",
    "Miles",
    "Fuel",
    "Tax Due",
    "Units",
    "Evidence",
    "Status",
];
const INSPECTOR: &[&str] = &[
    "Period",
    "Jurisdiction Summary",
    "Trip Evidence",
    "Fuel Purchases",
    "Vehicle Units",
    "Exceptions",
    "Recalculate",
    "Close",
];
const PRIMARY_ACTION: &str = "Recalculate";
#[allow(dead_code)]
const PHASE5_ROUTE_ALIGNMENT_CLASS: &str = "phase5-finance-admin-route";

#[component]
pub fn IftaPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "IFTA", eyebrow: "Finance", primary_action: PRIMARY_ACTION, tabs: TABS, columns: COLUMNS, inspector: INSPECTOR, read_api_route: Some("/api/finance/ifta") }/> }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ifta_workspace_surfaces_period_closeout_controls() {
        for required in [
            "Periods",
            "Jurisdictions",
            "Exceptions",
            "Evidence",
            "Closed",
            "Tax Due",
            "Trip Evidence",
            "Fuel Purchases",
            "Vehicle Units",
            "Recalculate",
            "Close",
        ] {
            assert!(
                TABS.contains(&required)
                    || COLUMNS.contains(&required)
                    || INSPECTOR.contains(&required)
                    || PRIMARY_ACTION == required,
                "missing IFTA UI control {required}"
            );
        }
    }
}
