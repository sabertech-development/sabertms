use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &["Loads", "KPI", "Lane", "Commissions", "IFTA"];
const COLUMNS: &[&str] = &["Report", "Scope", "Period", "Owner", "Last Run", "Format"];
const INSPECTOR: &[&str] = &["Report", "Filters", "Schedule", "Exports"];

#[component]
pub fn ReportingPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Reporting", eyebrow: "Finance", primary_action: "Run Report", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
