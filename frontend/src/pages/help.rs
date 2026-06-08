use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &["Learn", "Support", "Problems", "Requests"];
const COLUMNS: &[&str] = &["Item", "Type", "Status", "Owner", "Updated"];
const INSPECTOR: &[&str] = &["Item", "Type", "Status", "Notes"];

#[component]
pub fn HelpPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Help", eyebrow: "Support", primary_action: "New Request", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR, read_api_route: None }/> }
}
