use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_params_map};
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;

const TASK_TABLE_ROUTE: &str = "/api/dashboard/tasks?limit=50";
const TASK_SESSION_ROUTE: &str = "/api/auth/session";
const TASK_TABLE_COLUMNS: &[TaskTableColumn] = &[
    TaskTableColumn {
        id: "id",
        label: "Task ID",
        min_width_px: 150,
        permission: None,
    },
    TaskTableColumn {
        id: "title",
        label: "Title",
        min_width_px: 260,
        permission: None,
    },
    TaskTableColumn {
        id: "status",
        label: "Status",
        min_width_px: 120,
        permission: None,
    },
    TaskTableColumn {
        id: "priority",
        label: "Priority",
        min_width_px: 120,
        permission: None,
    },
    TaskTableColumn {
        id: "owner",
        label: "Owner",
        min_width_px: 190,
        permission: None,
    },
    TaskTableColumn {
        id: "queue",
        label: "Queue",
        min_width_px: 170,
        permission: None,
    },
    TaskTableColumn {
        id: "due",
        label: "Due",
        min_width_px: 150,
        permission: None,
    },
    TaskTableColumn {
        id: "related_type",
        label: "Rel Type",
        min_width_px: 120,
        permission: None,
    },
    TaskTableColumn {
        id: "related",
        label: "Related",
        min_width_px: 170,
        permission: None,
    },
    TaskTableColumn {
        id: "source",
        label: "Source",
        min_width_px: 130,
        permission: None,
    },
    TaskTableColumn {
        id: "created_by",
        label: "Created By",
        min_width_px: 190,
        permission: Some("search.admin"),
    },
    TaskTableColumn {
        id: "updated",
        label: "Updated",
        min_width_px: 150,
        permission: None,
    },
    TaskTableColumn {
        id: "sla",
        label: "SLA",
        min_width_px: 120,
        permission: None,
    },
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct TaskTableColumn {
    id: &'static str,
    label: &'static str,
    min_width_px: u16,
    permission: Option<&'static str>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct TaskListContract {
    #[serde(default)]
    tasks: Vec<TaskListRecord>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct TaskListRecord {
    id: String,
    title: String,
    status: String,
    #[serde(default)]
    priority: Option<String>,
    owner: Option<String>,
    #[serde(default)]
    queue: Option<String>,
    due_at: Option<String>,
    source_record_id: Option<String>,
    source_record_kind: Option<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    created_by: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
    #[serde(default)]
    sla_state: Option<String>,
    route_target: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskTableRow {
    id: String,
    title: String,
    status: String,
    priority_label: String,
    owner_label: String,
    queue_label: String,
    due_label: String,
    related_type_label: String,
    related_label: String,
    source_label: String,
    created_by_label: String,
    updated_label: String,
    sla_label: String,
    route_target: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct TaskSessionResponse {
    user: Option<TaskSessionUser>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct TaskSessionUser {
    #[serde(default)]
    permissions: Vec<String>,
}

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
    let navigate = use_navigate();
    let rows = create_rw_signal(Vec::<TaskTableRow>::new());
    let loading = create_rw_signal(true);
    let error = create_rw_signal(None::<String>);
    let refresh_token = create_rw_signal(0_u64);
    let permissions = create_rw_signal(Vec::<String>::new());
    let auth_navigate = navigate.clone();

    create_effect(move |_| {
        spawn_local(async move {
            if let Ok(response) = Request::get(TASK_SESSION_ROUTE).send().await {
                if response.ok() {
                    if let Ok(session) = response.json::<TaskSessionResponse>().await {
                        permissions.set(
                            session
                                .user
                                .map(|user| user.permissions)
                                .unwrap_or_default(),
                        );
                    }
                }
            }
        });
    });

    create_effect(move |_| {
        refresh_token.get();
        loading.set(true);
        error.set(None);
        let auth_navigate = auth_navigate.clone();

        spawn_local(async move {
            match Request::get(task_table_route()).send().await {
                Ok(response) if response.ok() => match response.json::<TaskListContract>().await {
                    Ok(contract) => rows.set(task_rows_from_response(contract)),
                    Err(_) => error.set(Some("Tasks unavailable".to_string())),
                },
                Ok(response) => {
                    let status = response.status();
                    if status == 401 || status == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        error.set(Some(detail_error_message(status, "Tasks")));
                    }
                }
                Err(_) => error.set(Some("Tasks unavailable".to_string())),
            }

            loading.set(false);
        });
    });

    view! {
        <section class="feature-page tasks-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>"Tasks"</h1>
                </div>
                <button
                    class="primary-action permission-disabled"
                    type="button"
                    disabled=true
                    title="Task creation route pending"
                >
                    "New Task"
                </button>
            </header>

            <section class="work-area tasks-work-area">
                <div class="grid-header">
                    <div>
                        <p class="eyebrow">"Live queue"</p>
                        <h2>"Task Table"</h2>
                    </div>
                    <div class="grid-tools">
                        <button
                            type="button"
                            disabled=move || loading.get()
                            on:click=move |_| refresh_token.update(|token| *token += 1)
                        >
                            "Refresh"
                        </button>
                    </div>
                </div>

                {move || {
                    if let Some(message) = error.get() {
                        view! { <div class="search-alert" role="alert">{message}</div> }.into_view()
                    } else {
                        view! {}.into_view()
                    }
                }}

                <div class="tasks-table-scroll dense-tasks-table" tabindex="0" aria-label="Tasks table">
                    <table>
                        <thead>
                            <tr>
                                {move || visible_task_table_columns(&permissions.get()).into_iter().map(|column| {
                                    let style = format!("min-width: {}px", column.min_width_px);
                                    view! { <th style=style>{column.label}</th> }
                                }).collect_view()}
                            </tr>
                        </thead>
                        <tbody>
                            {move || task_table_body(
                                rows.get(),
                                loading.get(),
                                visible_task_table_columns(&permissions.get()),
                            )}
                        </tbody>
                    </table>
                </div>
            </section>
        </section>
    }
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
    let compact = value
        .split_once('.')
        .map(|(prefix, _)| prefix)
        .unwrap_or(value)
        .replace('T', " ")
        .replace('Z', "");

    compact
        .rsplit_once(':')
        .map(|(prefix, _)| prefix.to_string())
        .unwrap_or(compact)
}

fn task_table_route() -> &'static str {
    TASK_TABLE_ROUTE
}

fn visible_task_table_columns(permissions: &[String]) -> Vec<TaskTableColumn> {
    TASK_TABLE_COLUMNS
        .iter()
        .copied()
        .filter(|column| {
            column.permission.is_none_or(|permission| {
                permissions
                    .iter()
                    .any(|user_permission| user_permission.eq_ignore_ascii_case(permission))
            })
        })
        .collect()
}

fn task_rows_from_response(response: TaskListContract) -> Vec<TaskTableRow> {
    response.tasks.into_iter().map(TaskTableRow::from).collect()
}

impl From<TaskListRecord> for TaskTableRow {
    fn from(record: TaskListRecord) -> Self {
        Self {
            id: record.id,
            title: record.title,
            status: record.status,
            priority_label: optional_value(record.priority),
            owner_label: optional_value(record.owner),
            queue_label: optional_value(record.queue),
            due_label: record
                .due_at
                .as_deref()
                .map(compact_date)
                .unwrap_or_else(|| "-".to_string()),
            related_type_label: record
                .source_record_kind
                .as_deref()
                .map(task_related_kind_label)
                .unwrap_or_else(|| "-".to_string()),
            related_label: task_related_label(
                record.source_record_kind.as_deref(),
                record.source_record_id.as_deref(),
            ),
            source_label: optional_value(record.source),
            created_by_label: optional_value(record.created_by),
            updated_label: record
                .updated_at
                .as_deref()
                .map(compact_date)
                .unwrap_or_else(|| "-".to_string()),
            sla_label: record
                .sla_state
                .as_deref()
                .map(task_sla_label)
                .unwrap_or_else(|| "-".to_string()),
            route_target: record.route_target,
        }
    }
}

fn task_related_label(kind: Option<&str>, id: Option<&str>) -> String {
    let Some(id) = id.map(str::trim).filter(|value| !value.is_empty()) else {
        return "-".to_string();
    };

    let label = kind
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(task_related_kind_label)
        .unwrap_or_else(|| "Record".to_string());

    format!("{label} {id}")
}

fn task_related_kind_label(kind: &str) -> String {
    let mut chars = kind.replace('_', " ").chars().collect::<Vec<_>>();
    if let Some(first) = chars.first_mut() {
        first.make_ascii_uppercase();
    }
    chars.into_iter().collect()
}

fn task_sla_label(value: &str) -> String {
    value.trim().replace('_', " ")
}

fn task_table_body(rows: Vec<TaskTableRow>, loading: bool, columns: Vec<TaskTableColumn>) -> View {
    let column_count = columns.len().max(1).to_string();
    if loading {
        return view! {
            <tr>
                <td colspan=column_count class="tasks-table-state tasks-loading-state">
                    <span>"Loading"</span>
                </td>
            </tr>
        }
        .into_view();
    }

    if rows.is_empty() {
        return view! {
            <tr>
                <td colspan=column_count class="tasks-table-state tasks-empty-state">
                    "No task records"
                </td>
            </tr>
        }
        .into_view();
    }

    rows.into_iter()
        .map(|row| {
            view! {
                <tr class="tasks-row">
                    {columns.iter().map(|column| task_table_cell(&row, column)).collect_view()}
                </tr>
            }
        })
        .collect_view()
}

fn task_table_cell(row: &TaskTableRow, column: &TaskTableColumn) -> View {
    match column.id {
        "id" => view! { <td data-label="Task ID"><a href=row.route_target.clone()>{row.id.clone()}</a></td> }.into_view(),
        "title" => view! { <td data-label="Title">{row.title.clone()}</td> }.into_view(),
        "status" => view! { <td data-label="Status"><span class="tasks-status-chip">{row.status.clone()}</span></td> }.into_view(),
        "priority" => view! { <td data-label="Priority">{row.priority_label.clone()}</td> }.into_view(),
        "owner" => view! { <td data-label="Owner">{row.owner_label.clone()}</td> }.into_view(),
        "queue" => view! { <td data-label="Queue">{row.queue_label.clone()}</td> }.into_view(),
        "due" => view! { <td data-label="Due">{row.due_label.clone()}</td> }.into_view(),
        "related_type" => view! { <td data-label="Rel Type">{row.related_type_label.clone()}</td> }.into_view(),
        "related" => view! { <td data-label="Related">{row.related_label.clone()}</td> }.into_view(),
        "source" => view! { <td data-label="Source">{row.source_label.clone()}</td> }.into_view(),
        "created_by" => view! { <td data-label="Created By">{row.created_by_label.clone()}</td> }.into_view(),
        "updated" => view! { <td data-label="Updated">{row.updated_label.clone()}</td> }.into_view(),
        "sla" => view! { <td data-label="SLA">{row.sla_label.clone()}</td> }.into_view(),
        _ => view! {}.into_view(),
    }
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

    #[test]
    fn tasks_table_shell_uses_existing_backend_route() {
        assert_eq!(task_table_route(), "/api/dashboard/tasks?limit=50");
    }

    #[test]
    fn tasks_table_shell_has_dense_operator_columns() {
        let labels: Vec<&str> = TASK_TABLE_COLUMNS
            .iter()
            .map(|column| column.label)
            .collect();

        assert_eq!(
            labels,
            vec![
                "Task ID",
                "Title",
                "Status",
                "Priority",
                "Owner",
                "Queue",
                "Due",
                "Rel Type",
                "Related",
                "Source",
                "Created By",
                "Updated",
                "SLA"
            ]
        );
        assert!(TASK_TABLE_COLUMNS
            .iter()
            .all(|column| column.min_width_px >= 110));
        assert_eq!(
            visible_task_table_columns(&[])
                .into_iter()
                .map(|column| column.label)
                .collect::<Vec<_>>(),
            vec![
                "Task ID", "Title", "Status", "Priority", "Owner", "Queue", "Due", "Rel Type",
                "Related", "Source", "Updated", "SLA"
            ]
        );
    }

    #[test]
    fn tasks_table_rows_come_only_from_backend_contract() {
        let response = TaskListContract {
            tasks: vec![TaskListRecord {
                id: "task-1001".to_string(),
                title: "Resolve STLoads sync mismatch".to_string(),
                status: "open".to_string(),
                priority: Some("high".to_string()),
                owner: Some("ops@saber.example".to_string()),
                queue: Some("STLoads exceptions".to_string()),
                due_at: Some("2026-05-24T14:00:00Z".to_string()),
                source_record_id: Some("load-42".to_string()),
                source_record_kind: Some("load".to_string()),
                source: Some("stloads".to_string()),
                created_by: Some("dispatcher@saber.example".to_string()),
                updated_at: Some("2026-05-24T13:30:00Z".to_string()),
                sla_state: Some("due_soon".to_string()),
                route_target: "/tasks/task-1001".to_string(),
            }],
        };

        let rows = task_rows_from_response(response);

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, "task-1001");
        assert_eq!(rows[0].title, "Resolve STLoads sync mismatch");
        assert_eq!(rows[0].owner_label, "ops@saber.example");
        assert_eq!(rows[0].priority_label, "high");
        assert_eq!(rows[0].queue_label, "STLoads exceptions");
        assert_eq!(rows[0].due_label, "2026-05-24 14:00");
        assert_eq!(rows[0].related_type_label, "Load");
        assert_eq!(rows[0].related_label, "Load load-42");
        assert_eq!(rows[0].source_label, "stloads");
        assert_eq!(rows[0].created_by_label, "dispatcher@saber.example");
        assert_eq!(rows[0].updated_label, "2026-05-24 13:30");
        assert_eq!(rows[0].sla_label, "due soon");
    }

    #[test]
    fn tasks_table_shell_css_keeps_sticky_horizontal_table() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".tasks-table-scroll"));
        assert!(styles.contains(".dense-tasks-table table"));
        assert!(styles.contains("min-width: 1840px"));
        assert!(styles.contains(".dense-tasks-table thead th"));
        assert!(styles.contains("position: sticky"));
    }
}
