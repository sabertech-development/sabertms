use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &["Carriers", "Compliance", "Onboarding", "Import"];
const COLUMNS: &[&str] = &[
    "Carrier",
    "Status",
    "MC",
    "DOT",
    "Insurance",
    "Contact",
    "Phone",
    "Last Used",
];
const INSPECTOR: &[&str] = &["Carrier", "Authority", "Insurance", "Contacts", "Documents"];

#[component]
pub fn CarriersPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Carriers", eyebrow: "Network", primary_action: "New Carrier", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
