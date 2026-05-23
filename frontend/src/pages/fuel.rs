use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &["Purchases", "Imports", "Exceptions", "Exports"];
const COLUMNS: &[&str] = &[
    "Purchase", "Unit", "Date", "State", "Gallons", "Amount", "Status",
];
const INSPECTOR: &[&str] = &["Purchase", "Unit", "Receipt", "Jurisdiction", "Audit"];

#[component]
pub fn FuelPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Fuel", eyebrow: "Finance", primary_action: "Import", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
