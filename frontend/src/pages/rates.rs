use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &["Rate Check", "Lane History", "DAT", "LTL"];
const COLUMNS: &[&str] = &[
    "Lane",
    "Mode",
    "Origin",
    "Destination",
    "Low",
    "Average",
    "High",
    "Source",
];
const INSPECTOR: &[&str] = &["Lane", "Mode", "History", "Source", "Notes"];

#[component]
pub fn RatesPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Rates", eyebrow: "Finance", primary_action: "New Quote", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
