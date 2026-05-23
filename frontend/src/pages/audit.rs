use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &["Events", "Loads", "Accounting", "Security", "Integrations"];
const COLUMNS: &[&str] = &["Event", "Entity", "Actor", "Action", "Time", "Source"];
const INSPECTOR: &[&str] = &["Event", "Entity", "Actor", "Before", "After"];

#[component]
pub fn AuditPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Audit", eyebrow: "Admin", primary_action: "Export", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
