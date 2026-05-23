use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;
use leptos_router::use_params_map;

const TABS: &[&str] = &["Customers", "Contacts", "Credit", "Import"];
const COLUMNS: &[&str] = &[
    "Customer", "Status", "City", "State", "Contact", "Email", "Phone", "Terms",
];
const INSPECTOR: &[&str] = &["Customer", "Contacts", "Locations", "Terms", "Open AR"];

#[component]
pub fn CustomersPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Customers", eyebrow: "Network", primary_action: "New Customer", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}

#[component]
pub fn CustomerDetailPage() -> impl IntoView {
    let params = use_params_map();
    let customer_id = create_memo(move |_| {
        params
            .get()
            .get("customer_id")
            .cloned()
            .unwrap_or_else(|| "Unknown".to_string())
    });

    view! {
        <section class="feature-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Network"</p>
                    <h1>{move || format!("Customer {}", customer_id.get())}</h1>
                </div>
                <button class="primary-action" type="button">"New Load"</button>
            </header>
            <nav class="detail-subnav" aria-label="Customer sections">
                <a class="active" href="#">"Overview"</a>
                <a href="#">"Loads"</a>
                <a href="#">"Contacts"</a>
                <a href="#">"Locations"</a>
                <a href="#">"Credit"</a>
            </nav>
            <section class="work-area detail-shell">
                <div class="grid-header">
                    <h2>"Customer Workspace"</h2>
                    <div class="grid-tools">
                        <button type="button">"Refresh"</button>
                    </div>
                </div>
                <div class="detail-placeholder">
                    <p class="eyebrow">"Record"</p>
                    <h2>{move || customer_id.get()}</h2>
                </div>
            </section>
        </section>
    }
}
