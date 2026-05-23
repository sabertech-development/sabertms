use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &["Trips", "Fuel", "Jurisdictions", "Reports", "Exports"];
const COLUMNS: &[&str] = &[
    "Trip",
    "Unit",
    "Jurisdiction",
    "Miles",
    "Fuel",
    "Quarter",
    "Status",
];
const INSPECTOR: &[&str] = &["Trip", "Unit", "Jurisdiction", "Miles", "Fuel"];

#[component]
pub fn IftaPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "IFTA", eyebrow: "Finance", primary_action: "Export", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
