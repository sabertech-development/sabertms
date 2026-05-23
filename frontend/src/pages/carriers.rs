use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;
use leptos_router::use_params_map;

const TABS: &[&str] = &["Carriers", "Compliance", "Onboarding", "Import"];
const COLUMNS: &[&str] = &[
    "Carrier",
    "Status",
    "MC",
    "DOT",
    "Insurance",
    "Contact",
    "Phone",
    "Last Used",
];
const INSPECTOR: &[&str] = &["Carrier", "Authority", "Insurance", "Contacts", "Documents"];

#[component]
pub fn CarriersPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Carriers", eyebrow: "Network", primary_action: "New Carrier", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}

#[component]
pub fn CarrierDetailPage() -> impl IntoView {
    let params = use_params_map();
    let carrier_id = create_memo(move |_| {
        params
            .get()
            .get("carrier_id")
            .cloned()
            .unwrap_or_else(|| "Unknown".to_string())
    });

    view! {
        <section class="feature-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Network"</p>
                    <h1>{move || format!("Carrier {}", carrier_id.get())}</h1>
                </div>
                <button class="primary-action" type="button">"Assign"</button>
            </header>
            <nav class="detail-subnav" aria-label="Carrier sections">
                <a class="active" href="#">"Overview"</a>
                <a href="#">"Loads"</a>
                <a href="#">"Compliance"</a>
                <a href="#">"Contacts"</a>
                <a href="#">"Documents"</a>
            </nav>
            <section class="work-area detail-shell">
                <div class="grid-header">
                    <h2>"Carrier Workspace"</h2>
                    <div class="grid-tools">
                        <button type="button">"Refresh"</button>
                    </div>
                </div>
                <div class="detail-placeholder">
                    <p class="eyebrow">"Record"</p>
                    <h2>{move || carrier_id.get()}</h2>
                </div>
            </section>
        </section>
    }
}
