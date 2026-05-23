use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &["Search", "Posted", "Matches", "Settings"];
const COLUMNS: &[&str] = &[
    "Board",
    "Lane",
    "Pickup",
    "Equipment",
    "Rate",
    "Status",
    "Posted",
];
const INSPECTOR: &[&str] = &["Board", "Lane", "Equipment", "Rate", "Notes"];

#[component]
pub fn LoadBoardsPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Load Boards", eyebrow: "Operations", primary_action: "Post Load", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
