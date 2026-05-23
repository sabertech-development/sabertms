use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &["Orders", "Quotes", "Pickup", "In Transit", "Exceptions"];
const COLUMNS: &[&str] = &[
    "Order",
    "Status",
    "Customer",
    "Origin",
    "Destination",
    "Pieces",
    "Weight",
    "Carrier",
    "Quote",
];
const INSPECTOR: &[&str] = &[
    "Order",
    "Customer",
    "Carrier",
    "Pickup",
    "Delivery",
    "Documents",
];

#[component]
pub fn LtlOrdersPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "LTL Orders", eyebrow: "Operations", primary_action: "New Order", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
