use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;
use leptos_router::use_params_map;

const TABS: &[&str] = &[
    "View",
    "Search",
    "Build",
    "Templates",
    "Load Boards",
    "Accounting",
];
const COLUMNS: &[&str] = &[
    "Load",
    "Status",
    "Customer",
    "Origin",
    "Destination",
    "Pickup",
    "Delivery",
    "Carrier",
    "Revenue",
    "Cost",
    "Margin",
];
const INSPECTOR: &[&str] = &[
    "Load",
    "Customer",
    "Carrier",
    "Stops",
    "Charges",
    "Documents",
    "Contact Log",
];

#[component]
pub fn LoadsPage() -> impl IntoView {
    view! {
        <FeaturePage spec=PageSpec {
            title: "Loads",
            eyebrow: "Operations",
            primary_action: "Build Load",
            tabs: TABS,
            columns: COLUMNS,
            inspector: INSPECTOR,
        }/>
    }
}

#[component]
pub fn LoadDetailPage() -> impl IntoView {
    let params = use_params_map();
    let load_id = create_memo(move |_| {
        params
            .get()
            .get("load_id")
            .cloned()
            .unwrap_or_else(|| "Unknown".to_string())
    });

    view! {
        <section class="feature-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>{move || format!("Load {}", load_id.get())}</h1>
                </div>
                <button class="primary-action" type="button">"Push to STLoads"</button>
            </header>

            <nav class="detail-subnav" aria-label="Load sections">
                <a class="active" href="#">"Overview"</a>
                <a href="#">"Stops"</a>
                <a href="#">"Rates"</a>
                <a href="#">"Documents"</a>
                <a href="#">"Loadboard"</a>
                <a href="#">"Events"</a>
            </nav>

            <section class="work-area detail-shell">
                <div class="grid-header">
                    <h2>"Load Workspace"</h2>
                    <div class="grid-tools">
                        <button type="button">"Refresh"</button>
                        <button type="button">"Audit"</button>
                    </div>
                </div>
                <div class="detail-placeholder">
                    <p class="eyebrow">"Record"</p>
                    <h2>{move || load_id.get()}</h2>
                    <p>"Search results now land on a stable load detail route. The next pass can bind this screen to the load profile API."</p>
                </div>
            </section>
        </section>
    }
}
