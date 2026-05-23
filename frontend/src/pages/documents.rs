use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &["Processing", "Search", "Templates", "E-Sign"];
const COLUMNS: &[&str] = &[
    "Document", "Type", "Status", "Entity", "Uploaded", "Owner", "Action",
];
const INSPECTOR: &[&str] = &["Document", "Type", "Entity", "Status", "Audit"];

#[component]
pub fn DocumentsPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Documents", eyebrow: "Operations", primary_action: "Upload", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
