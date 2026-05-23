use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &[
    "Invoices",
    "Bills",
    "AR/AP",
    "Commissions",
    "Driver Pay",
    "QuickBooks",
];
const COLUMNS: &[&str] = &[
    "Item", "Type", "Status", "Company", "Load", "Date", "Amount", "Balance",
];
const INSPECTOR: &[&str] = &["Item", "Company", "Load", "Terms", "Documents", "Export"];

#[component]
pub fn AccountingPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Accounting", eyebrow: "Finance", primary_action: "New Invoice", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
