use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &["Pending", "Approved", "Submitted", "Paid", "Settings"];
const COLUMNS: &[&str] = &[
    "Bill", "Carrier", "Load", "Amount", "Method", "Status", "Due",
];
const INSPECTOR: &[&str] = &["Bill", "Carrier", "Load", "Documents", "Payment"];

#[component]
pub fn CarrierPaymentsPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Carrier Payments", eyebrow: "Finance", primary_action: "Submit", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
