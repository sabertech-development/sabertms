use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &["Open", "Exceptions", "Overdue", "Assigned", "Closed"];
const COLUMNS: &[&str] = &[
    "Task", "Type", "Priority", "Entity", "Owner", "Due", "Status",
];
const INSPECTOR: &[&str] = &["Task", "Entity", "Owner", "Due", "Audit"];

#[component]
pub fn TasksPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Tasks", eyebrow: "Operations", primary_action: "New Task", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
