use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &[
    "Templates",
    "Rate Confirmations",
    "Invoices",
    "BOL",
    "Email",
];
const COLUMNS: &[&str] = &["Template", "Type", "Status", "Updated", "Owner"];
const INSPECTOR: &[&str] = &["Template", "Type", "Fields", "Version", "Audit"];

#[component]
pub fn DocumentTemplatesPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Document Templates", eyebrow: "Operations", primary_action: "New Template", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
