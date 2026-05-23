use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &["Messages", "Contact Log", "Check Calls", "Templates"];
const COLUMNS: &[&str] = &["Thread", "Entity", "Type", "Status", "Owner", "Updated"];
const INSPECTOR: &[&str] = &["Thread", "Entity", "Participants", "Audit"];

#[component]
pub fn MessagesPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Messages", eyebrow: "Support", primary_action: "New Message", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
