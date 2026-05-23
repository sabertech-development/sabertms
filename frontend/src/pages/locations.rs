use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;
use leptos_router::use_params_map;

const TABS: &[&str] = &["Locations", "Facilities", "Import"];
const COLUMNS: &[&str] = &[
    "Location", "Type", "City", "State", "Postal", "Contact", "Hours",
];
const INSPECTOR: &[&str] = &["Location", "Address", "Contacts", "Hours", "Notes"];

#[component]
pub fn LocationsPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Locations", eyebrow: "Network", primary_action: "New Location", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}

#[component]
pub fn LocationDetailPage() -> impl IntoView {
    let params = use_params_map();
    let location_id = create_memo(move |_| {
        params
            .get()
            .get("location_id")
            .cloned()
            .unwrap_or_else(|| "Unknown".to_string())
    });

    view! {
        <section class="feature-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Network"</p>
                    <h1>{move || format!("Location {}", location_id.get())}</h1>
                </div>
                <button class="primary-action" type="button">"Plan Stop"</button>
            </header>
            <nav class="detail-subnav" aria-label="Location sections">
                <a class="active" href="#">"Overview"</a>
                <a href="#">"Loads"</a>
                <a href="#">"Contacts"</a>
                <a href="#">"Hours"</a>
                <a href="#">"Notes"</a>
            </nav>
            <section class="work-area detail-shell">
                <div class="grid-header">
                    <h2>"Location Workspace"</h2>
                    <div class="grid-tools">
                        <button type="button">"Refresh"</button>
                    </div>
                </div>
                <div class="detail-placeholder">
                    <p class="eyebrow">"Record"</p>
                    <h2>{move || location_id.get()}</h2>
                </div>
            </section>
        </section>
    }
}
