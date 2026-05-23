use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &[
    "View",
    "Search",
    "Build",
    "Templates",
    "Load Boards",
    "Accounting",
];
const COLUMNS: &[&str] = &[
    "Load",
    "Status",
    "Customer",
    "Origin",
    "Destination",
    "Pickup",
    "Delivery",
    "Carrier",
    "Revenue",
    "Cost",
    "Margin",
];
const INSPECTOR: &[&str] = &[
    "Load",
    "Customer",
    "Carrier",
    "Stops",
    "Charges",
    "Documents",
    "Contact Log",
];

#[component]
pub fn LoadsPage() -> impl IntoView {
    view! {
        <FeaturePage spec=PageSpec {
            title: "Loads",
            eyebrow: "Operations",
            primary_action: "Build Load",
            tabs: TABS,
            columns: COLUMNS,
            inspector: INSPECTOR,
        }/>
    }
}
