use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &["Drivers", "Power Units", "Trailers", "Groups"];
const COLUMNS: &[&str] = &[
    "Asset",
    "Type",
    "Status",
    "Driver",
    "Terminal",
    "Expiration",
    "Notes",
];
const INSPECTOR: &[&str] = &["Asset", "Status", "Driver", "Documents", "Maintenance"];

#[component]
pub fn AssetsPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Assets", eyebrow: "Network", primary_action: "New Asset", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
