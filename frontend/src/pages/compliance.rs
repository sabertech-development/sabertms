use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &["Carriers", "Insurance", "Authority", "Monitoring", "Alerts"];
const COLUMNS: &[&str] = &[
    "Entity",
    "Type",
    "Status",
    "Authority",
    "Insurance",
    "Expires",
    "Alert",
];
const INSPECTOR: &[&str] = &["Entity", "Authority", "Insurance", "Monitoring", "Audit"];

#[component]
pub fn CompliancePage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Compliance", eyebrow: "Admin", primary_action: "Review", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
