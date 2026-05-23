use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &["Accounting", "Tracking", "Rates", "EDI", "Payments"];
const COLUMNS: &[&str] = &[
    "Integration",
    "Category",
    "Status",
    "Account",
    "Last Sync",
    "Owner",
];
const INSPECTOR: &[&str] = &["Integration", "Status", "Credentials", "Mappings", "Audit"];

#[component]
pub fn IntegrationsPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Integrations", eyebrow: "Admin", primary_action: "Connect", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}
