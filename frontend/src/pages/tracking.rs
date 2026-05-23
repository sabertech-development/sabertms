use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &["Active", "Overdue", "Check Calls", "Provider Mapping"];
const COLUMNS: &[&str] = &[
    "Load",
    "Status",
    "Provider",
    "Last Update",
    "Location",
    "ETA",
    "Exception",
];
const INSPECTOR: &[&str] = &["Load", "Provider", "Last Update", "Check Calls", "Audit"];

#[component]
pub fn TrackingPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Tracking", eyebrow: "Operations", primary_action: "Check Call", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
