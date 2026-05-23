use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &[
    "Organization",
    "Users",
    "Roles",
    "Lists",
    "Rules",
    "Integrations",
];
const COLUMNS: &[&str] = &["Setting", "Area", "Status", "Updated", "Owner"];
const INSPECTOR: &[&str] = &["Setting", "Area", "Permissions", "Audit"];

#[component]
pub fn SettingsPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Settings", eyebrow: "Admin", primary_action: "New Rule", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
