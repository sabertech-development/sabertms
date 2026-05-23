use crate::page_frame::{FeaturePage, PageSpec};
use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_params_map};
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;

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

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct LoadboardLoadDetail {
    id: String,
    load_number: String,
    status: String,
    customer_id: Option<String>,
    origin_location_id: Option<String>,
    destination_location_id: Option<String>,
    created_at: String,
    updated_at: String,
}

#[component]
pub fn LoadBoardsPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Load Boards", eyebrow: "Operations", primary_action: "Post Load", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}

#[component]
pub fn LoadBoardDetailPage() -> impl IntoView {
    let navigate = use_navigate();
    let params = use_params_map();
    let post_id = create_memo(move |_| {
        params
            .get()
            .get("post_id")
            .cloned()
            .unwrap_or_else(|| "Unknown".to_string())
    });
    let detail = create_rw_signal(None::<LoadboardLoadDetail>);
    let loading = create_rw_signal(true);
    let error = create_rw_signal(None::<String>);
    let auth_navigate = navigate.clone();

    create_effect(move |_| {
        let id = post_id.get();
        loading.set(true);
        error.set(None);
        detail.set(None);
        let auth_navigate = auth_navigate.clone();

        spawn_local(async move {
            match Request::get(&format!("/api/loadboard/loads/{id}"))
                .send()
                .await
            {
                Ok(response) if response.ok() => match response.json::<LoadboardLoadDetail>().await
                {
                    Ok(record) => detail.set(Some(record)),
                    Err(_) => error.set(Some("Loadboard record unavailable".to_string())),
                },
                Ok(response) => {
                    let status = response.status();
                    if status == 401 || status == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        error.set(Some(detail_error_message(status, "Loadboard record")));
                    }
                }
                Err(_) => error.set(Some("Loadboard record unavailable".to_string())),
            }

            loading.set(false);
        });
    });

    view! {
        <section class="feature-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>{move || detail.get().map(|record| record.load_number).unwrap_or_else(|| "Loadboard".to_string())}</h1>
                </div>
                <button class="primary-action" type="button">"Push to STLoads"</button>
            </header>
            <nav class="detail-subnav" aria-label="Loadboard sections">
                <a class="active" href="#">"Overview"</a>
                <a href="#">"Posting"</a>
                <a href="#">"Matches"</a>
                <a href="#">"Sync"</a>
                <a href="#">"Audit"</a>
            </nav>
            <section class="work-area detail-shell">
                <div class="grid-header">
                    <h2>"Loadboard Overview"</h2>
                    <div class="grid-tools">
                        <button type="button">"Refresh"</button>
                    </div>
                </div>
                {move || detail_panel(
                    loading.get(),
                    error.get(),
                    detail.get().map(|record| vec![
                        ("Status".to_string(), record.status),
                        ("Customer ID".to_string(), optional_value(record.customer_id)),
                        ("Origin ID".to_string(), optional_value(record.origin_location_id)),
                        ("Destination ID".to_string(), optional_value(record.destination_location_id)),
                        ("Updated".to_string(), compact_date(&record.updated_at)),
                        ("ID".to_string(), record.id),
                    ]),
                )}
            </section>
        </section>
    }
}

fn detail_error_message(status: u16, label: &str) -> String {
    if status == 404 {
        format!("{label} not found")
    } else {
        format!("{label} unavailable")
    }
}

fn optional_value(value: Option<String>) -> String {
    value
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "-".to_string())
}

fn compact_date(value: &str) -> String {
    value
        .split_once('.')
        .map(|(prefix, _)| prefix)
        .unwrap_or(value)
        .replace('T', " ")
        .replace('Z', "")
}

fn detail_panel(
    loading: bool,
    error: Option<String>,
    rows: Option<Vec<(String, String)>>,
) -> impl IntoView {
    if loading {
        view! { <div class="preview-message">"Loading"</div> }.into_view()
    } else if let Some(message) = error {
        view! { <div class="search-alert">{message}</div> }.into_view()
    } else if let Some(rows) = rows {
        view! { <dl class="inspector-list">{rows.into_iter().map(|(label, value)| view! { <div><dt>{label}</dt><dd>{value}</dd></div> }).collect_view()}</dl> }.into_view()
    } else {
        view! { <div class="preview-message">"No record"</div> }.into_view()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loadboard_detail_error_message_handles_not_found() {
        assert_eq!(
            detail_error_message(404, "Loadboard record"),
            "Loadboard record not found"
        );
        assert_eq!(
            detail_error_message(500, "Loadboard record"),
            "Loadboard record unavailable"
        );
    }
}
