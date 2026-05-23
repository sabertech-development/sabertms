use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &[
    "Dispatch",
    "Exceptions",
    "Tracking",
    "Documents",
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
    "Pickup",
    "Delivery",
    "Documents",
    "Accounting",
];

#[component]
pub fn DashboardPage() -> impl IntoView {
    view! {
        <FeaturePage spec=PageSpec {
            title: "Load Console",
            eyebrow: "Operations",
            primary_action: "New Load",
            tabs: TABS,
            columns: COLUMNS,
            inspector: INSPECTOR,
        }/>
    }
}
