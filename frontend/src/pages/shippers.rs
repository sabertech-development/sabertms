use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &["Directory", "Prospects", "Watchlist"];
const COLUMNS: &[&str] = &[
    "Shipper", "Industry", "City", "State", "Lane", "Contact", "Status",
];
const INSPECTOR: &[&str] = &["Shipper", "Lane", "Contact", "Notes"];

#[component]
pub fn ShippersPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Shippers", eyebrow: "Network", primary_action: "Add Prospect", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
