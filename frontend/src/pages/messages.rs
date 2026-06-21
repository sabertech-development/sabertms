use crate::page_frame::{FeaturePage, PageSpec};
use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_params_map};
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;

const TABS: &[&str] = &["Messages", "Contact Log", "Check Calls", "Templates"];
const COLUMNS: &[&str] = &["Thread", "Entity", "Type", "Status", "Owner", "Updated"];
const INSPECTOR: &[&str] = &["Thread", "Entity", "Participants", "Audit"];
#[allow(dead_code)]
const PHASE5_ROUTE_ALIGNMENT_CLASS: &str = "phase5-communications-route";

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct MessageDetail {
    id: String,
    entity_type: String,
    entity_id: Option<String>,
    subject: String,
    body: String,
    channel: String,
    status: String,
    created_at: String,
    updated_at: String,
}

#[component]
pub fn MessagesPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Messages", eyebrow: "Support", primary_action: "New Message", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR, read_api_route: None }/> }
}

#[component]
pub fn MessageDetailPage() -> impl IntoView {
    let navigate = use_navigate();
    let params = use_params_map();
    let message_id = create_memo(move |_| {
        params
            .get()
            .get("message_id")
            .cloned()
            .unwrap_or_else(|| "Unknown".to_string())
    });
    let detail = create_rw_signal(None::<MessageDetail>);
    let loading = create_rw_signal(true);
    let error = create_rw_signal(None::<String>);
    let auth_navigate = navigate.clone();

    create_effect(move |_| {
        let id = message_id.get();
        loading.set(true);
        error.set(None);
        detail.set(None);
        let auth_navigate = auth_navigate.clone();

        spawn_local(async move {
            match Request::get(&format!("/api/messages/{id}")).send().await {
                Ok(response) if response.ok() => match response.json::<MessageDetail>().await {
                    Ok(record) => detail.set(Some(record)),
                    Err(_) => error.set(Some("Message unavailable".to_string())),
                },
                Ok(response) => {
                    let status = response.status();
                    if status == 401 || status == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        error.set(Some(detail_error_message(status, "Message")));
                    }
                }
                Err(_) => error.set(Some("Message unavailable".to_string())),
            }

            loading.set(false);
        });
    });

    view! {
        <section class="feature-page enterprise-route-shell phase5-route-aligned phase5-communications-route">
            <header class="feature-header enterprise-command-header">
                <div>
                    <p class="eyebrow">"Support"</p>
                    <h1>{move || detail.get().map(|record| record.subject).unwrap_or_else(|| "Message".to_string())}</h1>
                </div>
                <button class="primary-action" type="button">"Reply"</button>
            </header>
            <nav class="detail-subnav" aria-label="Message sections">
                <a class="active" href="#">"Overview"</a>
                <a href="#">"Entity"</a>
                <a href="#">"History"</a>
                <a href="#">"Audit"</a>
            </nav>
            <section class="work-area detail-shell">
                <div class="grid-header">
                    <h2>"Message Overview"</h2>
                    <div class="grid-tools">
                        <button type="button">"Refresh"</button>
                    </div>
                </div>
                {move || detail_panel(
                    loading.get(),
                    error.get(),
                    detail.get().map(|record| vec![
                        ("Status".to_string(), record.status),
                        ("Channel".to_string(), record.channel),
                        ("Entity".to_string(), record.entity_type),
                        ("Entity ID".to_string(), optional_value(record.entity_id)),
                        ("Body".to_string(), compact_body(&record.body)),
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

fn compact_body(value: &str) -> String {
    if value.chars().count() > 160 {
        format!("{}...", value.chars().take(160).collect::<String>())
    } else {
        value.to_string()
    }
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
    fn message_detail_error_message_handles_not_found() {
        assert_eq!(detail_error_message(404, "Message"), "Message not found");
        assert_eq!(detail_error_message(500, "Message"), "Message unavailable");
    }

    #[test]
    fn compact_body_truncates_long_messages() {
        assert_eq!(compact_body("short"), "short");
        assert!(compact_body(&"a".repeat(161)).ends_with("..."));
    }
}
