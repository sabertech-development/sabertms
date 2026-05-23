use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &["Locations", "Facilities", "Import"];
const COLUMNS: &[&str] = &[
    "Location", "Type", "City", "State", "Postal", "Contact", "Hours",
];
const INSPECTOR: &[&str] = &["Location", "Address", "Contacts", "Hours", "Notes"];

#[component]
pub fn LocationsPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Locations", eyebrow: "Network", primary_action: "New Location", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
