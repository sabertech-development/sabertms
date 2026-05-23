use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;
use leptos_router::use_params_map;

const TABS: &[&str] = &["All", "Calls", "Email", "SMS", "Notes"];
const COLUMNS: &[&str] = &[
    "Entry",
    "Entity",
    "Type",
    "Direction",
    "Owner",
    "Time",
    "Status",
];
const INSPECTOR: &[&str] = &["Entry", "Entity", "Participants", "Body", "Audit"];

#[component]
pub fn ContactLogPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Contact Log", eyebrow: "Support", primary_action: "Log Contact", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}

#[component]
pub fn ContactDetailPage() -> impl IntoView {
    let params = use_params_map();
    let contact_id = create_memo(move |_| {
        params
            .get()
            .get("contact_id")
            .cloned()
            .unwrap_or_else(|| "Unknown".to_string())
    });

    view! {
        <section class="feature-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Support"</p>
                    <h1>{move || format!("Contact {}", contact_id.get())}</h1>
                </div>
                <button class="primary-action" type="button">"Log Contact"</button>
            </header>
            <nav class="detail-subnav" aria-label="Contact sections">
                <a class="active" href="#">"Overview"</a>
                <a href="#">"History"</a>
                <a href="#">"Entity"</a>
                <a href="#">"Audit"</a>
            </nav>
            <section class="work-area detail-shell">
                <div class="grid-header">
                    <h2>"Contact Workspace"</h2>
                    <div class="grid-tools">
                        <button type="button">"Refresh"</button>
                    </div>
                </div>
                <div class="detail-placeholder">
                    <p class="eyebrow">"Record"</p>
                    <h2>{move || contact_id.get()}</h2>
                </div>
            </section>
        </section>
    }
}
