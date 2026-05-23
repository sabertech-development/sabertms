use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &["Incoming", "Accepted", "Rejected", "Build Loads", "Log"];
const COLUMNS: &[&str] = &[
    "Tender",
    "Partner",
    "Status",
    "Received",
    "Origin",
    "Destination",
    "Pickup",
    "Delivery",
];
const INSPECTOR: &[&str] = &["Tender", "Partner", "Status", "References", "Errors"];

#[component]
pub fn EdiPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "EDI / Tenders", eyebrow: "Operations", primary_action: "Import", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
