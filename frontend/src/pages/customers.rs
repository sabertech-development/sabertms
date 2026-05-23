use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &["Customers", "Contacts", "Credit", "Import"];
const COLUMNS: &[&str] = &[
    "Customer", "Status", "City", "State", "Contact", "Email", "Phone", "Terms",
];
const INSPECTOR: &[&str] = &["Customer", "Contacts", "Locations", "Terms", "Open AR"];

#[component]
pub fn CustomersPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Customers", eyebrow: "Network", primary_action: "New Customer", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
