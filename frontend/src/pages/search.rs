use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &["All", "Loads", "Companies", "Locations", "Compliance"];
const COLUMNS: &[&str] = &["Result", "Type", "Status", "Reference", "Updated"];
const INSPECTOR: &[&str] = &["Result", "Type", "Reference", "Related", "Audit"];

#[component]
pub fn SearchPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Search", eyebrow: "Operations", primary_action: "Search", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
