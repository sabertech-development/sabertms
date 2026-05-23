use crate::page_frame::{FeaturePage, PageSpec};
use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_params_map};
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;

const TABS: &[&str] = &["Open", "Exceptions", "Overdue", "Assigned", "Closed"];
const COLUMNS: &[&str] = &[
    "Task", "Type", "Priority", "Entity", "Owner", "Due", "Status",
];
const INSPECTOR: &[&str] = &["Task", "Entity", "Owner", "Due", "Audit"];

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct TaskDetail {
    id: String,
    entity_type: String,
    entity_id: Option<String>,
    title: String,
    status: String,
    assigned_user_id: Option<String>,
    due_at: Option<String>,
    created_at: String,
    updated_at: String,
}

#[component]
pub fn TasksPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Tasks", eyebrow: "Operations", primary_action: "New Task", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR }/> }
}

#[component]
pub fn TaskDetailPage() -> impl IntoView {
    let navigate = use_navigate();
    let params = use_params_map();
    let task_id = create_memo(move |_| {
        params
            .get()
            .get("task_id")
            .cloned()
            .unwrap_or_else(|| "Unknown".to_string())
    });
    let detail = create_rw_signal(None::<TaskDetail>);
    let loading = create_rw_signal(true);
    let error = create_rw_signal(None::<String>);
    let auth_navigate = navigate.clone();

    create_effect(move |_| {
        let id = task_id.get();
        loading.set(true);
        error.set(None);
        detail.set(None);
        let auth_navigate = auth_navigate.clone();

        spawn_local(async move {
            match Request::get(&format!("/api/tasks/{id}")).send().await {
                Ok(response) if response.ok() => match response.json::<TaskDetail>().await {
                    Ok(record) => detail.set(Some(record)),
                    Err(_) => error.set(Some("Task unavailable".to_string())),
                },
                Ok(response) => {
                    let status = response.status();
                    if status == 401 || status == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        error.set(Some(detail_error_message(status, "Task")));
                    }
                }
                Err(_) => error.set(Some("Task unavailable".to_string())),
            }

            loading.set(false);
        });
    });

    view! {
        <section class="feature-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>{move || detail.get().map(|record| record.title).unwrap_or_else(|| "Task".to_string())}</h1>
                </div>
                <button class="primary-action" type="button">"Complete"</button>
            </header>
            <nav class="detail-subnav" aria-label="Task sections">
                <a class="active" href="#">"Overview"</a>
                <a href="#">"Entity"</a>
                <a href="#">"Assignment"</a>
                <a href="#">"Audit"</a>
            </nav>
            <section class="work-area detail-shell">
                <div class="grid-header">
                    <h2>"Task Overview"</h2>
                    <div class="grid-tools">
                        <button type="button">"Refresh"</button>
                    </div>
                </div>
                {move || detail_panel(
                    loading.get(),
                    error.get(),
                    detail.get().map(|record| vec![
                        ("Status".to_string(), record.status),
                        ("Entity".to_string(), record.entity_type),
                        ("Entity ID".to_string(), optional_value(record.entity_id)),
                        ("Assigned".to_string(), optional_value(record.assigned_user_id)),
                        ("Due".to_string(), record.due_at.as_deref().map(compact_date).unwrap_or_else(|| "-".to_string())),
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
    fn task_detail_error_message_handles_not_found() {
        assert_eq!(detail_error_message(404, "Task"), "Task not found");
        assert_eq!(detail_error_message(500, "Task"), "Task unavailable");
    }
}
