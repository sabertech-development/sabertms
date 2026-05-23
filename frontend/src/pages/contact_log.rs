use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &["All", "Calls", "Email", "SMS", "Notes"];
const COLUMNS: &[&str] = &[
    "Entry",
    "Entity",
    "Type",
    "Direction",
    "Owner",
    "Time",
    "Status",
];
const INSPECTOR: &[&str] = &["Entry", "Entity", "Participants", "Body", "Audit"];

#[component]
pub fn ContactLogPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Contact Log", eyebrow: "Support", primary_action: "Log Contact", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
