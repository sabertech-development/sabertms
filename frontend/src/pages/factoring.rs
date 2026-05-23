use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &["Eligible", "Submitted", "Funded", "Rejected", "Settings"];
const COLUMNS: &[&str] = &[
    "Load",
    "Customer",
    "Invoice",
    "Amount",
    "Status",
    "Factor",
    "Submitted",
];
const INSPECTOR: &[&str] = &["Load", "Invoice", "Factor", "Documents", "Status"];

#[component]
pub fn FactoringPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Factoring", eyebrow: "Finance", primary_action: "Submit", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
