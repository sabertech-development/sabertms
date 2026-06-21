use gloo_net::http::Request;
use gloo_timers::callback::Timeout;
use leptos::*;
use leptos_router::{use_navigate, use_params_map, use_query_map};
use serde::{Deserialize, Serialize};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

const TASK_TABLE_ROUTE: &str = "/api/dashboard/tasks";
const TASK_SERVICE_LEVEL_WIDGETS_ROUTE: &str = "/api/tasks/service-level-widgets";
const TASK_DATA_QUALITY_ROUTE: &str = "/api/tasks/data-quality";
const TASK_AUTOMATION_KILL_SWITCH_ROUTE: &str = "/api/tasks/automation-kill-switch";
const TASK_CALENDAR_ROUTE: &str = "/api/tasks/calendar";
const TASK_QUICK_CREATE_ROUTE: &str = "/api/tasks";
const TASK_BULK_REVIEW_ROUTE: &str = "/api/tasks/bulk/review";
const TASK_SESSION_ROUTE: &str = "/api/auth/session";
const TASK_PREFERENCES_ROUTE: &str = "/api/dashboard/preferences";
const TASK_CSRF_HEADER: &str = "x-sabertms-csrf";
const TASK_CSRF_TOKEN: &str = "tasks.v1";
const TASK_DASHBOARD_CSRF_TOKEN: &str = "dashboard.v1";
const TASK_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const DEFAULT_TASK_PAGE_LIMIT: &str = "50";
const DEFAULT_TASK_SAVED_VIEW_ID: &str = "my_tasks";
const DEFAULT_TASK_DENSITY: &str = "dense";
const DEFAULT_TASK_INSPECTOR_WIDTH_PX: u16 = 360;
const MIN_TASK_INSPECTOR_WIDTH_PX: u16 = 300;
const MAX_TASK_INSPECTOR_WIDTH_PX: u16 = 520;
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
        id: "task_type",
        label: "Type",
        min_width_px: 170,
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

fn task_bulk_review_route() -> &'static str {
    TASK_BULK_REVIEW_ROUTE
}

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
    #[serde(default)]
    next_cursor: Option<String>,
    #[serde(default)]
    limit: Option<i64>,
    #[serde(default)]
    cursor: Option<i64>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct TaskListRecord {
    id: String,
    title: String,
    status: String,
    #[serde(default)]
    task_type: Option<String>,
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
    #[serde(default)]
    sensitivity_labels: Vec<String>,
    route_target: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct TaskServiceLevelWidgetEnvelope {
    #[serde(default)]
    widgets: Vec<TaskServiceLevelWidgetContract>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct TaskServiceLevelWidgetContract {
    id: String,
    label: String,
    count: i64,
    severity: String,
    route_target: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct TaskDataQualityDashboardContract {
    issue_count: i64,
    high_severity_count: i64,
    route: String,
    bulk_review_route: String,
    audit_operation: String,
    #[serde(default)]
    issues: Vec<TaskDataQualityIssueContract>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct TaskDataQualityIssueContract {
    rule_code: String,
    severity: String,
    task_id: String,
    title: String,
    status: String,
    priority: String,
    #[serde(default)]
    queue: Option<String>,
    route_target: String,
    remediation_action: String,
    remediation_route: String,
    bulk_review_action: String,
    false_positive_suppression_key: String,
    audit_reference: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct TaskAutomationKillSwitchContract {
    company_scope: String,
    #[serde(default)]
    paused: Vec<TaskAutomationKillSwitchStatusContract>,
    manual_task_continuity: bool,
    redaction_state: String,
    route: String,
    update_route: String,
    audit_operation: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct TaskAutomationKillSwitchStatusContract {
    automation: String,
    enabled: bool,
    paused_by_scope: Option<String>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct TaskCalendarEntry {
    task_id: String,
    entry_kind: String,
    title: String,
    starts_at: String,
    #[serde(default)]
    route_target: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct TaskBulkReviewContract {
    action: String,
    affected_count: i64,
    selected_count: i64,
    failed_count: i64,
    #[serde(default)]
    queues: Vec<String>,
    #[serde(default)]
    related_entity_types: Vec<String>,
    #[serde(default)]
    warnings: Vec<String>,
    high_risk: bool,
    requires_confirmation: bool,
    mutation_route: String,
    #[serde(default)]
    per_task: Vec<TaskBulkReviewItem>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct TaskBulkReviewItem {
    task_id: String,
    #[serde(default)]
    eligible: bool,
    #[serde(default)]
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct TaskBulkReviewState {
    action: String,
    loading: bool,
    error: Option<String>,
    review: Option<TaskBulkReviewContract>,
}

#[derive(Clone, Debug, Serialize)]
struct TaskBulkReviewRequest {
    action: String,
    task_ids: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskTableRow {
    id: String,
    title: String,
    status: String,
    task_type_label: String,
    priority_label: String,
    owner_label: String,
    queue_label: String,
    due_label: String,
    related_record_kind: String,
    related_record_id: String,
    related_type_label: String,
    related_label: String,
    source_label: String,
    created_by_label: String,
    updated_label: String,
    sla_label: String,
    sensitivity_labels: Vec<String>,
    route_target: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskAlertState {
    category: &'static str,
    label: String,
    route: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskEmptyState {
    kind: &'static str,
    title: &'static str,
    message: &'static str,
    clear_route: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TaskLoadTrigger {
    Route,
    Refresh,
    Bulk,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskLoadingState {
    kind: &'static str,
    label: &'static str,
    aria_label: &'static str,
    route: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskErrorState {
    kind: &'static str,
    label: &'static str,
    message: &'static str,
    retry_label: &'static str,
    route: String,
    preserve_rows: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct TaskSessionResponse {
    user: Option<TaskSessionUser>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct TaskSessionUser {
    #[serde(default)]
    email: String,
    #[serde(default)]
    permissions: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct TaskSavedView {
    id: String,
    label: String,
    backend_view: String,
    custom: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct TaskPreferencesEnvelope {
    #[serde(default)]
    preferences: TaskDashboardPreferences,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
struct TaskDashboardPreferences {
    #[serde(default)]
    layout: Vec<String>,
    #[serde(default)]
    density: Option<String>,
    #[serde(default)]
    columns: Vec<String>,
    #[serde(default)]
    open_sections: Vec<String>,
    #[serde(default)]
    inspector_width_px: Option<u16>,
    #[serde(default)]
    inspector_pinned: Option<bool>,
    #[serde(default)]
    inspector_collapsed: Option<bool>,
    #[serde(default)]
    active_layout_id: Option<String>,
    #[serde(default)]
    saved_layouts: Vec<TaskDashboardSavedLayout>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct TaskDashboardSavedLayout {
    id: String,
    label: String,
    #[serde(default)]
    sections: Vec<String>,
    #[serde(default)]
    immutable: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct TaskUserPreferences {
    column_ids: Vec<String>,
    density: String,
    selected_view: String,
    sort: String,
    filters: TaskCommandFilters,
    inspector_width_px: u16,
    custom_views: Vec<TaskSavedView>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
struct TaskCommandFilters {
    query: String,
    owner: String,
    status: String,
    priority: String,
    queue: String,
    due: String,
    task_type: String,
    source: String,
    related_type: String,
    related: String,
    team: String,
    customer: String,
    carrier: String,
    blocker: String,
    watcher: String,
    created: String,
    created_from: String,
    created_to: String,
    export_format: String,
    sla: String,
    escalation: String,
    sort: String,
    limit: String,
    cursor: String,
    selected_id: String,
    inspector: String,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct TaskCommandPermissions {
    can_filter: bool,
    can_use_owner_filter: bool,
    can_export: bool,
    can_create: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct TaskCreateCommandPayload {
    title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    entity_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    task_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    priority: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    queue: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    source_record_kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    source_record_id: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskFilterChip {
    id: &'static str,
    label: &'static str,
    value: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskInspectorSection {
    title: String,
    items: Vec<(String, String)>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskActionButton {
    id: &'static str,
    label: &'static str,
    route: String,
    enabled: bool,
    disabled_reason: Option<String>,
    mutation: bool,
    requires_idempotency_key: bool,
    audit: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskBulkAction {
    id: &'static str,
    label: &'static str,
    route: String,
    enabled: bool,
    disabled_reason: Option<String>,
    mutation: bool,
    requires_idempotency_key: bool,
    audit: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskBulkOutcome {
    selected: usize,
    succeeded: usize,
    failed: usize,
    skipped: usize,
    failures: Vec<TaskBulkFailure>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskBulkFailure {
    task_id: String,
    reason: String,
    route: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskOptimisticUpdate {
    task_id: String,
    route: String,
    status: Option<String>,
    owner: Option<String>,
    priority: Option<String>,
    due_label: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskOptimisticSnapshot {
    rows: Vec<TaskTableRow>,
    selected_id: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskOptimisticState {
    rows: Vec<TaskTableRow>,
    selected_id: String,
    message: String,
    route: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskMutationDraft {
    route: String,
    task_id: String,
    field: String,
    value: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskMutationFeedback {
    kind: &'static str,
    message: &'static str,
    detail: String,
    route: String,
    draft: Option<TaskMutationDraft>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskStaleWriteConflict {
    task_id: String,
    expected_updated_at: Option<String>,
    current_updated_at: String,
    refresh_route: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskRefreshState {
    rows: Vec<TaskTableRow>,
    selected_id: String,
    inspector_open: bool,
    table_stale: bool,
    inspector_stale: bool,
    message: String,
    route: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskCommentRecord {
    id: String,
    author: String,
    created_at: String,
    body: String,
    sensitive: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskActivityRecord {
    id: String,
    event_kind: String,
    timestamp: String,
    actor: String,
    source: String,
    detail: String,
    sensitive: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskLinkedRecord {
    id: String,
    link_kind: String,
    label: String,
    route_target: String,
    body: String,
    sensitive: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskAssignmentRecord {
    id: String,
    field: String,
    from_value: String,
    to_value: String,
    actor: String,
    timestamp: String,
    reason: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskEscalationRecord {
    owner: String,
    escalated_at: String,
    reason: String,
    sensitive: bool,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct TaskDetail {
    id: String,
    entity_type: String,
    entity_id: Option<String>,
    title: String,
    status: String,
    task_type: String,
    assigned_user_id: Option<String>,
    due_at: Option<String>,
    created_at: String,
    updated_at: String,
}

#[component]
pub fn TasksPage() -> impl IntoView {
    let navigate = use_navigate();
    let query_map = use_query_map();
    let rows = create_rw_signal(Vec::<TaskTableRow>::new());
    let loading = create_rw_signal(true);
    let loading_trigger = create_rw_signal(TaskLoadTrigger::Route);
    let bulk_loading = create_rw_signal(None::<String>);
    let error = create_rw_signal(None::<TaskErrorState>);
    let refresh_stale = create_rw_signal(false);
    let inspector_stale = create_rw_signal(false);
    let next_cursor = create_rw_signal(None::<String>);
    let refresh_token = create_rw_signal(0_u64);
    let navigation_token = create_rw_signal(0_u64);
    let permissions = create_rw_signal(Vec::<String>::new());
    let service_level_widgets = create_rw_signal(Vec::<TaskServiceLevelWidgetContract>::new());
    let data_quality_dashboard = create_rw_signal(None::<TaskDataQualityDashboardContract>);
    let automation_kill_switch = create_rw_signal(None::<TaskAutomationKillSwitchContract>);
    let bulk_review = create_rw_signal(None::<TaskBulkReviewState>);
    let mutation_feedback = create_rw_signal(None::<TaskMutationFeedback>);
    let command_filters = create_rw_signal(task_filters_with_stored_sort(
        &query_map.get_untracked().to_query_string(),
        None,
    ));
    let user_email = create_rw_signal(None::<String>);
    let selected_view = create_rw_signal(read_selected_task_view(None));
    let selected_task_id = create_rw_signal(task_selected_id_option(
        &command_filters.get_untracked().selected_id,
    ));
    let custom_views = create_rw_signal(read_custom_task_saved_views(None));
    let custom_view_name = create_rw_signal(String::new());
    let task_preferences = create_rw_signal(task_local_user_preferences(None));
    let task_density = create_rw_signal(DEFAULT_TASK_DENSITY.to_string());
    let preferred_task_columns = create_rw_signal(default_task_column_ids());
    let task_inspector_width = create_rw_signal(DEFAULT_TASK_INSPECTOR_WIDTH_PX);
    let task_preferences_ready = create_rw_signal(false);
    let auth_navigate = navigate.clone();
    let data_navigate = navigate.clone();
    let navigate_for_keyboard = navigate.clone();

    let create_task_from_command_bar = move || {
        if !tasks_command_permissions(&permissions.get_untracked()).can_create {
            mutation_feedback.set(Some(TaskMutationFeedback {
                kind: "error",
                message: "Task not created",
                detail: "New Task requires permission".to_string(),
                route: format!("POST {TASK_QUICK_CREATE_ROUTE}"),
                draft: None,
            }));
            return;
        }

        mutation_feedback.set(Some(TaskMutationFeedback {
            kind: "pending",
            message: "Creating task",
            detail: "Posting New task to the task quick-create route".to_string(),
            route: format!("POST {TASK_QUICK_CREATE_ROUTE}"),
            draft: None,
        }));

        let filters = command_filters.get_untracked();
        spawn_local(async move {
            let payload = task_create_command_payload(&filters);
            let request = Request::post(TASK_QUICK_CREATE_ROUTE)
                .header(TASK_CSRF_HEADER, TASK_CSRF_TOKEN)
                .header(
                    TASK_IDEMPOTENCY_HEADER,
                    &task_create_command_idempotency_key(),
                )
                .json(&payload);

            let result = match request {
                Ok(request) => request.send().await,
                Err(_) => {
                    let _ = mutation_feedback.try_set(Some(TaskMutationFeedback {
                        kind: "error",
                        message: "Task not created",
                        detail: "The create request could not be prepared".to_string(),
                        route: format!("POST {TASK_QUICK_CREATE_ROUTE}"),
                        draft: None,
                    }));
                    return;
                }
            };

            match result {
                Ok(response) if response.ok() => {
                    let _ = mutation_feedback.try_set(Some(TaskMutationFeedback {
                        kind: "success",
                        message: "Task created",
                        detail: "New task was created and the task list is refreshing".to_string(),
                        route: format!("POST {TASK_QUICK_CREATE_ROUTE}"),
                        draft: None,
                    }));
                    let _ = refresh_token.try_update(|token| *token += 1);
                }
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    let _ = mutation_feedback.try_set(Some(TaskMutationFeedback {
                        kind: "error",
                        message: "Task not created",
                        detail: "New Task requires permission".to_string(),
                        route: format!("POST {TASK_QUICK_CREATE_ROUTE}"),
                        draft: None,
                    }));
                }
                _ => {
                    let _ = mutation_feedback.try_set(Some(TaskMutationFeedback {
                        kind: "error",
                        message: "Task not created",
                        detail: "The create task action failed".to_string(),
                        route: format!("POST {TASK_QUICK_CREATE_ROUTE}"),
                        draft: None,
                    }));
                }
            }
        });
    };

    create_effect(move |_| {
        spawn_local(async move {
            if let Ok(response) = Request::get(TASK_SESSION_ROUTE).send().await {
                if response.ok() {
                    if let Ok(session) = response.json::<TaskSessionResponse>().await {
                        if let Some(user) = session.user {
                            let email = Some(user.email);
                            let fallback_preferences =
                                task_local_user_preferences(email.as_deref());
                            let remote_preferences =
                                match Request::get(TASK_PREFERENCES_ROUTE).send().await {
                                    Ok(response) if response.ok() => response
                                        .json::<TaskPreferencesEnvelope>()
                                        .await
                                        .ok()
                                        .map(|envelope| envelope.preferences),
                                    _ => None,
                                };
                            let restored_preferences = remote_preferences
                                .map(|preferences| {
                                    task_preferences_from_dashboard(
                                        preferences,
                                        &fallback_preferences,
                                    )
                                })
                                .unwrap_or(fallback_preferences);
                            permissions.set(user.permissions);
                            let query = query_map.get_untracked().to_query_string();
                            command_filters
                                .set(task_filters_with_preferences(&query, &restored_preferences));
                            selected_view.set(restored_preferences.selected_view.clone());
                            custom_views.set(restored_preferences.custom_views.clone());
                            task_density.set(restored_preferences.density.clone());
                            preferred_task_columns.set(restored_preferences.column_ids.clone());
                            task_inspector_width.set(restored_preferences.inspector_width_px);
                            task_preferences.set(restored_preferences);
                            user_email.set(email);
                            task_preferences_ready.set(true);
                        }
                    }
                }
            }
        });
    });

    create_effect(move |_| {
        let filters = task_filters_with_stored_sort(
            &query_map.get().to_query_string(),
            user_email.get_untracked().as_deref(),
        );
        if command_filters.get_untracked() != filters {
            selected_task_id.set(task_selected_id_option(&filters.selected_id));
            command_filters.set(filters);
        }
    });

    create_effect(move |_| {
        if !task_preferences_ready.get() {
            return;
        }

        let preferences = TaskUserPreferences {
            column_ids: preferred_task_columns.get(),
            density: task_density.get(),
            selected_view: selected_view.get(),
            sort: command_filters.get().sort,
            filters: command_filters.get(),
            inspector_width_px: task_inspector_width.get(),
            custom_views: custom_views.get(),
        };
        task_preferences.set(preferences.clone());
        persist_task_user_preferences(user_email.get_untracked().as_deref(), &preferences);
    });

    create_effect(move |_| {
        if !tasks_command_permissions(&permissions.get()).can_filter {
            service_level_widgets.set(Vec::new());
            data_quality_dashboard.set(None);
            automation_kill_switch.set(None);
            return;
        }

        spawn_local(async move {
            match Request::get(TASK_SERVICE_LEVEL_WIDGETS_ROUTE).send().await {
                Ok(response) if response.ok() => {
                    if let Ok(envelope) = response.json::<TaskServiceLevelWidgetEnvelope>().await {
                        service_level_widgets.set(envelope.widgets);
                    }
                }
                _ => service_level_widgets.set(Vec::new()),
            }
        });

        spawn_local(async move {
            match Request::get(TASK_DATA_QUALITY_ROUTE).send().await {
                Ok(response) if response.ok() => {
                    if let Ok(envelope) = response.json::<TaskDataQualityDashboardContract>().await
                    {
                        data_quality_dashboard.set(Some(envelope));
                    }
                }
                _ => data_quality_dashboard.set(None),
            }
        });

        spawn_local(async move {
            match Request::get(TASK_AUTOMATION_KILL_SWITCH_ROUTE).send().await {
                Ok(response) if response.ok() => {
                    if let Ok(envelope) = response.json::<TaskAutomationKillSwitchContract>().await
                    {
                        automation_kill_switch.set(Some(envelope));
                    }
                }
                _ => automation_kill_switch.set(None),
            }
        });
    });

    create_effect(move |_| {
        refresh_token.get();
        let filters = command_filters.get();
        loading.set(true);
        error.set(None);
        let auth_navigate = auth_navigate.clone();
        let data_navigate = data_navigate.clone();

        spawn_local(async move {
            let selected = selected_view.get_untracked();
            let custom = custom_views.get_untracked();
            if !should_request_tasks(&filters, &selected) {
                rows.set(Vec::new());
                selected_task_id.set(None);
                loading.set(false);
                loading_trigger.set(TaskLoadTrigger::Route);
                return;
            }
            let route = task_table_route_for_view_and_filters(
                &task_saved_view_by_id(&custom, &selected),
                &filters,
            );
            match Request::get(&route).send().await {
                Ok(response) if response.ok() => match response.json::<TaskListContract>().await {
                    Ok(contract) => {
                        next_cursor.set(contract.next_cursor.clone());
                        let next_rows = task_rows_from_response(contract);
                        let mut next_filters = filters.clone();
                        clear_missing_task_selection(&mut next_filters, &next_rows);
                        selected_task_id.set(task_selected_id_option(&next_filters.selected_id));
                        if next_filters.selected_id != filters.selected_id {
                            command_filters.set(next_filters.clone());
                            data_navigate(&tasks_search_url(&next_filters), Default::default());
                        }
                        rows.set(next_rows);
                        refresh_stale.set(false);
                        inspector_stale.set(false);
                    }
                    Err(_) => {
                        if rows.get_untracked().is_empty() {
                            error.set(Some(task_backend_unavailable_error(
                                false, &filters, &route,
                            )));
                        } else {
                            error.set(Some(task_partial_failure_error(&filters, &route)));
                            refresh_stale.set(true);
                            inspector_stale.set(task_inspector_is_open(&filters));
                        }
                    }
                },
                Ok(response) => {
                    let status = response.status();
                    if status == 401 {
                        auth_navigate("/login", Default::default());
                    } else {
                        let has_rows = !rows.get_untracked().is_empty();
                        error.set(Some(task_http_error_state(
                            status, has_rows, &filters, &route,
                        )));
                        if has_rows {
                            refresh_stale.set(true);
                            inspector_stale.set(task_inspector_is_open(&filters));
                        }
                    }
                }
                Err(_) => {
                    if rows.get_untracked().is_empty() {
                        error.set(Some(task_offline_error(false, &filters, &route)));
                    } else {
                        error.set(Some(task_offline_error(true, &filters, &route)));
                        refresh_stale.set(true);
                        inspector_stale.set(task_inspector_is_open(&filters));
                    }
                }
            }

            loading.set(false);
            loading_trigger.set(TaskLoadTrigger::Route);
        });
    });

    let schedule_task_navigation: Rc<dyn Fn(TaskCommandFilters)> = {
        let navigate = navigate.clone();
        Rc::new(move |filters: TaskCommandFilters| {
            navigation_token.update(|token| *token += 1);
            let request_token = navigation_token.get_untracked();
            let url = tasks_search_url(&filters);
            let navigate = navigate.clone();
            Timeout::new(350, move || {
                if navigation_token.get_untracked() == request_token {
                    navigate(&url, Default::default());
                }
            })
            .forget();
        })
    };
    let schedule_search_navigation = schedule_task_navigation.clone();
    let schedule_owner_navigation = schedule_task_navigation.clone();
    let schedule_related_navigation = schedule_task_navigation.clone();

    view! {
        <section
            id="tasks-main"
            class="feature-page enterprise-route-shell phase5-route-aligned phase5-tasks-route tasks-page tasks-visual-contract"
            tabindex="0"
            on:keydown=move |event| {
                let editing = event_target_is_editable(&event);
                let key = event.key();
                if !should_handle_task_shortcut(&key, editing) {
                    return;
                }

                match key.as_str() {
                    "ArrowDown" | "ArrowUp" => {
                        event.prevent_default();
                        let delta = if key == "ArrowDown" { 1 } else { -1 };
                        if let Some(next_id) = move_task_selection(
                            &rows.get_untracked(),
                            selected_task_id.get_untracked().as_deref().unwrap_or_default(),
                            delta,
                        ) {
                            let mut next = command_filters.get_untracked();
                            next.selected_id = next_id.clone();
                            selected_task_id.set(Some(next_id));
                            command_filters.set(next.clone());
                            navigate_for_keyboard(&tasks_search_url(&next), Default::default());
                        }
                    }
                    "Enter" => {
                        event.prevent_default();
                        let mut next = command_filters.get_untracked();
                        if next.selected_id.trim().is_empty() {
                            if let Some(next_id) = selected_task_id
                                .get_untracked()
                                .or_else(|| rows.get_untracked().first().map(|row| row.id.clone()))
                            {
                                next.selected_id = next_id.clone();
                                selected_task_id.set(Some(next_id));
                            }
                        }
                        if !next.selected_id.trim().is_empty() {
                            open_task_inspector(&mut next);
                            command_filters.set(next.clone());
                            navigate_for_keyboard(&tasks_search_url(&next), Default::default());
                        }
                    }
                    "Escape" => {
                        let mut next = command_filters.get_untracked();
                        if task_inspector_is_open(&next) {
                            close_task_inspector(&mut next);
                            command_filters.set(next.clone());
                            navigate_for_keyboard(&tasks_search_url(&next), Default::default());
                        }
                    }
                    _ => {}
                }
            }
        >
            <a class="tasks-skip-link" href="#tasks-table-region">"Skip to task table"</a>
            <p class="sr-only" aria-live="polite" aria-atomic="true">
                {move || task_accessibility_status_message(
                    loading.get(),
                    error.get().as_ref(),
                    rows.get().len(),
                    selected_task_id.get().as_deref(),
                    task_inspector_is_open(&command_filters.get()),
                )}
            </p>
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>"Tasks"</h1>
                </div>
            </header>

            <section class="work-area tasks-work-area">
                <nav class="tasks-saved-views" aria-label="Task saved views">
                    {move || all_task_saved_views(&custom_views.get()).into_iter().map(|view| {
                        let view_id = view.id.clone();
                        let active_id = view.id.clone();
                        let label = view.label.clone();
                        view! {
                            <button
                                type="button"
                                class:active=move || selected_view.get() == active_id
                                on:click=move |_| {
                                    selected_view.set(view_id.clone());
                                    write_selected_task_view(user_email.get_untracked().as_deref(), &view_id);
                                    refresh_token.update(|token| *token += 1);
                                }
                            >
                                {label}
                            </button>
                        }
                    }).collect_view()}
                    <form
                        class="tasks-save-view"
                        on:submit=move |event| {
                            event.prevent_default();
                            let selected = selected_view.get_untracked();
                            let existing_views = custom_views.get_untracked();
                            let selected_backend_view =
                                task_saved_view_by_id(&existing_views, &selected).backend_view;
                            if let Some(view) = build_custom_task_saved_view(
                                &custom_view_name.get_untracked(),
                                &selected_backend_view,
                            ) {
                                custom_views.update(|views| upsert_custom_task_saved_view(views, view));
                                write_custom_task_saved_views(
                                    user_email.get_untracked().as_deref(),
                                    &custom_views.get_untracked(),
                                );
                                custom_view_name.set(String::new());
                            }
                        }
                    >
                        <input
                            type="text"
                            aria-label="Saved view name"
                            placeholder="Save current view"
                            prop:value=move || custom_view_name.get()
                            on:input=move |event| custom_view_name.set(event_target_value(&event))
                        />
                        <button type="submit">"Save"</button>
                    </form>
                    <div class="tasks-preference-tools" aria-label="Task preferences">
                        <select
                            class="tasks-density-toggle"
                            aria-label="Task density"
                            prop:value=move || task_density.get()
                            on:change=move |event| {
                                task_density.set(normalize_task_density(&event_target_value(&event)));
                            }
                        >
                            <option value="dense">"Dense"</option>
                            <option value="comfortable">"Comfort"</option>
                        </select>
                        <details class="tasks-column-menu">
                            <summary>"Columns"</summary>
                            <div>
                                {TASK_TABLE_COLUMNS.iter().map(|column| {
                                    let column_id = column.id.to_string();
                                    let active_column_id = column.id.to_string();
                                    let pressed_column_id = column.id.to_string();
                                    let label = column.label;
                                    view! {
                                        <button
                                            type="button"
                                            class:active-column=move || preferred_task_columns.get().contains(&active_column_id)
                                            aria-pressed=move || preferred_task_columns.get().contains(&pressed_column_id).to_string()
                                            on:click=move |_| {
                                                preferred_task_columns.update(|columns| {
                                                    toggle_task_preference_column(columns, &column_id);
                                                });
                                            }
                                        >
                                            {label}
                                        </button>
                                    }
                                }).collect_view()}
                            </div>
                        </details>
                        <button
                            type="button"
                            class="tasks-preferences-reset"
                            aria-label="Reset task preferences"
                            on:click=move |_| {
                                let defaults = task_reset_user_preferences();
                                selected_view.set(defaults.selected_view.clone());
                                custom_views.set(defaults.custom_views.clone());
                                task_density.set(defaults.density.clone());
                                preferred_task_columns.set(defaults.column_ids.clone());
                                task_inspector_width.set(defaults.inspector_width_px);
                                command_filters.set(defaults.filters.clone());
                                selected_task_id.set(None);
                                persist_task_user_preferences(user_email.get_untracked().as_deref(), &defaults);
                            }
                        >
                            "Reset"
                        </button>
                    </div>
                </nav>
                {move || {
                    let widgets = task_service_level_widgets_visible(
                        &service_level_widgets.get(),
                        &permissions.get(),
                    );
                    if widgets.is_empty() {
                        view! {}.into_view()
                    } else {
                        view! {
                            <div class="tasks-service-level-widgets" aria-label="Task service-level widgets">
                                {widgets.into_iter().map(|widget| {
                                    let href = task_service_level_widget_href(&widget);
                                    let class_name = format!(
                                        "tasks-service-level-widget tasks-widget-{}",
                                        task_widget_severity_class(&widget.severity),
                                    );
                                    let title = format!("GET /api/tasks/service-level-widgets -> {}", href);
                                    view! {
                                        <a
                                            class=class_name
                                            href=href
                                            data-widget-id=widget.id
                                            data-route="GET /api/tasks/service-level-widgets"
                                            title=title
                                        >
                                            <span>{widget.label}</span>
                                            <strong>{widget.count}</strong>
                                        </a>
                                    }
                                }).collect_view()}
                            </div>
                        }.into_view()
                    }
                }}
                {move || {
                    match data_quality_dashboard.get() {
                        Some(dashboard) if dashboard.issue_count > 0 => {
                            let summary = task_data_quality_summary(&dashboard);
                            let top_issues = task_data_quality_top_issues(&dashboard);
                            view! {
                                <section
                                    class="tasks-data-quality-dashboard"
                                    aria-label="Tasks data quality dashboard"
                                    data-route=dashboard.route.clone()
                                    data-audit=dashboard.audit_operation.clone()
                                    data-bulk-review=dashboard.bulk_review_route.clone()
                                >
                                    <header>
                                        <span>{summary}</span>
                                        <a href="/tasks?view=data_quality">"Review"</a>
                                    </header>
                                    <div>
                                        {top_issues.into_iter().map(|issue| {
                                            let class_name = format!(
                                                "tasks-data-quality-issue tasks-quality-{}",
                                                task_data_quality_severity_class(&issue.severity),
                                            );
                                            view! {
                                                <a
                                                    class=class_name
                                                    href=issue.route_target.clone()
                                                    data-rule=issue.rule_code.clone()
                                                    data-remediation=issue.remediation_action.clone()
                                                    data-remediation-route=issue.remediation_route.clone()
                                                    data-bulk-action=issue.bulk_review_action.clone()
                                                    data-suppression=issue.false_positive_suppression_key.clone()
                                                    data-audit-reference=issue.audit_reference.clone()
                                                >
                                                    <span>{task_data_quality_rule_label(&issue.rule_code)}</span>
                                                    <strong>{issue.severity}</strong>
                                                </a>
                                            }
                                        }).collect_view()}
                                    </div>
                                </section>
                            }.into_view()
                        }
                        _ => view! {}.into_view(),
                    }
                }}
                {move || {
                    match automation_kill_switch.get() {
                        Some(contract) if !contract.paused.is_empty() => {
                            let summary = task_automation_kill_switch_summary(&contract);
                            view! {
                                <section
                                    class="tasks-automation-kill-switch"
                                    aria-label="Tasks automation paused"
                                    data-route=contract.route.clone()
                                    data-update-route=contract.update_route.clone()
                                    data-audit=contract.audit_operation.clone()
                                    data-redaction=contract.redaction_state.clone()
                                >
                                    <header>
                                        <span>{summary}</span>
                                        <small>{task_manual_task_continuity_label(contract.manual_task_continuity)}</small>
                                    </header>
                                    <div>
                                        {contract.paused.into_iter().map(|status| {
                                            let automation = status.automation.clone();
                                            let label = task_automation_label(&automation);
                                            let scope = status.paused_by_scope.unwrap_or_default();
                                            let title = status
                                                .reason
                                                .unwrap_or_else(|| "Automation paused".to_string());
                                            view! {
                                                <span
                                                    class="tasks-automation-pause-chip"
                                                    data-automation=automation
                                                    data-scope=scope
                                                    title=title
                                                >
                                                    {label}
                                                </span>
                                            }
                                        }).collect_view()}
                                    </div>
                                </section>
                            }.into_view()
                        }
                        _ => view! {}.into_view(),
                    }
                }}
                <div class="tasks-command-bar" aria-label="Tasks command bar">
                    <div class="tasks-command-filters">
                        <input
                            type="search"
                            aria-label="Task search"
                            placeholder="Search tasks"
                            disabled=move || !tasks_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().query
                            on:input={
                                let schedule_search_navigation = schedule_search_navigation.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.query = event_target_value(&event);
                                    reset_task_cursor(&mut next);
                                    command_filters.set(next.clone());
                                    schedule_search_navigation(next);
                                }
                            }
                        />
                        <input
                            type="search"
                            aria-label="Assignee"
                            placeholder="Assignee"
                            disabled=move || !tasks_command_permissions(&permissions.get()).can_use_owner_filter
                            prop:value=move || command_filters.get().owner
                            on:input={
                                let schedule_owner_navigation = schedule_owner_navigation.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.owner = event_target_value(&event);
                                    reset_task_cursor(&mut next);
                                    command_filters.set(next.clone());
                                    schedule_owner_navigation(next);
                                }
                            }
                        />
                        <select
                            aria-label="Status"
                            disabled=move || !tasks_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().status
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.status = event_target_value(&event);
                                    reset_task_cursor(&mut next);
                                    command_filters.set(next.clone());
                                    navigate(&tasks_search_url(&next), Default::default());
                                }
                            }
                        >
                            <option value="">"Status"</option>
                            <option value="open">"Open"</option>
                            <option value="pending">"Pending"</option>
                            <option value="in_progress">"In Progress"</option>
                            <option value="blocked">"Blocked"</option>
                        </select>
                        <select
                            aria-label="Priority"
                            disabled=move || !tasks_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().priority
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.priority = event_target_value(&event);
                                    reset_task_cursor(&mut next);
                                    command_filters.set(next.clone());
                                    navigate(&tasks_search_url(&next), Default::default());
                                }
                            }
                        >
                            <option value="">"Priority"</option>
                            <option value="critical">"Critical"</option>
                            <option value="high">"High"</option>
                            <option value="normal">"Normal"</option>
                            <option value="low">"Low"</option>
                        </select>
                        <select
                            aria-label="Due date"
                            disabled=move || !tasks_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().due
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.due = event_target_value(&event);
                                    reset_task_cursor(&mut next);
                                    command_filters.set(next.clone());
                                    navigate(&tasks_search_url(&next), Default::default());
                                }
                            }
                        >
                            <option value="">"Due"</option>
                            <option value="overdue">"Overdue"</option>
                            <option value="due_soon">"Due Soon"</option>
                            <option value="today">"Today"</option>
                            <option value="tomorrow">"Tomorrow"</option>
                            <option value="this_week">"This Week"</option>
                            <option value="no_due_date">"No Due"</option>
                        </select>
                        <select
                            aria-label="Task sort"
                            disabled=move || !tasks_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().sort
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.sort = event_target_value(&event);
                                    reset_task_cursor(&mut next);
                                    command_filters.set(next.clone());
                                    write_task_sort(user_email.get_untracked().as_deref(), &next.sort);
                                    navigate(&tasks_search_url(&next), Default::default());
                                }
                            }
                        >
                            <option value="">"Sort"</option>
                            <option value="priority_desc">"Priority Desc"</option>
                            <option value="priority_asc">"Priority Asc"</option>
                            <option value="due_asc">"Due Asc"</option>
                            <option value="due_desc">"Due Desc"</option>
                            <option value="status_asc">"Status Asc"</option>
                            <option value="status_desc">"Status Desc"</option>
                            <option value="owner_asc">"Owner Asc"</option>
                            <option value="owner_desc">"Owner Desc"</option>
                            <option value="queue_asc">"Queue Asc"</option>
                            <option value="queue_desc">"Queue Desc"</option>
                            <option value="related_asc">"Related Asc"</option>
                            <option value="related_desc">"Related Desc"</option>
                            <option value="source_asc">"Source Asc"</option>
                            <option value="source_desc">"Source Desc"</option>
                            <option value="updated_desc">"Updated Desc"</option>
                            <option value="updated_asc">"Updated Asc"</option>
                            <option value="sla_desc">"SLA Desc"</option>
                            <option value="sla_asc">"SLA Asc"</option>
                        </select>
                        <select
                            aria-label="Task type"
                            disabled=move || !tasks_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().task_type
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.task_type = event_target_value(&event);
                                    reset_task_cursor(&mut next);
                                    command_filters.set(next.clone());
                                    navigate(&tasks_search_url(&next), Default::default());
                                }
                            }
                        >
                            <option value="">"Type"</option>
                            <option value="load">"Load"</option>
                            <option value="exception">"Exception"</option>
                            <option value="document">"Document"</option>
                            <option value="accounting">"Accounting"</option>
                        </select>
                        <input
                            type="search"
                            aria-label="Related entity"
                            placeholder="Related"
                            disabled=move || !tasks_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().related
                            on:input={
                                let schedule_related_navigation = schedule_related_navigation.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.related = event_target_value(&event);
                                    reset_task_cursor(&mut next);
                                    command_filters.set(next.clone());
                                    schedule_related_navigation(next);
                                }
                            }
                        />
                    </div>
                    <div class="tasks-command-actions">
                        <button
                            type="button"
                            disabled=move || loading.get()
                            aria-label="Refresh task table"
                            on:click=move |_| {
                                loading_trigger.set(TaskLoadTrigger::Refresh);
                                refresh_token.update(|token| *token += 1);
                            }
                        >
                            {move || if loading.get() && loading_trigger.get() == TaskLoadTrigger::Refresh { "Refreshing" } else { "Refresh" }}
                        </button>
                        <a
                            href=move || tasks_export_url(&command_filters.get())
                            class:disabled-action=move || !tasks_command_permissions(&permissions.get()).can_export || rows.get().is_empty()
                            aria-disabled=move || (!tasks_command_permissions(&permissions.get()).can_export || rows.get().is_empty()).to_string()
                            aria-label="Export tasks"
                            title=move || {
                                if !tasks_command_permissions(&permissions.get()).can_export {
                                    "Export requires permission"
                                } else if rows.get().is_empty() {
                                    "No task rows to export"
                                } else {
                                    "Export"
                                }
                            }
                        >
                            "Export"
                        </a>
                        <button
                            type="button"
                            data-route="POST /api/dashboard/bulk"
                            class:tasks-bulk-loading=move || bulk_loading.get().as_deref() == Some("assign")
                            disabled=move || {
                                let selected = task_bulk_selected_ids(selected_task_id.get());
                                bulk_loading.get().is_some() || task_bulk_actions(&selected, &permissions.get())
                                    .into_iter()
                                    .find(|action| action.id == "assign")
                                    .and_then(|action| action.disabled_reason)
                                    .is_some()
                            }
                            aria-label=move || task_bulk_loading_state("assign", &task_bulk_selected_ids(selected_task_id.get()))
                                .map(|state| state.aria_label)
                                .unwrap_or("Bulk assign tasks")
                            on:click=move |_| {
                                let selected = task_bulk_selected_ids(selected_task_id.get_untracked());
                                if task_bulk_loading_state("assign", &selected).is_some() {
                                    start_task_bulk_review(bulk_review, "assign", selected);
                                }
                            }
                            title=move || {
                                let selected = task_bulk_selected_ids(selected_task_id.get());
                                task_bulk_actions(&selected, &permissions.get())
                                    .into_iter()
                                    .find(|action| action.id == "assign")
                                    .and_then(|action| action.disabled_reason)
                                    .unwrap_or_else(|| "POST /api/dashboard/bulk".to_string())
                            }
                        >
                            {move || if bulk_loading.get().as_deref() == Some("assign") { "Applying" } else { "Bulk assign" }}
                        </button>
                        <button
                            type="button"
                            data-route="POST /api/dashboard/bulk"
                            class:tasks-bulk-loading=move || bulk_loading.get().as_deref() == Some("status")
                            disabled=move || {
                                let selected = task_bulk_selected_ids(selected_task_id.get());
                                bulk_loading.get().is_some() || task_bulk_actions(&selected, &permissions.get())
                                    .into_iter()
                                    .find(|action| action.id == "status")
                                    .and_then(|action| action.disabled_reason)
                                    .is_some()
                            }
                            aria-label=move || task_bulk_loading_state("status", &task_bulk_selected_ids(selected_task_id.get()))
                                .map(|state| state.aria_label)
                                .unwrap_or("Bulk status tasks")
                            on:click=move |_| {
                                let selected = task_bulk_selected_ids(selected_task_id.get_untracked());
                                if task_bulk_loading_state("status", &selected).is_some() {
                                    start_task_bulk_review(bulk_review, "status", selected);
                                }
                            }
                            title=move || {
                                let selected = task_bulk_selected_ids(selected_task_id.get());
                                task_bulk_actions(&selected, &permissions.get())
                                    .into_iter()
                                    .find(|action| action.id == "status")
                                    .and_then(|action| action.disabled_reason)
                                    .unwrap_or_else(|| "POST /api/dashboard/bulk".to_string())
                            }
                        >
                            {move || if bulk_loading.get().as_deref() == Some("status") { "Applying" } else { "Bulk status" }}
                        </button>
                        <button
                            type="button"
                            data-route="PATCH /api/tasks/bulk/priority"
                            class:tasks-bulk-loading=move || bulk_loading.get().as_deref() == Some("priority")
                            disabled=move || {
                                let selected = task_bulk_selected_ids(selected_task_id.get());
                                bulk_loading.get().is_some() || task_bulk_actions(&selected, &permissions.get())
                                    .into_iter()
                                    .find(|action| action.id == "priority")
                                    .and_then(|action| action.disabled_reason)
                                    .is_some()
                            }
                            aria-label=move || task_bulk_loading_state("priority", &task_bulk_selected_ids(selected_task_id.get()))
                                .map(|state| state.aria_label)
                                .unwrap_or("Bulk priority tasks")
                            on:click=move |_| {
                                let selected = task_bulk_selected_ids(selected_task_id.get_untracked());
                                if task_bulk_loading_state("priority", &selected).is_some() {
                                    start_task_bulk_review(bulk_review, "priority", selected);
                                }
                            }
                            title=move || {
                                let selected = task_bulk_selected_ids(selected_task_id.get());
                                task_bulk_actions(&selected, &permissions.get())
                                    .into_iter()
                                    .find(|action| action.id == "priority")
                                    .and_then(|action| action.disabled_reason)
                                    .unwrap_or_else(|| "PATCH /api/tasks/bulk/priority".to_string())
                            }
                        >
                            {move || if bulk_loading.get().as_deref() == Some("priority") { "Applying" } else { "Bulk priority" }}
                        </button>
                        <a
                            href=move || {
                                let selected = task_bulk_selected_ids(selected_task_id.get());
                                task_bulk_export_route(&selected).trim_start_matches("GET ").to_string()
                            }
                            aria-label="Bulk export selected tasks"
                            class:disabled-action=move || {
                                let selected = task_bulk_selected_ids(selected_task_id.get());
                                task_bulk_actions(&selected, &permissions.get())
                                    .into_iter()
                                    .find(|action| action.id == "export")
                                    .and_then(|action| action.disabled_reason)
                                    .is_some()
                            }
                            aria-disabled=move || {
                                let selected = task_bulk_selected_ids(selected_task_id.get());
                                task_bulk_actions(&selected, &permissions.get())
                                    .into_iter()
                                    .find(|action| action.id == "export")
                                    .and_then(|action| action.disabled_reason)
                                    .is_some()
                                    .to_string()
                            }
                            title=move || {
                                let selected = task_bulk_selected_ids(selected_task_id.get());
                                task_bulk_actions(&selected, &permissions.get())
                                    .into_iter()
                                    .find(|action| action.id == "export")
                                    .and_then(|action| action.disabled_reason)
                                    .unwrap_or_else(|| task_bulk_export_route(&selected))
                            }
                        >
                            "Bulk export"
                        </a>
                        <button
                            type="button"
                            class="primary-action"
                            data-route=format!("POST {TASK_QUICK_CREATE_ROUTE}")
                            data-duplicate-route=move || task_duplicate_warning_route(&command_filters.get())
                            aria-label="Create task"
                            disabled=move || !tasks_command_permissions(&permissions.get()).can_create
                            on:click=move |_| create_task_from_command_bar()
                            title=move || {
                                if tasks_command_permissions(&permissions.get()).can_create {
                                    "POST /api/tasks"
                                } else {
                                    "New Task requires permission"
                                }
                            }
                        >
                            "New Task"
                        </button>
                    </div>
                </div>
                {move || {
                    mutation_feedback.get().map(|feedback| {
                        let items = task_mutation_feedback_items(&feedback);
                        let stale_class = if feedback.kind == "stale" {
                            " tasks-stale-conflict"
                        } else {
                            ""
                        };
                        let is_stale = feedback.kind == "stale";
                        view! {
                            <section class=format!("tasks-mutation-feedback tasks-mutation-{}{}", feedback.kind, stale_class) aria-live="polite" data-route=feedback.route.clone()>
                                <strong>{feedback.message}</strong>
                                <span>{feedback.detail.clone()}</span>
                                <div>
                                    {items.into_iter().map(|(label, value)| view! { <span>{format!("{label}: {value}")}</span> }).collect_view()}
                                    {if is_stale {
                                        view! {
                                            <>
                                                <button type="button" data-route=feedback.route.clone()>"Refresh"</button>
                                                <button type="button" data-route=feedback.draft.as_ref().map(|draft| draft.route.clone()).unwrap_or_default()>"Reapply"</button>
                                            </>
                                        }.into_view()
                                    } else {
                                        view! {}.into_view()
                                    }}
                                </div>
                            </section>
                        }.into_view()
                    }).unwrap_or_else(|| view! {}.into_view())
                }}
                {move || {
                    if let Some(state) = bulk_review.get() {
                        let action = state.action.clone();
                        let summary = task_bulk_review_summary(&state);
                        let warnings = task_bulk_review_warning_items(&state);
                        let confirm_disabled = state.loading || state.review.is_none();
                        let results_state = state.clone();
                        let confirm_state = state.clone();
                        view! {
                            <section class="tasks-bulk-review" aria-live="polite" data-route="POST /api/tasks/bulk/review">
                                <div>
                                    <strong>"Confirm bulk action"</strong>
                                    <span>{summary}</span>
                                </div>
                                <div class="tasks-bulk-review-warning">
                                    {warnings.into_iter().map(|warning| view! { <span>{warning}</span> }).collect_view()}
                                </div>
                                <div class="tasks-bulk-review-results">
                                    {move || results_state.review.clone().map(|review| {
                                        review.per_task.into_iter().take(4).map(|item| {
                                            let label = if item.eligible { "Ready" } else { "Blocked" };
                                            let reason = item.reason.unwrap_or_else(|| review.mutation_route.clone());
                                            view! { <span>{format!("{label}: {} - {reason}", item.task_id)}</span> }
                                        }).collect_view()
                                    }).unwrap_or_else(|| view! {}.into_view())}
                                </div>
                                <div class="tasks-bulk-review-actions">
                                    <button
                                        type="button"
                                        disabled=confirm_disabled
                                        on:click=move |_| {
                                            if task_bulk_review_requires_confirmation(&confirm_state) {
                                                start_task_bulk_loading(bulk_loading, &action);
                                                bulk_review.set(None);
                                            }
                                        }
                                    >
                                        "Confirm"
                                    </button>
                                    <button type="button" on:click=move |_| bulk_review.set(None)>"Cancel"</button>
                                </div>
                            </section>
                        }.into_view()
                    } else {
                        view! {}.into_view()
                    }
                }}
                <details class="tasks-advanced-filter-panel">
                    <summary>"Advanced filters"</summary>
                    <div class="tasks-advanced-filter-grid">
                        <input
                            type="search"
                            aria-label="Queue"
                            placeholder="Queue"
                            disabled=move || !tasks_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().queue
                            on:input={
                                let schedule_task_navigation = schedule_task_navigation.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.queue = event_target_value(&event);
                                    reset_task_cursor(&mut next);
                                    command_filters.set(next.clone());
                                    schedule_task_navigation(next);
                                }
                            }
                        />
                        <input
                            type="search"
                            aria-label="Source"
                            placeholder="Source"
                            disabled=move || !tasks_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().source
                            on:input={
                                let schedule_task_navigation = schedule_task_navigation.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.source = event_target_value(&event);
                                    reset_task_cursor(&mut next);
                                    command_filters.set(next.clone());
                                    schedule_task_navigation(next);
                                }
                            }
                        />
                        <input
                            type="search"
                            aria-label="Team"
                            placeholder="Team"
                            disabled=move || !tasks_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().team
                            on:input={
                                let schedule_task_navigation = schedule_task_navigation.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.team = event_target_value(&event);
                                    reset_task_cursor(&mut next);
                                    command_filters.set(next.clone());
                                    schedule_task_navigation(next);
                                }
                            }
                        />
                        <input
                            type="search"
                            aria-label="Customer"
                            placeholder="Customer"
                            disabled=move || !tasks_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().customer
                            on:input={
                                let schedule_task_navigation = schedule_task_navigation.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.customer = event_target_value(&event);
                                    reset_task_cursor(&mut next);
                                    command_filters.set(next.clone());
                                    schedule_task_navigation(next);
                                }
                            }
                        />
                        <input
                            type="search"
                            aria-label="Carrier"
                            placeholder="Carrier"
                            disabled=move || !tasks_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().carrier
                            on:input={
                                let schedule_task_navigation = schedule_task_navigation.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.carrier = event_target_value(&event);
                                    reset_task_cursor(&mut next);
                                    command_filters.set(next.clone());
                                    schedule_task_navigation(next);
                                }
                            }
                        />
                        <input
                            type="search"
                            aria-label="Watcher"
                            placeholder="Watcher"
                            disabled=move || !tasks_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().watcher
                            on:input={
                                let schedule_task_navigation = schedule_task_navigation.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.watcher = event_target_value(&event);
                                    reset_task_cursor(&mut next);
                                    command_filters.set(next.clone());
                                    schedule_task_navigation(next);
                                }
                            }
                        />
                        <select
                            aria-label="Blocker"
                            disabled=move || !tasks_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().blocker
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.blocker = event_target_value(&event);
                                    reset_task_cursor(&mut next);
                                    command_filters.set(next.clone());
                                    navigate(&tasks_search_url(&next), Default::default());
                                }
                            }
                        >
                            <option value="">"Blocker"</option>
                            <option value="blocked">"Blocked"</option>
                            <option value="unblocked">"Unblocked"</option>
                        </select>
                        <select
                            aria-label="Created"
                            disabled=move || !tasks_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().created
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.created = event_target_value(&event);
                                    reset_task_cursor(&mut next);
                                    command_filters.set(next.clone());
                                    navigate(&tasks_search_url(&next), Default::default());
                                }
                            }
                        >
                            <option value="">"Created"</option>
                            <option value="today">"Today"</option>
                            <option value="this_week">"This Week"</option>
                            <option value="last_7_days">"Last 7 Days"</option>
                            <option value="this_month">"This Month"</option>
                        </select>
                        <input
                            type="datetime-local"
                            aria-label="Created from"
                            disabled=move || !tasks_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().created_from
                            on:input={
                                let schedule_task_navigation = schedule_task_navigation.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.created_from = event_target_value(&event);
                                    reset_task_cursor(&mut next);
                                    command_filters.set(next.clone());
                                    schedule_task_navigation(next);
                                }
                            }
                        />
                        <input
                            type="datetime-local"
                            aria-label="Created to"
                            disabled=move || !tasks_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().created_to
                            on:input={
                                let schedule_task_navigation = schedule_task_navigation.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.created_to = event_target_value(&event);
                                    reset_task_cursor(&mut next);
                                    command_filters.set(next.clone());
                                    schedule_task_navigation(next);
                                }
                            }
                        />
                        <select
                            aria-label="Export format"
                            disabled=move || !tasks_command_permissions(&permissions.get()).can_export
                            prop:value=move || command_filters.get().export_format
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.export_format = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    navigate(&tasks_search_url(&next), Default::default());
                                }
                            }
                        >
                            <option value="">"CSV"</option>
                            <option value="csv">"CSV"</option>
                            <option value="excel">"Excel"</option>
                        </select>
                        <select
                            aria-label="Related type"
                            disabled=move || !tasks_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().related_type
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.related_type = event_target_value(&event);
                                    reset_task_cursor(&mut next);
                                    command_filters.set(next.clone());
                                    navigate(&tasks_search_url(&next), Default::default());
                                }
                            }
                        >
                            <option value="">"Rel Type"</option>
                            <option value="load">"Load"</option>
                            <option value="exception">"Exception"</option>
                            <option value="document">"Document"</option>
                            <option value="invoice">"Invoice"</option>
                            <option value="accounting">"Accounting"</option>
                        </select>
                        <select
                            aria-label="SLA state"
                            disabled=move || !tasks_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().sla
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.sla = event_target_value(&event);
                                    reset_task_cursor(&mut next);
                                    command_filters.set(next.clone());
                                    navigate(&tasks_search_url(&next), Default::default());
                                }
                            }
                        >
                            <option value="">"SLA"</option>
                            <option value="overdue">"Overdue"</option>
                            <option value="due_soon">"Due Soon"</option>
                            <option value="stale">"Stale"</option>
                            <option value="open">"Open"</option>
                        </select>
                        <select
                            aria-label="Escalation"
                            disabled=move || !tasks_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().escalation
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.escalation = event_target_value(&event);
                                    reset_task_cursor(&mut next);
                                    command_filters.set(next.clone());
                                    navigate(&tasks_search_url(&next), Default::default());
                                }
                            }
                        >
                            <option value="">"Escalation"</option>
                            <option value="escalated">"Escalated"</option>
                            <option value="normal">"Normal"</option>
                        </select>
                    </div>
                </details>
                {{
                let chip_navigate = navigate.clone();
                move || {
                    let chips = active_task_filter_chips(&command_filters.get(), &permissions.get());
                    if chips.is_empty() {
                        view! {}.into_view()
                    } else {
                        view! {
                            <div class="tasks-filter-chip-row" aria-label="Active task filters">
                                {chips.into_iter().map(|chip| {
                                    let id = chip.id;
                                    let label = chip.label;
                                    let value = chip.value;
                                    let navigate = chip_navigate.clone();
                                    view! {
                                        <button
                                            type="button"
                                            on:click=move |_| {
                                                let next = clear_task_filter(command_filters.get_untracked(), id);
                                                command_filters.set(next.clone());
                                                navigate(&tasks_search_url(&next), Default::default());
                                            }
                                        >
                                            <span>{label}</span>
                                            <strong>{value}</strong>
                                        </button>
                                    }
                                }).collect_view()}
                                <button
                                    type="button"
                                    aria-label="Clear task filters"
                                    on:click={
                                        let navigate = chip_navigate.clone();
                                        move |_| {
                                            let next = clear_task_filter(command_filters.get_untracked(), "all");
                                            command_filters.set(next.clone());
                                            navigate(&tasks_search_url(&next), Default::default());
                                        }
                                    }
                                >
                                    <span>"Clear"</span>
                                    <strong>"All"</strong>
                                </button>
                            </div>
                        }.into_view()
                    }
                }
                }}
                <div
                    class="tasks-workspace-grid"
                    style=move || format!("--tasks-inspector-width: {}px", task_inspector_width.get())
                >
                    <div class=move || if refresh_stale.get() { "tasks-table-panel tasks-table-stale" } else { "tasks-table-panel" }>
                        <div class="grid-header">
                            <div>
                                <p class="eyebrow">"Live queue"</p>
                                <h2>"Task Table"</h2>
                                <p class="tasks-queue-summary">
                                    {move || task_unassigned_queue_summary(&rows.get())}
                                </p>
                                <p class="tasks-alert-summary" aria-live="polite">
                                    {move || task_alert_summary(&rows.get())}
                                </p>
                            </div>
                        </div>

                        {move || {
                            if let Some(state) = error.get() {
                                view! {
                                    <div class="search-alert tasks-error-state" role="alert" data-kind=state.kind data-route=state.route>
                                        <strong>{state.label}</strong>
                                        <span>{state.message}</span>
                                        <button
                                            type="button"
                                            aria-label="Retry loading tasks"
                                            on:click=move |_| {
                                                loading_trigger.set(TaskLoadTrigger::Refresh);
                                                refresh_token.update(|token| *token += 1);
                                            }
                                        >
                                            {state.retry_label}
                                        </button>
                                    </div>
                                }.into_view()
                            } else {
                                view! {}.into_view()
                            }
                        }}

                        <div
                            id="tasks-table-region"
                            class=move || format!("tasks-table-scroll dense-tasks-table density-{}", task_density.get())
                            tabindex="0"
                            aria-label="Tasks table"
                            aria-describedby="tasks-table-description"
                        >
                            <table role="grid" aria-rowcount=move || (rows.get().len() + 1).to_string()>
                                <caption class="sr-only">"Tasks queue table"</caption>
                                <thead>
                                    <tr>
                                        {move || visible_task_table_columns_for_preferences(&permissions.get(), &preferred_task_columns.get()).into_iter().map(|column| {
                                            let style = format!("min-width: {}px", column.min_width_px);
                                            view! { <th scope="col" style=style>{column.label}</th> }
                                        }).collect_view()}
                                    </tr>
                                </thead>
                                <tbody>
                                    {{
                                    let select_navigate = navigate.clone();
                                    move || task_table_body(
                                        rows.get(),
                                        if loading.get() {
                                            Some(task_table_loading_state(
                                                &rows.get(),
                                                &command_filters.get(),
                                                refresh_stale.get(),
                                                loading_trigger.get(),
                                            ))
                                        } else {
                                            None
                                        },
                                        visible_task_table_columns_for_preferences(
                                            &permissions.get(),
                                            &preferred_task_columns.get(),
                                        ),
                                        task_empty_state(
                                            &rows.get(),
                                            &command_filters.get(),
                                            &selected_view.get(),
                                        ),
                                        selected_task_id.get(),
                                        {
                                            let navigate = select_navigate.clone();
                                            Rc::new(move |task_id: String| {
                                                let mut next = command_filters.get_untracked();
                                                next.selected_id = task_id.clone();
                                                selected_task_id.set(Some(task_id));
                                                command_filters.set(next.clone());
                                                navigate(&tasks_search_url(&next), Default::default());
                                            })
                                        },
                                        {
                                            let navigate = select_navigate.clone();
                                            Rc::new(move || {
                                                selected_view.set(DEFAULT_TASK_SAVED_VIEW_ID.to_string());
                                                write_selected_task_view(
                                                    user_email.get_untracked().as_deref(),
                                                    DEFAULT_TASK_SAVED_VIEW_ID,
                                                );
                                                command_filters.set(TaskCommandFilters::default());
                                                selected_task_id.set(None);
                                                navigate("/tasks", Default::default());
                                            })
                                        },
                                    )
                                    }}
                                </tbody>
                            </table>
                            <p id="tasks-table-description" class="sr-only">
                                "Use arrow keys to move between task rows, Enter to open the inspector, and Escape to close the inspector."
                            </p>
                        </div>
                        <div class="tasks-pagination-footer" aria-label="Tasks pagination">
                            <button
                                type="button"
                                disabled=move || loading.get() || task_current_cursor(&command_filters.get()) == 0
                                aria-label="Previous task page"
                                on:click={
                                    let navigate = navigate.clone();
                                    move |_| {
                                        loading_trigger.set(TaskLoadTrigger::Route);
                                        let next = task_previous_page_filters(&command_filters.get_untracked());
                                        command_filters.set(next.clone());
                                        navigate(&tasks_search_url(&next), Default::default());
                                    }
                                }
                            >
                                "Previous"
                            </button>
                            <select
                                aria-label="Task page size"
                                disabled=move || loading.get()
                                prop:value=move || task_page_limit(&command_filters.get())
                                on:change={
                                    let navigate = navigate.clone();
                                    move |event| {
                                        let mut next = command_filters.get_untracked();
                                        next.limit = event_target_value(&event);
                                        reset_task_cursor(&mut next);
                                        command_filters.set(next.clone());
                                        navigate(&tasks_search_url(&next), Default::default());
                                    }
                                }
                            >
                                <option value="25">"25"</option>
                                <option value="50">"50"</option>
                                <option value="100">"100"</option>
                            </select>
                            <span>{move || task_page_label(&command_filters.get(), next_cursor.get().as_deref())}</span>
                            <button
                                type="button"
                                disabled=move || loading.get() || next_cursor.get().is_none()
                                aria-label="Next task page"
                                on:click={
                                    let navigate = navigate.clone();
                                    move |_| {
                                        loading_trigger.set(TaskLoadTrigger::Route);
                                        if let Some(cursor) = next_cursor.get_untracked() {
                                            let next = task_next_page_filters(&command_filters.get_untracked(), &cursor);
                                            command_filters.set(next.clone());
                                            navigate(&tasks_search_url(&next), Default::default());
                                        }
                                    }
                                }
                            >
                                "Next"
                            </button>
                        </div>
                    </div>
                    {{
                    let close_navigate = navigate.clone();
                    move || {
                        let filters = command_filters.get();
                        let current_rows = rows.get();
                        let selected_row = if task_inspector_is_open(&filters) {
                            selected_task_id
                                .get()
                                .as_deref()
                                .and_then(|id| selected_task_row(&current_rows, id))
                                .cloned()
                        } else {
                            None
                        };
                        let inspector_open = task_inspector_is_open(&filters);
                        let inspector_loading = task_inspector_loading_state(
                            loading.get(),
                            inspector_open && selected_row.is_none(),
                        );
                        let close_navigate = close_navigate.clone();
                        task_inspector_drawer(
                            selected_row,
                            inspector_open,
                            inspector_loading,
                            inspector_stale.get(),
                            permissions.get(),
                            Rc::new(move || {
                                let mut next = command_filters.get_untracked();
                                close_task_inspector(&mut next);
                                command_filters.set(next.clone());
                                close_navigate(&tasks_search_url(&next), Default::default());
                            }),
                        )
                    }
                    }}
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
                        ("Type".to_string(), task_type_label(&record.task_type)),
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
    let value = value.trim();
    let Some(time_start) = value
        .find('T')
        .or_else(|| value.find(' '))
        .map(|index| index + 1)
    else {
        return value.to_string();
    };
    if value.len() < time_start + 5 {
        return value.to_string();
    }

    let date = value.get(..time_start.saturating_sub(1)).unwrap_or(value);
    let time = value.get(time_start..time_start + 5).unwrap_or_default();
    let mut compact = format!("{date} {time}");
    if let Some(offset) = task_due_timezone_offset(value) {
        compact.push(' ');
        compact.push_str(offset);
    }
    compact
}

fn task_due_timezone_offset(value: &str) -> Option<&str> {
    let value = value.trim();
    if value.ends_with('Z') {
        return None;
    }

    let time_start = value.find('T').or_else(|| value.find(' '))? + 1;
    let tail = value.get(time_start..)?;
    let offset_start = tail.rfind(|ch| matches!(ch, '+' | '-'))?;
    let offset = tail.get(offset_start..offset_start + 6)?;
    let mut chars = offset.chars();
    let sign = chars.next()?;
    if !matches!(sign, '+' | '-') {
        return None;
    }
    let rest = chars.collect::<String>();
    let bytes = rest.as_bytes();
    if bytes.len() == 5
        && bytes[0].is_ascii_digit()
        && bytes[1].is_ascii_digit()
        && bytes[2] == b':'
        && bytes[3].is_ascii_digit()
        && bytes[4].is_ascii_digit()
    {
        Some(offset)
    } else {
        None
    }
}

fn task_table_route(view_id: &str) -> String {
    let view = task_saved_view_by_id(&[], view_id);
    task_table_route_for_view(&view)
}

fn task_table_route_for_view(view: &TaskSavedView) -> String {
    task_table_route_for_view_and_filters(view, &TaskCommandFilters::default())
}

fn task_table_route_for_view_and_filters(
    view: &TaskSavedView,
    filters: &TaskCommandFilters,
) -> String {
    let mut route = format!(
        "{TASK_TABLE_ROUTE}?limit={}&view={}",
        task_page_limit(filters),
        view.backend_view
    );
    let params = task_filter_params_for(filters, false, true, false);
    if !params.is_empty() {
        route.push('&');
        route.push_str(&params.join("&"));
    }
    route
}

fn tasks_search_url(filters: &TaskCommandFilters) -> String {
    let params = task_filter_params(filters);
    if params.is_empty() {
        "/tasks".to_string()
    } else {
        format!("/tasks?{}", params.join("&"))
    }
}

fn tasks_export_url(filters: &TaskCommandFilters) -> String {
    let mut params = vec!["section=tasks".to_string()];
    params.extend(task_filter_params_for(filters, false, false, false));
    format!("/api/dashboard/export?{}", params.join("&"))
}

fn task_duplicate_warning_route(filters: &TaskCommandFilters) -> String {
    let mut duplicate_filters = filters.clone();
    if duplicate_filters.status.trim().is_empty() {
        duplicate_filters.status = "open".to_string();
    }
    duplicate_filters.cursor.clear();
    duplicate_filters.selected_id.clear();
    duplicate_filters.inspector.clear();
    let params = task_filter_params_for(&duplicate_filters, false, false, false);
    if params.is_empty() {
        "/api/tasks?status=open".to_string()
    } else {
        format!("/api/tasks?{}", params.join("&"))
    }
}

fn task_calendar_route(filters: &TaskCommandFilters) -> String {
    let params = task_filter_params_for(filters, false, false, false)
        .into_iter()
        .filter(|param| {
            !param.starts_with("q=")
                && !param.starts_with("due=")
                && !param.starts_with("sla=")
                && !param.starts_with("escalation=")
                && !param.starts_with("sort=")
        })
        .collect::<Vec<_>>();
    if params.is_empty() {
        format!("GET {TASK_CALENDAR_ROUTE}")
    } else {
        format!("GET {TASK_CALENDAR_ROUTE}?{}", params.join("&"))
    }
}

fn task_calendar_entry_items(entry: &TaskCalendarEntry) -> Vec<(String, String)> {
    vec![
        (
            "Kind".to_string(),
            task_related_kind_label(entry.entry_kind.trim()),
        ),
        ("Title".to_string(), task_summary_value(&entry.title)),
        ("Time".to_string(), task_summary_value(&entry.starts_at)),
        ("Route".to_string(), task_summary_value(&entry.route_target)),
    ]
}

fn task_filter_params(filters: &TaskCommandFilters) -> Vec<String> {
    task_filter_params_for(filters, true, true, true)
}

fn task_filter_params_for(
    filters: &TaskCommandFilters,
    include_limit: bool,
    include_cursor: bool,
    include_selected: bool,
) -> Vec<String> {
    let mut params = Vec::<String>::new();
    if include_limit && task_limit_is_non_default(&filters.limit) {
        push_task_param(&mut params, "limit", &filters.limit);
    }
    if include_cursor {
        push_task_param(&mut params, "cursor", &filters.cursor);
    }
    if task_query_is_searchable(&filters.query) || has_task_filters_except_query(filters) {
        push_task_param(&mut params, "q", &filters.query);
    }
    push_task_param(&mut params, "owner", &filters.owner);
    push_task_param(&mut params, "status", &filters.status);
    push_task_param(&mut params, "priority", &filters.priority);
    push_task_param(&mut params, "queue", &filters.queue);
    push_task_param(&mut params, "due", &filters.due);
    push_task_param(&mut params, "type", &filters.task_type);
    push_task_param(&mut params, "source", &filters.source);
    push_task_param(&mut params, "related_type", &filters.related_type);
    push_task_param(&mut params, "related", &filters.related);
    push_task_param(&mut params, "team", &filters.team);
    push_task_param(&mut params, "customer", &filters.customer);
    push_task_param(&mut params, "carrier", &filters.carrier);
    push_task_param(&mut params, "blocker", &filters.blocker);
    push_task_param(&mut params, "watcher", &filters.watcher);
    push_task_param(&mut params, "created", &filters.created);
    push_task_param(&mut params, "created_from", &filters.created_from);
    push_task_param(&mut params, "created_to", &filters.created_to);
    push_task_param(&mut params, "format", &filters.export_format);
    push_task_param(&mut params, "sla", &filters.sla);
    push_task_param(&mut params, "escalation", &filters.escalation);
    push_task_param(&mut params, "sort", &filters.sort);
    if include_selected {
        push_task_param(&mut params, "selected_id", &filters.selected_id);
        push_task_param(&mut params, "inspector", &filters.inspector);
    }
    params
}

fn should_request_tasks(filters: &TaskCommandFilters, selected_view: &str) -> bool {
    if !filters.query.trim().is_empty()
        && !task_query_is_searchable(&filters.query)
        && !has_task_filters_except_query(filters)
        && selected_view == DEFAULT_TASK_SAVED_VIEW_ID
    {
        return false;
    }

    filters.query.trim().is_empty()
        || task_query_is_searchable(&filters.query)
        || has_task_filters_except_query(filters)
        || selected_view != DEFAULT_TASK_SAVED_VIEW_ID
}

fn task_empty_state(
    rows: &[TaskTableRow],
    filters: &TaskCommandFilters,
    selected_view: &str,
) -> Option<TaskEmptyState> {
    if !rows.is_empty() {
        return None;
    }

    if task_filters_hide_available_tasks(filters, selected_view) {
        Some(TaskEmptyState {
            kind: "no-results",
            title: "No results",
            message: "No backend tasks match the current filters.",
            clear_route: Some("/tasks".to_string()),
        })
    } else {
        Some(TaskEmptyState {
            kind: "empty",
            title: "No tasks",
            message: "The backend returned no task records.",
            clear_route: None,
        })
    }
}

fn task_filters_hide_available_tasks(filters: &TaskCommandFilters, selected_view: &str) -> bool {
    selected_view != DEFAULT_TASK_SAVED_VIEW_ID
        || [
            filters.query.as_str(),
            filters.owner.as_str(),
            filters.status.as_str(),
            filters.priority.as_str(),
            filters.queue.as_str(),
            filters.due.as_str(),
            filters.task_type.as_str(),
            filters.source.as_str(),
            filters.related_type.as_str(),
            filters.related.as_str(),
            filters.sla.as_str(),
            filters.escalation.as_str(),
        ]
        .iter()
        .any(|value| !value.trim().is_empty())
}

fn task_table_loading_state(
    rows: &[TaskTableRow],
    filters: &TaskCommandFilters,
    stale_refresh: bool,
    trigger: TaskLoadTrigger,
) -> TaskLoadingState {
    let route = task_table_route_for_view_and_filters(
        &task_saved_view_by_id(&[], DEFAULT_TASK_SAVED_VIEW_ID),
        filters,
    );
    if trigger == TaskLoadTrigger::Bulk {
        return TaskLoadingState {
            kind: "bulk",
            label: "Applying",
            aria_label: "Applying bulk task action",
            route,
        };
    }
    if trigger == TaskLoadTrigger::Refresh || stale_refresh {
        return TaskLoadingState {
            kind: "refresh",
            label: "Refreshing",
            aria_label: "Refreshing task table",
            route,
        };
    }
    if !filters.cursor.trim().is_empty() && !rows.is_empty() {
        return TaskLoadingState {
            kind: "pagination",
            label: "Loading page",
            aria_label: "Loading task page",
            route,
        };
    }
    TaskLoadingState {
        kind: "initial",
        label: "Loading",
        aria_label: "Loading task table",
        route,
    }
}

fn task_inspector_loading_state(loading: bool, hydrating: bool) -> Option<TaskLoadingState> {
    if loading && hydrating {
        Some(TaskLoadingState {
            kind: "inspector",
            label: "Hydrating",
            aria_label: "Hydrating task inspector",
            route: "GET /api/dashboard/tasks?selected_id={task_id}".to_string(),
        })
    } else {
        None
    }
}

fn task_bulk_loading_state(action_id: &str, selected_ids: &[String]) -> Option<TaskLoadingState> {
    if task_bulk_selected_count(selected_ids) == 0 {
        return None;
    }
    let route = task_bulk_actions(selected_ids, &["search.admin".to_string()])
        .into_iter()
        .find(|action| action.id == action_id && action.mutation)
        .map(|action| action.route)?;
    Some(TaskLoadingState {
        kind: "bulk",
        label: "Applying",
        aria_label: "Applying bulk task action",
        route,
    })
}

fn start_task_bulk_loading(state: RwSignal<Option<String>>, action_id: &str) {
    let action = action_id.trim().to_string();
    if action.is_empty() {
        return;
    }
    state.set(Some(action.clone()));
    Timeout::new(600, move || {
        if state.get_untracked().as_deref() == Some(action.as_str()) {
            state.set(None);
        }
    })
    .forget();
}

fn start_task_bulk_review(
    state: RwSignal<Option<TaskBulkReviewState>>,
    action_id: &'static str,
    selected_ids: Vec<String>,
) {
    state.set(Some(TaskBulkReviewState {
        action: action_id.to_string(),
        loading: true,
        error: None,
        review: None,
    }));
    let payload = task_bulk_review_request(action_id, selected_ids);
    spawn_local(async move {
        let next_state = match Request::post(task_bulk_review_route()).json(&payload) {
            Ok(request) => match request.send().await {
                Ok(response) if response.ok() => {
                    match response.json::<TaskBulkReviewContract>().await {
                        Ok(review) => TaskBulkReviewState {
                            action: review.action.clone(),
                            loading: false,
                            error: None,
                            review: Some(review),
                        },
                        Err(_) => TaskBulkReviewState {
                            action: action_id.to_string(),
                            loading: false,
                            error: Some("Review unavailable".to_string()),
                            review: None,
                        },
                    }
                }
                _ => TaskBulkReviewState {
                    action: action_id.to_string(),
                    loading: false,
                    error: Some("Review unavailable".to_string()),
                    review: None,
                },
            },
            Err(_) => TaskBulkReviewState {
                action: action_id.to_string(),
                loading: false,
                error: Some("Review unavailable".to_string()),
                review: None,
            },
        };
        state.set(Some(next_state));
    });
}

fn task_bulk_review_request(action: &str, task_ids: Vec<String>) -> TaskBulkReviewRequest {
    TaskBulkReviewRequest {
        action: action.to_string(),
        task_ids,
    }
}

fn task_bulk_review_summary(state: &TaskBulkReviewState) -> String {
    if state.loading {
        return "Reviewing selected tasks".to_string();
    }
    if let Some(error) = &state.error {
        return error.clone();
    }
    match &state.review {
        Some(review) => format!(
            "{} affected, {} blocked, route {}",
            review.affected_count, review.failed_count, review.mutation_route
        ),
        None => "Review unavailable".to_string(),
    }
}

fn task_bulk_review_requires_confirmation(state: &TaskBulkReviewState) -> bool {
    state
        .review
        .as_ref()
        .map(|review| review.requires_confirmation || review.high_risk || review.affected_count > 0)
        .unwrap_or(false)
}

fn task_bulk_review_warning_items(state: &TaskBulkReviewState) -> Vec<String> {
    state
        .review
        .as_ref()
        .map(|review| {
            let mut warnings = review
                .warnings
                .iter()
                .map(|warning| task_summary_value(warning))
                .collect::<Vec<_>>();
            if review.queues.len() > 1 {
                warnings.push(format!("Queues: {}", review.queues.join(", ")));
            }
            if review.related_entity_types.len() > 1 {
                warnings.push(format!(
                    "Related: {}",
                    review.related_entity_types.join(", ")
                ));
            }
            if warnings.is_empty() {
                warnings.push("Review ready".to_string());
            }
            warnings
        })
        .unwrap_or_else(|| vec!["Review pending".to_string()])
}

fn task_http_error_state(
    status: u16,
    has_rows: bool,
    filters: &TaskCommandFilters,
    route: &str,
) -> TaskErrorState {
    if has_rows {
        return match status {
            403 => task_permission_error(true, filters, route),
            429 => task_rate_limited_error(true, filters, route),
            404 if task_related_context_active(filters) => {
                task_related_unavailable_error(true, filters, route)
            }
            409 => task_stale_data_error(filters, route),
            _ => task_partial_failure_error(filters, route),
        };
    }

    match status {
        403 => task_permission_error(false, filters, route),
        429 => task_rate_limited_error(false, filters, route),
        404 if task_related_context_active(filters) => {
            task_related_unavailable_error(false, filters, route)
        }
        409 => task_stale_data_error(filters, route),
        _ => task_backend_unavailable_error(false, filters, route),
    }
}

fn task_permission_error(
    preserve_rows: bool,
    filters: &TaskCommandFilters,
    route: &str,
) -> TaskErrorState {
    task_error_state(
        "permission_denied",
        "Permission denied",
        "You do not have access to this task view.",
        "Retry",
        filters,
        route,
        preserve_rows,
    )
}

fn task_offline_error(
    preserve_rows: bool,
    filters: &TaskCommandFilters,
    route: &str,
) -> TaskErrorState {
    task_error_state(
        "offline",
        "Offline",
        if preserve_rows {
            "Showing the last task rows."
        } else {
            "Tasks are unavailable while offline."
        },
        "Retry",
        filters,
        route,
        preserve_rows,
    )
}

fn task_backend_unavailable_error(
    preserve_rows: bool,
    filters: &TaskCommandFilters,
    route: &str,
) -> TaskErrorState {
    task_error_state(
        "backend_unavailable",
        "Tasks unavailable",
        "The task service did not return a usable response.",
        "Retry",
        filters,
        route,
        preserve_rows,
    )
}

fn task_partial_failure_error(filters: &TaskCommandFilters, route: &str) -> TaskErrorState {
    task_error_state(
        "partial_failure",
        "Refresh failed",
        "Showing the last task rows.",
        "Retry",
        filters,
        route,
        true,
    )
}

fn task_rate_limited_error(
    preserve_rows: bool,
    filters: &TaskCommandFilters,
    route: &str,
) -> TaskErrorState {
    task_error_state(
        "rate_limited",
        "Rate limited",
        "Wait before retrying this task request.",
        "Retry",
        filters,
        route,
        preserve_rows,
    )
}

fn task_stale_data_error(filters: &TaskCommandFilters, route: &str) -> TaskErrorState {
    task_error_state(
        "stale_data",
        "Stale data",
        "Refresh before changing this task.",
        "Refresh",
        filters,
        route,
        true,
    )
}

fn task_related_unavailable_error(
    preserve_rows: bool,
    filters: &TaskCommandFilters,
    route: &str,
) -> TaskErrorState {
    task_error_state(
        "related_unavailable",
        "Related unavailable",
        "The related record is not available.",
        "Retry",
        filters,
        route,
        preserve_rows,
    )
}

fn task_error_state(
    kind: &'static str,
    label: &'static str,
    message: &'static str,
    retry_label: &'static str,
    filters: &TaskCommandFilters,
    route: &str,
    preserve_rows: bool,
) -> TaskErrorState {
    TaskErrorState {
        kind,
        label,
        message,
        retry_label,
        route: task_error_retry_route(filters, route),
        preserve_rows,
    }
}

fn task_error_retry_route(filters: &TaskCommandFilters, route: &str) -> String {
    let route = route.trim();
    if !route.is_empty() {
        route.to_string()
    } else {
        task_table_route_for_view_and_filters(
            &task_saved_view_by_id(&[], DEFAULT_TASK_SAVED_VIEW_ID),
            filters,
        )
    }
}

fn task_related_context_active(filters: &TaskCommandFilters) -> bool {
    !filters.selected_id.trim().is_empty()
        || !filters.related.trim().is_empty()
        || !filters.related_type.trim().is_empty()
}

fn task_query_is_searchable(query: &str) -> bool {
    query.trim().chars().count() >= 2
}

fn has_task_filters_except_query(filters: &TaskCommandFilters) -> bool {
    [
        filters.owner.as_str(),
        filters.status.as_str(),
        filters.priority.as_str(),
        filters.queue.as_str(),
        filters.due.as_str(),
        filters.task_type.as_str(),
        filters.source.as_str(),
        filters.related_type.as_str(),
        filters.related.as_str(),
        filters.team.as_str(),
        filters.customer.as_str(),
        filters.carrier.as_str(),
        filters.blocker.as_str(),
        filters.watcher.as_str(),
        filters.created.as_str(),
        filters.created_from.as_str(),
        filters.created_to.as_str(),
        filters.export_format.as_str(),
        filters.sla.as_str(),
        filters.escalation.as_str(),
        filters.sort.as_str(),
        filters.cursor.as_str(),
        filters.selected_id.as_str(),
        filters.inspector.as_str(),
        if task_limit_is_non_default(&filters.limit) {
            filters.limit.as_str()
        } else {
            ""
        },
    ]
    .iter()
    .any(|value| !value.trim().is_empty())
}

fn push_task_param(params: &mut Vec<String>, key: &str, value: &str) {
    let value = value.trim();
    if !value.is_empty() {
        params.push(format!("{key}={}", urlencoding::encode(value)));
    }
}

fn task_filters_from_query_string(query: &str) -> TaskCommandFilters {
    let mut filters = TaskCommandFilters::default();
    for pair in query.trim_start_matches('?').split('&') {
        if pair.trim().is_empty() {
            continue;
        }
        let mut parts = pair.splitn(2, '=');
        let key = parts.next().unwrap_or_default();
        let value = task_decode_query_value(parts.next().unwrap_or_default());
        match key {
            "q" => filters.query = value,
            "owner" => filters.owner = value,
            "status" => filters.status = value,
            "priority" => filters.priority = value,
            "queue" => filters.queue = value,
            "due" => filters.due = value,
            "type" => filters.task_type = value,
            "source" => filters.source = value,
            "related_type" => filters.related_type = value,
            "related" => filters.related = value,
            "team" => filters.team = value,
            "customer" => filters.customer = value,
            "carrier" => filters.carrier = value,
            "blocker" => filters.blocker = value,
            "watcher" => filters.watcher = value,
            "created" => filters.created = value,
            "created_from" => filters.created_from = value,
            "created_to" => filters.created_to = value,
            "format" => filters.export_format = value,
            "sla" => filters.sla = value,
            "escalation" => filters.escalation = value,
            "sort" => filters.sort = value,
            "limit" => filters.limit = value,
            "cursor" => filters.cursor = value,
            "selected_id" => filters.selected_id = value,
            "inspector" => filters.inspector = value,
            _ => {}
        }
    }
    filters
}

fn task_filters_with_stored_sort(query: &str, user_email: Option<&str>) -> TaskCommandFilters {
    let mut filters = task_filters_from_query_string(query);
    if filters.sort.trim().is_empty() {
        filters.sort = read_task_sort(user_email);
    }
    filters
}

fn active_task_filter_chips(
    filters: &TaskCommandFilters,
    permissions: &[String],
) -> Vec<TaskFilterChip> {
    let mut chips = Vec::<TaskFilterChip>::new();
    push_task_filter_chip(&mut chips, "q", "Search", &filters.query);
    if tasks_command_permissions(permissions).can_use_owner_filter {
        push_task_filter_chip(&mut chips, "owner", "Assignee", &filters.owner);
    }
    push_task_filter_chip(&mut chips, "status", "Status", &filters.status);
    push_task_filter_chip(&mut chips, "priority", "Priority", &filters.priority);
    push_task_filter_chip(&mut chips, "queue", "Queue", &filters.queue);
    push_task_filter_chip(&mut chips, "due", "Due", &filters.due);
    push_task_filter_chip(&mut chips, "type", "Type", &filters.task_type);
    push_task_filter_chip(&mut chips, "source", "Source", &filters.source);
    push_task_filter_chip(
        &mut chips,
        "related_type",
        "Rel Type",
        &filters.related_type,
    );
    push_task_filter_chip(&mut chips, "related", "Related", &filters.related);
    push_task_filter_chip(&mut chips, "team", "Team", &filters.team);
    push_task_filter_chip(&mut chips, "customer", "Customer", &filters.customer);
    push_task_filter_chip(&mut chips, "carrier", "Carrier", &filters.carrier);
    push_task_filter_chip(&mut chips, "blocker", "Blocker", &filters.blocker);
    push_task_filter_chip(&mut chips, "watcher", "Watcher", &filters.watcher);
    push_task_filter_chip(&mut chips, "created", "Created", &filters.created);
    push_task_filter_chip(
        &mut chips,
        "created_from",
        "Created From",
        &filters.created_from,
    );
    push_task_filter_chip(&mut chips, "created_to", "Created To", &filters.created_to);
    push_task_filter_chip(&mut chips, "format", "Export", &filters.export_format);
    push_task_filter_chip(&mut chips, "sla", "SLA", &filters.sla);
    push_task_filter_chip(&mut chips, "escalation", "Escalation", &filters.escalation);
    chips
}

fn push_task_filter_chip(
    chips: &mut Vec<TaskFilterChip>,
    id: &'static str,
    label: &'static str,
    value: &str,
) {
    let value = value.trim();
    if !value.is_empty() {
        chips.push(TaskFilterChip {
            id,
            label,
            value: value.to_string(),
        });
    }
}

fn clear_task_filter(mut filters: TaskCommandFilters, id: &str) -> TaskCommandFilters {
    match id {
        "q" => filters.query.clear(),
        "owner" => filters.owner.clear(),
        "status" => filters.status.clear(),
        "priority" => filters.priority.clear(),
        "queue" => filters.queue.clear(),
        "due" => filters.due.clear(),
        "type" => filters.task_type.clear(),
        "source" => filters.source.clear(),
        "related_type" => filters.related_type.clear(),
        "related" => filters.related.clear(),
        "team" => filters.team.clear(),
        "customer" => filters.customer.clear(),
        "carrier" => filters.carrier.clear(),
        "blocker" => filters.blocker.clear(),
        "watcher" => filters.watcher.clear(),
        "created" => filters.created.clear(),
        "created_from" => filters.created_from.clear(),
        "created_to" => filters.created_to.clear(),
        "format" => filters.export_format.clear(),
        "sla" => filters.sla.clear(),
        "escalation" => filters.escalation.clear(),
        "sort" => filters.sort.clear(),
        "cursor" => filters.cursor.clear(),
        "limit" => filters.limit.clear(),
        "selected_id" => filters.selected_id.clear(),
        "inspector" => filters.inspector.clear(),
        "all" => filters = TaskCommandFilters::default(),
        _ => {}
    }
    if id != "cursor" && id != "limit" && id != "selected_id" && id != "inspector" {
        reset_task_cursor(&mut filters);
    }
    filters
}

fn reset_task_cursor(filters: &mut TaskCommandFilters) {
    filters.cursor.clear();
}

fn task_page_limit(filters: &TaskCommandFilters) -> String {
    let value = filters.limit.trim();
    if matches!(value, "25" | "50" | "100") {
        value.to_string()
    } else {
        DEFAULT_TASK_PAGE_LIMIT.to_string()
    }
}

fn task_limit_is_non_default(value: &str) -> bool {
    let value = value.trim();
    !value.is_empty() && value != DEFAULT_TASK_PAGE_LIMIT
}

fn task_current_cursor(filters: &TaskCommandFilters) -> i64 {
    filters
        .cursor
        .trim()
        .parse::<i64>()
        .ok()
        .filter(|cursor| *cursor > 0)
        .unwrap_or(0)
}

fn task_previous_page_filters(filters: &TaskCommandFilters) -> TaskCommandFilters {
    let mut next = filters.clone();
    let limit = task_page_limit(filters).parse::<i64>().unwrap_or(50);
    let previous = task_current_cursor(filters).saturating_sub(limit);
    if previous == 0 {
        next.cursor.clear();
    } else {
        next.cursor = previous.to_string();
    }
    next
}

fn task_next_page_filters(filters: &TaskCommandFilters, cursor: &str) -> TaskCommandFilters {
    let mut next = filters.clone();
    next.cursor = cursor.trim().to_string();
    next
}

fn task_selected_id_option(task_id: &str) -> Option<String> {
    task_id
        .trim()
        .split_once('?')
        .map(|(id, _)| id)
        .unwrap_or_else(|| task_id.trim())
        .trim_matches('/')
        .split('/')
        .next_back()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
}

fn clear_missing_task_selection(filters: &mut TaskCommandFilters, rows: &[TaskTableRow]) {
    if filters.selected_id.trim().is_empty() {
        return;
    }
    if !rows.iter().any(|row| row.id == filters.selected_id) {
        filters.selected_id.clear();
    }
}

fn selected_task_index(rows: &[TaskTableRow], selected_id: &str) -> Option<usize> {
    rows.iter().position(|row| row.id == selected_id)
}

fn move_task_selection(rows: &[TaskTableRow], selected_id: &str, delta: isize) -> Option<String> {
    if rows.is_empty() {
        return None;
    }

    let Some(current) = selected_task_index(rows, selected_id) else {
        return Some(if delta < 0 {
            rows[rows.len().saturating_sub(1)].id.clone()
        } else {
            rows[0].id.clone()
        });
    };
    let next = current.saturating_add_signed(delta).min(rows.len() - 1);
    Some(rows[next].id.clone())
}

fn selectable_task_row_class(row: &TaskTableRow, selected_id: &str) -> String {
    let mut classes = vec!["tasks-row"];
    if task_is_stale(row) {
        classes.push("tasks-row-stale");
    }
    if task_is_blocking(row) {
        classes.push("tasks-row-blocking");
    }
    if task_is_unassigned(row) {
        classes.push("tasks-row-unassigned");
    }
    if task_is_high_priority_unassigned(row) {
        classes.push("tasks-row-priority-unassigned");
    }
    if task_alert_state(row).is_some() {
        classes.push("tasks-row-alert");
    }
    if !selected_id.trim().is_empty() && row.id == selected_id {
        classes.push("tasks-row-selected");
    }
    classes.join(" ")
}

fn task_row_accessible_label(row: &TaskTableRow) -> String {
    format!(
        "Task {}, {}, {}, {}, owner {}, due {}, source {}",
        row.id,
        row.title,
        row.status,
        row.priority_label,
        row.owner_label,
        row.due_label,
        row.source_label
    )
}

fn task_accessibility_status_message(
    loading: bool,
    error: Option<&TaskErrorState>,
    row_count: usize,
    selected_id: Option<&str>,
    inspector_open: bool,
) -> String {
    if loading {
        return "Loading tasks".to_string();
    }
    if let Some(error) = error {
        return format!("{}: {}", error.label, error.message);
    }
    let selected = selected_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("none");
    let inspector = if inspector_open {
        "inspector open"
    } else {
        "inspector closed"
    };
    format!("{row_count} task rows loaded, selected task {selected}, {inspector}")
}

fn task_inspector_focus_trap_mode(is_open: bool) -> &'static str {
    if is_open {
        "none-non-modal"
    } else {
        "none"
    }
}

fn open_task_inspector(filters: &mut TaskCommandFilters) {
    if !filters.selected_id.trim().is_empty() {
        filters.inspector = "open".to_string();
    }
}

fn close_task_inspector(filters: &mut TaskCommandFilters) {
    filters.inspector.clear();
}

fn task_inspector_is_open(filters: &TaskCommandFilters) -> bool {
    filters.inspector == "open" && !filters.selected_id.trim().is_empty()
}

fn selected_task_row<'a>(rows: &'a [TaskTableRow], selected_id: &str) -> Option<&'a TaskTableRow> {
    rows.iter().find(|row| row.id == selected_id.trim())
}

fn task_inspector_title(row: Option<&TaskTableRow>) -> String {
    row.map(|row| row.title.clone())
        .unwrap_or_else(|| "No selection".to_string())
}

fn task_inspector_state_label(row: Option<&TaskTableRow>) -> String {
    row.map(|row| task_related_kind_label(&row.status))
        .unwrap_or_else(|| "No task selected".to_string())
}

fn task_inspector_sections(
    row: Option<&TaskTableRow>,
    permissions: &[String],
) -> Vec<TaskInspectorSection> {
    let Some(row) = row else {
        return vec![TaskInspectorSection {
            title: "Summary".to_string(),
            items: vec![("State".to_string(), "No selection".to_string())],
        }];
    };

    vec![
        TaskInspectorSection {
            title: "Summary".to_string(),
            items: task_summary_items(row, permissions),
        },
        TaskInspectorSection {
            title: "Related".to_string(),
            items: task_related_snapshot_items(row, permissions),
        },
        TaskInspectorSection {
            title: "Comments".to_string(),
            items: task_comment_items(row, permissions, &[]),
        },
        TaskInspectorSection {
            title: "Activity".to_string(),
            items: task_activity_items(row, &[]),
        },
        TaskInspectorSection {
            title: "Links".to_string(),
            items: task_link_items(row, permissions, &[]),
        },
        TaskInspectorSection {
            title: "Assignment".to_string(),
            items: task_assignment_items(row, permissions, &[]),
        },
        TaskInspectorSection {
            title: "SLA".to_string(),
            items: task_sla_items(row, permissions, None),
        },
        TaskInspectorSection {
            title: "Actions".to_string(),
            items: task_action_items(row, permissions),
        },
    ]
}

fn task_action_items(row: &TaskTableRow, permissions: &[String]) -> Vec<(String, String)> {
    let mut items = vec![("Open".to_string(), row.route_target.clone())];
    items.extend(
        task_action_buttons(Some(row), permissions)
            .into_iter()
            .map(|action| {
                (
                    action.label.to_string(),
                    if action.enabled {
                        action.route
                    } else {
                        action
                            .disabled_reason
                            .unwrap_or_else(|| "Unavailable".to_string())
                    },
                )
            }),
    );
    items
}

fn task_action_buttons(
    selected: Option<&TaskTableRow>,
    permissions: &[String],
) -> Vec<TaskActionButton> {
    let task_id = selected.map(|row| row.id.as_str()).unwrap_or("{task_id}");
    [
        task_action_button(
            "create",
            "New",
            format!("POST {TASK_QUICK_CREATE_ROUTE}"),
            task_action_allowed(
                true,
                permissions,
                "tasks.create",
                "Requires task create permission",
            ),
            true,
            "task_action_audit",
        ),
        task_action_button(
            "assign",
            "Assign",
            "POST /api/dashboard/actions/assign".to_string(),
            task_selected_action_allowed(
                selected,
                permissions,
                "tasks.assign",
                "Requires task assignment permission",
            ),
            true,
            "task_action_audit",
        ),
        task_action_button(
            "refresh",
            "Refresh",
            format!("GET /api/dashboard/tasks?selected_id={task_id}"),
            task_selected_action_allowed(
                selected,
                permissions,
                "tasks.read",
                "Requires task read permission",
            ),
            false,
            "dashboard_task_refresh",
        ),
        task_action_button(
            "reassign",
            "Reassign",
            format!("PATCH /api/tasks/{task_id}/assignment"),
            task_selected_action_allowed(
                selected,
                permissions,
                "tasks.assign",
                "Requires task assignment permission",
            ),
            true,
            "task_action_audit",
        ),
        task_action_button(
            "update_status",
            "Status",
            "POST /api/dashboard/actions/status".to_string(),
            task_selected_action_allowed(
                selected,
                permissions,
                "tasks.status",
                "Requires task status permission",
            ),
            true,
            "task_action_audit",
        ),
        task_action_button(
            "block",
            "Block",
            format!("PATCH /api/tasks/{task_id}/status"),
            task_lifecycle_action_allowed(
                selected,
                permissions,
                "blocked",
                "Requires task status permission",
            ),
            true,
            "task_action_audit",
        ),
        task_action_button(
            "unblock",
            "Unblock",
            format!("PATCH /api/tasks/{task_id}/status"),
            task_lifecycle_action_allowed(
                selected,
                permissions,
                "open",
                "Requires task status permission",
            ),
            true,
            "task_action_audit",
        ),
        task_action_button(
            "change_priority",
            "Priority",
            format!("PATCH /api/tasks/{task_id}/priority"),
            task_selected_action_allowed(
                selected,
                permissions,
                "tasks.priority",
                "Requires task priority permission",
            ),
            true,
            "task_action_audit",
        ),
        task_action_button(
            "change_due_date",
            "Due",
            format!("PATCH /api/tasks/{task_id}/due-date"),
            task_selected_action_allowed(
                selected,
                permissions,
                "tasks.due_date",
                "Requires task due date permission",
            ),
            true,
            "task_action_audit",
        ),
        task_action_button(
            "add_comment",
            "Comment",
            format!("POST /api/tasks/{task_id}/comments"),
            task_selected_action_allowed(
                selected,
                permissions,
                "tasks.comment",
                "Requires task comment permission",
            ),
            true,
            "task_action_audit",
        ),
        task_action_button(
            "attach_evidence",
            "Attach",
            format!("POST /api/tasks/{task_id}/attachments"),
            task_selected_action_allowed(
                selected,
                permissions,
                "tasks.update",
                "Requires task update permission",
            ),
            true,
            "task_action_audit",
        ),
        task_action_button(
            "link_entity",
            "Link",
            format!("POST /api/tasks/{task_id}/links"),
            task_selected_action_allowed(
                selected,
                permissions,
                "tasks.link",
                "Requires task link permission",
            ),
            true,
            "task_action_audit",
        ),
        task_action_button(
            "complete",
            "Complete",
            format!("PATCH /api/tasks/{task_id}/status"),
            task_lifecycle_action_allowed(
                selected,
                permissions,
                "completed",
                "Requires task status permission",
            ),
            true,
            "task_action_audit",
        ),
        task_action_button(
            "cancel",
            "Cancel",
            format!("PATCH /api/tasks/{task_id}/status"),
            task_lifecycle_action_allowed(
                selected,
                permissions,
                "canceled",
                "Requires task status permission",
            ),
            true,
            "task_action_audit",
        ),
        task_action_button(
            "reopen",
            "Reopen",
            format!("PATCH /api/tasks/{task_id}/status"),
            task_reopen_action_allowed(selected, permissions),
            true,
            "task_action_audit",
        ),
        task_action_button(
            "escalate",
            "Escalate",
            format!("POST /api/tasks/{task_id}/escalations"),
            task_selected_action_allowed(
                selected,
                permissions,
                "tasks.escalate",
                "Requires task escalation permission",
            ),
            true,
            "task_action_audit",
        ),
        task_action_button(
            "archive",
            "Archive",
            format!("POST /api/tasks/{task_id}/archive"),
            task_selected_action_allowed(
                selected,
                permissions,
                "tasks.archive",
                "Requires task archive permission",
            ),
            true,
            "task_action_audit",
        ),
        task_action_button(
            "print_summary",
            "Print",
            format!("GET /api/tasks/{task_id}/print-summary"),
            task_selected_action_allowed(
                selected,
                permissions,
                "tasks.read",
                "Requires task read permission",
            ),
            false,
            "task_print_summary_read",
        ),
        task_action_button(
            "pdf_summary",
            "PDF",
            format!("GET /api/tasks/{task_id}/pdf-summary"),
            task_selected_action_allowed(
                selected,
                permissions,
                "tasks.export",
                "Requires task export permission",
            ),
            false,
            "task_pdf_summary_export",
        ),
        task_action_button(
            "export",
            "Export",
            "GET /api/dashboard/export?section=tasks".to_string(),
            task_action_allowed(
                true,
                permissions,
                "tasks.export",
                "Requires task export permission",
            ),
            false,
            "dashboard_export_audit",
        ),
    ]
    .into_iter()
    .collect()
}

fn task_mobile_action_bar_buttons(
    selected: Option<&TaskTableRow>,
    permissions: &[String],
) -> Vec<TaskActionButton> {
    const MOBILE_ACTION_IDS: [&str; 10] = [
        "assign",
        "reassign",
        "update_status",
        "block",
        "unblock",
        "add_comment",
        "attach_evidence",
        "escalate",
        "complete",
        "archive",
    ];

    let all_actions = task_action_buttons(selected, permissions);
    MOBILE_ACTION_IDS
        .iter()
        .filter_map(|id| all_actions.iter().find(|action| action.id == *id).cloned())
        .collect()
}

fn task_mobile_action_bar_summary(
    selected: Option<&TaskTableRow>,
    permissions: &[String],
) -> String {
    let actions = task_mobile_action_bar_buttons(selected, permissions);
    let enabled = actions.iter().filter(|action| action.enabled).count();
    format!("{enabled}/{} actions available", actions.len())
}

fn task_cross_module_workflow_buttons(
    source_key: &str,
    permissions: &[String],
) -> Vec<TaskActionButton> {
    task_cross_module_workflow_action_contracts()
        .iter()
        .filter(|contract| contract.source_key == source_key)
        .filter(|contract| {
            has_task_permission(permissions, contract.source_permission)
                || has_task_permission(permissions, "search.admin")
        })
        .filter(|contract| {
            has_task_permission(permissions, contract.task_permission)
                || has_task_permission(permissions, "tasks.admin")
                || has_task_permission(permissions, "search.admin")
        })
        .map(|contract| {
            task_action_button(
                contract.id,
                contract.label,
                contract.route.to_string(),
                Ok(()),
                true,
                "task_cross_module_workflow_action",
            )
        })
        .collect()
}

#[derive(Clone, Copy)]
struct TaskCrossModuleWorkflowActionContract {
    id: &'static str,
    label: &'static str,
    source_key: &'static str,
    route: &'static str,
    task_permission: &'static str,
    source_permission: &'static str,
}

fn task_cross_module_workflow_action_contracts() -> &'static [TaskCrossModuleWorkflowActionContract]
{
    &[
        TaskCrossModuleWorkflowActionContract {
            id: "request_tracking",
            label: "Track",
            source_key: "loads",
            route: "POST /api/tasks/tracking/:tracking_event_id/tasks",
            task_permission: "tasks.create",
            source_permission: "search.loads",
        },
        TaskCrossModuleWorkflowActionContract {
            id: "resolve_missing_pod",
            label: "POD",
            source_key: "documents",
            route: "POST /api/tasks/documents/:document_id/tasks",
            task_permission: "tasks.create",
            source_permission: "search.documents",
        },
        TaskCrossModuleWorkflowActionContract {
            id: "review_tender",
            label: "Tender",
            source_key: "edi_tenders",
            route: "POST /api/tasks",
            task_permission: "tasks.create",
            source_permission: "search.loads",
        },
        TaskCrossModuleWorkflowActionContract {
            id: "follow_up_with_carrier",
            label: "Carrier",
            source_key: "carriers",
            route: "POST /api/tasks",
            task_permission: "tasks.create",
            source_permission: "search.network",
        },
        TaskCrossModuleWorkflowActionContract {
            id: "clear_billing_hold",
            label: "Billing",
            source_key: "accounting",
            route: "POST /api/tasks/accounting/:record_kind/:record_id/complete",
            task_permission: "tasks.create",
            source_permission: "search.accounting",
        },
        TaskCrossModuleWorkflowActionContract {
            id: "confirm_appointment",
            label: "Appt",
            source_key: "loads",
            route: "POST /api/tasks/loads/:load_id/tasks",
            task_permission: "tasks.create",
            source_permission: "search.loads",
        },
    ]
}

fn task_bulk_actions(selected_ids: &[String], permissions: &[String]) -> Vec<TaskBulkAction> {
    [
        task_bulk_action(
            "assign",
            "Bulk assign",
            "POST /api/dashboard/bulk".to_string(),
            task_bulk_allowed(
                selected_ids,
                permissions,
                "tasks.assign",
                "Requires bulk assignment permission",
            ),
            true,
            "task_bulk_action_audit",
        ),
        task_bulk_action(
            "status",
            "Bulk status",
            "POST /api/dashboard/bulk".to_string(),
            task_bulk_allowed(
                selected_ids,
                permissions,
                "tasks.status",
                "Requires bulk status permission",
            ),
            true,
            "task_bulk_action_audit",
        ),
        task_bulk_action(
            "priority",
            "Bulk priority",
            "PATCH /api/tasks/bulk/priority".to_string(),
            task_bulk_allowed(
                selected_ids,
                permissions,
                "tasks.priority",
                "Requires bulk priority permission",
            ),
            true,
            "task_bulk_action_audit",
        ),
        task_bulk_action(
            "export",
            "Bulk export",
            task_bulk_export_route(selected_ids),
            task_bulk_allowed(
                selected_ids,
                permissions,
                "tasks.export",
                "Requires task export permission",
            ),
            false,
            "dashboard_export_audit",
        ),
    ]
    .into_iter()
    .collect()
}

fn task_bulk_action(
    id: &'static str,
    label: &'static str,
    route: String,
    allowed: Result<(), String>,
    mutation: bool,
    audit: &'static str,
) -> TaskBulkAction {
    let disabled_reason = allowed.err();
    TaskBulkAction {
        id,
        label,
        route,
        enabled: disabled_reason.is_none(),
        disabled_reason,
        mutation,
        requires_idempotency_key: mutation,
        audit,
    }
}

fn task_bulk_allowed(
    selected_ids: &[String],
    permissions: &[String],
    permission: &str,
    denied_reason: &str,
) -> Result<(), String> {
    if task_bulk_selected_count(selected_ids) == 0 {
        return Err("Select one or more tasks".to_string());
    }
    task_action_allowed(true, permissions, permission, denied_reason)?;
    task_action_allowed(
        true,
        permissions,
        "tasks.bulk",
        "Requires task bulk permission",
    )
}

fn task_bulk_selected_count(selected_ids: &[String]) -> usize {
    selected_ids
        .iter()
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .collect::<std::collections::BTreeSet<_>>()
        .len()
}

fn task_bulk_selected_ids(selected_id: Option<String>) -> Vec<String> {
    selected_id
        .into_iter()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .collect()
}

fn task_bulk_export_route(selected_ids: &[String]) -> String {
    let selected = selected_ids
        .iter()
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>()
        .join(",");
    if selected.is_empty() {
        "GET /api/dashboard/export?section=tasks".to_string()
    } else {
        format!(
            "GET /api/dashboard/export?section=tasks&selected_ids={}",
            urlencoding::encode(&selected)
        )
    }
}

fn task_bulk_result_message(outcome: &TaskBulkOutcome) -> String {
    if outcome.selected == 0 {
        return "No tasks selected".to_string();
    }
    let mut parts = vec![format!("{} changed", outcome.succeeded)];
    if outcome.failed > 0 {
        parts.push(format!("{} failed", outcome.failed));
    }
    if outcome.skipped > 0 {
        parts.push(format!("{} skipped", outcome.skipped));
    }
    parts.join(", ")
}

fn task_bulk_failure_items(outcome: &TaskBulkOutcome) -> Vec<(String, String)> {
    outcome
        .failures
        .iter()
        .map(|failure| {
            (
                task_summary_value(&failure.task_id),
                format!(
                    "{} - {}",
                    task_summary_value(&failure.reason),
                    task_summary_value(&failure.route)
                ),
            )
        })
        .collect()
}

fn task_mutation_success_feedback(route: &str) -> TaskMutationFeedback {
    TaskMutationFeedback {
        kind: "success",
        message: "Action saved",
        detail: task_summary_value(route),
        route: route.to_string(),
        draft: None,
    }
}

fn task_mutation_failure_feedback(reason: &str, route: &str) -> TaskMutationFeedback {
    TaskMutationFeedback {
        kind: "failure",
        message: "Action failed",
        detail: task_summary_value(reason),
        route: route.to_string(),
        draft: None,
    }
}

fn task_mutation_validation_feedback(
    draft: &TaskMutationDraft,
    reason: &str,
    route: &str,
) -> TaskMutationFeedback {
    TaskMutationFeedback {
        kind: "validation",
        message: "Validation failed",
        detail: task_summary_value(reason),
        route: route.to_string(),
        draft: Some(draft.clone()),
    }
}

fn task_preserve_validation_draft(feedback: &TaskMutationFeedback) -> Option<TaskMutationDraft> {
    if feedback.kind == "validation" {
        feedback.draft.clone()
    } else {
        None
    }
}

fn task_route_value(value: &str) -> String {
    urlencoding::encode(value.trim()).into_owned()
}

fn task_stale_conflict_refresh_route(task_id: &str) -> String {
    format!(
        "GET /api/dashboard/tasks?selected_id={}",
        task_route_value(task_id)
    )
}

fn task_stale_conflict_feedback(
    conflict: &TaskStaleWriteConflict,
    draft: &TaskMutationDraft,
) -> TaskMutationFeedback {
    let expected = conflict
        .expected_updated_at
        .as_deref()
        .map(task_summary_value)
        .unwrap_or_else(|| "missing expected_updated_at".to_string());
    TaskMutationFeedback {
        kind: "stale",
        message: "Refresh required",
        detail: format!(
            "Current {} replaced expected {}",
            task_summary_value(&conflict.current_updated_at),
            expected
        ),
        route: conflict.refresh_route.clone(),
        draft: Some(draft.clone()),
    }
}

fn task_stale_conflict_reapply_draft(feedback: &TaskMutationFeedback) -> Option<TaskMutationDraft> {
    if feedback.kind == "stale" {
        feedback.draft.clone()
    } else {
        None
    }
}

fn task_mutation_feedback_items(feedback: &TaskMutationFeedback) -> Vec<(String, String)> {
    let mut items = vec![(
        feedback.message.to_string(),
        format!("{} - {}", feedback.detail, feedback.route),
    )];
    if let Some(draft) = &feedback.draft {
        items.push((
            "Preserved input".to_string(),
            format!("{} {}={}", draft.task_id, draft.field, draft.value),
        ));
    }
    items
}

fn task_apply_optimistic_update(
    rows: &[TaskTableRow],
    selected_id: &str,
    update: &TaskOptimisticUpdate,
) -> (TaskOptimisticState, TaskOptimisticSnapshot) {
    let snapshot = TaskOptimisticSnapshot {
        rows: rows.to_vec(),
        selected_id: selected_id.to_string(),
    };
    let mut next_rows = rows.to_vec();
    if let Some(row) = next_rows
        .iter_mut()
        .find(|row| row.id.trim() == update.task_id.trim())
    {
        if let Some(status) = update.status.as_deref() {
            row.status = task_lifecycle_status_token(status);
        }
        if let Some(owner) = update.owner.as_deref() {
            row.owner_label = task_summary_value(owner);
        }
        if let Some(priority) = update.priority.as_deref() {
            row.priority_label = task_priority_label(Some(priority));
        }
        if let Some(due_label) = update.due_label.as_deref() {
            row.due_label = task_summary_value(due_label);
        }
        row.updated_label = "Pending".to_string();
    }

    (
        TaskOptimisticState {
            rows: next_rows,
            selected_id: selected_id.to_string(),
            message: "Saving".to_string(),
            route: update.route.clone(),
        },
        snapshot,
    )
}

fn task_reconcile_optimistic_update(
    state: &TaskOptimisticState,
    backend_row: TaskTableRow,
) -> TaskOptimisticState {
    let mut rows = state.rows.clone();
    if let Some(row) = rows
        .iter_mut()
        .find(|row| row.id.trim() == backend_row.id.trim())
    {
        *row = backend_row;
    }
    TaskOptimisticState {
        rows,
        selected_id: state.selected_id.clone(),
        message: "Saved".to_string(),
        route: state.route.clone(),
    }
}

fn task_rollback_optimistic_update(
    snapshot: TaskOptimisticSnapshot,
    route: &str,
) -> TaskOptimisticState {
    TaskOptimisticState {
        rows: snapshot.rows,
        selected_id: snapshot.selected_id,
        message: "Action failed".to_string(),
        route: route.to_string(),
    }
}

fn task_refresh_success_state(
    current_rows: &[TaskTableRow],
    filters: &TaskCommandFilters,
    refreshed_rows: Vec<TaskTableRow>,
    selected_id_override: Option<&str>,
) -> TaskRefreshState {
    let mut next_filters = filters.clone();
    if let Some(selected_id) = selected_id_override {
        next_filters.selected_id = selected_id.to_string();
    }
    clear_missing_task_selection(&mut next_filters, &refreshed_rows);
    if next_filters.selected_id.trim().is_empty() {
        close_task_inspector(&mut next_filters);
    }

    TaskRefreshState {
        rows: if refreshed_rows.is_empty() {
            current_rows.to_vec()
        } else {
            refreshed_rows
        },
        selected_id: next_filters.selected_id.clone(),
        inspector_open: task_inspector_is_open(&next_filters),
        table_stale: false,
        inspector_stale: false,
        message: "Refreshed".to_string(),
        route: task_refresh_selected_route(&next_filters),
    }
}

fn task_refresh_failure_state(
    current_rows: &[TaskTableRow],
    filters: &TaskCommandFilters,
    partial_failure: bool,
) -> TaskRefreshState {
    TaskRefreshState {
        rows: current_rows.to_vec(),
        selected_id: filters.selected_id.clone(),
        inspector_open: task_inspector_is_open(filters),
        table_stale: partial_failure,
        inspector_stale: partial_failure && task_inspector_is_open(filters),
        message: "Refresh failed".to_string(),
        route: task_refresh_selected_route(filters),
    }
}

fn task_refresh_selected_route(filters: &TaskCommandFilters) -> String {
    if filters.selected_id.trim().is_empty() {
        "GET /api/dashboard/tasks".to_string()
    } else {
        format!(
            "GET /api/dashboard/tasks?selected_id={}",
            filters.selected_id.trim()
        )
    }
}

fn task_action_button(
    id: &'static str,
    label: &'static str,
    route: String,
    allowed: Result<(), String>,
    mutation: bool,
    audit: &'static str,
) -> TaskActionButton {
    let disabled_reason = allowed.err();
    TaskActionButton {
        id,
        label,
        route,
        enabled: disabled_reason.is_none(),
        disabled_reason,
        mutation,
        requires_idempotency_key: mutation,
        audit,
    }
}

fn task_selected_action_allowed(
    selected: Option<&TaskTableRow>,
    permissions: &[String],
    permission: &str,
    denied_reason: &str,
) -> Result<(), String> {
    if selected.is_none() {
        return Err("Select a task first".to_string());
    }
    task_action_allowed(true, permissions, permission, denied_reason)
}

fn task_lifecycle_action_allowed(
    selected: Option<&TaskTableRow>,
    permissions: &[String],
    target_status: &str,
    denied_reason: &str,
) -> Result<(), String> {
    task_selected_action_allowed(selected, permissions, "tasks.status", denied_reason)?;
    let Some(row) = selected else {
        return Err("Select a task first".to_string());
    };
    let current = task_lifecycle_status_token(&row.status);
    let target = task_lifecycle_status_token(target_status);
    if task_lifecycle_transition_allowed(&current, &target) {
        return Ok(());
    }
    Err(task_lifecycle_disabled_reason(&current, &target))
}

fn task_reopen_action_allowed(
    selected: Option<&TaskTableRow>,
    permissions: &[String],
) -> Result<(), String> {
    task_selected_action_allowed(
        selected,
        permissions,
        "tasks.status",
        "Requires task status permission",
    )?;
    let Some(row) = selected else {
        return Err("Select a task first".to_string());
    };
    let current = task_lifecycle_status_token(&row.status);
    if task_lifecycle_transition_allowed(&current, "open") {
        Ok(())
    } else {
        Err(task_lifecycle_disabled_reason(&current, "open"))
    }
}

fn task_lifecycle_statuses() -> Vec<&'static str> {
    vec![
        "open",
        "assigned",
        "in_progress",
        "waiting",
        "blocked",
        "escalated",
        "completed",
        "canceled",
        "archived",
    ]
}

fn task_lifecycle_status_token(value: &str) -> String {
    match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "assign" => "assigned".to_string(),
        "started" | "working" => "in_progress".to_string(),
        "paused" | "pause" | "on_hold" => "waiting".to_string(),
        "escalate" => "escalated".to_string(),
        "complete" | "done" => "completed".to_string(),
        "cancelled" => "canceled".to_string(),
        "archive" | "closed" => "archived".to_string(),
        value => value.to_string(),
    }
}

fn task_lifecycle_transition_allowed(from: &str, to: &str) -> bool {
    let from = task_lifecycle_status_token(from);
    let to = task_lifecycle_status_token(to);
    if from == to {
        return false;
    }
    if !task_lifecycle_statuses().contains(&from.as_str())
        || !task_lifecycle_statuses().contains(&to.as_str())
    {
        return false;
    }
    match from.as_str() {
        "open" => matches!(
            to.as_str(),
            "assigned"
                | "in_progress"
                | "waiting"
                | "blocked"
                | "escalated"
                | "completed"
                | "canceled"
        ),
        "assigned" => matches!(
            to.as_str(),
            "open" | "in_progress" | "waiting" | "blocked" | "escalated" | "completed" | "canceled"
        ),
        "in_progress" => matches!(
            to.as_str(),
            "open" | "assigned" | "waiting" | "blocked" | "escalated" | "completed" | "canceled"
        ),
        "waiting" => matches!(
            to.as_str(),
            "open" | "assigned" | "in_progress" | "blocked" | "escalated" | "canceled"
        ),
        "blocked" => matches!(
            to.as_str(),
            "open" | "assigned" | "in_progress" | "waiting" | "escalated" | "canceled"
        ),
        "escalated" => matches!(
            to.as_str(),
            "open" | "assigned" | "in_progress" | "waiting" | "blocked" | "completed" | "canceled"
        ),
        "completed" | "canceled" => matches!(to.as_str(), "open" | "archived"),
        "archived" => false,
        _ => false,
    }
}

fn task_lifecycle_disabled_reason(from: &str, to: &str) -> String {
    match (from, to) {
        ("completed", "completed") => "Task is already complete",
        ("canceled", "canceled") => "Task is already canceled",
        ("archived", _) => "Archived tasks cannot be changed",
        ("completed", "canceled") => "Cannot cancel a completed task",
        ("canceled", "completed") => "Reopen task before completing",
        ("blocked", "completed") => "Resolve blocker before completing",
        (_, "open") => "Task is not closed",
        _ => "Status transition is not allowed",
    }
    .to_string()
}

fn task_action_allowed(
    available: bool,
    permissions: &[String],
    permission: &str,
    denied_reason: &str,
) -> Result<(), String> {
    if !available {
        return Err("Unavailable".to_string());
    }
    if has_task_permission(permissions, permission)
        || has_task_permission(permissions, "search.admin")
    {
        Ok(())
    } else {
        Err(denied_reason.to_string())
    }
}

fn task_summary_items(row: &TaskTableRow, permissions: &[String]) -> Vec<(String, String)> {
    let mut items = vec![
        ("Task".to_string(), task_summary_value(&row.id)),
        ("Title".to_string(), task_summary_value(&row.title)),
        ("Status".to_string(), task_summary_value(&row.status)),
        (
            "Priority".to_string(),
            task_summary_value(&row.priority_label),
        ),
        ("Type".to_string(), task_summary_value(&row.task_type_label)),
        ("Owner".to_string(), task_summary_value(&row.owner_label)),
        ("Queue".to_string(), task_summary_value(&row.queue_label)),
        ("Due".to_string(), task_summary_value(&row.due_label)),
        (
            "Rel Type".to_string(),
            task_summary_value(&row.related_type_label),
        ),
        ("Source".to_string(), task_summary_value(&row.source_label)),
        (
            "Related".to_string(),
            task_summary_value(&row.related_label),
        ),
    ];

    if has_task_permission(permissions, "search.admin") {
        items.push((
            "Creator".to_string(),
            task_summary_value(&row.created_by_label),
        ));
    }

    items.push((
        "Updated".to_string(),
        task_summary_value(&row.updated_label),
    ));
    if let Some(alert) = task_alert_state(row) {
        items.push(("Alert".to_string(), task_alert_action_label(&alert)));
    }
    items
}

fn task_summary_value(value: &str) -> String {
    let value = value.trim();
    if value.is_empty() || value == "-" {
        "Missing".to_string()
    } else {
        value.to_string()
    }
}

fn task_comment_items(
    row: &TaskTableRow,
    permissions: &[String],
    comments: &[TaskCommentRecord],
) -> Vec<(String, String)> {
    task_comment_items_with_loading(row, permissions, comments, false)
}

fn task_comment_items_with_loading(
    row: &TaskTableRow,
    permissions: &[String],
    comments: &[TaskCommentRecord],
    loading: bool,
) -> Vec<(String, String)> {
    let route = task_comments_api_route(row);
    if loading {
        return vec![
            ("State".to_string(), "Loading".to_string()),
            ("List".to_string(), format!("GET {route}")),
        ];
    }

    if comments.is_empty() {
        return vec![
            ("State".to_string(), "No comments".to_string()),
            ("List".to_string(), format!("GET {route}")),
            (
                "Create".to_string(),
                task_comment_create_route(&route, permissions),
            ),
        ];
    }

    let mut items = Vec::new();
    for comment in comments {
        items.push(("Author".to_string(), task_summary_value(&comment.author)));
        items.push((
            "Time".to_string(),
            task_summary_value(&compact_date(&comment.created_at)),
        ));
        items.push((
            "Body".to_string(),
            task_comment_body_label(comment, permissions),
        ));
        items.push((
            "Delete".to_string(),
            task_comment_delete_route(&route, comment, permissions),
        ));
    }
    items
}

fn task_comments_api_route(row: &TaskTableRow) -> String {
    format!("/api/tasks/{}/comments", row.id.trim())
}

fn task_comment_create_route(route: &str, permissions: &[String]) -> String {
    if task_comment_can_create(permissions) {
        format!("POST {route}")
    } else {
        "Not permitted".to_string()
    }
}

fn task_comment_delete_route(
    route: &str,
    comment: &TaskCommentRecord,
    permissions: &[String],
) -> String {
    if task_comment_can_delete(permissions) {
        format!("DELETE {route}/{}", comment.id.trim())
    } else {
        "Not permitted".to_string()
    }
}

fn task_comment_body_label(comment: &TaskCommentRecord, permissions: &[String]) -> String {
    let body = comment.body.trim();
    if body.is_empty() {
        return "Missing".to_string();
    }

    if task_comment_text_is_sensitive(body)
        || (comment.sensitive && !task_comment_can_view_sensitive(permissions))
    {
        "[redacted]".to_string()
    } else {
        body.to_string()
    }
}

fn task_comment_text_is_sensitive(value: &str) -> bool {
    let value = value.to_ascii_lowercase();
    if [
        "password",
        "passwd",
        "credential",
        "secret",
        "token",
        "bearer",
        "authorization",
        "api_key",
        "apikey",
        "cookie",
        "session",
        "internal note",
        "restricted",
        "contact",
        "email",
        "phone",
        "driver",
        "customer rate",
        "carrier cost",
        "gross margin",
        "invoice total",
        "billing amount",
        "financial",
        "bank account",
        "tax id",
    ]
    .iter()
    .any(|needle| value.contains(needle))
    {
        return true;
    }

    let has_email_shape = value.contains('@')
        && value
            .split('@')
            .nth(1)
            .is_some_and(|domain| domain.contains('.'));
    let has_currency_shape = value.contains('$')
        || value.contains(" usd")
        || value.starts_with("usd ")
        || value.contains(" eur")
        || value.starts_with("eur ");
    let digit_count = value.chars().filter(|ch| ch.is_ascii_digit()).count();
    let has_phone_shape = digit_count >= 10
        && value
            .chars()
            .all(|ch| ch.is_ascii_digit() || " +-().extx".contains(ch));

    has_email_shape || has_currency_shape || has_phone_shape
}

fn task_comment_can_create(permissions: &[String]) -> bool {
    has_task_permission(permissions, "tasks.comment")
        || has_task_permission(permissions, "tasks.admin")
        || has_task_permission(permissions, "search.admin")
}

fn task_comment_can_delete(permissions: &[String]) -> bool {
    has_task_permission(permissions, "tasks.admin")
        || has_task_permission(permissions, "search.admin")
}

fn task_comment_can_view_sensitive(permissions: &[String]) -> bool {
    has_task_permission(permissions, "tasks.admin")
        || has_task_permission(permissions, "search.admin")
}

fn task_activity_items(
    row: &TaskTableRow,
    activity: &[TaskActivityRecord],
) -> Vec<(String, String)> {
    let route = task_activity_api_route(row);
    if activity.is_empty() {
        return vec![
            ("State".to_string(), "No activity".to_string()),
            ("List".to_string(), format!("GET {route}")),
        ];
    }

    let mut sorted = activity.to_vec();
    sorted.sort_by(|left, right| {
        right
            .timestamp
            .cmp(&left.timestamp)
            .then_with(|| right.id.cmp(&left.id))
    });

    let mut items = Vec::new();
    for record in sorted {
        items.push((
            "Event".to_string(),
            task_activity_event_label(&record.event_kind),
        ));
        items.push((
            "Time".to_string(),
            task_summary_value(&compact_date(&record.timestamp)),
        ));
        items.push(("Actor".to_string(), task_summary_value(&record.actor)));
        items.push(("Source".to_string(), task_summary_value(&record.source)));
        items.push(("Detail".to_string(), task_activity_detail_label(&record)));
    }
    items
}

fn task_activity_api_route(row: &TaskTableRow) -> String {
    format!("/api/tasks/{}/activity", row.id.trim())
}

fn task_activity_event_label(event_kind: &str) -> String {
    match normalize_task_related_kind(event_kind).as_str() {
        "task_created" | "created" => "Created",
        "assignment_changed" | "assigned" | "reassigned" => "Assigned",
        "status_changed" | "status" => "Status",
        "priority_changed" | "priority" => "Priority",
        "due_date_changed" | "due_changed" | "due" => "Due date",
        "comment_added" | "comment_deleted" | "comment" => "Comment",
        "escalation_changed" | "escalated" | "escalation" => "Escalated",
        "related_entity_linked" | "related_entity_changed" | "related" => "Related",
        "task_completed" | "completed" => "Completed",
        _ => "Activity",
    }
    .to_string()
}

fn task_activity_detail_label(record: &TaskActivityRecord) -> String {
    let detail = record.detail.trim();
    if detail.is_empty() {
        return "Missing".to_string();
    }

    if record.sensitive || task_comment_text_is_sensitive(detail) {
        "[redacted]".to_string()
    } else {
        detail.to_string()
    }
}

fn task_link_items(
    row: &TaskTableRow,
    permissions: &[String],
    links: &[TaskLinkedRecord],
) -> Vec<(String, String)> {
    if links.is_empty() {
        return vec![
            ("State".to_string(), "No documents or messages".to_string()),
            (
                "Docs".to_string(),
                format!("GET {}", task_documents_api_route(row)),
            ),
            (
                "Msgs".to_string(),
                format!("GET {}", task_messages_api_route(row)),
            ),
            (
                "Link".to_string(),
                task_link_create_route(row, permissions)
                    .unwrap_or_else(|| "Not permitted".to_string()),
            ),
            (
                "Merge".to_string(),
                task_merge_route(row, permissions).unwrap_or_else(|| "Not permitted".to_string()),
            ),
        ];
    }

    let mut items = Vec::new();
    for link in links {
        let permitted = task_link_is_permitted(&link.link_kind, permissions);
        items.push(("Kind".to_string(), task_link_kind_label(&link.link_kind)));
        items.push(("Title".to_string(), task_summary_value(&link.label)));
        items.push((
            "Route".to_string(),
            if permitted {
                task_summary_value(&link.route_target)
            } else {
                "Not permitted".to_string()
            },
        ));
        items.push(("Body".to_string(), task_link_body_label(link, permitted)));
        items.push((
            "Act".to_string(),
            format!("GET {}", task_activity_api_route(row)),
        ));
    }
    items.push((
        "Link".to_string(),
        task_link_create_route(row, permissions).unwrap_or_else(|| "Not permitted".to_string()),
    ));
    items.push((
        "Merge".to_string(),
        task_merge_route(row, permissions).unwrap_or_else(|| "Not permitted".to_string()),
    ));
    items
}

fn task_documents_api_route(row: &TaskTableRow) -> String {
    format!("/api/tasks/{}/documents", row.id.trim())
}

fn task_messages_api_route(row: &TaskTableRow) -> String {
    format!("/api/tasks/{}/messages", row.id.trim())
}

fn task_link_create_route(row: &TaskTableRow, permissions: &[String]) -> Option<String> {
    if task_link_can_create(permissions) {
        Some(format!("POST /api/tasks/{}/links", row.id.trim()))
    } else {
        None
    }
}

fn task_merge_route(row: &TaskTableRow, permissions: &[String]) -> Option<String> {
    if task_merge_can_create(permissions) {
        Some(format!("POST /api/tasks/{}/merge", row.id.trim()))
    } else {
        None
    }
}

fn task_link_kind_label(kind: &str) -> String {
    match normalize_task_related_kind(kind).as_str() {
        "document" | "documents" => "Document",
        "message" | "messages" => "Message",
        _ => "Link",
    }
    .to_string()
}

fn task_link_body_label(link: &TaskLinkedRecord, permitted: bool) -> String {
    let body = link.body.trim();
    if body.is_empty() {
        return "Missing".to_string();
    }

    if !permitted || link.sensitive || task_comment_text_is_sensitive(body) {
        "[redacted]".to_string()
    } else {
        body.to_string()
    }
}

fn task_link_is_permitted(kind: &str, permissions: &[String]) -> bool {
    if has_task_permission(permissions, "tasks.admin")
        || has_task_permission(permissions, "search.admin")
    {
        return true;
    }

    match normalize_task_related_kind(kind).as_str() {
        "document" | "documents" | "message" | "messages" => {
            has_task_permission(permissions, "tasks.link")
                || has_task_permission(permissions, "search.documents")
        }
        _ => false,
    }
}

fn task_link_can_create(permissions: &[String]) -> bool {
    has_task_permission(permissions, "tasks.link")
        || has_task_permission(permissions, "tasks.update")
        || has_task_permission(permissions, "tasks.admin")
        || has_task_permission(permissions, "search.admin")
}

fn task_merge_can_create(permissions: &[String]) -> bool {
    has_task_permission(permissions, "tasks.update")
        || has_task_permission(permissions, "tasks.admin")
        || has_task_permission(permissions, "search.admin")
}

fn task_assignment_items(
    row: &TaskTableRow,
    permissions: &[String],
    history: &[TaskAssignmentRecord],
) -> Vec<(String, String)> {
    let mut items = vec![
        ("Owner".to_string(), task_summary_value(&row.owner_label)),
        ("Queue".to_string(), task_summary_value(&row.queue_label)),
        ("Q Owner".to_string(), task_queue_owner_label(row)),
    ];

    if let Some(alert) = task_unassigned_alert_label(row) {
        items.push(("Alert".to_string(), alert));
    }

    if history.is_empty() {
        items.push(("Hist".to_string(), "No history".to_string()));
        items.push((
            "List".to_string(),
            format!("GET {}", task_assignments_api_route(row)),
        ));
        items.push((
            "Handoff".to_string(),
            format!("GET {}", task_handoffs_api_route(row)),
        ));
        items.push((
            "Assign".to_string(),
            task_assignment_route(row, permissions).unwrap_or_else(|| "Not permitted".to_string()),
        ));
        items.push((
            "Hand".to_string(),
            task_handoff_route(row, permissions).unwrap_or_else(|| "Not permitted".to_string()),
        ));
        return items;
    }

    let mut sorted = history.to_vec();
    sorted.sort_by(|left, right| {
        right
            .timestamp
            .cmp(&left.timestamp)
            .then_with(|| right.id.cmp(&left.id))
    });

    for record in sorted {
        items.push((
            "Change".to_string(),
            format!(
                "{} {} -> {}",
                task_assignment_field_label(&record.field),
                task_summary_value(&record.from_value),
                task_summary_value(&record.to_value)
            ),
        ));
        items.push(("Actor".to_string(), task_summary_value(&record.actor)));
        items.push((
            "Time".to_string(),
            task_summary_value(&compact_date(&record.timestamp)),
        ));
        items.push((
            "Reason".to_string(),
            task_assignment_reason_label(&record.reason),
        ));
        items.push((
            "Act".to_string(),
            format!("GET {}", task_activity_api_route(row)),
        ));
    }

    items.push((
        "Handoff".to_string(),
        format!("GET {}", task_handoffs_api_route(row)),
    ));
    items.push((
        "Assign".to_string(),
        task_assignment_route(row, permissions).unwrap_or_else(|| "Not permitted".to_string()),
    ));
    items.push((
        "Hand".to_string(),
        task_handoff_route(row, permissions).unwrap_or_else(|| "Not permitted".to_string()),
    ));
    items
}

fn task_assignments_api_route(row: &TaskTableRow) -> String {
    format!("/api/tasks/{}/assignments", row.id.trim())
}

fn task_handoffs_api_route(row: &TaskTableRow) -> String {
    format!("/api/tasks/{}/handoffs", row.id.trim())
}

fn task_assignment_route(row: &TaskTableRow, permissions: &[String]) -> Option<String> {
    if task_assignment_can_reassign(permissions) {
        Some(format!("PATCH /api/tasks/{}/assignment", row.id.trim()))
    } else {
        None
    }
}

fn task_handoff_route(row: &TaskTableRow, permissions: &[String]) -> Option<String> {
    if task_assignment_can_reassign(permissions) {
        Some(format!("POST /api/tasks/{}/handoffs", row.id.trim()))
    } else {
        None
    }
}

fn task_assignment_can_reassign(permissions: &[String]) -> bool {
    has_task_permission(permissions, "tasks.assign")
        || has_task_permission(permissions, "tasks.admin")
        || has_task_permission(permissions, "search.admin")
}

fn task_assignment_field_label(field: &str) -> &'static str {
    match normalize_task_related_kind(field).as_str() {
        "queue" => "Queue",
        _ => "Owner",
    }
}

fn task_assignment_reason_label(reason: &str) -> String {
    let reason = reason.trim();
    if reason.is_empty() {
        return "Missing".to_string();
    }

    if task_comment_text_is_sensitive(reason) {
        "[redacted]".to_string()
    } else {
        reason.to_string()
    }
}

fn task_sla_items(
    row: &TaskTableRow,
    permissions: &[String],
    escalation: Option<&TaskEscalationRecord>,
) -> Vec<(String, String)> {
    let mut items = vec![
        ("State".to_string(), task_sla_state_label(&row.sla_label)),
        (
            "Owner".to_string(),
            escalation
                .map(|record| task_summary_value(&record.owner))
                .unwrap_or_else(|| "Missing".to_string()),
        ),
        (
            "Time".to_string(),
            escalation
                .map(|record| task_summary_value(&compact_date(&record.escalated_at)))
                .unwrap_or_else(|| "Missing".to_string()),
        ),
    ];

    if let Some(escalation) = escalation {
        items.push((
            "Reason".to_string(),
            task_escalation_reason_label(escalation),
        ));
    }

    if let Some(reason) = task_blocker_reason(row) {
        items.push(("Block".to_string(), reason.to_string()));
    }
    if let Some(route) = task_blocker_readiness_route(row, permissions) {
        items.push(("Ready".to_string(), format!("GET {route}")));
    }
    items.push((
        "Route".to_string(),
        format!("GET {}", task_sla_api_route(row)),
    ));
    if task_is_stale(row) {
        items.push(("Refresh".to_string(), task_refresh_route(row)));
    }
    items.push((
        "Esc".to_string(),
        task_escalation_route(row, permissions).unwrap_or_else(|| "Not permitted".to_string()),
    ));
    items
}

fn task_sla_api_route(row: &TaskTableRow) -> String {
    format!("/api/tasks/{}/sla", row.id.trim())
}

fn task_refresh_route(row: &TaskTableRow) -> String {
    format!("GET /api/dashboard/tasks?selected_id={}", row.id.trim())
}

fn task_escalation_route(row: &TaskTableRow, permissions: &[String]) -> Option<String> {
    if task_escalation_can_create(permissions) {
        Some(format!("POST /api/tasks/{}/escalations", row.id.trim()))
    } else {
        None
    }
}

fn task_escalation_can_create(permissions: &[String]) -> bool {
    has_task_permission(permissions, "tasks.escalate")
        || has_task_permission(permissions, "tasks.admin")
        || has_task_permission(permissions, "search.admin")
}

fn task_sla_state_label(value: &str) -> String {
    match normalize_task_related_kind(value).as_str() {
        "due_soon" => "Due soon",
        "overdue" => "Overdue",
        "no_due_date" => "No due date",
        "stale" => "Stale",
        "escalated" => "Escalated",
        "blocked" => "Blocked",
        "paused" | "waiting" => "Paused",
        "open" => "Open",
        "" => "Missing",
        _ => return task_related_kind_label(value),
    }
    .to_string()
}

fn task_sla_table_label(row: &TaskTableRow) -> String {
    if let Some(reason) = task_blocker_reason(row) {
        format!("{} - {}", row.sla_label.trim(), reason)
    } else {
        row.sla_label.clone()
    }
}

fn task_escalation_reason_label(record: &TaskEscalationRecord) -> String {
    let reason = record.reason.trim();
    if reason.is_empty() {
        return "Missing".to_string();
    }

    if record.sensitive || task_comment_text_is_sensitive(reason) {
        "[redacted]".to_string()
    } else {
        reason.to_string()
    }
}

fn task_related_snapshot_items(
    row: &TaskTableRow,
    permissions: &[String],
) -> Vec<(String, String)> {
    let kind = row.related_record_kind.trim();
    let record_id = row.related_record_id.trim();
    if kind.is_empty() || record_id.is_empty() {
        return vec![("State".to_string(), "Missing".to_string())];
    }

    vec![
        ("Kind".to_string(), task_related_snapshot_kind(row)),
        ("Record".to_string(), task_summary_value(&row.related_label)),
        ("Source".to_string(), task_summary_value(&row.source_label)),
        (
            "Route".to_string(),
            task_related_snapshot_route(row, permissions)
                .unwrap_or_else(|| "Not permitted".to_string()),
        ),
    ]
}

fn task_related_snapshot_kind(row: &TaskTableRow) -> String {
    let label = row.related_type_label.trim();
    if label.is_empty() || label == "-" {
        task_related_kind_label(&row.related_record_kind)
    } else {
        label.to_string()
    }
}

fn task_related_snapshot_route(row: &TaskTableRow, permissions: &[String]) -> Option<String> {
    let kind = normalize_task_related_kind(&row.related_record_kind);
    let record_id = row.related_record_id.trim();
    if record_id.is_empty() || !task_related_route_is_permitted(&kind, permissions) {
        return None;
    }

    match kind.as_str() {
        "load" => Some(format!("/loads/{record_id}")),
        "tracking" | "tracking_event" => Some(format!("/tracking/{record_id}")),
        "customer" => Some(format!("/customers/{record_id}")),
        "carrier" => Some(format!("/carriers/{record_id}")),
        "shipper" => Some(format!("/shippers/{record_id}")),
        "location" | "facility" => Some(format!("/locations/{record_id}")),
        "asset" => Some(format!("/assets/{record_id}")),
        "document" => Some(format!("/documents/{record_id}")),
        "invoice" | "accounting" => Some(format!("/accounting/invoices/{record_id}")),
        "claim" | "customer_claim" => Some(format!("/claims/{record_id}")),
        "edi" | "edi_tender" | "customer_tender" | "tender" => {
            Some(format!("/tenders/{record_id}"))
        }
        "ltl" | "ltl_order" => Some(format!("/ltl/orders/{record_id}")),
        "stloads" | "stloads_issue" | "stloads_sync_issue" | "loadboard" => {
            Some(format!("/load-boards/stloads/{record_id}"))
        }
        _ => None,
    }
}

fn task_related_route_is_permitted(kind: &str, permissions: &[String]) -> bool {
    if has_task_permission(permissions, "search.admin") {
        return true;
    }

    match kind {
        "load" | "tracking" | "tracking_event" | "edi" | "edi_tender" | "customer_tender"
        | "tender" | "ltl" | "ltl_order" | "stloads" | "stloads_issue" | "stloads_sync_issue"
        | "loadboard" => has_task_permission(permissions, "search.loads"),
        "document" => has_task_permission(permissions, "search.documents"),
        "invoice" | "accounting" | "claim" | "customer_claim" => {
            has_task_permission(permissions, "search.accounting")
        }
        "customer" | "carrier" | "shipper" | "location" | "facility" => {
            has_task_permission(permissions, "search.network")
        }
        "asset" => has_task_permission(permissions, "search.assets"),
        _ => false,
    }
}

fn normalize_task_related_kind(kind: &str) -> String {
    kind.trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .trim_matches('_')
        .to_string()
}

fn should_handle_task_shortcut(key: &str, editing: bool) -> bool {
    match key {
        "Escape" => true,
        "ArrowDown" | "ArrowUp" | "Enter" => !editing,
        _ => false,
    }
}

fn event_target_is_editable(event: &ev::KeyboardEvent) -> bool {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
        .map(|element| {
            let tag = element.tag_name().to_ascii_lowercase();
            matches!(tag.as_str(), "input" | "textarea" | "select")
                || element.has_attribute("contenteditable")
        })
        .unwrap_or(false)
}

fn task_page_label(filters: &TaskCommandFilters, next_cursor: Option<&str>) -> String {
    let current = task_current_cursor(filters);
    let limit = task_page_limit(filters).parse::<i64>().unwrap_or(50);
    let start = current + 1;
    let end = current + limit;
    if next_cursor.is_some() {
        format!("{start}-{end}")
    } else {
        format!("{start}+")
    }
}

fn task_decode_query_value(value: &str) -> String {
    let normalized = value.replace('+', " ");
    urlencoding::decode(&normalized)
        .map(|value| value.into_owned())
        .unwrap_or(normalized)
}

fn tasks_command_permissions(permissions: &[String]) -> TaskCommandPermissions {
    TaskCommandPermissions {
        can_filter: has_task_permission(permissions, "tasks.read")
            || has_task_permission(permissions, "search.read"),
        can_use_owner_filter: has_task_permission(permissions, "tasks.admin")
            || has_task_permission(permissions, "search.admin"),
        can_export: has_task_permission(permissions, "tasks.export")
            || has_task_permission(permissions, "search.export")
            || has_task_permission(permissions, "tasks.admin")
            || has_task_permission(permissions, "search.admin"),
        can_create: has_task_permission(permissions, "tasks.create")
            || has_task_permission(permissions, "tasks.admin")
            || has_task_permission(permissions, "search.admin"),
    }
}

fn task_create_command_payload(filters: &TaskCommandFilters) -> TaskCreateCommandPayload {
    let context = task_quick_create_context(filters);
    TaskCreateCommandPayload {
        title: task_quick_create_title(&context),
        entity_type: context.source_record_kind.clone(),
        task_type: Some(context.task_type),
        priority: Some(context.priority),
        queue: Some(context.queue),
        source_record_kind: context.source_record_kind,
        source_record_id: context.source_record_id,
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TaskQuickCreateContext {
    source_record_kind: Option<String>,
    source_record_id: Option<String>,
    task_type: String,
    priority: String,
    queue: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct TaskQuickCreateEntryContext {
    id: &'static str,
    label: &'static str,
    source: &'static str,
}

fn task_quick_create_contexts() -> &'static [TaskQuickCreateEntryContext] {
    &[
        TaskQuickCreateEntryContext {
            id: "global_header",
            label: "global header",
            source: "task",
        },
        TaskQuickCreateEntryContext {
            id: "command_center",
            label: "Command Center",
            source: "task",
        },
        TaskQuickCreateEntryContext {
            id: "loads",
            label: "Loads",
            source: "load",
        },
        TaskQuickCreateEntryContext {
            id: "tracking",
            label: "Tracking",
            source: "tracking",
        },
        TaskQuickCreateEntryContext {
            id: "documents",
            label: "Documents",
            source: "document",
        },
        TaskQuickCreateEntryContext {
            id: "edi_tenders",
            label: "EDI/Tenders",
            source: "edi_tender",
        },
        TaskQuickCreateEntryContext {
            id: "load_boards",
            label: "Load Boards",
            source: "loadboard",
        },
        TaskQuickCreateEntryContext {
            id: "ltl_orders",
            label: "LTL Orders",
            source: "ltl_order",
        },
        TaskQuickCreateEntryContext {
            id: "customers",
            label: "Customers",
            source: "customer",
        },
        TaskQuickCreateEntryContext {
            id: "carriers",
            label: "Carriers",
            source: "carrier",
        },
        TaskQuickCreateEntryContext {
            id: "shippers",
            label: "Shippers",
            source: "shipper",
        },
        TaskQuickCreateEntryContext {
            id: "locations",
            label: "Locations",
            source: "location",
        },
        TaskQuickCreateEntryContext {
            id: "assets",
            label: "Assets",
            source: "asset",
        },
        TaskQuickCreateEntryContext {
            id: "search",
            label: "Search",
            source: "task",
        },
    ]
}

fn task_quick_create_context(filters: &TaskCommandFilters) -> TaskQuickCreateContext {
    let source = task_quick_create_source_kind(filters).unwrap_or_else(|| "task".to_string());
    let source_id = task_quick_create_source_id(filters);
    let (task_type, priority, queue) = task_quick_create_defaults(&source);

    TaskQuickCreateContext {
        source_record_kind: Some(source),
        source_record_id: source_id,
        task_type: task_type.to_string(),
        priority: priority.to_string(),
        queue: queue.to_string(),
    }
}

fn task_quick_create_source_kind(filters: &TaskCommandFilters) -> Option<String> {
    let source = filters.source.trim().to_ascii_lowercase();
    let related = filters.related_type.trim().to_ascii_lowercase();
    let selected = filters.selected_id.trim();

    if !selected.is_empty() {
        return Some("task".to_string());
    }

    for value in [source.as_str(), related.as_str()] {
        let mapped = match value {
            "global_header" | "global" | "header" | "command_center" | "command-center"
            | "operations" | "operation" | "search" => Some("task"),
            "loads" | "load" => Some("load"),
            "tracking" => Some("tracking"),
            "documents" | "document" => Some("document"),
            "edi" | "edi_tenders" | "tenders" | "tender" => Some("edi_tender"),
            "loadboards" | "loadboard" | "load_boards" | "stloads" => Some("loadboard"),
            "ltl" | "ltl_orders" | "ltl_order" => Some("ltl_order"),
            "customers" | "customer" => Some("customer"),
            "carriers" | "carrier" => Some("carrier"),
            "shippers" | "shipper" => Some("shipper"),
            "locations" | "location" => Some("location"),
            "assets" | "asset" => Some("asset"),
            _ => None,
        };
        if let Some(mapped) = mapped {
            return Some(mapped.to_string());
        }
    }

    None
}

fn task_quick_create_source_id(filters: &TaskCommandFilters) -> Option<String> {
    task_selected_id_option(&filters.selected_id)
        .or_else(|| non_empty_string(&filters.related))
        .filter(|value| value.len() <= 120)
}

fn task_quick_create_defaults(source: &str) -> (&'static str, &'static str, &'static str) {
    match source {
        "tracking" => ("tracking_check", "high", "tracking"),
        "document" => ("document_request", "normal", "documents"),
        "edi_tender" => ("tender_follow_up", "high", "tenders"),
        "loadboard" => ("stloads_sync_issue", "high", "stloads_exceptions"),
        "ltl_order" => ("ltl_follow_up", "normal", "ltl"),
        "customer" => ("customer_update", "normal", "customer_service"),
        "carrier" => ("carrier_call", "normal", "carrier"),
        "shipper" => ("general_follow_up", "normal", "general"),
        "location" => ("general_follow_up", "normal", "general"),
        "asset" => ("compliance_review", "high", "compliance"),
        "load" => ("load_follow_up", "normal", "dispatch"),
        _ => ("general_follow_up", "normal", "general"),
    }
}

fn task_quick_create_title(context: &TaskQuickCreateContext) -> String {
    match context.source_record_kind.as_deref() {
        Some("tracking") => "New tracking follow-up".to_string(),
        Some("document") => "New document request".to_string(),
        Some("edi_tender") => "New tender follow-up".to_string(),
        Some("loadboard") => "New load board follow-up".to_string(),
        Some("ltl_order") => "New LTL follow-up".to_string(),
        Some("customer") => "New customer follow-up".to_string(),
        Some("carrier") => "New carrier follow-up".to_string(),
        Some("shipper") => "New shipper follow-up".to_string(),
        Some("location") => "New location follow-up".to_string(),
        Some("asset") => "New asset follow-up".to_string(),
        Some("load") => "New load follow-up".to_string(),
        _ => "New task".to_string(),
    }
}

fn non_empty_string(value: &str) -> Option<String> {
    let value = value
        .trim()
        .split_once('?')
        .map(|(id, _)| id)
        .unwrap_or_else(|| value.trim())
        .trim_matches('/')
        .trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

fn task_create_command_idempotency_key() -> String {
    format!(
        "tasks-command-create-{}-{}",
        js_sys::Date::now() as u64,
        (js_sys::Math::random() * 1_000_000.0) as u64
    )
}

fn task_service_level_widgets_visible(
    widgets: &[TaskServiceLevelWidgetContract],
    permissions: &[String],
) -> Vec<TaskServiceLevelWidgetContract> {
    if !tasks_command_permissions(permissions).can_filter {
        return Vec::new();
    }
    widgets
        .iter()
        .filter(|widget| !widget.route_target.trim().is_empty())
        .cloned()
        .collect()
}

fn task_service_level_widget_href(widget: &TaskServiceLevelWidgetContract) -> String {
    let route = widget.route_target.trim();
    if route.is_empty() {
        "/tasks".to_string()
    } else {
        route.to_string()
    }
}

fn task_data_quality_summary(dashboard: &TaskDataQualityDashboardContract) -> String {
    format!(
        "{} data quality issues, {} high severity",
        dashboard.issue_count, dashboard.high_severity_count
    )
}

fn task_data_quality_top_issues(
    dashboard: &TaskDataQualityDashboardContract,
) -> Vec<TaskDataQualityIssueContract> {
    dashboard.issues.iter().take(6).cloned().collect()
}

fn task_automation_kill_switch_summary(contract: &TaskAutomationKillSwitchContract) -> String {
    format!("{} task automation controls paused", contract.paused.len())
}

fn task_manual_task_continuity_label(enabled: bool) -> &'static str {
    if enabled {
        "Manual tasks available"
    } else {
        "Manual tasks paused"
    }
}

fn task_automation_label(value: &str) -> String {
    match value.trim() {
        "auto_created_tasks" => "Auto-created tasks",
        "escalation_automation" => "Escalations",
        "recurrence_generation" => "Recurrences",
        "webhook_publishing" => "Webhooks",
        "notification_automation" => "Notifications",
        _ => "Automation",
    }
    .to_string()
}

fn task_data_quality_severity_class(severity: &str) -> &'static str {
    match severity.trim().to_ascii_lowercase().as_str() {
        "critical" => "critical",
        "high" => "high",
        "medium" => "medium",
        _ => "low",
    }
}

fn task_data_quality_rule_label(value: &str) -> String {
    match value.trim() {
        "missing_owner" => "Missing owner",
        "missing_due_date" => "Missing due",
        "invalid_source_link" => "Invalid source",
        "orphaned_task" => "Orphaned task",
        "stale_blocked_state" => "Stale blocked",
        "overdue_without_owner" => "Overdue owner",
        "duplicate_candidate" => "Duplicate",
        "missing_required_evidence" => "Missing evidence",
        "failed_notification" => "Failed notify",
        _ => "Data quality",
    }
    .to_string()
}

fn task_widget_severity_class(severity: &str) -> &'static str {
    match severity.trim().to_ascii_lowercase().as_str() {
        "critical" => "critical",
        "high" => "high",
        "medium" => "medium",
        _ => "low",
    }
}

fn builtin_task_saved_views() -> Vec<TaskSavedView> {
    [
        ("my_tasks", "My Tasks"),
        ("team_queue", "Team Queue"),
        ("due_soon", "Due Soon"),
        ("overdue", "Overdue"),
        ("blocked", "Blocked"),
        ("stloads_issues", "STLoads Issues"),
        ("unassigned", "Unassigned"),
        ("escalated", "Escalated"),
        ("completed", "Completed"),
        ("archived", "Archived"),
    ]
    .into_iter()
    .map(|(id, label)| TaskSavedView {
        id: id.to_string(),
        label: label.to_string(),
        backend_view: id.to_string(),
        custom: false,
    })
    .collect()
}

fn all_task_saved_views(custom_views: &[TaskSavedView]) -> Vec<TaskSavedView> {
    let mut views = builtin_task_saved_views();
    views.extend(custom_views.iter().filter(|view| view.custom).cloned());
    views
}

fn task_saved_view_by_id(custom_views: &[TaskSavedView], id: &str) -> TaskSavedView {
    all_task_saved_views(custom_views)
        .into_iter()
        .find(|view| view.id == id)
        .unwrap_or_else(|| builtin_task_saved_views().remove(0))
}

fn build_custom_task_saved_view(label: &str, backend_view: &str) -> Option<TaskSavedView> {
    let label = label.trim();
    if label.is_empty() {
        return None;
    }

    Some(TaskSavedView {
        id: format!("custom-{}", task_storage_token(label)),
        label: label.chars().take(32).collect(),
        backend_view: backend_view.to_string(),
        custom: true,
    })
}

fn upsert_custom_task_saved_view(views: &mut Vec<TaskSavedView>, view: TaskSavedView) {
    views.retain(|existing| existing.id != view.id);
    views.push(view);
}

fn task_saved_view_storage_key(user_email: Option<&str>) -> String {
    format!(
        "sabertms.tasks.saved-views.{}",
        task_user_storage_scope(user_email)
    )
}

fn task_selected_view_storage_key(user_email: Option<&str>) -> String {
    format!(
        "sabertms.tasks.selected-view.{}",
        task_user_storage_scope(user_email)
    )
}

fn task_sort_storage_key(user_email: Option<&str>) -> String {
    format!(
        "sabertms.tasks.sort.{}",
        task_user_storage_scope(user_email)
    )
}

fn task_preferences_storage_key(user_email: Option<&str>) -> String {
    format!(
        "sabertms.tasks.preferences.{}",
        task_user_storage_scope(user_email)
    )
}

fn task_user_storage_scope(user_email: Option<&str>) -> String {
    user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.to_ascii_lowercase())
        .unwrap_or_else(|| "workspace".to_string())
}

fn task_storage_token(value: &str) -> String {
    let token = value
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '-' })
        .collect::<String>()
        .trim_matches('-')
        .to_string();

    if token.is_empty() {
        "view".to_string()
    } else {
        token
    }
}

fn read_selected_task_view(user_email: Option<&str>) -> String {
    read_local_storage_value(&task_selected_view_storage_key(user_email))
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_TASK_SAVED_VIEW_ID.to_string())
}

fn write_selected_task_view(user_email: Option<&str>, selected_view: &str) {
    write_local_storage_value(&task_selected_view_storage_key(user_email), selected_view);
}

fn read_task_sort(user_email: Option<&str>) -> String {
    read_local_storage_value(&task_sort_storage_key(user_email))
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_default()
}

fn write_task_sort(user_email: Option<&str>, sort: &str) {
    write_local_storage_value(&task_sort_storage_key(user_email), sort.trim());
}

fn read_custom_task_saved_views(user_email: Option<&str>) -> Vec<TaskSavedView> {
    read_local_storage_value(&task_saved_view_storage_key(user_email))
        .and_then(|value| serde_json::from_str::<Vec<TaskSavedView>>(&value).ok())
        .unwrap_or_default()
        .into_iter()
        .filter(|view| view.custom && !view.label.trim().is_empty())
        .collect()
}

fn write_custom_task_saved_views(user_email: Option<&str>, views: &[TaskSavedView]) {
    if let Ok(value) = serde_json::to_string(views) {
        write_local_storage_value(&task_saved_view_storage_key(user_email), &value);
    }
}

fn task_default_user_preferences() -> TaskUserPreferences {
    TaskUserPreferences {
        column_ids: default_task_column_ids(),
        density: DEFAULT_TASK_DENSITY.to_string(),
        selected_view: DEFAULT_TASK_SAVED_VIEW_ID.to_string(),
        sort: String::new(),
        filters: TaskCommandFilters::default(),
        inspector_width_px: DEFAULT_TASK_INSPECTOR_WIDTH_PX,
        custom_views: Vec::new(),
    }
}

fn task_reset_user_preferences() -> TaskUserPreferences {
    task_default_user_preferences()
}

fn default_task_column_ids() -> Vec<String> {
    TASK_TABLE_COLUMNS
        .iter()
        .map(|column| column.id.to_string())
        .collect()
}

fn normalize_task_density(value: &str) -> String {
    match value.trim().to_ascii_lowercase().as_str() {
        "comfortable" => "comfortable".to_string(),
        _ => DEFAULT_TASK_DENSITY.to_string(),
    }
}

fn normalize_task_sort_token(value: &str) -> Option<String> {
    match value.trim() {
        "priority_desc" | "priority_asc" | "due_asc" | "due_desc" | "status_asc"
        | "status_desc" | "owner_asc" | "owner_desc" | "queue_asc" | "queue_desc"
        | "related_asc" | "related_desc" | "source_asc" | "source_desc" | "updated_desc"
        | "updated_asc" | "sla_desc" | "sla_asc" => Some(value.trim().to_string()),
        _ => None,
    }
}

fn normalize_task_inspector_width(width: u16) -> u16 {
    width.clamp(MIN_TASK_INSPECTOR_WIDTH_PX, MAX_TASK_INSPECTOR_WIDTH_PX)
}

fn normalize_task_column_ids(columns: Vec<String>) -> Vec<String> {
    let allowed = default_task_column_ids();
    let mut normalized = columns
        .into_iter()
        .filter(|column| allowed.contains(column))
        .fold(Vec::<String>::new(), |mut acc, column| {
            if !acc.contains(&column) {
                acc.push(column);
            }
            acc
        });
    if normalized.is_empty() {
        normalized = allowed;
    }
    normalized
}

fn task_local_user_preferences(user_email: Option<&str>) -> TaskUserPreferences {
    read_local_storage_value(&task_preferences_storage_key(user_email))
        .and_then(|value| serde_json::from_str::<TaskUserPreferences>(&value).ok())
        .map(normalize_task_user_preferences)
        .unwrap_or_else(|| {
            let mut preferences = task_default_user_preferences();
            preferences.selected_view = read_selected_task_view(user_email);
            preferences.sort = read_task_sort(user_email);
            preferences.filters.sort = preferences.sort.clone();
            preferences.custom_views = read_custom_task_saved_views(user_email);
            preferences
        })
}

fn normalize_task_user_preferences(mut preferences: TaskUserPreferences) -> TaskUserPreferences {
    preferences.column_ids = normalize_task_column_ids(preferences.column_ids);
    preferences.density = normalize_task_density(&preferences.density);
    if preferences.selected_view.trim().is_empty() {
        preferences.selected_view = DEFAULT_TASK_SAVED_VIEW_ID.to_string();
    }
    preferences.sort = normalize_task_sort_token(&preferences.sort).unwrap_or_default();
    preferences.filters.sort = preferences.sort.clone();
    preferences.inspector_width_px = normalize_task_inspector_width(preferences.inspector_width_px);
    preferences.custom_views = preferences
        .custom_views
        .into_iter()
        .filter(|view| view.custom && !view.label.trim().is_empty())
        .collect();
    preferences
}

fn task_filters_with_preferences(
    query: &str,
    preferences: &TaskUserPreferences,
) -> TaskCommandFilters {
    let mut filters = task_filters_from_query_string(query);
    if query.trim().is_empty() {
        filters = preferences.filters.clone();
    }
    if filters.sort.trim().is_empty() {
        filters.sort = preferences.sort.clone();
    }
    filters
}

fn task_preferences_from_dashboard(
    preferences: TaskDashboardPreferences,
    fallback: &TaskUserPreferences,
) -> TaskUserPreferences {
    let mut restored = fallback.clone();
    if let Some(density) = preferences.density {
        restored.density = normalize_task_density(&density);
    }
    if !preferences.columns.is_empty() {
        restored.column_ids = normalize_task_column_ids(preferences.columns);
    }
    if let Some(width) = preferences.inspector_width_px {
        restored.inspector_width_px = normalize_task_inspector_width(width);
    }
    restored.custom_views = task_custom_views_from_dashboard(&preferences.saved_layouts);
    for token in preferences.open_sections {
        apply_task_preference_token(&mut restored, &token);
    }
    normalize_task_user_preferences(restored)
}

fn task_preferences_to_dashboard(preferences: &TaskUserPreferences) -> TaskDashboardPreferences {
    let preferences = normalize_task_user_preferences(preferences.clone());
    let mut open_sections = vec![
        format!("tasks.selected_view:{}", preferences.selected_view),
        format!("tasks.sort:{}", preferences.sort),
    ];
    open_sections.extend(task_filter_preference_tokens(&preferences.filters));
    TaskDashboardPreferences {
        density: Some(preferences.density),
        columns: preferences.column_ids,
        open_sections,
        inspector_width_px: Some(preferences.inspector_width_px),
        saved_layouts: preferences
            .custom_views
            .iter()
            .map(task_custom_view_to_dashboard_layout)
            .collect(),
        ..Default::default()
    }
}

fn task_filter_preference_tokens(filters: &TaskCommandFilters) -> Vec<String> {
    [
        ("q", filters.query.as_str()),
        ("owner", filters.owner.as_str()),
        ("status", filters.status.as_str()),
        ("priority", filters.priority.as_str()),
        ("queue", filters.queue.as_str()),
        ("due", filters.due.as_str()),
        ("type", filters.task_type.as_str()),
        ("source", filters.source.as_str()),
        ("related_type", filters.related_type.as_str()),
        ("related", filters.related.as_str()),
        ("team", filters.team.as_str()),
        ("customer", filters.customer.as_str()),
        ("carrier", filters.carrier.as_str()),
        ("blocker", filters.blocker.as_str()),
        ("watcher", filters.watcher.as_str()),
        ("created", filters.created.as_str()),
        ("created_from", filters.created_from.as_str()),
        ("created_to", filters.created_to.as_str()),
        ("format", filters.export_format.as_str()),
        ("sla", filters.sla.as_str()),
        ("escalation", filters.escalation.as_str()),
    ]
    .into_iter()
    .filter(|(_, value)| !value.trim().is_empty())
    .map(|(key, value)| format!("tasks.filter.{key}:{}", urlencoding::encode(value.trim())))
    .collect()
}

fn apply_task_preference_token(preferences: &mut TaskUserPreferences, token: &str) {
    if let Some(value) = token.strip_prefix("tasks.selected_view:") {
        if !value.trim().is_empty() {
            preferences.selected_view = value.trim().to_string();
        }
    } else if let Some(value) = token.strip_prefix("tasks.sort:") {
        preferences.sort = normalize_task_sort_token(value).unwrap_or_default();
        preferences.filters.sort = preferences.sort.clone();
    } else if let Some(rest) = token.strip_prefix("tasks.filter.") {
        if let Some((field, value)) = rest.split_once(':') {
            let value = task_decode_query_value(value);
            apply_task_filter_preference(&mut preferences.filters, field, value);
        }
    }
}

fn apply_task_filter_preference(filters: &mut TaskCommandFilters, field: &str, value: String) {
    match field {
        "q" => filters.query = value,
        "owner" => filters.owner = value,
        "status" => filters.status = value,
        "priority" => filters.priority = value,
        "queue" => filters.queue = value,
        "due" => filters.due = value,
        "type" => filters.task_type = value,
        "source" => filters.source = value,
        "related_type" => filters.related_type = value,
        "related" => filters.related = value,
        "team" => filters.team = value,
        "customer" => filters.customer = value,
        "carrier" => filters.carrier = value,
        "blocker" => filters.blocker = value,
        "watcher" => filters.watcher = value,
        "created" => filters.created = value,
        "created_from" => filters.created_from = value,
        "created_to" => filters.created_to = value,
        "format" => filters.export_format = value,
        "sla" => filters.sla = value,
        "escalation" => filters.escalation = value,
        _ => {}
    }
}

fn task_custom_views_from_dashboard(layouts: &[TaskDashboardSavedLayout]) -> Vec<TaskSavedView> {
    layouts
        .iter()
        .filter_map(|layout| {
            layout
                .id
                .strip_prefix("tasks-view-")
                .map(|id| TaskSavedView {
                    id: id.to_string(),
                    label: layout.label.clone(),
                    backend_view: layout
                        .sections
                        .first()
                        .cloned()
                        .unwrap_or_else(|| DEFAULT_TASK_SAVED_VIEW_ID.to_string()),
                    custom: true,
                })
        })
        .collect()
}

fn task_custom_view_to_dashboard_layout(view: &TaskSavedView) -> TaskDashboardSavedLayout {
    TaskDashboardSavedLayout {
        id: format!("tasks-view-{}", view.id),
        label: view.label.clone(),
        sections: vec![view.backend_view.clone()],
        immutable: false,
    }
}

fn write_task_user_preferences(user_email: Option<&str>, preferences: &TaskUserPreferences) {
    if let Ok(value) = serde_json::to_string(preferences) {
        write_local_storage_value(&task_preferences_storage_key(user_email), &value);
    }
    write_selected_task_view(user_email, &preferences.selected_view);
    write_task_sort(user_email, &preferences.sort);
    write_custom_task_saved_views(user_email, &preferences.custom_views);
}

fn persist_task_user_preferences(user_email: Option<&str>, preferences: &TaskUserPreferences) {
    write_task_user_preferences(user_email, preferences);
    let payload = task_preferences_to_dashboard(preferences);
    spawn_local(async move {
        let Ok(request) = Request::put(TASK_PREFERENCES_ROUTE)
            .header(TASK_CSRF_HEADER, TASK_DASHBOARD_CSRF_TOKEN)
            .json(&payload)
        else {
            return;
        };
        let _ = request.send().await;
    });
}

fn toggle_task_preference_column(columns: &mut Vec<String>, column_id: &str) {
    if columns.iter().any(|column| column == column_id) {
        if columns.len() > 1 {
            columns.retain(|column| column != column_id);
        }
    } else if default_task_column_ids()
        .iter()
        .any(|allowed| allowed == column_id)
    {
        columns.push(column_id.to_string());
    }
}

#[cfg(target_arch = "wasm32")]
fn read_local_storage_value(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_local_storage_value(_key: &str) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_local_storage_value(key: &str, value: &str) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, value);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_local_storage_value(_key: &str, _value: &str) {}

fn visible_task_table_columns(permissions: &[String]) -> Vec<TaskTableColumn> {
    TASK_TABLE_COLUMNS
        .iter()
        .copied()
        .filter(|column| {
            column
                .permission
                .is_none_or(|permission| has_task_permission(permissions, permission))
        })
        .collect()
}

fn visible_task_table_columns_for_preferences(
    permissions: &[String],
    preferred_columns: &[String],
) -> Vec<TaskTableColumn> {
    let preferred = normalize_task_column_ids(preferred_columns.to_vec());
    let columns = visible_task_table_columns(permissions)
        .into_iter()
        .filter(|column| preferred.iter().any(|id| id == column.id))
        .collect::<Vec<_>>();
    if columns.is_empty() {
        visible_task_table_columns(permissions)
    } else {
        columns
    }
}

fn has_task_permission(permissions: &[String], permission: &str) -> bool {
    let requested = permission.trim().to_ascii_lowercase();
    permissions
        .iter()
        .map(|value| value.trim().to_ascii_lowercase())
        .any(|value| {
            value == requested
                || task_permission_aliases(&requested)
                    .iter()
                    .any(|alias| value == *alias)
        })
}

fn task_permission_aliases(permission: &str) -> &'static [&'static str] {
    match permission {
        "tasks.read" => &["search.read"],
        "search.read" => &["tasks.read"],
        "tasks.create" => &["search.admin"],
        "tasks.update" => &[
            "tasks.status",
            "tasks.priority",
            "tasks.due_date",
            "search.admin",
        ],
        "tasks.assign" => &["search.admin"],
        "tasks.status" => &["tasks.update", "search.admin"],
        "tasks.priority" => &["tasks.update", "search.admin"],
        "tasks.due_date" => &["tasks.update", "search.admin"],
        "tasks.comment" => &["search.admin"],
        "tasks.link" => &["search.documents", "search.admin"],
        "tasks.escalate" => &["search.admin"],
        "tasks.export" => &["search.export", "search.admin"],
        "tasks.bulk" => &["search.admin"],
        "tasks.admin" => &["search.admin"],
        "search.admin" => &["tasks.admin"],
        "search.export" => &["tasks.export"],
        "search.documents" => &["tasks.link"],
        _ => &[],
    }
}

fn task_rows_from_response(response: TaskListContract) -> Vec<TaskTableRow> {
    response.tasks.into_iter().map(TaskTableRow::from).collect()
}

impl From<TaskListRecord> for TaskTableRow {
    fn from(record: TaskListRecord) -> Self {
        let inferred_task_type = inferred_task_type_source(&record);
        let task_type = record.task_type.as_deref().unwrap_or(&inferred_task_type);
        let related_record_kind = record.source_record_kind.unwrap_or_default();
        let related_record_id = record.source_record_id.unwrap_or_default();
        Self {
            id: record.id,
            title: record.title,
            status: record.status,
            task_type_label: task_type_label(
                normalize_task_type_token(task_type).unwrap_or("load_follow_up"),
            ),
            priority_label: task_priority_label(record.priority.as_deref()),
            owner_label: optional_value(record.owner),
            queue_label: optional_value(record.queue),
            due_label: record
                .due_at
                .as_deref()
                .map(compact_date)
                .unwrap_or_else(|| "-".to_string()),
            related_type_label: if related_record_kind.trim().is_empty() {
                "-".to_string()
            } else {
                task_related_kind_label(&related_record_kind)
            },
            related_record_kind: related_record_kind.clone(),
            related_record_id: related_record_id.clone(),
            related_label: task_related_label(
                Some(related_record_kind.as_str()),
                Some(related_record_id.as_str()),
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
            sensitivity_labels: task_visible_sensitivity_labels(&record.sensitivity_labels),
            route_target: record.route_target,
        }
    }
}

fn task_visible_sensitivity_labels(labels: &[String]) -> Vec<String> {
    labels
        .iter()
        .filter_map(|label| task_sensitivity_label(label).map(str::to_string))
        .collect()
}

fn task_sensitivity_label(value: &str) -> Option<&'static str> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "strategic" | "strategic_account" => Some("Strategic"),
        "vip" => Some("VIP"),
        "restricted" => Some("Restricted"),
        "escalated" => Some("Escalated"),
        "payment_risk" | "payment" => Some("Payment risk"),
        "compliance_sensitive" | "compliance" => Some("Compliance"),
        "privacy_sensitive" | "privacy" => Some("Privacy"),
        _ => None,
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
    let normalized = normalize_task_related_kind(kind);
    let label = match normalized.as_str() {
        "edi" | "edi_tender" | "customer_tender" | "tender" => "EDI tender",
        "ltl" | "ltl_order" => "LTL order",
        "loadboard" | "stloads" | "stloads_issue" | "stloads_sync_issue" => "Load board post",
        "customer_claim" | "claim" => "Claim",
        "tracking_event" | "tracking" => "Tracking",
        "shipper" => "Shipper",
        "location" | "facility" => "Location",
        "asset" => "Asset",
        _ => "",
    };
    if !label.is_empty() {
        return label.to_string();
    }

    let mut chars = normalized.replace('_', " ").chars().collect::<Vec<_>>();
    if let Some(first) = chars.first_mut() {
        first.make_ascii_uppercase();
    }
    chars.into_iter().collect()
}

#[cfg(test)]
fn task_type_taxonomy_tokens() -> Vec<&'static str> {
    vec![
        "load_follow_up",
        "carrier_call",
        "customer_update",
        "tracking_check",
        "document_request",
        "billing_review",
        "rate_confirmation",
        "stloads_sync_issue",
        "exception_resolution",
        "claim_osd_follow_up",
        "internal_admin",
    ]
}

fn normalize_task_type_token(value: &str) -> Option<&'static str> {
    let token = value
        .trim()
        .to_ascii_lowercase()
        .replace("st loads", "stloads")
        .replace("os&d", "osd")
        .replace("o s d", "osd")
        .replace(|ch: char| !ch.is_ascii_alphanumeric(), "_")
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_");

    match token.as_str() {
        "load" | "load_followup" | "load_follow_up" | "follow_up" => Some("load_follow_up"),
        "carrier" | "carrier_call" | "call_carrier" => Some("carrier_call"),
        "customer" | "customer_update" | "customer_follow_up" => Some("customer_update"),
        "tracking" | "tracking_check" | "check_call" | "carrier_check_call" => {
            Some("tracking_check")
        }
        "document" | "document_request" | "documents" | "doc_request" => Some("document_request"),
        "billing" | "billing_review" | "accounting" | "invoice" => Some("billing_review"),
        "rate_confirmation" | "rate_confirm" | "ratecon" => Some("rate_confirmation"),
        "stloads" | "stloads_issue" | "stloads_sync" | "stloads_sync_issue" => {
            Some("stloads_sync_issue")
        }
        "exception" | "exception_resolution" | "resolve_exception" => Some("exception_resolution"),
        "claim" | "osd" | "claim_osd" | "claim_osd_follow_up" | "osd_follow_up" => {
            Some("claim_osd_follow_up")
        }
        "internal" | "internal_admin" | "admin" => Some("internal_admin"),
        _ => None,
    }
}

fn task_type_label(token: &str) -> String {
    match normalize_task_type_token(token).unwrap_or("load_follow_up") {
        "load_follow_up" => "Load follow-up",
        "carrier_call" => "Carrier call",
        "customer_update" => "Customer update",
        "tracking_check" => "Tracking check",
        "document_request" => "Document request",
        "billing_review" => "Billing review",
        "rate_confirmation" => "Rate confirmation",
        "stloads_sync_issue" => "STLoads sync issue",
        "exception_resolution" => "Exception resolution",
        "claim_osd_follow_up" => "Claim/OS&D follow-up",
        "internal_admin" => "Internal admin",
        _ => "Load follow-up",
    }
    .to_string()
}

#[cfg(test)]
fn task_priority_tokens() -> Vec<&'static str> {
    vec!["critical", "high", "normal", "low"]
}

fn normalize_task_priority_token(value: &str) -> Option<&'static str> {
    match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "critical" | "urgent" | "escalated" | "p0" => Some("critical"),
        "high" | "p1" => Some("high"),
        "normal" | "medium" | "standard" | "p2" => Some("normal"),
        "low" | "deferred" | "p3" => Some("low"),
        _ => None,
    }
}

fn task_priority_label(value: Option<&str>) -> String {
    match value.and_then(normalize_task_priority_token) {
        Some("critical") => "critical",
        Some("high") => "high",
        Some("normal") => "normal",
        Some("low") => "low",
        _ => "normal",
    }
    .to_string()
}

fn task_priority_rank(value: &str) -> u8 {
    match normalize_task_priority_token(value).unwrap_or("normal") {
        "critical" => 4,
        "high" => 3,
        "normal" => 2,
        "low" => 1,
        _ => 2,
    }
}

#[cfg(test)]
fn task_due_filter_tokens() -> Vec<&'static str> {
    vec![
        "overdue",
        "due_soon",
        "today",
        "tomorrow",
        "this_week",
        "no_due_date",
    ]
}

fn task_is_stale(row: &TaskTableRow) -> bool {
    normalize_task_related_kind(&row.sla_label) == "stale"
}

fn task_is_blocking(row: &TaskTableRow) -> bool {
    normalize_task_related_kind(&row.sla_label) == "blocked"
        || (normalize_task_related_kind(&row.status) == "blocked"
            && task_blocker_category(row).is_some())
}

fn task_blocker_category(row: &TaskTableRow) -> Option<&'static str> {
    let task_type = normalize_task_type_token(&row.task_type_label).unwrap_or("load_follow_up");
    let source = normalize_task_related_kind(&row.source_label);
    let related = normalize_task_related_kind(&row.related_record_kind);
    let queue = normalize_task_related_kind(&row.queue_label);
    let title = normalize_task_related_kind(&row.title);

    if task_type == "document_request" || related == "document" || queue.contains("document") {
        return Some("documents");
    }
    if task_type == "billing_review"
        || matches!(related.as_str(), "invoice" | "accounting")
        || queue.contains("billing")
        || queue.contains("accounting")
        || title.contains("billing")
        || title.contains("invoice")
    {
        return Some("billing");
    }
    if task_type == "tracking_check" || queue.contains("tracking") || title.contains("tracking") {
        return Some("tracking");
    }
    if task_type == "stloads_sync_issue"
        || source == "stloads"
        || queue.contains("stloads")
        || title.contains("stloads")
    {
        return Some("stloads_sync");
    }
    if related == "load"
        && (queue.contains("close")
            || title.contains("close")
            || title.contains("closeout")
            || title.contains("load_close"))
    {
        return Some("load_close");
    }
    None
}

fn task_blocker_reason(row: &TaskTableRow) -> Option<&'static str> {
    if !task_is_blocking(row) {
        return None;
    }

    match task_blocker_category(row)? {
        "load_close" => Some("Load close blocked"),
        "billing" => Some("Billing blocked"),
        "documents" => Some("Documents blocked"),
        "tracking" => Some("Tracking blocked"),
        "stloads_sync" => Some("STLoads sync blocked"),
        _ => None,
    }
}

fn task_blocker_readiness_route(row: &TaskTableRow, permissions: &[String]) -> Option<String> {
    let record_id = row.related_record_id.trim();
    if record_id.is_empty() {
        return None;
    }

    match task_blocker_category(row)? {
        "stloads_sync" if task_related_route_is_permitted("loadboard", permissions) => {
            Some(format!("/load-boards/stloads/{record_id}"))
        }
        "documents" if task_related_route_is_permitted("document", permissions) => {
            Some(format!("/documents/{record_id}"))
        }
        "billing" if task_related_route_is_permitted("invoice", permissions) => {
            Some(format!("/accounting/invoices/{record_id}"))
        }
        "load_close" | "tracking" if task_related_route_is_permitted("load", permissions) => {
            Some(format!("/loads/{record_id}"))
        }
        _ => None,
    }
}

fn task_is_unassigned(row: &TaskTableRow) -> bool {
    let owner = row.owner_label.trim();
    owner.is_empty() || matches!(owner, "-" | "Unassigned" | "Missing")
}

fn task_queue_owner_label(row: &TaskTableRow) -> String {
    if task_is_unassigned(row) {
        "Unassigned".to_string()
    } else {
        task_summary_value(&row.owner_label)
    }
}

fn task_unassigned_queue_summary(rows: &[TaskTableRow]) -> String {
    let unassigned_count = rows.iter().filter(|row| task_is_unassigned(row)).count();
    let priority_count = rows
        .iter()
        .filter(|row| task_is_high_priority_unassigned(row))
        .count();
    format!("Unassigned {unassigned_count} | Priority {priority_count}")
}

fn task_unassigned_alert_label(row: &TaskTableRow) -> Option<String> {
    if !task_is_high_priority_unassigned(row) {
        return None;
    }

    let priority = task_priority_label(Some(&row.priority_label));
    let mut chars = priority.chars();
    let label = chars
        .next()
        .map(|first| format!("{}{}", first.to_ascii_uppercase(), chars.as_str()))
        .unwrap_or_else(|| "High".to_string());
    Some(format!("{label} unassigned"))
}

fn task_is_high_priority_unassigned(row: &TaskTableRow) -> bool {
    task_priority_rank(&row.priority_label) >= task_priority_rank("high") && task_is_unassigned(row)
}

fn task_alert_state(row: &TaskTableRow) -> Option<TaskAlertState> {
    let sla = normalize_task_related_kind(&row.sla_label);
    if task_is_blocking(row) {
        let task_type = normalize_task_type_token(&row.task_type_label).unwrap_or("load_follow_up");
        return Some(TaskAlertState {
            category: "blocked",
            label: task_blocker_reason(row).unwrap_or("Blocked").to_string(),
            route: format!(
                "/tasks?sla=blocked&type={task_type}&selected_id={}&inspector=open",
                row.id.trim()
            ),
        });
    }
    if sla == "overdue" {
        return Some(TaskAlertState {
            category: "overdue",
            label: "Overdue".to_string(),
            route: format!(
                "/tasks?sla=overdue&selected_id={}&inspector=open",
                row.id.trim()
            ),
        });
    }
    if task_is_high_priority_unassigned(row) {
        return Some(TaskAlertState {
            category: "unassigned_priority",
            label: "Priority unassigned".to_string(),
            route: format!(
                "/tasks?view=unassigned&priority={}&selected_id={}&inspector=open",
                task_priority_label(Some(&row.priority_label)),
                row.id.trim()
            ),
        });
    }
    if sla == "stale" {
        return Some(TaskAlertState {
            category: "stale",
            label: "Stale".to_string(),
            route: format!(
                "/tasks?sla=stale&selected_id={}&inspector=open",
                row.id.trim()
            ),
        });
    }
    if task_is_escalated(row) {
        return Some(TaskAlertState {
            category: "escalated",
            label: "Escalated".to_string(),
            route: format!(
                "/tasks?escalation=escalated&selected_id={}&inspector=open",
                row.id.trim()
            ),
        });
    }
    if sla == "due_soon" {
        return Some(TaskAlertState {
            category: "due_soon",
            label: "Due soon".to_string(),
            route: format!(
                "/tasks?sla=due_soon&selected_id={}&inspector=open",
                row.id.trim()
            ),
        });
    }
    None
}

fn task_is_escalated(row: &TaskTableRow) -> bool {
    normalize_task_related_kind(&row.sla_label) == "escalated"
        || normalize_task_related_kind(&row.status).contains("escalat")
        || normalize_task_related_kind(&row.queue_label).contains("escalat")
}

fn task_alert_action_label(alert: &TaskAlertState) -> String {
    format!("{} -> {}", alert.label, alert.route)
}

fn task_alert_summary(rows: &[TaskTableRow]) -> String {
    let mut total = 0;
    let mut blocked = 0;
    let mut escalated = 0;
    for row in rows {
        if let Some(alert) = task_alert_state(row) {
            total += 1;
            if alert.category == "blocked" {
                blocked += 1;
            }
            if alert.category == "escalated" {
                escalated += 1;
            }
        }
    }
    format!("Alerts {total} | Blocked {blocked} | Esc {escalated}")
}

#[cfg(test)]
fn task_type_is_permitted(task_type: &str, permissions: &[String]) -> bool {
    if has_task_permission(permissions, "search.admin") {
        return true;
    }

    match normalize_task_type_token(task_type).unwrap_or("load_follow_up") {
        "document_request" => has_task_permission(permissions, "search.documents"),
        "billing_review" | "claim_osd_follow_up" => {
            has_task_permission(permissions, "search.accounting")
        }
        "stloads_sync_issue" | "exception_resolution" | "rate_confirmation" => {
            has_task_permission(permissions, "search.loads")
        }
        "internal_admin" => false,
        _ => has_task_permission(permissions, "search.read"),
    }
}

fn inferred_task_type_source(record: &TaskListRecord) -> String {
    let source = record.source.as_deref().unwrap_or_default();
    let kind = record.source_record_kind.as_deref().unwrap_or_default();
    let title = record.title.as_str();
    let combined = format!("{source} {kind} {title}");
    let lower = combined.to_ascii_lowercase();

    if lower.contains("stloads") {
        "stloads_sync_issue"
    } else if lower.contains("rate confirmation") || lower.contains("rate con") {
        "rate_confirmation"
    } else if lower.contains("claim") || lower.contains("os&d") || lower.contains("osd") {
        "claim_osd_follow_up"
    } else if kind.eq_ignore_ascii_case("document") || lower.contains("document") {
        "document_request"
    } else if matches!(kind.to_ascii_lowercase().as_str(), "invoice" | "accounting")
        || lower.contains("billing")
    {
        "billing_review"
    } else if lower.contains("carrier") {
        "carrier_call"
    } else if lower.contains("customer") {
        "customer_update"
    } else if lower.contains("tracking") || lower.contains("check call") {
        "tracking_check"
    } else if kind.eq_ignore_ascii_case("exception") || lower.contains("exception") {
        "exception_resolution"
    } else if kind.eq_ignore_ascii_case("health") || lower.contains("admin") {
        "internal_admin"
    } else {
        "load_follow_up"
    }
    .to_string()
}

fn task_sla_label(value: &str) -> String {
    normalize_task_related_kind(value).replace('_', " ")
}

fn task_table_body(
    rows: Vec<TaskTableRow>,
    loading_state: Option<TaskLoadingState>,
    columns: Vec<TaskTableColumn>,
    empty_state: Option<TaskEmptyState>,
    selected_id: Option<String>,
    select_task: Rc<dyn Fn(String)>,
    clear_filters: Rc<dyn Fn()>,
) -> View {
    let column_count = columns.len().max(1).to_string();
    if let Some(state) = loading_state {
        let class = format!(
            "tasks-table-state tasks-loading-state tasks-loading-{}",
            state.kind
        );
        return view! {
            <tr>
                <td colspan=column_count class=class aria-label=state.aria_label data-route=state.route>
                    <span>{state.label}</span>
                </td>
            </tr>
        }
        .into_view();
    }

    if rows.is_empty() {
        let state = empty_state.unwrap_or(TaskEmptyState {
            kind: "empty",
            title: "No tasks",
            message: "The backend returned no task records.",
            clear_route: None,
        });
        let row_class = format!("tasks-empty-row tasks-{}", state.kind);
        let show_clear = state.clear_route.is_some();
        return view! {
            <tr class=row_class>
                <td colspan=column_count class="tasks-table-state tasks-empty-state">
                    <div>
                        <strong>{state.title}</strong>
                        <span>{state.message}</span>
                        {move || {
                            if show_clear {
                                let clear_filters = clear_filters.clone();
                                view! {
                                    <button
                                        type="button"
                                        aria-label="Clear all task filters"
                                        class="tasks-clear-results"
                                        data-route=state.clear_route.clone().unwrap_or_default()
                                        on:click=move |_| clear_filters()
                                    >
                                        "Clear filters"
                                    </button>
                                }.into_view()
                            } else {
                                view! {}.into_view()
                            }
                        }}
                    </div>
                </td>
            </tr>
        }
        .into_view();
    }

    let selected_id = selected_id.unwrap_or_default();
    rows.into_iter()
        .enumerate()
        .map(|(index, row)| {
            let row_id = row.id.clone();
            let class = selectable_task_row_class(&row, &selected_id);
            let is_selected = row.id == selected_id;
            let select_task = select_task.clone();
            let row_index = (index + 2).to_string();
            view! {
                <tr
                    class=class
                    tabindex="0"
                    aria-rowindex=row_index
                    aria-selected=is_selected.to_string()
                    aria-label=task_row_accessible_label(&row)
                    on:click=move |_| select_task(row_id.clone())
                    on:focus=move |_| {}
                >
                    {columns.iter().map(|column| task_table_cell(&row, column)).collect_view()}
                </tr>
            }
        })
        .collect_view()
}

fn task_table_cell(row: &TaskTableRow, column: &TaskTableColumn) -> View {
    match column.id {
        "id" => view! { <td data-label="Task ID"><a href=row.route_target.clone()>{row.id.clone()}</a></td> }.into_view(),
        "title" => view! {
            <td data-label="Title">
                <span class="tasks-title-cell-text">{row.title.clone()}</span>
                {if row.sensitivity_labels.is_empty() {
                    view! {}.into_view()
                } else {
                    view! {
                        <span class="tasks-sensitivity-labels" aria-label="Task sensitivity labels">
                            {row.sensitivity_labels.iter().map(|label| view! {
                                <span class="tasks-sensitivity-label">{label.clone()}</span>
                            }).collect_view()}
                        </span>
                    }.into_view()
                }}
            </td>
        }.into_view(),
        "status" => view! { <td data-label="Status"><span class="tasks-status-chip">{row.status.clone()}</span></td> }.into_view(),
        "task_type" => view! { <td data-label="Type">{row.task_type_label.clone()}</td> }.into_view(),
        "priority" => view! { <td data-label="Priority">{row.priority_label.clone()}</td> }.into_view(),
        "owner" => view! { <td data-label="Owner">{row.owner_label.clone()}</td> }.into_view(),
        "queue" => view! { <td data-label="Queue">{row.queue_label.clone()}</td> }.into_view(),
        "due" => view! { <td data-label="Due">{row.due_label.clone()}</td> }.into_view(),
        "related_type" => view! { <td data-label="Rel Type">{row.related_type_label.clone()}</td> }.into_view(),
        "related" => view! { <td data-label="Related">{row.related_label.clone()}</td> }.into_view(),
        "source" => view! { <td data-label="Source">{row.source_label.clone()}</td> }.into_view(),
        "created_by" => view! { <td data-label="Created By">{row.created_by_label.clone()}</td> }.into_view(),
        "updated" => view! { <td data-label="Updated">{row.updated_label.clone()}</td> }.into_view(),
        "sla" => view! { <td data-label="SLA">{task_sla_table_label(row)}</td> }.into_view(),
        _ => view! {}.into_view(),
    }
}

fn task_inspector_drawer(
    row: Option<TaskTableRow>,
    is_open: bool,
    loading_state: Option<TaskLoadingState>,
    is_stale: bool,
    permissions: Vec<String>,
    close_inspector: Rc<dyn Fn()>,
) -> View {
    let row_ref = row.as_ref();
    let title = task_inspector_title(row_ref);
    let state = task_inspector_state_label(row_ref);
    let sections = task_inspector_sections(row_ref, &permissions);
    let mobile_actions = task_mobile_action_bar_buttons(row_ref, &permissions);
    let action_summary = task_mobile_action_bar_summary(row_ref, &permissions);
    let class = if is_open && row_ref.is_some() && is_stale {
        "tasks-inspector-drawer inspector-open inspector-stale"
    } else if is_open && row_ref.is_some() {
        "tasks-inspector-drawer inspector-open"
    } else {
        "tasks-inspector-drawer inspector-empty"
    };

    view! {
        <aside
            class=class
            aria-label="Task inspector"
            aria-modal="false"
            data-focus-trap=task_inspector_focus_trap_mode(is_open)
        >
            <div class="tasks-inspector-shell">
                <header class="tasks-inspector-header">
                    <div>
                        <p class="eyebrow">"Inspector"</p>
                        <h2>{title}</h2>
                        <span>{state}</span>
                    </div>
                    <button
                        type="button"
                        aria-label="Close task inspector"
                        disabled=!is_open
                        on:click=move |_| close_inspector()
                    >
                        "Close"
                    </button>
                </header>
                <nav
                    class="tasks-mobile-action-bar"
                    aria-label="Selected task actions"
                    data-route-family="task-owned-actions"
                >
                    <span class="tasks-mobile-action-summary">{action_summary}</span>
                    <div>
                        {mobile_actions.into_iter().map(|action| {
                            let id = action.id;
                            let label = action.label.to_string();
                            let aria = format!("{label} selected task");
                            let title = action
                                .disabled_reason
                                .clone()
                                .unwrap_or_else(|| action.route.clone());
                            let route = action.route.clone();
                            let mutation = action.mutation.to_string();
                            let idempotency = action.requires_idempotency_key.to_string();
                            let audit = action.audit;
                            let destructive = id == "archive";
                            let enabled = action.enabled;
                            view! {
                                <button
                                    type="button"
                                    class="tasks-mobile-action"
                                    class:tasks-mobile-destructive=destructive
                                    disabled=!enabled
                                    aria-label=aria
                                    title=title
                                    aria-busy="false"
                                    data-action=id
                                    data-route=route
                                    data-mutation=mutation
                                    data-idempotency=idempotency
                                    data-audit=audit
                                >
                                    {label}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </nav>
                <div class="tasks-inspector-body">
                    {if let Some(state) = loading_state {
                        view! {
                            <section class="tasks-inspector-section tasks-inspector-loading" aria-label=state.aria_label data-route=state.route>
                                <h3>"Summary"</h3>
                                <dl>
                                    <div>
                                        <dt>"State"</dt>
                                        <dd>{state.label}</dd>
                                    </div>
                                </dl>
                            </section>
                        }.into_view()
                    } else {
                        view! {
                            {sections.into_iter().map(|section| view! {
                                <section class="tasks-inspector-section">
                                    <h3>{section.title}</h3>
                                    <dl>
                                        {section.items.into_iter().map(|(label, value)| view! {
                                            <div>
                                                <dt>{label}</dt>
                                                <dd>{value}</dd>
                                            </div>
                                        }).collect_view()}
                                    </dl>
                                </section>
                            }).collect_view()}
                        }.into_view()
                    }}
                </div>
            </div>
        </aside>
    }
    .into_view()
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
        assert_eq!(
            task_table_route("my_tasks"),
            "/api/dashboard/tasks?limit=50&view=my_tasks"
        );
    }

    #[test]
    fn tasks_saved_views_include_required_builtin_views_and_compact_labels() {
        let views = builtin_task_saved_views();
        let labels = views
            .iter()
            .map(|view| view.label.as_str())
            .collect::<Vec<_>>();

        assert_eq!(
            labels,
            vec![
                "My Tasks",
                "Team Queue",
                "Due Soon",
                "Overdue",
                "Blocked",
                "STLoads Issues",
                "Unassigned",
                "Escalated",
                "Completed",
                "Archived"
            ]
        );
        assert!(views.iter().all(|view| view.label.len() <= 22));
        assert_eq!(
            task_saved_view_storage_key(Some(" Operator@SaberTechLogistics.com ")),
            "sabertms.tasks.saved-views.operator@sabertechlogistics.com"
        );
        assert_eq!(
            task_selected_view_storage_key(Some(" Operator@SaberTechLogistics.com ")),
            "sabertms.tasks.selected-view.operator@sabertechlogistics.com"
        );
    }

    #[test]
    fn tasks_saved_view_routes_preserve_backend_view_filter() {
        let view = TaskSavedView {
            id: "stloads_issues".to_string(),
            label: "STLoads Issues".to_string(),
            backend_view: "stloads_issues".to_string(),
            custom: false,
        };

        assert_eq!(
            task_table_route_for_view(&view),
            "/api/dashboard/tasks?limit=50&view=stloads_issues"
        );
    }

    #[test]
    fn tasks_user_preferences_restore_backend_then_local_and_reset_defaults() {
        let source = include_str!("tasks.rs");
        let routes = include_str!("../../../apiroutes.md");
        let remote = TaskDashboardPreferences {
            density: Some("comfortable".to_string()),
            columns: vec![
                "id".to_string(),
                "title".to_string(),
                "status".to_string(),
                "priority".to_string(),
                "source".to_string(),
            ],
            open_sections: vec![
                "tasks.selected_view:stloads_issues".to_string(),
                "tasks.sort:priority_desc".to_string(),
                "tasks.filter.status:open".to_string(),
                "tasks.filter.priority:high".to_string(),
            ],
            inspector_width_px: Some(420),
            saved_layouts: vec![TaskDashboardSavedLayout {
                id: "tasks-view-custom-stloads-critical".to_string(),
                label: "STLoads Critical".to_string(),
                sections: vec!["stloads_issues".to_string()],
                immutable: false,
            }],
            ..Default::default()
        };
        let fallback = TaskUserPreferences {
            selected_view: "my_tasks".to_string(),
            sort: "updated_desc".to_string(),
            filters: TaskCommandFilters {
                queue: "Dispatch".to_string(),
                ..Default::default()
            },
            ..task_default_user_preferences()
        };

        let restored = task_preferences_from_dashboard(remote, &fallback);

        assert_eq!(restored.density, "comfortable");
        assert_eq!(
            restored.column_ids,
            vec!["id", "title", "status", "priority", "source"]
        );
        assert_eq!(restored.selected_view, "stloads_issues");
        assert_eq!(restored.sort, "priority_desc");
        assert_eq!(restored.filters.status, "open");
        assert_eq!(restored.filters.priority, "high");
        assert_eq!(restored.inspector_width_px, 420);
        assert_eq!(restored.custom_views[0].label, "STLoads Critical");

        let payload = task_preferences_to_dashboard(&restored);
        assert_eq!(payload.density.as_deref(), Some("comfortable"));
        assert!(payload
            .open_sections
            .contains(&"tasks.selected_view:stloads_issues".to_string()));
        assert!(payload
            .open_sections
            .contains(&"tasks.sort:priority_desc".to_string()));
        assert!(payload
            .open_sections
            .contains(&"tasks.filter.status:open".to_string()));
        assert_eq!(payload.inspector_width_px, Some(420));

        let defaults = task_reset_user_preferences();
        assert_eq!(defaults.density, "dense");
        assert_eq!(defaults.selected_view, DEFAULT_TASK_SAVED_VIEW_ID);
        assert!(defaults.sort.is_empty());
        assert!(defaults.filters.status.is_empty());
        assert_eq!(defaults.inspector_width_px, 360);

        for expected in [
            "const TASK_PREFERENCES_ROUTE: &str = \"/api/dashboard/preferences\"",
            "Request::get(TASK_PREFERENCES_ROUTE)",
            "Request::put(TASK_PREFERENCES_ROUTE)",
            "task_local_user_preferences",
            "persist_task_user_preferences",
            "task_reset_user_preferences",
            "tasks-column-menu",
            "tasks-density-toggle",
            "tasks-preferences-reset",
        ] {
            assert!(
                source.contains(expected),
                "missing Tasks preference source contract {expected}"
            );
        }

        for expected in [
            "Tasks user preference persistence:",
            "Preferences read route:  GET /api/dashboard/preferences",
            "Preferences write route: PUT /api/dashboard/preferences",
            "Browser route:           /tasks",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                routes.contains(expected),
                "missing Tasks preference route documentation {expected}"
            );
        }
    }

    #[test]
    fn tasks_command_bar_preserves_filters_in_url_and_data_route() {
        let filters = TaskCommandFilters {
            query: "STLoads 204".to_string(),
            owner: "ops@saber.example".to_string(),
            status: "open".to_string(),
            priority: "high".to_string(),
            queue: String::new(),
            due: "today".to_string(),
            task_type: "load".to_string(),
            source: String::new(),
            related_type: String::new(),
            related: "LD-1001".to_string(),
            sla: String::new(),
            escalation: String::new(),
            sort: "priority_desc".to_string(),
            ..Default::default()
        };
        let view = task_saved_view_by_id(&[], "stloads_issues");

        assert_eq!(
            tasks_search_url(&filters),
            "/tasks?q=STLoads%20204&owner=ops%40saber.example&status=open&priority=high&due=today&type=load&related=LD-1001&sort=priority_desc"
        );
        assert_eq!(
            task_table_route_for_view_and_filters(&view, &filters),
            "/api/dashboard/tasks?limit=50&view=stloads_issues&q=STLoads%20204&owner=ops%40saber.example&status=open&priority=high&due=today&type=load&related=LD-1001&sort=priority_desc"
        );
        assert_eq!(
            task_filters_from_query_string("q=STLoads%20204&owner=ops%40saber.example&status=open&priority=high&due=today&type=load&related=LD-1001&sort=priority_desc"),
            filters
        );
        assert_eq!(
            tasks_export_url(&filters),
            "/api/dashboard/export?section=tasks&q=STLoads%20204&owner=ops%40saber.example&status=open&priority=high&due=today&type=load&related=LD-1001&sort=priority_desc"
        );
    }

    #[test]
    fn tasks_search_behavior_blocks_broad_short_queries_unless_filtered() {
        let mut filters = TaskCommandFilters {
            query: "s".to_string(),
            ..Default::default()
        };

        assert!(!should_request_tasks(&filters, "my_tasks"));
        assert_eq!(tasks_search_url(&filters), "/tasks");

        filters.owner = "ops@saber.example".to_string();
        assert!(should_request_tasks(&filters, "my_tasks"));
        assert_eq!(
            tasks_search_url(&filters),
            "/tasks?q=s&owner=ops%40saber.example"
        );

        filters.query.clear();
        assert!(should_request_tasks(&filters, "my_tasks"));
        assert!(should_request_tasks(
            &TaskCommandFilters::default(),
            "stloads_issues"
        ));
    }

    #[test]
    fn tasks_loading_states_distinguish_table_inspector_comments_and_bulk_without_layout_shift() {
        let filters = TaskCommandFilters::default();
        let initial = task_table_loading_state(&[], &filters, false, TaskLoadTrigger::Route);
        assert_eq!(initial.kind, "initial");
        assert_eq!(initial.label, "Loading");
        assert_eq!(initial.aria_label, "Loading task table");

        let row = test_task_table_row("task-1001");
        let refresh =
            task_table_loading_state(&[row.clone()], &filters, true, TaskLoadTrigger::Refresh);
        assert_eq!(refresh.kind, "refresh");
        assert_eq!(refresh.label, "Refreshing");
        assert_eq!(refresh.aria_label, "Refreshing task table");

        let paged_filters = TaskCommandFilters {
            cursor: "50".to_string(),
            ..Default::default()
        };
        let pagination = task_table_loading_state(
            &[row.clone()],
            &paged_filters,
            false,
            TaskLoadTrigger::Route,
        );
        assert_eq!(pagination.kind, "pagination");
        assert_eq!(pagination.label, "Loading page");

        let inspector = task_inspector_loading_state(true, true).unwrap();
        assert_eq!(inspector.kind, "inspector");
        assert_eq!(inspector.label, "Hydrating");
        assert_eq!(inspector.aria_label, "Hydrating task inspector");

        assert_eq!(
            task_comment_items_with_loading(&row, &["search.read".to_string()], &[], true),
            vec![
                ("State".to_string(), "Loading".to_string()),
                (
                    "List".to_string(),
                    "GET /api/tasks/task-1001/comments".to_string()
                ),
            ]
        );

        let bulk = task_bulk_loading_state("assign", &["task-1001".to_string()]).unwrap();
        assert_eq!(bulk.kind, "bulk");
        assert_eq!(bulk.label, "Applying");
        assert_eq!(bulk.aria_label, "Applying bulk task action");
        assert_eq!(bulk.route, "POST /api/dashboard/bulk");

        let styles = include_str!("../../styles.css");
        assert!(styles.contains(".tasks-loading-state"));
        assert!(styles.contains("min-height: 30px"));
        assert!(styles.contains(".tasks-inspector-loading"));
        assert!(styles.contains(".tasks-bulk-loading"));
    }

    #[test]
    fn tasks_error_states_are_operator_safe_scoped_and_preserve_existing_rows() {
        let filters = TaskCommandFilters {
            selected_id: "task-1001".to_string(),
            inspector: "open".to_string(),
            ..Default::default()
        };
        let route = "GET /api/dashboard/tasks?selected_id=task-1001";

        let permission = task_http_error_state(403, false, &filters, route);
        assert_eq!(permission.kind, "permission_denied");
        assert_eq!(permission.label, "Permission denied");
        assert!(!permission.preserve_rows);
        assert_eq!(permission.retry_label, "Retry");
        assert_eq!(permission.route, route);

        let rate_limited = task_http_error_state(429, true, &filters, route);
        assert_eq!(rate_limited.kind, "rate_limited");
        assert!(rate_limited.preserve_rows);
        assert_eq!(
            rate_limited.message,
            "Wait before retrying this task request."
        );

        let related = task_http_error_state(404, true, &filters, route);
        assert_eq!(related.kind, "related_unavailable");
        assert_eq!(related.label, "Related unavailable");
        assert!(related.preserve_rows);

        let stale = task_http_error_state(409, true, &filters, route);
        assert_eq!(stale.kind, "stale_data");
        assert_eq!(stale.retry_label, "Refresh");
        assert!(stale.preserve_rows);

        let offline = task_offline_error(true, &filters, route);
        assert_eq!(offline.kind, "offline");
        assert_eq!(offline.message, "Showing the last task rows.");
        assert!(offline.preserve_rows);

        let backend = task_backend_unavailable_error(false, &TaskCommandFilters::default(), "");
        assert_eq!(backend.kind, "backend_unavailable");
        assert_eq!(backend.label, "Tasks unavailable");
        assert!(backend.route.starts_with("/api/dashboard/tasks?"));

        let partial = task_partial_failure_error(&filters, route);
        assert_eq!(partial.kind, "partial_failure");
        assert_eq!(partial.label, "Refresh failed");
        assert!(partial.preserve_rows);

        for state in [
            permission,
            rate_limited,
            related,
            stale,
            offline,
            backend,
            partial,
        ] {
            let combined = format!("{} {}", state.label, state.message).to_ascii_lowercase();
            assert!(!combined.contains("sql"));
            assert!(!combined.contains("token"));
            assert!(!combined.contains("panic"));
            assert!(!combined.contains("stack"));
        }

        let styles = include_str!("../../styles.css");
        assert!(styles.contains(".tasks-error-state"));
        assert!(styles.contains(".tasks-error-state button"));
    }

    #[test]
    fn tasks_empty_and_no_results_states_do_not_render_placeholder_rows() {
        let rows = Vec::<TaskTableRow>::new();
        let empty = task_empty_state(&rows, &TaskCommandFilters::default(), "my_tasks").unwrap();
        assert_eq!(
            empty,
            TaskEmptyState {
                kind: "empty",
                title: "No tasks",
                message: "The backend returned no task records.",
                clear_route: None,
            }
        );

        let filtered = TaskCommandFilters {
            query: "STLoads 204".to_string(),
            ..Default::default()
        };
        let no_results = task_empty_state(&rows, &filtered, "my_tasks").unwrap();
        assert_eq!(no_results.kind, "no-results");
        assert_eq!(no_results.title, "No results");
        assert_eq!(no_results.clear_route.as_deref(), Some("/tasks"));
        assert!(task_filters_hide_available_tasks(&filtered, "my_tasks"));
        assert!(task_filters_hide_available_tasks(
            &TaskCommandFilters::default(),
            "stloads_issues"
        ));
        assert!(
            task_empty_state(&[test_task_table_row("task-1001")], &filtered, "my_tasks").is_none()
        );

        let source = include_str!("tasks.rs");
        let styles = include_str!("../../styles.css");
        assert!(source.contains("tasks-empty-row"));
        assert!(source.contains("tasks-clear-results"));
        assert!(!empty.message.to_ascii_lowercase().contains("demo"));
        assert!(!no_results
            .message
            .to_ascii_lowercase()
            .contains("placeholder"));
        assert!(styles.contains(".tasks-empty-row"));
        assert!(styles.contains(".tasks-no-results"));
        assert!(styles.contains(".tasks-clear-results"));
    }

    #[test]
    fn tasks_search_input_is_debounced_before_url_navigation() {
        let source = include_str!("tasks.rs");

        assert!(source.contains("schedule_task_navigation"));
        assert!(source.contains("Timeout::new(350"));
        assert!(source.contains("let schedule_search_navigation"));
        assert!(source.contains("on:input"));
    }

    #[test]
    fn tasks_advanced_filters_round_trip_chips_and_clear_actions() {
        let filters = TaskCommandFilters {
            query: "STLoads".to_string(),
            owner: "ops@saber.example".to_string(),
            status: "open".to_string(),
            priority: "high".to_string(),
            queue: "Accounting".to_string(),
            due: "today".to_string(),
            task_type: "load".to_string(),
            source: "stloads".to_string(),
            related_type: "load".to_string(),
            related: "LD-1001".to_string(),
            team: "dispatch floor".to_string(),
            customer: "Acme".to_string(),
            carrier: "Roadrunner".to_string(),
            blocker: "blocked".to_string(),
            watcher: "supervisor@saber.example".to_string(),
            created: "this_week".to_string(),
            created_from: "2026-06-01T00:00:00Z".to_string(),
            created_to: "2026-06-15T23:59:59Z".to_string(),
            export_format: "excel".to_string(),
            sla: "overdue".to_string(),
            escalation: "escalated".to_string(),
            ..Default::default()
        };

        assert_eq!(
            tasks_search_url(&filters),
            "/tasks?q=STLoads&owner=ops%40saber.example&status=open&priority=high&queue=Accounting&due=today&type=load&source=stloads&related_type=load&related=LD-1001&team=dispatch%20floor&customer=Acme&carrier=Roadrunner&blocker=blocked&watcher=supervisor%40saber.example&created=this_week&created_from=2026-06-01T00%3A00%3A00Z&created_to=2026-06-15T23%3A59%3A59Z&format=excel&sla=overdue&escalation=escalated"
        );
        assert_eq!(
            task_filters_from_query_string("q=STLoads&owner=ops%40saber.example&status=open&priority=high&queue=Accounting&due=today&type=load&source=stloads&related_type=load&related=LD-1001&team=dispatch%20floor&customer=Acme&carrier=Roadrunner&blocker=blocked&watcher=supervisor%40saber.example&created=this_week&created_from=2026-06-01T00%3A00%3A00Z&created_to=2026-06-15T23%3A59%3A59Z&format=excel&sla=overdue&escalation=escalated"),
            filters
        );

        let chips = active_task_filter_chips(&filters, &["search.admin".to_string()]);
        assert_eq!(
            chips
                .iter()
                .map(|chip| (chip.id, chip.label))
                .collect::<Vec<_>>(),
            vec![
                ("q", "Search"),
                ("owner", "Assignee"),
                ("status", "Status"),
                ("priority", "Priority"),
                ("queue", "Queue"),
                ("due", "Due"),
                ("type", "Type"),
                ("source", "Source"),
                ("related_type", "Rel Type"),
                ("related", "Related"),
                ("team", "Team"),
                ("customer", "Customer"),
                ("carrier", "Carrier"),
                ("blocker", "Blocker"),
                ("watcher", "Watcher"),
                ("created", "Created"),
                ("created_from", "Created From"),
                ("created_to", "Created To"),
                ("format", "Export"),
                ("sla", "SLA"),
                ("escalation", "Escalation"),
            ]
        );

        let cleared = clear_task_filter(filters.clone(), "queue");
        assert!(cleared.queue.is_empty());
        assert_eq!(cleared.source, filters.source);
        let cleared_watcher = clear_task_filter(filters.clone(), "watcher");
        assert!(cleared_watcher.watcher.is_empty());
        assert_eq!(cleared_watcher.customer, filters.customer);
        assert_eq!(
            clear_task_filter(filters, "all"),
            TaskCommandFilters::default()
        );
    }

    #[test]
    fn tasks_advanced_filters_are_permission_aware_and_have_compact_styles() {
        let source = include_str!("tasks.rs");
        let styles = include_str!("../../styles.css");

        assert!(source.contains("tasks-advanced-filter-panel"));
        assert!(source.contains("aria-label=\"Queue\""));
        assert!(source.contains("aria-label=\"Source\""));
        assert!(source.contains("aria-label=\"Team\""));
        assert!(source.contains("aria-label=\"Customer\""));
        assert!(source.contains("aria-label=\"Carrier\""));
        assert!(source.contains("aria-label=\"Watcher\""));
        assert!(source.contains("aria-label=\"Blocker\""));
        assert!(source.contains("aria-label=\"Created\""));
        assert!(source.contains("aria-label=\"Created from\""));
        assert!(source.contains("aria-label=\"Created to\""));
        assert!(source.contains("aria-label=\"Export format\""));
        assert!(source.contains("aria-label=\"Related type\""));
        assert!(source.contains("aria-label=\"SLA state\""));
        assert!(source.contains("aria-label=\"Escalation\""));
        assert!(source.contains("active_task_filter_chips"));
        assert!(source.contains("clear_task_filter"));
        assert!(source.contains("can_use_owner_filter"));
        assert!(styles.contains(".tasks-filter-chip-row"));
        assert!(styles.contains(".tasks-advanced-filter-panel"));
    }

    #[test]
    fn tasks_sort_options_are_stable_url_persisted_and_compact() {
        let source = include_str!("tasks.rs");
        let filters = TaskCommandFilters {
            sort: "sla_desc".to_string(),
            ..Default::default()
        };

        assert_eq!(tasks_search_url(&filters), "/tasks?sort=sla_desc");
        assert_eq!(
            task_table_route_for_view_and_filters(
                &task_saved_view_by_id(&[], "my_tasks"),
                &filters
            ),
            "/api/dashboard/tasks?limit=50&view=my_tasks&sort=sla_desc"
        );
        assert_eq!(
            task_filters_from_query_string("sort=sla_desc").sort,
            "sla_desc"
        );
        assert_eq!(
            task_sort_storage_key(Some(" Operator@SaberTechLogistics.com ")),
            "sabertms.tasks.sort.operator@sabertechlogistics.com"
        );

        for expected in [
            "aria-label=\"Task sort\"",
            "priority_desc",
            "due_asc",
            "status_asc",
            "owner_asc",
            "queue_asc",
            "related_asc",
            "source_asc",
            "updated_desc",
            "sla_desc",
            "write_task_sort",
        ] {
            assert!(
                source.contains(expected),
                "missing task sort frontend contract {expected}"
            );
        }
    }

    #[test]
    fn tasks_pagination_round_trips_url_data_route_and_response_cursor() {
        let filters = TaskCommandFilters {
            limit: "25".to_string(),
            cursor: "50".to_string(),
            sort: "updated_desc".to_string(),
            ..Default::default()
        };
        let view = task_saved_view_by_id(&[], "my_tasks");

        assert_eq!(
            tasks_search_url(&filters),
            "/tasks?limit=25&cursor=50&sort=updated_desc"
        );
        assert_eq!(
            task_table_route_for_view_and_filters(&view, &filters),
            "/api/dashboard/tasks?limit=25&view=my_tasks&cursor=50&sort=updated_desc"
        );
        assert_eq!(
            task_filters_from_query_string("limit=25&cursor=50&sort=updated_desc"),
            filters
        );

        let response = serde_json::from_str::<TaskListContract>(
            r#"{"tasks":[],"next_cursor":"75","limit":25,"cursor":50}"#,
        )
        .unwrap();
        assert_eq!(response.next_cursor.as_deref(), Some("75"));
        assert_eq!(response.limit, Some(25));
        assert_eq!(response.cursor, Some(50));
    }

    #[test]
    fn tasks_pagination_controls_are_compact_and_reset_cursor_on_filter_change() {
        let source = include_str!("tasks.rs");
        let styles = include_str!("../../styles.css");
        let mut filters = TaskCommandFilters {
            cursor: "50".to_string(),
            sort: "due_desc".to_string(),
            ..Default::default()
        };

        reset_task_cursor(&mut filters);
        assert!(filters.cursor.is_empty());
        assert_eq!(filters.sort, "due_desc");

        for expected in [
            "tasks-pagination-footer",
            "aria-label=\"Task page size\"",
            "Previous",
            "Next",
            "task_previous_page_filters",
            "task_next_page_filters",
            "reset_task_cursor",
        ] {
            assert!(
                source.contains(expected),
                "missing task pagination frontend contract {expected}"
            );
        }
        assert!(styles.contains(".tasks-pagination-footer"));
        assert!(styles.contains("min-height: 42px"));
    }

    #[test]
    fn tasks_selection_round_trips_url_and_clears_missing_records() {
        let mut filters = TaskCommandFilters {
            query: "STLoads".to_string(),
            selected_id: "task-1001".to_string(),
            ..Default::default()
        };

        assert_eq!(
            tasks_search_url(&filters),
            "/tasks?q=STLoads&selected_id=task-1001"
        );
        assert_eq!(
            task_filters_from_query_string("q=STLoads&selected_id=task-1001").selected_id,
            "task-1001"
        );
        assert_eq!(
            task_table_route_for_view_and_filters(
                &task_saved_view_by_id(&[], "my_tasks"),
                &filters
            ),
            "/api/dashboard/tasks?limit=50&view=my_tasks&q=STLoads"
        );

        clear_missing_task_selection(&mut filters, &[test_task_table_row("task-1001")]);
        assert_eq!(filters.selected_id, "task-1001");
        clear_missing_task_selection(&mut filters, &[test_task_table_row("task-2002")]);
        assert!(filters.selected_id.is_empty());
    }

    #[test]
    fn tasks_refresh_preserves_context_and_marks_partial_failures_stale() {
        let rows = vec![
            test_task_table_row("task-1001"),
            test_task_table_row("task-2002"),
        ];
        let filters = TaskCommandFilters {
            selected_id: "task-1001".to_string(),
            inspector: "open".to_string(),
            ..Default::default()
        };
        let mut refreshed = rows[0].clone();
        refreshed.updated_label = "2026-05-25 16:30".to_string();

        let success = task_refresh_success_state(
            &rows,
            &filters,
            vec![refreshed.clone(), rows[1].clone()],
            None,
        );
        assert_eq!(success.rows[0], refreshed);
        assert_eq!(success.selected_id, "task-1001");
        assert!(success.inspector_open);
        assert!(!success.table_stale);
        assert!(!success.inspector_stale);
        assert_eq!(success.message, "Refreshed");
        assert_eq!(
            success.route,
            "GET /api/dashboard/tasks?selected_id=task-1001"
        );

        let partial = task_refresh_failure_state(&rows, &filters, true);
        assert_eq!(partial.rows, rows);
        assert_eq!(partial.selected_id, "task-1001");
        assert!(partial.inspector_open);
        assert!(partial.table_stale);
        assert!(partial.inspector_stale);
        assert_eq!(partial.message, "Refresh failed");

        let mut missing = rows[1].clone();
        missing.id = "task-3003".to_string();
        let cleared = task_refresh_success_state(&rows, &filters, vec![missing], None);
        assert!(cleared.selected_id.is_empty());
        assert!(!cleared.inspector_open);
    }

    #[test]
    fn tasks_selection_moves_within_visible_rows_and_marks_row_class() {
        let rows = vec![
            test_task_table_row("task-1001"),
            test_task_table_row("task-2002"),
            test_task_table_row("task-3003"),
        ];

        assert_eq!(
            move_task_selection(&rows, "", 1).as_deref(),
            Some("task-1001")
        );
        assert_eq!(
            move_task_selection(&rows, "task-1001", 1).as_deref(),
            Some("task-2002")
        );
        assert_eq!(
            move_task_selection(&rows, "task-3003", 1).as_deref(),
            Some("task-3003")
        );
        assert_eq!(
            move_task_selection(&rows, "task-1001", -1).as_deref(),
            Some("task-1001")
        );
        assert_eq!(move_task_selection(&[], "", 1), None);

        assert_eq!(
            selectable_task_row_class(&rows[0], "task-1001"),
            "tasks-row tasks-row-alert tasks-row-selected"
        );
        assert_eq!(
            selectable_task_row_class(&rows[0], "task-2002"),
            "tasks-row tasks-row-alert"
        );
    }

    #[test]
    fn tasks_selection_frontend_contract_is_accessible_and_keyboard_owned() {
        let source = include_str!("tasks.rs");
        let styles = include_str!("../../styles.css");

        for expected in [
            "selected_task_id",
            "selected_id",
            "aria-selected",
            "on:keydown",
            "ArrowDown",
            "ArrowUp",
            "move_task_selection",
            "clear_missing_task_selection",
        ] {
            assert!(
                source.contains(expected),
                "missing task selection frontend contract {expected}"
            );
        }
        assert!(styles.contains(".tasks-row-selected"));
        assert!(styles.contains(".tasks-row:focus-visible"));
    }

    #[test]
    fn tasks_accessibility_contract_pins_table_labels_focus_and_contrast() {
        let source = include_str!("tasks.rs");
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");

        for expected in [
            "tasks-skip-link",
            "Skip to task table",
            "task_accessibility_status_message",
            "role=\"grid\"",
            "aria-rowcount",
            "aria-rowindex",
            "<caption class=\"sr-only\">",
            "aria-describedby=\"tasks-table-description\"",
            "aria-label=task_row_accessible_label(&row)",
            "scope=\"col\"",
            "aria-label=\"Export tasks\"",
            "aria-label=\"Bulk export selected tasks\"",
            "aria-label=\"Create task\"",
            "aria-label=\"Clear task filters\"",
            "aria-label=\"Clear all task filters\"",
            "aria-label=\"Retry loading tasks\"",
            "aria-live=\"polite\"",
            "aria-atomic=\"true\"",
            "aria-modal=\"false\"",
            "data-focus-trap",
            "task_inspector_focus_trap_mode",
            "task_row_accessible_label",
        ] {
            assert!(
                source.contains(expected),
                "missing Tasks accessibility source contract {expected}"
            );
        }

        for expected in [
            ".tasks-skip-link",
            ".tasks-page:focus-visible",
            ".tasks-saved-views button:focus-visible",
            ".tasks-command-bar input:focus-visible",
            ".tasks-command-bar select:focus-visible",
            ".tasks-command-bar button:focus-visible",
            ".tasks-command-bar a:focus-visible",
            ".tasks-table-scroll:focus-visible",
            ".tasks-filter-chip-row button:focus-visible",
            ".tasks-pagination-footer button:focus-visible",
            ".tasks-inspector-header button:focus-visible",
            ".tasks-mobile-action:focus-visible",
            "@media (prefers-reduced-motion: reduce)",
            "outline: 2px solid #8ed7ff",
            "color: #d7e5ee",
            "color: #c5d3dd",
        ] {
            assert!(
                styles.contains(expected),
                "missing Tasks accessibility style contract {expected}"
            );
        }

        for expected in [
            "Tasks accessibility coverage:",
            "docs/tasks-accessibility-pass.md",
            "Browser route:          /tasks",
            "Session route:          GET /api/auth/session",
            "Primary data route:     GET /api/dashboard/tasks",
            "Export route:           GET /api/dashboard/export?section=tasks",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                routes.contains(expected),
                "missing Tasks accessibility route documentation {expected}"
            );
        }

        let row = test_task_table_row("task-1001");
        assert_eq!(
            task_row_accessible_label(&row),
            "Task task-1001, Resolve STLoads exception, open, high, owner ops@saber.example, due 2026-05-24 14:00, source stloads"
        );
        assert_eq!(
            task_accessibility_status_message(false, None, 3, Some("task-1001"), true),
            "3 task rows loaded, selected task task-1001, inspector open"
        );
        assert_eq!(
            task_accessibility_status_message(true, None, 0, None, false),
            "Loading tasks"
        );
        assert_eq!(task_inspector_focus_trap_mode(true), "none-non-modal");
        assert_eq!(task_inspector_focus_trap_mode(false), "none");
    }

    #[test]
    fn tasks_service_level_widgets_use_backend_aggregates_and_filtered_links() {
        let source = include_str!("tasks.rs");
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");

        for expected in [
            "TASK_SERVICE_LEVEL_WIDGETS_ROUTE",
            "GET /api/tasks/service-level-widgets",
            "TaskServiceLevelWidgetContract",
            "TaskServiceLevelWidgetEnvelope",
            "task_service_level_widgets_visible",
            "task_service_level_widget_href",
            "tasks-service-level-widgets",
            "Overdue",
            "Due Today",
            "High Unassigned",
            "Escalated",
            "Blocked",
            "Queue Backlog",
        ] {
            assert!(
                source.contains(expected),
                "missing Tasks service-level widget frontend contract {expected}"
            );
        }

        for expected in [
            ".tasks-service-level-widgets",
            ".tasks-service-level-widget",
            ".tasks-widget-critical",
            ".tasks-widget-high",
            ".tasks-widget-medium",
        ] {
            assert!(
                styles.contains(expected),
                "missing Tasks service-level widget style {expected}"
            );
        }

        assert!(routes.contains("GET /api/tasks/service-level-widgets"));
        assert!(routes.contains("STLoads remains the loadboard of record"));
    }

    #[test]
    fn tasks_data_quality_dashboard_uses_route_owned_issues_remediation_and_audit() {
        let source = include_str!("tasks.rs");
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");

        for expected in [
            "TASK_DATA_QUALITY_ROUTE",
            "GET /api/tasks/data-quality",
            "TaskDataQualityDashboardContract",
            "TaskDataQualityIssueContract",
            "data_quality_dashboard",
            "tasks-data-quality-dashboard",
            "data-remediation-route",
            "data-bulk-action",
            "data-suppression",
            "data-audit-reference",
            "task_data_quality_summary",
            "task_data_quality_top_issues",
            "task_data_quality_rule_label",
            "task_data_quality_severity_class",
        ] {
            assert!(
                source.contains(expected),
                "missing Tasks data quality dashboard source {expected}"
            );
        }

        for expected in [
            ".tasks-data-quality-dashboard",
            ".tasks-data-quality-issue",
            ".tasks-quality-critical",
            ".tasks-quality-high",
            ".tasks-quality-medium",
            ".tasks-quality-low",
            "grid-template-columns: repeat(auto-fit, minmax(132px, 1fr))",
        ] {
            assert!(
                styles.contains(expected),
                "missing Tasks data quality dashboard style {expected}"
            );
        }

        for expected in [
            "GET /api/tasks/data-quality",
            "GET /api/tasks/data-quality?queue={queue}&rule={rule}",
            "POST /api/tasks/bulk/review",
            "task_data_quality_dashboard_read",
            "invalid_task_data_quality_rule",
            "missing owner",
            "missing due date",
            "invalid source link",
            "orphaned task",
            "stale blocked state",
            "overdue without owner",
            "duplicate candidate",
            "missing required evidence",
            "failed notification",
        ] {
            assert!(
                routes.contains(expected),
                "missing Tasks data quality route documentation {expected}"
            );
        }

        let dashboard = TaskDataQualityDashboardContract {
            issue_count: 7,
            high_severity_count: 3,
            route: "GET /api/tasks/data-quality".to_string(),
            bulk_review_route: "POST /api/tasks/bulk/review".to_string(),
            audit_operation: "task_data_quality_dashboard_read".to_string(),
            issues: vec![TaskDataQualityIssueContract {
                rule_code: "missing_owner".to_string(),
                severity: "high".to_string(),
                task_id: "task-174".to_string(),
                title: "Assign task".to_string(),
                status: "open".to_string(),
                priority: "high".to_string(),
                queue: None,
                route_target: "/tasks?selected_id=task-174&inspector=open".to_string(),
                remediation_action: "assign_owner_or_queue".to_string(),
                remediation_route: "PATCH /api/tasks/task-174/assignment".to_string(),
                bulk_review_action: "assign".to_string(),
                false_positive_suppression_key: "task-174:missing_owner".to_string(),
                audit_reference: "task_data_quality_missing_owner:task-174".to_string(),
            }],
        };

        assert_eq!(
            task_data_quality_summary(&dashboard),
            "7 data quality issues, 3 high severity"
        );
        assert_eq!(task_data_quality_top_issues(&dashboard).len(), 1);
        assert_eq!(
            task_data_quality_rule_label("failed_notification"),
            "Failed notify"
        );
        assert_eq!(task_data_quality_severity_class("critical"), "critical");
    }

    #[test]
    fn tasks_automation_kill_switch_shows_paused_controls_without_raw_configuration() {
        let source = include_str!("tasks.rs");
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");

        for expected in [
            "TASK_AUTOMATION_KILL_SWITCH_ROUTE",
            "GET /api/tasks/automation-kill-switch",
            "TaskAutomationKillSwitchContract",
            "TaskAutomationKillSwitchStatusContract",
            "automation_kill_switch",
            "tasks-automation-kill-switch",
            "tasks-automation-pause-chip",
            "task_automation_kill_switch_summary",
            "task_manual_task_continuity_label",
            "task_automation_label",
            "data-redaction",
        ] {
            assert!(
                source.contains(expected),
                "missing Tasks automation kill switch frontend contract {expected}"
            );
        }

        for expected in [
            ".tasks-automation-kill-switch",
            ".tasks-automation-pause-chip",
            "border-left: 3px solid #db8c57",
        ] {
            assert!(
                styles.contains(expected),
                "missing Tasks automation kill switch style {expected}"
            );
        }

        for expected in [
            "Tasks automation kill switch:",
            "GET /api/tasks/automation-kill-switch",
            "PUT /api/tasks/automation-kill-switch",
            "task_automation_kill_switch_read",
            "task_automation_kill_switch_updated",
            "task_automation_suppressed",
            "task_event_publish_suppressed",
        ] {
            assert!(
                routes.contains(expected),
                "missing Tasks automation kill switch route documentation {expected}"
            );
        }

        let contract = TaskAutomationKillSwitchContract {
            company_scope: "Acme".to_string(),
            paused: vec![
                TaskAutomationKillSwitchStatusContract {
                    automation: "webhook_publishing".to_string(),
                    enabled: false,
                    paused_by_scope: Some("system".to_string()),
                    reason: Some("Restricted reason redacted".to_string()),
                },
                TaskAutomationKillSwitchStatusContract {
                    automation: "notification_automation".to_string(),
                    enabled: false,
                    paused_by_scope: Some("company".to_string()),
                    reason: Some("Quiet period".to_string()),
                },
            ],
            manual_task_continuity: true,
            redaction_state: "restricted_configuration_redacted".to_string(),
            route: "GET /api/tasks/automation-kill-switch".to_string(),
            update_route: "PUT /api/tasks/automation-kill-switch".to_string(),
            audit_operation: "task_automation_kill_switch_read".to_string(),
        };

        assert_eq!(
            task_automation_kill_switch_summary(&contract),
            "2 task automation controls paused"
        );
        assert_eq!(
            task_manual_task_continuity_label(contract.manual_task_continuity),
            "Manual tasks available"
        );
        assert_eq!(task_automation_label("webhook_publishing"), "Webhooks");
        assert_eq!(
            task_automation_label("notification_automation"),
            "Notifications"
        );
    }

    #[test]
    fn tasks_calendar_view_uses_route_owned_entries_filters_and_inspector_links() {
        let filters = TaskCommandFilters {
            owner: "ops@saber.example".to_string(),
            queue: "dispatch".to_string(),
            status: "open".to_string(),
            priority: "high".to_string(),
            task_type: "stloads_sync_issue".to_string(),
            related_type: "load".to_string(),
            related: "LD-1001".to_string(),
            ..TaskCommandFilters::default()
        };
        let route = task_calendar_route(&filters);
        assert_eq!(
            route,
            "GET /api/tasks/calendar?owner=ops%40saber.example&status=open&priority=high&queue=dispatch&type=stloads_sync_issue&related_type=load&related=LD-1001"
        );

        let entry = TaskCalendarEntry {
            task_id: "task-1001".to_string(),
            entry_kind: "handoff".to_string(),
            title: "STLoads follow-up".to_string(),
            starts_at: "2026-05-26T12:00:00Z".to_string(),
            route_target: "/tasks?selected_id=task-1001&inspector=open".to_string(),
            ..TaskCalendarEntry::default()
        };
        assert_eq!(
            task_calendar_entry_items(&entry),
            vec![
                ("Kind".to_string(), "Handoff".to_string()),
                ("Title".to_string(), "STLoads follow-up".to_string()),
                ("Time".to_string(), "2026-05-26T12:00:00Z".to_string()),
                (
                    "Route".to_string(),
                    "/tasks?selected_id=task-1001&inspector=open".to_string()
                ),
            ]
        );
        assert!(task_calendar_entry_items(&entry)
            .iter()
            .all(|(label, _)| label.len() <= 8));
    }

    #[test]
    fn tasks_keyboard_shortcuts_do_not_steal_text_input_keys() {
        assert!(should_handle_task_shortcut("ArrowDown", false));
        assert!(should_handle_task_shortcut("ArrowUp", false));
        assert!(should_handle_task_shortcut("Enter", false));
        assert!(should_handle_task_shortcut("Escape", false));
        assert!(should_handle_task_shortcut("Escape", true));

        assert!(!should_handle_task_shortcut("ArrowDown", true));
        assert!(!should_handle_task_shortcut("ArrowUp", true));
        assert!(!should_handle_task_shortcut("Enter", true));
        assert!(!should_handle_task_shortcut("/", false));
    }

    #[test]
    fn tasks_keyboard_open_and_close_inspector_round_trips_url() {
        let mut filters = TaskCommandFilters {
            selected_id: "task-1001".to_string(),
            ..Default::default()
        };

        open_task_inspector(&mut filters);
        assert!(task_inspector_is_open(&filters));
        assert_eq!(
            tasks_search_url(&filters),
            "/tasks?selected_id=task-1001&inspector=open"
        );
        assert_eq!(
            task_filters_from_query_string("selected_id=task-1001&inspector=open"),
            filters
        );
        assert_eq!(
            task_table_route_for_view_and_filters(
                &task_saved_view_by_id(&[], "my_tasks"),
                &filters
            ),
            "/api/dashboard/tasks?limit=50&view=my_tasks"
        );
        assert_eq!(
            tasks_export_url(&filters),
            "/api/dashboard/export?section=tasks"
        );

        close_task_inspector(&mut filters);
        assert!(!task_inspector_is_open(&filters));
        assert_eq!(tasks_search_url(&filters), "/tasks?selected_id=task-1001");
    }

    #[test]
    fn tasks_keyboard_frontend_contract_uses_page_level_shortcuts() {
        let source = include_str!("tasks.rs");

        for expected in [
            "event_target_is_editable",
            "should_handle_task_shortcut",
            "open_task_inspector",
            "close_task_inspector",
            "task_inspector_is_open",
            "\"Enter\"",
            "\"Escape\"",
            "inspector=open",
        ] {
            assert!(
                source.contains(expected),
                "missing task keyboard contract {expected}"
            );
        }
    }

    #[test]
    fn tasks_inspector_drawer_uses_selected_backend_row_without_placeholder_records() {
        let rows = vec![
            test_task_table_row("task-1001"),
            test_task_table_row("task-2002"),
        ];
        let selected = selected_task_row(&rows, "task-1001");
        let missing = selected_task_row(&rows, "task-missing");

        assert_eq!(selected.map(|row| row.id.as_str()), Some("task-1001"));
        assert!(missing.is_none());
        assert_eq!(task_inspector_title(selected), "Resolve STLoads exception");
        assert_eq!(task_inspector_title(None), "No selection");
        assert_eq!(task_inspector_state_label(selected), "Open");
        assert_eq!(task_inspector_state_label(None), "No task selected");
    }

    #[test]
    fn tasks_inspector_drawer_sections_are_complete_and_terse() {
        let row = test_task_table_row("task-1001");
        let sections = task_inspector_sections(Some(&row), &["search.admin".to_string()]);

        assert_eq!(
            sections
                .iter()
                .map(|section| section.title.as_str())
                .collect::<Vec<_>>(),
            vec![
                "Summary",
                "Related",
                "Comments",
                "Activity",
                "Links",
                "Assignment",
                "SLA",
                "Actions"
            ]
        );
        assert!(sections
            .iter()
            .find(|section| section.title == "Summary")
            .unwrap()
            .items
            .iter()
            .any(|(label, value)| label == "Task" && value == "task-1001"));
        assert!(sections
            .iter()
            .find(|section| section.title == "Related")
            .unwrap()
            .items
            .iter()
            .any(|(label, value)| label == "Record" && value == "Load LD-1001"));
        assert!(sections
            .iter()
            .find(|section| section.title == "Actions")
            .unwrap()
            .items
            .iter()
            .any(|(label, value)| label == "Open" && value == "/tasks/task-1001"));
        assert_eq!(
            task_inspector_sections(None, &[])
                .iter()
                .flat_map(|section| section.items.iter())
                .map(|(label, value)| (label.as_str(), value.as_str()))
                .collect::<Vec<_>>(),
            vec![("State", "No selection")]
        );
    }

    #[test]
    fn tasks_summary_inspector_section_uses_required_fields_and_permissions() {
        let mut row = test_task_table_row("task-1001");
        row.priority_label = "-".to_string();
        row.due_label = "-".to_string();
        row.related_type_label = "-".to_string();
        row.related_label = "-".to_string();
        row.source_label = "-".to_string();
        row.updated_label = "-".to_string();

        let admin_items = task_summary_items(&row, &["search.admin".to_string()]);
        assert_eq!(
            admin_items
                .iter()
                .map(|(label, _)| label.as_str())
                .collect::<Vec<_>>(),
            vec![
                "Task", "Title", "Status", "Priority", "Type", "Owner", "Queue", "Due", "Rel Type",
                "Source", "Related", "Creator", "Updated", "Alert",
            ]
        );
        assert!(admin_items.iter().all(|(label, _)| label.len() <= 8));
        assert!(admin_items
            .iter()
            .any(|(label, value)| label == "Title" && value == "Resolve STLoads exception"));
        assert!(admin_items
            .iter()
            .any(|(label, value)| label == "Due" && value == "Missing"));
        assert!(admin_items
            .iter()
            .any(|(label, value)| label == "Related" && value == "Missing"));
        assert!(admin_items
            .iter()
            .any(|(label, value)| label == "Creator" && value == "dispatcher@saber.example"));

        let operator_items = task_summary_items(&row, &["search.read".to_string()]);
        assert!(!operator_items.iter().any(|(label, _)| label == "Creator"));
    }

    #[test]
    fn tasks_related_snapshot_uses_row_related_entity_and_permissioned_routes() {
        let mut row = test_task_table_row("task-1001");
        row.related_record_kind = "load".to_string();
        row.related_record_id = "LD-1001".to_string();
        row.source_label = "stloads".to_string();

        let load_items = task_related_snapshot_items(&row, &["search.loads".to_string()]);
        assert_eq!(
            load_items
                .iter()
                .map(|(label, _)| label.as_str())
                .collect::<Vec<_>>(),
            vec!["Kind", "Record", "Source", "Route"]
        );
        assert!(load_items.iter().all(|(label, _)| label.len() <= 8));
        assert!(load_items
            .iter()
            .any(|(label, value)| label == "Route" && value == "/loads/LD-1001"));

        let denied_items = task_related_snapshot_items(&row, &["search.read".to_string()]);
        assert!(denied_items
            .iter()
            .any(|(label, value)| label == "Route" && value == "Not permitted"));

        row.related_record_kind = "stloads_issue".to_string();
        row.related_record_id = "sync-77".to_string();
        row.related_type_label = "STLoads issue".to_string();
        row.related_label = "STLoads issue sync-77".to_string();
        let stloads_items = task_related_snapshot_items(&row, &["search.loads".to_string()]);
        assert!(stloads_items
            .iter()
            .any(|(label, value)| label == "Route" && value == "/load-boards/stloads/sync-77"));

        row.related_record_kind.clear();
        row.related_record_id.clear();
        row.related_type_label = "-".to_string();
        row.related_label = "-".to_string();
        assert_eq!(
            task_related_snapshot_items(&row, &[])
                .iter()
                .map(|(label, value)| (label.as_str(), value.as_str()))
                .collect::<Vec<_>>(),
            vec![("State", "Missing")]
        );
    }

    #[test]
    fn tasks_related_snapshot_supports_source_record_linking_modules_and_safe_routes() {
        let mut row = test_task_table_row("task-134");
        row.related_record_id = "src-134".to_string();

        for (kind, permission, route, label) in [
            ("tracking", "search.loads", "/tracking/src-134", "Tracking"),
            (
                "edi_tender",
                "search.loads",
                "/tenders/src-134",
                "EDI tender",
            ),
            (
                "loadboard",
                "search.loads",
                "/load-boards/stloads/src-134",
                "Load board post",
            ),
            (
                "ltl_order",
                "search.loads",
                "/ltl/orders/src-134",
                "LTL order",
            ),
            ("shipper", "search.network", "/shippers/src-134", "Shipper"),
            (
                "location",
                "search.network",
                "/locations/src-134",
                "Location",
            ),
            ("asset", "search.assets", "/assets/src-134", "Asset"),
            ("claim", "search.accounting", "/claims/src-134", "Claim"),
        ] {
            row.related_record_kind = kind.to_string();
            row.related_type_label.clear();
            let allowed = task_related_snapshot_items(&row, &[permission.to_string()]);
            assert!(
                allowed
                    .iter()
                    .any(|(item_label, value)| item_label == "Kind" && value == label),
                "{kind} label"
            );
            assert!(
                allowed
                    .iter()
                    .any(|(item_label, value)| item_label == "Route" && value == route),
                "{kind} route"
            );

            let denied = task_related_snapshot_items(&row, &["search.read".to_string()]);
            assert!(denied
                .iter()
                .any(|(item_label, value)| item_label == "Route" && value == "Not permitted"));
        }
    }

    #[test]
    fn tasks_comments_section_uses_route_owned_empty_state_without_placeholders() {
        let row = test_task_table_row("task-1001");
        let items = task_comment_items(&row, &["tasks.comment".to_string()], &[]);

        assert_eq!(
            items
                .iter()
                .map(|(label, value)| (label.as_str(), value.as_str()))
                .collect::<Vec<_>>(),
            vec![
                ("State", "No comments"),
                ("List", "GET /api/tasks/task-1001/comments"),
                ("Create", "POST /api/tasks/task-1001/comments"),
            ]
        );
        let denied_items = task_comment_items(&row, &["tasks.read".to_string()], &[]);
        assert!(denied_items
            .iter()
            .any(|(label, value)| label == "Create" && value == "Not permitted"));
        assert!(items.iter().all(|(label, _)| label.len() <= 8));
    }

    #[test]
    fn tasks_comments_show_author_timestamp_and_permissioned_delete_route() {
        let row = test_task_table_row("task-1001");
        let comments = vec![TaskCommentRecord {
            id: "comment-42".to_string(),
            author: "ops@saber.example".to_string(),
            created_at: "2026-05-24T13:30:00Z".to_string(),
            body: "Carrier confirmed STLoads sync follow-up.".to_string(),
            sensitive: false,
        }];

        let read_items = task_comment_items(&row, &["search.read".to_string()], &comments);
        assert!(read_items
            .iter()
            .any(|(label, value)| label == "Author" && value == "ops@saber.example"));
        assert!(read_items
            .iter()
            .any(|(label, value)| label == "Time" && value == "2026-05-24 13:30"));
        assert!(read_items
            .iter()
            .any(|(label, value)| label == "Delete" && value == "Not permitted"));

        let admin_items = task_comment_items(&row, &["search.admin".to_string()], &comments);
        assert!(admin_items.iter().any(|(label, value)| label == "Delete"
            && value == "DELETE /api/tasks/task-1001/comments/comment-42"));
        assert!(admin_items.iter().all(|(label, _)| label.len() <= 8));
    }

    #[test]
    fn tasks_comments_redact_sensitive_values_before_display() {
        let row = test_task_table_row("task-1001");
        let comments = vec![
            TaskCommentRecord {
                id: "comment-secret".to_string(),
                author: "ops@saber.example".to_string(),
                created_at: "2026-05-24T13:30:00Z".to_string(),
                body: "Bearer token abc123".to_string(),
                sensitive: false,
            },
            TaskCommentRecord {
                id: "comment-restricted".to_string(),
                author: "billing@saber.example".to_string(),
                created_at: "2026-05-24T13:45:00Z".to_string(),
                body: "Customer rate is restricted.".to_string(),
                sensitive: true,
            },
            TaskCommentRecord {
                id: "comment-contact".to_string(),
                author: "dispatch@saber.example".to_string(),
                created_at: "2026-05-24T14:00:00Z".to_string(),
                body: "Call driver at +1 (555) 123-4567 about USD 900.".to_string(),
                sensitive: false,
            },
        ];

        let admin_items = task_comment_items(&row, &["search.admin".to_string()], &comments);
        assert_eq!(
            admin_items
                .iter()
                .filter(|(label, value)| label == "Body" && value == "[redacted]")
                .count(),
            3
        );

        let read_items = task_comment_items(&row, &["search.read".to_string()], &comments);
        assert_eq!(
            read_items
                .iter()
                .filter(|(label, value)| label == "Body" && value == "[redacted]")
                .count(),
            3
        );
    }

    #[test]
    fn tasks_activity_timeline_uses_route_owned_empty_state_without_placeholders() {
        let row = test_task_table_row("task-1001");
        let items = task_activity_items(&row, &[]);

        assert_eq!(
            items
                .iter()
                .map(|(label, value)| (label.as_str(), value.as_str()))
                .collect::<Vec<_>>(),
            vec![
                ("State", "No activity"),
                ("List", "GET /api/tasks/task-1001/activity"),
            ]
        );
        assert!(items.iter().all(|(label, _)| label.len() <= 8));
    }

    #[test]
    fn tasks_activity_timeline_covers_required_event_types_sorted_by_backend_time() {
        let row = test_task_table_row("task-1001");
        let activity = vec![
            test_task_activity("created", "task_created", "2026-05-24T09:00:00Z"),
            test_task_activity("assigned", "assignment_changed", "2026-05-24T09:30:00Z"),
            test_task_activity("status", "status_changed", "2026-05-24T10:00:00Z"),
            test_task_activity("priority", "priority_changed", "2026-05-24T10:30:00Z"),
            test_task_activity("due", "due_date_changed", "2026-05-24T11:00:00Z"),
            test_task_activity("comment", "comment_added", "2026-05-24T11:30:00Z"),
            test_task_activity("escalation", "escalation_changed", "2026-05-24T12:00:00Z"),
            test_task_activity("related", "related_entity_linked", "2026-05-24T12:30:00Z"),
            test_task_activity("completed", "task_completed", "2026-05-24T13:00:00Z"),
        ];

        let items = task_activity_items(&row, &activity);
        let events = items
            .iter()
            .filter(|(label, _)| label == "Event")
            .map(|(_, value)| value.as_str())
            .collect::<Vec<_>>();

        assert_eq!(
            events,
            vec![
                "Completed",
                "Related",
                "Escalated",
                "Comment",
                "Due date",
                "Priority",
                "Status",
                "Assigned",
                "Created",
            ]
        );
        assert!(items
            .iter()
            .any(|(label, value)| label == "Time" && value == "2026-05-24 13:00"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Actor" && value == "ops@saber.example"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Source" && value == "stloads"));
        assert!(items.iter().all(|(label, _)| label.len() <= 8));
    }

    #[test]
    fn tasks_activity_timeline_redacts_sensitive_values_before_display() {
        let row = test_task_table_row("task-1001");
        let activity = vec![
            TaskActivityRecord {
                id: "activity-secret".to_string(),
                event_kind: "comment_added".to_string(),
                timestamp: "2026-05-24T13:00:00Z".to_string(),
                actor: "ops@saber.example".to_string(),
                source: "saber".to_string(),
                detail: "Bearer token abc123".to_string(),
                sensitive: false,
            },
            TaskActivityRecord {
                id: "activity-rate".to_string(),
                event_kind: "priority_changed".to_string(),
                timestamp: "2026-05-24T12:00:00Z".to_string(),
                actor: "billing@saber.example".to_string(),
                source: "saber".to_string(),
                detail: "Customer rate changed".to_string(),
                sensitive: true,
            },
        ];

        let items = task_activity_items(&row, &activity);
        assert_eq!(
            items
                .iter()
                .filter(|(label, value)| label == "Detail" && value == "[redacted]")
                .count(),
            2
        );
    }

    #[test]
    fn tasks_links_section_uses_route_owned_empty_state_without_placeholders() {
        let row = test_task_table_row("task-1001");
        let items = task_link_items(&row, &["search.documents".to_string()], &[]);

        assert_eq!(
            items
                .iter()
                .map(|(label, value)| (label.as_str(), value.as_str()))
                .collect::<Vec<_>>(),
            vec![
                ("State", "No documents or messages"),
                ("Docs", "GET /api/tasks/task-1001/documents"),
                ("Msgs", "GET /api/tasks/task-1001/messages"),
                ("Link", "POST /api/tasks/task-1001/links"),
                ("Merge", "Not permitted"),
            ]
        );
        assert!(items.iter().all(|(label, _)| label.len() <= 8));
    }

    #[test]
    fn tasks_links_section_surfaces_permissioned_merge_route() {
        let row = test_task_table_row("task-1001");
        let denied_items = task_link_items(&row, &["search.documents".to_string()], &[]);
        let allowed_items = task_link_items(&row, &["tasks.update".to_string()], &[]);

        assert!(denied_items
            .iter()
            .any(|(label, value)| label == "Merge" && value == "Not permitted"));
        assert!(allowed_items.iter().any(|(label, value)| {
            label == "Merge" && value == "POST /api/tasks/task-1001/merge"
        }));
        assert!(allowed_items.iter().any(|(label, value)| {
            label == "Link" && value == "POST /api/tasks/task-1001/links"
        }));
        assert!(allowed_items.iter().all(|(label, _)| label.len() <= 8));
    }

    #[test]
    fn tasks_links_section_shows_permissioned_document_and_message_routes() {
        let row = test_task_table_row("task-1001");
        let links = vec![
            test_task_link(
                "doc-42",
                "document",
                "Rate confirmation",
                "/documents/doc-42",
            ),
            test_task_link("msg-77", "message", "Customer update", "/messages/msg-77"),
        ];

        let denied_items = task_link_items(&row, &["search.read".to_string()], &links);
        assert!(denied_items
            .iter()
            .any(|(label, value)| label == "Route" && value == "Not permitted"));
        assert!(denied_items
            .iter()
            .any(|(label, value)| label == "Body" && value == "[redacted]"));

        let allowed_items = task_link_items(&row, &["search.documents".to_string()], &links);
        assert!(allowed_items
            .iter()
            .any(|(label, value)| label == "Kind" && value == "Document"));
        assert!(allowed_items
            .iter()
            .any(|(label, value)| label == "Kind" && value == "Message"));
        assert!(allowed_items
            .iter()
            .any(|(label, value)| label == "Route" && value == "/documents/doc-42"));
        assert!(allowed_items
            .iter()
            .any(|(label, value)| label == "Route" && value == "/messages/msg-77"));
        assert!(allowed_items.iter().all(|(label, _)| label.len() <= 8));
    }

    #[test]
    fn tasks_links_section_redacts_sensitive_bodies_and_records_activity_route() {
        let row = test_task_table_row("task-1001");
        let links = vec![TaskLinkedRecord {
            id: "doc-secret".to_string(),
            link_kind: "document".to_string(),
            label: "Carrier packet".to_string(),
            route_target: "/documents/doc-secret".to_string(),
            body: "password token abc123".to_string(),
            sensitive: false,
        }];

        let items = task_link_items(&row, &["search.documents".to_string()], &links);
        assert!(items
            .iter()
            .any(|(label, value)| label == "Body" && value == "[redacted]"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Act" && value == "GET /api/tasks/task-1001/activity"));
    }

    #[test]
    fn tasks_assignment_history_uses_route_owned_empty_state_without_placeholders() {
        let row = test_task_table_row("task-1001");
        let items = task_assignment_items(&row, &["search.read".to_string()], &[]);

        assert_eq!(
            items
                .iter()
                .map(|(label, value)| (label.as_str(), value.as_str()))
                .collect::<Vec<_>>(),
            vec![
                ("Owner", "ops@saber.example"),
                ("Queue", "STLoads"),
                ("Q Owner", "ops@saber.example"),
                ("Hist", "No history"),
                ("List", "GET /api/tasks/task-1001/assignments"),
                ("Handoff", "GET /api/tasks/task-1001/handoffs"),
                ("Assign", "Not permitted"),
                ("Hand", "Not permitted"),
            ]
        );
        assert!(items.iter().all(|(label, _)| label.len() <= 8));
    }

    #[test]
    fn tasks_assignment_history_shows_owner_queue_actor_time_and_reason() {
        let row = test_task_table_row("task-1001");
        let history = vec![
            test_task_assignment(
                "assignment-1",
                "owner",
                "ops@saber.example",
                "tracking@saber.example",
                "dispatcher@saber.example",
                "2026-05-24T09:00:00Z",
                "STLoads follow-up",
            ),
            test_task_assignment(
                "assignment-2",
                "queue",
                "STLoads",
                "Tracking",
                "lead@saber.example",
                "2026-05-24T10:30:00Z",
                "Coverage handoff",
            ),
        ];

        let items = task_assignment_items(&row, &["search.admin".to_string()], &history);
        let changes = items
            .iter()
            .filter(|(label, _)| label == "Change")
            .map(|(_, value)| value.as_str())
            .collect::<Vec<_>>();

        assert_eq!(
            changes,
            vec![
                "Queue STLoads -> Tracking",
                "Owner ops@saber.example -> tracking@saber.example"
            ]
        );
        assert!(items
            .iter()
            .any(|(label, value)| label == "Actor" && value == "lead@saber.example"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Time" && value == "2026-05-24 10:30"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Reason" && value == "Coverage handoff"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Assign"
                && value == "PATCH /api/tasks/task-1001/assignment"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Act" && value == "GET /api/tasks/task-1001/activity"));
        assert!(items.iter().all(|(label, _)| label.len() <= 8));
    }

    #[test]
    fn tasks_assignment_section_exposes_shift_handoff_history_and_action_routes() {
        let row = test_task_table_row("task-1001");
        let items = task_assignment_items(&row, &["search.admin".to_string()], &[]);

        assert!(items.iter().any(
            |(label, value)| label == "Handoff" && value == "GET /api/tasks/task-1001/handoffs"
        ));
        assert!(
            items
                .iter()
                .any(|(label, value)| label == "Hand"
                    && value == "POST /api/tasks/task-1001/handoffs")
        );
        assert!(items.iter().all(|(label, _)| label.len() <= 8));
    }

    #[test]
    fn tasks_assignment_history_redacts_sensitive_reasons() {
        let row = test_task_table_row("task-1001");
        let history = vec![test_task_assignment(
            "assignment-secret",
            "owner",
            "ops@saber.example",
            "billing@saber.example",
            "lead@saber.example",
            "2026-05-24T10:30:00Z",
            "Bearer token abc123",
        )];

        let items = task_assignment_items(&row, &["search.admin".to_string()], &history);
        assert!(items
            .iter()
            .any(|(label, value)| label == "Reason" && value == "[redacted]"));
    }

    #[test]
    fn tasks_sla_section_uses_route_owned_state_without_placeholder_escalation() {
        let mut row = test_task_table_row("task-1001");
        row.sla_label = "due soon".to_string();
        let items = task_sla_items(&row, &["search.read".to_string()], None);

        assert_eq!(
            items
                .iter()
                .map(|(label, value)| (label.as_str(), value.as_str()))
                .collect::<Vec<_>>(),
            vec![
                ("State", "Due soon"),
                ("Owner", "Missing"),
                ("Time", "Missing"),
                ("Route", "GET /api/tasks/task-1001/sla"),
                ("Esc", "Not permitted"),
            ]
        );
        assert!(items.iter().all(|(label, _)| label.len() <= 8));
    }

    #[test]
    fn tasks_sla_state_mapping_covers_due_overdue_stale_escalated_and_blocked() {
        for (raw, expected) in [
            ("due_soon", "Due soon"),
            ("overdue", "Overdue"),
            ("stale", "Stale"),
            ("escalated", "Escalated"),
            ("blocked", "Blocked"),
            ("paused", "Paused"),
            ("open", "Open"),
        ] {
            assert_eq!(task_sla_state_label(raw), expected);
        }
    }

    #[test]
    fn tasks_stale_detection_marks_rows_and_surfaces_refresh_or_escalation() {
        let mut row = test_task_table_row("task-stale");
        row.sla_label = "stale".to_string();

        assert!(task_is_stale(&row));
        assert_eq!(
            selectable_task_row_class(&row, ""),
            "tasks-row tasks-row-stale tasks-row-alert"
        );

        let sla_items = task_sla_items(&row, &["search.admin".to_string()], None);
        assert!(sla_items
            .iter()
            .any(|(label, value)| label == "State" && value == "Stale"));
        assert!(sla_items.iter().any(|(label, value)| label == "Refresh"
            && value == "GET /api/dashboard/tasks?selected_id=task-stale"));
        assert!(sla_items
            .iter()
            .any(|(label, value)| label == "Esc"
                && value == "POST /api/tasks/task-stale/escalations"));

        let actions = task_action_buttons(Some(&row), &["search.read".to_string()]);
        assert!(actions.iter().any(|action| {
            action.id == "refresh"
                && action.enabled
                && action.route == "GET /api/dashboard/tasks?selected_id=task-stale"
                && !action.requires_idempotency_key
        }));
    }

    #[test]
    fn tasks_blocking_indicators_mark_categories_reason_and_readiness_routes() {
        let mut load_close = test_task_table_row("task-close");
        load_close.status = "blocked".to_string();
        load_close.title = "Block load closeout".to_string();
        load_close.task_type_label = "Load follow-up".to_string();
        load_close.queue_label = "Closeout".to_string();
        load_close.source_label = "dashboard".to_string();
        load_close.sla_label = "blocked".to_string();

        let mut billing = test_task_table_row("task-billing");
        billing.status = "blocked".to_string();
        billing.title = "Billing hold pending approval".to_string();
        billing.task_type_label = "Billing review".to_string();
        billing.related_record_kind = "invoice".to_string();
        billing.related_record_id = "INV-1001".to_string();
        billing.related_label = "Invoice INV-1001".to_string();
        billing.queue_label = "Billing".to_string();
        billing.source_label = "dashboard".to_string();
        billing.sla_label = "blocked".to_string();

        let mut documents = test_task_table_row("task-docs");
        documents.status = "blocked".to_string();
        documents.task_type_label = "Document request".to_string();
        documents.related_record_kind = "document".to_string();
        documents.related_record_id = "DOC-1001".to_string();
        documents.related_label = "Document DOC-1001".to_string();
        documents.queue_label = "Documents".to_string();
        documents.source_label = "dashboard".to_string();
        documents.sla_label = "blocked".to_string();

        let mut tracking = test_task_table_row("task-track");
        tracking.status = "blocked".to_string();
        tracking.task_type_label = "Tracking check".to_string();
        tracking.title = "Tracking exception blocks delivery update".to_string();
        tracking.queue_label = "Tracking".to_string();
        tracking.source_label = "dashboard".to_string();
        tracking.sla_label = "blocked".to_string();

        let mut stloads = test_task_table_row("task-stloads");
        stloads.status = "blocked".to_string();
        stloads.sla_label = "blocked".to_string();

        for (row, category, reason) in [
            (&load_close, "load_close", "Load close blocked"),
            (&billing, "billing", "Billing blocked"),
            (&documents, "documents", "Documents blocked"),
            (&tracking, "tracking", "Tracking blocked"),
            (&stloads, "stloads_sync", "STLoads sync blocked"),
        ] {
            assert!(task_is_blocking(row));
            assert_eq!(task_blocker_category(row), Some(category));
            assert_eq!(task_blocker_reason(row), Some(reason));
            assert!(selectable_task_row_class(row, "").contains("tasks-row-blocking"));
            assert!(task_sla_table_label(row).starts_with("blocked - "));
        }

        let items = task_sla_items(&stloads, &["search.admin".to_string()], None);
        assert!(items
            .iter()
            .any(|(label, value)| label == "Block" && value == "STLoads sync blocked"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Ready" && value == "GET /load-boards/stloads/LD-1001"));
        assert!(items.iter().all(|(label, _)| label.len() <= 8));
    }

    #[test]
    fn tasks_alert_states_map_operational_categories_to_terse_actions() {
        let mut overdue = test_task_table_row("task-overdue");
        overdue.sla_label = "overdue".to_string();

        let mut due_soon = test_task_table_row("task-due");
        due_soon.sla_label = "due soon".to_string();

        let mut unassigned = test_task_table_row("task-unassigned");
        unassigned.priority_label = "critical".to_string();
        unassigned.owner_label = "-".to_string();

        let mut stale = test_task_table_row("task-stale-alert");
        stale.sla_label = "stale".to_string();

        let mut escalated = test_task_table_row("task-escalated");
        escalated.sla_label = "escalated".to_string();

        let mut blocked = test_task_table_row("task-blocked-alert");
        blocked.status = "blocked".to_string();
        blocked.sla_label = "blocked".to_string();

        for (row, category, label, route) in [
            (
                &overdue,
                "overdue",
                "Overdue",
                "/tasks?sla=overdue&selected_id=task-overdue&inspector=open",
            ),
            (
                &due_soon,
                "due_soon",
                "Due soon",
                "/tasks?sla=due_soon&selected_id=task-due&inspector=open",
            ),
            (
                &unassigned,
                "unassigned_priority",
                "Priority unassigned",
                "/tasks?view=unassigned&priority=critical&selected_id=task-unassigned&inspector=open",
            ),
            (
                &stale,
                "stale",
                "Stale",
                "/tasks?sla=stale&selected_id=task-stale-alert&inspector=open",
            ),
            (
                &escalated,
                "escalated",
                "Escalated",
                "/tasks?escalation=escalated&selected_id=task-escalated&inspector=open",
            ),
            (
                &blocked,
                "blocked",
                "STLoads sync blocked",
                "/tasks?sla=blocked&type=stloads_sync_issue&selected_id=task-blocked-alert&inspector=open",
            ),
        ] {
            let alert = task_alert_state(row).expect("task alert");
            assert_eq!(alert.category, category);
            assert_eq!(alert.label, label);
            assert_eq!(alert.route, route);
            assert!(alert.label.len() <= 24);
        }

        assert_eq!(
            task_alert_summary(&[
                overdue.clone(),
                due_soon.clone(),
                unassigned.clone(),
                stale.clone(),
                escalated.clone(),
                blocked.clone(),
            ]),
            "Alerts 6 | Blocked 1 | Esc 1"
        );

        let summary = task_summary_items(&blocked, &["search.read".to_string()]);
        assert!(summary.iter().any(|(label, value)| label == "Alert"
            && value == "STLoads sync blocked -> /tasks?sla=blocked&type=stloads_sync_issue&selected_id=task-blocked-alert&inspector=open"));
    }

    #[test]
    fn tasks_sla_section_shows_escalation_owner_time_and_action_when_permitted() {
        let mut row = test_task_table_row("task-1001");
        row.sla_label = "escalated".to_string();
        let escalation = TaskEscalationRecord {
            owner: "lead@saber.example".to_string(),
            escalated_at: "2026-05-24T13:15:00Z".to_string(),
            reason: "Overdue STLoads exception".to_string(),
            sensitive: false,
        };

        let items = task_sla_items(&row, &["search.admin".to_string()], Some(&escalation));
        assert!(items
            .iter()
            .any(|(label, value)| label == "State" && value == "Escalated"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Owner" && value == "lead@saber.example"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Time" && value == "2026-05-24 13:15"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Reason" && value == "Overdue STLoads exception"));
        assert!(items.iter().any(
            |(label, value)| label == "Esc" && value == "POST /api/tasks/task-1001/escalations"
        ));
        assert!(items.iter().all(|(label, _)| label.len() <= 8));
    }

    #[test]
    fn tasks_sla_section_redacts_sensitive_escalation_reason() {
        let row = test_task_table_row("task-1001");
        let escalation = TaskEscalationRecord {
            owner: "lead@saber.example".to_string(),
            escalated_at: "2026-05-24T13:15:00Z".to_string(),
            reason: "secret token abc123".to_string(),
            sensitive: false,
        };

        let items = task_sla_items(&row, &["search.admin".to_string()], Some(&escalation));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Reason" && value == "[redacted]"));
    }

    #[test]
    fn tasks_action_buttons_cover_required_task_mutations_routes_idempotency_and_audit() {
        let row = test_task_table_row("task-127");
        let actions = task_action_buttons(Some(&row), &task_all_action_permissions());
        let ids: Vec<&str> = actions.iter().map(|action| action.id).collect();

        assert_eq!(
            ids,
            vec![
                "create",
                "assign",
                "refresh",
                "reassign",
                "update_status",
                "block",
                "unblock",
                "change_priority",
                "change_due_date",
                "add_comment",
                "attach_evidence",
                "link_entity",
                "complete",
                "cancel",
                "reopen",
                "escalate",
                "archive",
                "print_summary",
                "pdf_summary",
                "export",
            ]
        );

        for expected in [
            ("create", "POST /api/tasks"),
            ("assign", "POST /api/dashboard/actions/assign"),
            ("refresh", "GET /api/dashboard/tasks?selected_id=task-127"),
            ("reassign", "PATCH /api/tasks/task-127/assignment"),
            ("update_status", "POST /api/dashboard/actions/status"),
            ("block", "PATCH /api/tasks/task-127/status"),
            ("unblock", "PATCH /api/tasks/task-127/status"),
            ("change_priority", "PATCH /api/tasks/task-127/priority"),
            ("change_due_date", "PATCH /api/tasks/task-127/due-date"),
            ("add_comment", "POST /api/tasks/task-127/comments"),
            ("attach_evidence", "POST /api/tasks/task-127/attachments"),
            ("link_entity", "POST /api/tasks/task-127/links"),
            ("complete", "PATCH /api/tasks/task-127/status"),
            ("cancel", "PATCH /api/tasks/task-127/status"),
            ("reopen", "PATCH /api/tasks/task-127/status"),
            ("escalate", "POST /api/tasks/task-127/escalations"),
            ("archive", "POST /api/tasks/task-127/archive"),
            ("print_summary", "GET /api/tasks/task-127/print-summary"),
            ("pdf_summary", "GET /api/tasks/task-127/pdf-summary"),
            ("export", "GET /api/dashboard/export?section=tasks"),
        ] {
            let action = actions
                .iter()
                .find(|action| action.id == expected.0)
                .expect("missing action");
            assert_eq!(action.route, expected.1);
            if !matches!(action.id, "reopen" | "unblock") {
                assert!(action.enabled, "{} should be enabled", action.id);
            }
        }

        for action in actions.iter().filter(|action| action.mutation) {
            assert!(
                action.requires_idempotency_key,
                "{} mutation must use idempotency",
                action.id
            );
            assert_eq!(action.audit, "task_action_audit");
        }

        assert!(
            !actions
                .iter()
                .find(|action| action.id == "export")
                .unwrap()
                .requires_idempotency_key
        );
        assert_eq!(
            actions
                .iter()
                .find(|action| action.id == "print_summary")
                .unwrap()
                .audit,
            "task_print_summary_read"
        );
        assert_eq!(
            actions
                .iter()
                .find(|action| action.id == "pdf_summary")
                .unwrap()
                .audit,
            "task_pdf_summary_export"
        );
    }

    #[test]
    fn tasks_mobile_tablet_action_bar_keeps_high_use_actions_reachable_and_wrapping() {
        let source = include_str!("tasks.rs");
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");
        let row = test_task_table_row("task-172");
        let actions = task_mobile_action_bar_buttons(Some(&row), &task_all_action_permissions());
        let ids: Vec<&str> = actions.iter().map(|action| action.id).collect();

        assert_eq!(
            ids,
            vec![
                "assign",
                "reassign",
                "update_status",
                "block",
                "unblock",
                "add_comment",
                "attach_evidence",
                "escalate",
                "complete",
                "archive",
            ]
        );
        assert_eq!(
            task_mobile_action_bar_summary(Some(&row), &task_all_action_permissions()),
            "9/10 actions available"
        );
        assert!(actions.iter().all(|action| action.mutation));
        assert!(actions.iter().all(|action| action.requires_idempotency_key));
        assert!(actions.iter().any(|action| {
            action.id == "attach_evidence" && action.route == "POST /api/tasks/task-172/attachments"
        }));
        assert!(actions.iter().any(|action| {
            action.id == "archive" && action.route == "POST /api/tasks/task-172/archive"
        }));

        for expected in [
            "tasks-mobile-action-bar",
            "aria-label=\"Selected task actions\"",
            "data-route-family=\"task-owned-actions\"",
            "aria-busy=\"false\"",
            "data-idempotency",
            "data-audit",
            "tasks-mobile-destructive",
        ] {
            assert!(
                source.contains(expected),
                "missing Tasks mobile action bar source {expected}"
            );
        }

        for expected in [
            ".tasks-mobile-action-bar",
            ".tasks-mobile-action-summary",
            ".tasks-mobile-action",
            "grid-template-columns: repeat(auto-fit, minmax(88px, 1fr))",
            "min-height: 44px",
            "overflow-wrap: anywhere",
            ".tasks-mobile-action:disabled",
            ".tasks-mobile-action[aria-busy=\"true\"]",
            ".tasks-mobile-action.tasks-mobile-destructive",
            "@media (min-width: 761px) and (max-width: 1120px)",
            "grid-template-columns: repeat(5, minmax(88px, 1fr))",
            "@media (max-width: 760px)",
            "grid-template-columns: repeat(2, minmax(0, 1fr))",
        ] {
            assert!(
                styles.contains(expected),
                "missing Tasks mobile action bar style {expected}"
            );
        }

        for expected in [
            "Tasks mobile and tablet action bar:",
            "Browser route:       /tasks",
            "No new API route",
            "PATCH /api/tasks/:id/assignment",
            "PATCH /api/tasks/:id/status",
            "POST /api/tasks/:id/comments",
            "POST /api/tasks/:id/attachments",
            "POST /api/tasks/:id/escalations",
            "POST /api/tasks/:id/archive",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                routes.contains(expected),
                "missing Tasks mobile action bar route documentation {expected}"
            );
        }
    }

    #[test]
    fn tasks_cross_module_workflow_buttons_are_permission_aware_and_hidden_when_denied() {
        let allowed = task_cross_module_workflow_buttons(
            "accounting",
            &["tasks.create".to_string(), "search.accounting".to_string()],
        );
        assert!(allowed.iter().any(|button| {
            button.id == "clear_billing_hold"
                && button.enabled
                && button.route == "POST /api/tasks/accounting/:record_kind/:record_id/complete"
        }));

        let denied = task_cross_module_workflow_buttons("accounting", &["tasks.read".to_string()]);
        assert!(
            denied.is_empty(),
            "denied source workflow buttons must be hidden instead of disabled"
        );

        let loads = task_cross_module_workflow_buttons(
            "loads",
            &["tasks.create".to_string(), "search.loads".to_string()],
        );
        for expected in ["request_tracking", "confirm_appointment"] {
            assert!(
                loads.iter().any(|button| button.id == expected),
                "missing load source workflow button {expected}"
            );
        }
    }

    #[test]
    fn tasks_action_buttons_disable_unsafe_actions_with_reason_text() {
        let row = test_task_table_row("task-128");
        let read_only = task_action_buttons(Some(&row), &["search.read".to_string()]);

        assert_eq!(
            read_only
                .iter()
                .find(|action| action.id == "assign")
                .unwrap()
                .disabled_reason
                .as_deref(),
            Some("Requires task assignment permission")
        );
        assert_eq!(
            read_only
                .iter()
                .find(|action| action.id == "export")
                .unwrap()
                .disabled_reason
                .as_deref(),
            Some("Requires task export permission")
        );

        let no_selection = task_action_buttons(None, &task_all_action_permissions());
        for id in [
            "assign",
            "reassign",
            "update_status",
            "block",
            "unblock",
            "change_priority",
            "change_due_date",
            "add_comment",
            "attach_evidence",
            "link_entity",
            "complete",
            "cancel",
            "reopen",
            "escalate",
            "archive",
            "print_summary",
            "pdf_summary",
        ] {
            assert_eq!(
                no_selection
                    .iter()
                    .find(|action| action.id == id)
                    .unwrap()
                    .disabled_reason
                    .as_deref(),
                Some("Select a task first"),
                "{id} should require a selected task"
            );
        }

        let mut completed = row.clone();
        completed.status = "completed".to_string();
        let completed_actions =
            task_action_buttons(Some(&completed), &task_all_action_permissions());
        assert_eq!(
            completed_actions
                .iter()
                .find(|action| action.id == "complete")
                .unwrap()
                .disabled_reason
                .as_deref(),
            Some("Task is already complete")
        );
        assert!(
            completed_actions
                .iter()
                .find(|action| action.id == "reopen")
                .unwrap()
                .enabled
        );
    }

    #[test]
    fn tasks_bulk_actions_cover_assign_status_priority_export_routes_idempotency_and_audit() {
        let selected = vec!["task-1001".to_string(), "task-2002".to_string()];
        let actions = task_bulk_actions(&selected, &task_all_action_permissions());
        let ids: Vec<&str> = actions.iter().map(|action| action.id).collect();

        assert_eq!(ids, vec!["assign", "status", "priority", "export"]);
        for expected in [
            ("assign", "POST /api/dashboard/bulk"),
            ("status", "POST /api/dashboard/bulk"),
            ("priority", "PATCH /api/tasks/bulk/priority"),
            (
                "export",
                "GET /api/dashboard/export?section=tasks&selected_ids=task-1001%2Ctask-2002",
            ),
        ] {
            let action = actions
                .iter()
                .find(|action| action.id == expected.0)
                .expect("missing bulk action");
            assert_eq!(action.route, expected.1);
            assert!(action.enabled, "{} should be enabled", action.id);
        }

        for action in actions.iter().filter(|action| action.mutation) {
            assert!(action.requires_idempotency_key);
            assert_eq!(action.audit, "task_bulk_action_audit");
        }
        assert!(
            !actions
                .iter()
                .find(|action| action.id == "export")
                .unwrap()
                .requires_idempotency_key
        );
    }

    #[test]
    fn tasks_bulk_actions_disable_without_selection_or_permission() {
        let empty = task_bulk_actions(&[], &task_all_action_permissions());
        assert!(empty.iter().all(|action| !action.enabled));
        assert!(empty
            .iter()
            .all(|action| action.disabled_reason.as_deref() == Some("Select one or more tasks")));

        let read_only = task_bulk_actions(&["task-1001".to_string()], &["search.read".to_string()]);
        assert_eq!(
            read_only
                .iter()
                .find(|action| action.id == "assign")
                .unwrap()
                .disabled_reason
                .as_deref(),
            Some("Requires bulk assignment permission")
        );
        assert_eq!(
            read_only
                .iter()
                .find(|action| action.id == "export")
                .unwrap()
                .disabled_reason
                .as_deref(),
            Some("Requires task export permission")
        );
    }

    #[test]
    fn tasks_bulk_result_message_reports_partial_success_and_per_task_failures() {
        let outcome = TaskBulkOutcome {
            selected: 5,
            succeeded: 3,
            failed: 2,
            skipped: 1,
            failures: vec![
                TaskBulkFailure {
                    task_id: "task-1001".to_string(),
                    reason: "Task closed".to_string(),
                    route: "PATCH /api/tasks/task-1001/status".to_string(),
                },
                TaskBulkFailure {
                    task_id: "task-2002".to_string(),
                    reason: "Permission denied".to_string(),
                    route: "POST /api/dashboard/bulk".to_string(),
                },
            ],
        };

        assert_eq!(
            task_bulk_result_message(&outcome),
            "3 changed, 2 failed, 1 skipped"
        );
        assert_eq!(
            task_bulk_failure_items(&outcome),
            vec![
                (
                    "task-1001".to_string(),
                    "Task closed - PATCH /api/tasks/task-1001/status".to_string()
                ),
                (
                    "task-2002".to_string(),
                    "Permission denied - POST /api/dashboard/bulk".to_string()
                ),
            ]
        );
    }

    #[test]
    fn tasks_bulk_action_review_contract_requires_confirmation_before_mutation() {
        let source = include_str!("tasks.rs");
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");

        for expected in [
            "TASK_BULK_REVIEW_ROUTE",
            "task_bulk_review_route",
            "POST /api/tasks/bulk/review",
            "TaskBulkReviewContract",
            "TaskBulkReviewItem",
            "TaskBulkReviewState",
            "task_bulk_review_request",
            "task_bulk_review_summary",
            "task_bulk_review_requires_confirmation",
            "task_bulk_review_warning_items",
            "tasks-bulk-review",
            "Confirm bulk action",
            "affected_count",
            "per_task",
        ] {
            assert!(
                source.contains(expected),
                "missing Tasks bulk review frontend contract {expected}"
            );
        }

        for expected in [
            ".tasks-bulk-review",
            ".tasks-bulk-review-actions",
            ".tasks-bulk-review-warning",
            ".tasks-bulk-review-results",
        ] {
            assert!(
                styles.contains(expected),
                "missing Tasks bulk review style {expected}"
            );
        }

        assert!(routes.contains("POST /api/tasks/bulk/review"));
        assert!(routes.contains("STLoads remains the loadboard of record"));
    }

    #[test]
    fn tasks_optimistic_updates_apply_reconcile_and_rollback_without_losing_context() {
        let mut target = test_task_table_row("task-1001");
        target.owner_label = "ops@saber.example".to_string();
        target.priority_label = "normal".to_string();
        target.due_label = "2026-05-25 09:00".to_string();
        let other = test_task_table_row("task-2002");
        let rows = vec![target.clone(), other.clone()];
        let update = TaskOptimisticUpdate {
            task_id: "task-1001".to_string(),
            route: "PATCH /api/tasks/task-1001/status".to_string(),
            status: Some("in_progress".to_string()),
            owner: Some("lead@saber.example".to_string()),
            priority: Some("urgent".to_string()),
            due_label: Some("2026-05-26 14:30".to_string()),
        };

        let (pending, snapshot) = task_apply_optimistic_update(&rows, "task-1001", &update);
        assert_eq!(pending.selected_id, "task-1001");
        assert_eq!(pending.message, "Saving");
        assert_eq!(pending.route, "PATCH /api/tasks/task-1001/status");
        assert_eq!(pending.rows.len(), 2);
        assert_eq!(pending.rows[0].status, "in_progress");
        assert_eq!(pending.rows[0].owner_label, "lead@saber.example");
        assert_eq!(pending.rows[0].priority_label, "critical");
        assert_eq!(pending.rows[0].due_label, "2026-05-26 14:30");
        assert_eq!(pending.rows[0].updated_label, "Pending");
        assert_eq!(pending.rows[1], other);

        let mut backend_row = pending.rows[0].clone();
        backend_row.updated_label = "2026-05-25 15:45".to_string();
        let reconciled = task_reconcile_optimistic_update(&pending, backend_row.clone());
        assert_eq!(reconciled.selected_id, "task-1001");
        assert_eq!(reconciled.message, "Saved");
        assert_eq!(reconciled.rows[0], backend_row);
        assert_eq!(reconciled.rows[1].id, "task-2002");

        let rolled_back =
            task_rollback_optimistic_update(snapshot, "PATCH /api/tasks/task-1001/status");
        assert_eq!(rolled_back.selected_id, "task-1001");
        assert_eq!(rolled_back.message, "Action failed");
        assert_eq!(rolled_back.route, "PATCH /api/tasks/task-1001/status");
        assert_eq!(rolled_back.rows, rows);
    }

    #[test]
    fn tasks_undo_safe_mutation_feedback_preserves_input_and_never_fails_silently() {
        let source = include_str!("tasks.rs");
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");

        for expected in [
            "TaskMutationFeedback",
            "TaskMutationDraft",
            "task_mutation_success_feedback",
            "task_mutation_failure_feedback",
            "task_mutation_validation_feedback",
            "task_mutation_feedback_items",
            "task_preserve_validation_draft",
            "tasks-mutation-feedback",
            "tasks-mutation-success",
            "tasks-mutation-failure",
            "tasks-mutation-validation",
            "Action saved",
            "Action failed",
            "Validation failed",
        ] {
            assert!(
                source.contains(expected),
                "missing Tasks undo-safe mutation feedback source {expected}"
            );
        }

        for expected in [
            ".tasks-mutation-feedback",
            ".tasks-mutation-success",
            ".tasks-mutation-failure",
            ".tasks-mutation-validation",
        ] {
            assert!(
                styles.contains(expected),
                "missing Tasks undo-safe mutation feedback style {expected}"
            );
        }

        let draft = TaskMutationDraft {
            route: "PATCH /api/tasks/task-1001/status".to_string(),
            task_id: "task-1001".to_string(),
            field: "status".to_string(),
            value: "blocked".to_string(),
        };
        let validation = task_mutation_validation_feedback(
            &draft,
            "invalid_task_status",
            "PATCH /api/tasks/task-1001/status",
        );
        assert_eq!(validation.kind, "validation");
        assert_eq!(validation.draft, Some(draft.clone()));
        assert_eq!(task_preserve_validation_draft(&validation), Some(draft));
        assert_eq!(
            task_mutation_feedback_items(&validation),
            vec![
                (
                    "Validation failed".to_string(),
                    "invalid_task_status - PATCH /api/tasks/task-1001/status".to_string()
                ),
                (
                    "Preserved input".to_string(),
                    "task-1001 status=blocked".to_string()
                )
            ]
        );

        let success = task_mutation_success_feedback("PATCH /api/tasks/task-1001/status");
        assert_eq!(success.kind, "success");
        assert_eq!(success.message, "Action saved");
        let failure = task_mutation_failure_feedback(
            "permission_denied",
            "PATCH /api/tasks/task-1001/status",
        );
        assert_eq!(failure.kind, "failure");
        assert_eq!(failure.message, "Action failed");
        assert_eq!(failure.detail, "permission_denied");

        assert!(routes.contains("Tasks undo-safe mutation feedback:"));
        assert!(routes.contains("PATCH /api/tasks/:id"));
        assert!(routes.contains("POST /api/dashboard/actions/assign"));
        assert!(routes.contains("POST /api/dashboard/actions/status"));
        assert!(routes.contains("STLoads remains the loadboard of record"));
    }

    #[test]
    fn tasks_stale_data_protection_surfaces_refresh_and_reapply() {
        let source = include_str!("tasks.rs");
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");

        for expected in [
            "TaskStaleWriteConflict",
            "expected_updated_at",
            "current_updated_at",
            "task_stale_conflict_feedback",
            "task_stale_conflict_refresh_route",
            "task_stale_conflict_reapply_draft",
            "tasks-stale-conflict",
            "Refresh",
            "Reapply",
        ] {
            assert!(
                source.contains(expected),
                "missing Tasks stale data protection source {expected}"
            );
        }

        assert!(styles.contains(".tasks-stale-conflict"));
        assert!(styles.contains(".tasks-mutation-stale"));

        let draft = TaskMutationDraft {
            route: "PATCH /api/tasks/task-1001/status".to_string(),
            task_id: "task-1001".to_string(),
            field: "status".to_string(),
            value: "blocked".to_string(),
        };
        let conflict = TaskStaleWriteConflict {
            task_id: "task-1001".to_string(),
            expected_updated_at: Some("2026-05-25T12:00:00Z".to_string()),
            current_updated_at: "2026-05-25T12:03:00Z".to_string(),
            refresh_route: task_stale_conflict_refresh_route("task-1001"),
        };
        let feedback = task_stale_conflict_feedback(&conflict, &draft);

        assert_eq!(feedback.kind, "stale");
        assert_eq!(feedback.message, "Refresh required");
        assert_eq!(
            feedback.route,
            "GET /api/dashboard/tasks?selected_id=task-1001"
        );
        assert_eq!(task_stale_conflict_reapply_draft(&feedback), Some(draft));
        assert!(feedback.detail.contains("2026-05-25T12:03:00Z"));

        assert!(routes.contains("Tasks stale data protection:"));
        assert!(routes.contains("PATCH /api/tasks/:id"));
        assert!(routes.contains("stale_task_update_conflict"));
        assert!(routes.contains("STLoads remains the loadboard of record"));
    }

    #[test]
    fn tasks_lifecycle_state_machine_defines_valid_statuses_and_transitions() {
        assert_eq!(
            task_lifecycle_statuses(),
            vec![
                "open",
                "assigned",
                "in_progress",
                "waiting",
                "blocked",
                "escalated",
                "completed",
                "canceled",
                "archived",
            ]
        );

        for (from, to, expected) in [
            ("open", "assigned", true),
            ("open", "in_progress", true),
            ("open", "waiting", true),
            ("open", "blocked", true),
            ("open", "escalated", true),
            ("open", "completed", true),
            ("open", "canceled", true),
            ("assigned", "in_progress", true),
            ("in_progress", "waiting", true),
            ("in_progress", "blocked", true),
            ("in_progress", "escalated", true),
            ("in_progress", "completed", true),
            ("waiting", "in_progress", true),
            ("waiting", "blocked", true),
            ("blocked", "open", true),
            ("blocked", "in_progress", true),
            ("blocked", "completed", false),
            ("blocked", "archived", false),
            ("escalated", "completed", true),
            ("completed", "open", true),
            ("completed", "archived", true),
            ("completed", "canceled", false),
            ("canceled", "open", true),
            ("canceled", "archived", true),
            ("canceled", "completed", false),
            ("archived", "open", false),
            ("open", "mystery", false),
        ] {
            assert_eq!(
                task_lifecycle_transition_allowed(from, to),
                expected,
                "{from} -> {to}"
            );
        }
    }

    #[test]
    fn tasks_lifecycle_next_actions_match_status_state_machine() {
        for (status, expected_enabled, expected_disabled) in [
            (
                "open",
                vec!["complete", "cancel"],
                vec![("reopen", "Task is not closed")],
            ),
            (
                "blocked",
                vec!["cancel"],
                vec![("complete", "Resolve blocker before completing")],
            ),
            (
                "completed",
                vec!["reopen"],
                vec![
                    ("complete", "Task is already complete"),
                    ("cancel", "Cannot cancel a completed task"),
                ],
            ),
            (
                "canceled",
                vec!["reopen"],
                vec![
                    ("complete", "Reopen task before completing"),
                    ("cancel", "Task is already canceled"),
                ],
            ),
        ] {
            let mut row = test_task_table_row(&format!("task-{status}"));
            row.status = status.to_string();
            let actions = task_action_buttons(Some(&row), &task_all_action_permissions());

            for id in expected_enabled {
                assert!(
                    actions
                        .iter()
                        .find(|action| action.id == id)
                        .unwrap()
                        .enabled,
                    "{status} should enable {id}"
                );
            }
            for (id, reason) in expected_disabled {
                assert_eq!(
                    actions
                        .iter()
                        .find(|action| action.id == id)
                        .unwrap()
                        .disabled_reason
                        .as_deref(),
                    Some(reason),
                    "{status} should disable {id}"
                );
            }
        }
    }

    #[test]
    fn tasks_inspector_drawer_visual_contract_is_scrollable_responsive_and_route_owned() {
        let source = include_str!("tasks.rs");
        let styles = include_str!("../../styles.css");

        for expected in [
            "tasks-workspace-grid",
            "tasks-inspector-drawer",
            "tasks-inspector-body",
            "tasks-inspector-section",
            "task_inspector_sections",
            "selected_task_row",
            "task_inspector_title",
        ] {
            assert!(
                source.contains(expected),
                "missing task inspector frontend contract {expected}"
            );
        }
        assert!(styles.contains(".tasks-workspace-grid"));
        assert!(styles.contains(".tasks-inspector-drawer"));
        assert!(styles.contains(".tasks-inspector-body"));
        assert!(styles.contains(".inspector-stale"));
        assert!(styles.contains("overflow-y: auto"));
        assert!(styles.contains("@media (max-width: 900px)"));
    }

    #[test]
    fn tasks_responsive_layout_keeps_dense_table_sheet_and_documented_routes() {
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");

        for expected in [
            ".tasks-workspace-grid",
            "grid-template-columns: minmax(0, 1fr) minmax(300px, var(--tasks-inspector-width, 360px))",
            ".tasks-table-scroll",
            "overflow-x: auto",
            ".dense-tasks-table table",
            "min-width: 1840px",
            "@media (max-width: 1120px)",
            ".tasks-command-bar",
            "flex-wrap: wrap",
            ".tasks-command-filters",
            "flex: 1 1 520px",
            "@media (max-width: 900px)",
            "grid-template-columns: 1fr",
            "@media (max-width: 760px)",
            ".tasks-inspector-drawer.inspector-open",
            "height: calc(100dvh - 16px)",
            ".tasks-inspector-drawer.inspector-open .tasks-inspector-shell",
            "height: 100%",
        ] {
            assert!(
                styles.contains(expected),
                "missing responsive Tasks CSS contract {expected}"
            );
        }

        for expected in [
            "Tasks responsive layout:",
            "Browser route:       /tasks",
            "Session route:       GET /api/auth/session",
            "Data route:          GET /api/dashboard/tasks",
            "Export route:        GET /api/dashboard/export?section=tasks",
            "Create route:        POST /api/tasks",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                routes.contains(expected),
                "missing responsive Tasks route documentation {expected}"
            );
        }
    }

    #[test]
    fn tasks_visual_contract_blocks_overlap_raw_api_labels_and_unstyled_command_links() {
        let source = include_str!("tasks.rs");
        let production_source = source
            .split("#[cfg(test)]")
            .next()
            .expect("production tasks source");
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");

        for expected in [
            ".tasks-visual-contract",
            ".tasks-command-actions a",
            ".tasks-command-actions a:hover",
            ".tasks-command-actions a:active",
            ".tasks-command-actions a[aria-disabled=\"true\"]",
            ".tasks-command-actions .loading",
            ".tasks-command-actions .success",
            ".tasks-command-actions .error",
            ".tasks-table-scroll",
            "scrollbar-gutter: stable",
            "overscroll-behavior-inline: contain",
            "table-layout: fixed",
            "max-width: 220px",
            "text-overflow: ellipsis",
            ".tasks-row td",
            "min-height: var(--ops-table-row-height)",
            ".tasks-inspector-section :is(h3, dt, dd, a, button)",
            "word-break: break-word",
            ".tasks-error-state",
            "flex-wrap: wrap",
            ".tasks-empty-state > div",
            "@media (min-width: 761px) and (max-width: 1120px)",
            ".tasks-command-actions",
            "flex: 1 1 280px",
            ".tasks-table-panel",
            "min-height: 420px",
            ".tasks-visual-contract-no-raw-api",
        ] {
            assert!(
                styles.contains(expected),
                "missing Tasks production visual CSS contract {expected}"
            );
        }

        for forbidden in [
            "Raw route",
            "API debug",
            "GET /api/dashboard/tasks\"</",
            "POST /api/dashboard/bulk\"</",
            "stack trace",
        ] {
            assert!(
                !production_source.contains(forbidden),
                "visible Tasks source should not expose {forbidden}"
            );
        }

        for expected in [
            "Tasks visual contract and tablet behavior:",
            "Browser route:       /tasks",
            "No new API route",
            "GET /api/dashboard/tasks",
            "GET /api/dashboard/export?section=tasks",
            "no raw API labels",
            "desktop and tablet",
            "no overlapping text",
            "keyboard focus order",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                routes.contains(expected),
                "missing Tasks visual route documentation {expected}"
            );
        }
    }

    #[test]
    fn tasks_command_bar_defines_required_controls_and_permission_gates() {
        let styles = include_str!("../../styles.css");
        let source = include_str!("tasks.rs");
        let production_source = source
            .split("#[cfg(test)]")
            .next()
            .expect("production tasks source");

        for expected in [
            "aria-label=\"Task search\"",
            "aria-label=\"Assignee\"",
            "aria-label=\"Status\"",
            "aria-label=\"Priority\"",
            "aria-label=\"Due date\"",
            "aria-label=\"Task type\"",
            "aria-label=\"Related entity\"",
            "tasks_command_permissions",
            "tasks_export_url",
            "POST /api/tasks",
            "data-duplicate-route",
            "task_bulk_actions",
            "Bulk assign",
            "Bulk status",
            "Bulk priority",
            "Bulk export",
            "PATCH /api/tasks/bulk/priority",
        ] {
            assert!(
                source.contains(expected),
                "missing task command control {expected}"
            );
        }
        assert!(
            production_source.contains("on:click=move |_| create_task_from_command_bar()"),
            "New Task button must invoke the create-task action"
        );
        assert!(
            production_source.contains("Request::post(TASK_QUICK_CREATE_ROUTE)")
                && production_source.contains("x-sabertms-csrf")
                && production_source.contains("idempotency-key"),
            "New Task quick create must use the canonical task create route with CSRF and idempotency"
        );

        assert!(styles.contains(".tasks-command-bar"));
        assert!(styles.contains(".tasks-command-filters"));
        assert!(styles.contains(".tasks-command-actions"));

        let read_only = tasks_command_permissions(&["search.read".to_string()]);
        assert!(read_only.can_filter);
        assert!(!read_only.can_create);
        assert!(!read_only.can_use_owner_filter);
        assert!(!read_only.can_export);

        let creator = tasks_command_permissions(&["tasks.create".to_string()]);
        assert!(creator.can_create);

        let exporter = tasks_command_permissions(&["search.export".to_string()]);
        assert!(exporter.can_export);
    }

    #[test]
    fn tasks_command_bar_create_payload_uses_task_quick_create_defaults() {
        let payload = task_create_command_payload(&TaskCommandFilters::default());

        assert_eq!(payload.title, "New task");
        assert_eq!(payload.entity_type.as_deref(), Some("task"));
        assert_eq!(payload.task_type.as_deref(), Some("general_follow_up"));
        assert_eq!(payload.priority.as_deref(), Some("normal"));
        assert_eq!(payload.queue.as_deref(), Some("general"));
        assert_eq!(payload.source_record_kind.as_deref(), Some("task"));
        assert_eq!(payload.source_record_id, None);

        let mut filters = TaskCommandFilters::default();
        filters.source = "edi_tenders".to_string();
        filters.related = "TENDER-42".to_string();
        let tender_payload = task_create_command_payload(&filters);

        assert_eq!(tender_payload.title, "New tender follow-up");
        assert_eq!(tender_payload.entity_type.as_deref(), Some("edi_tender"));
        assert_eq!(
            tender_payload.task_type.as_deref(),
            Some("tender_follow_up")
        );
        assert_eq!(tender_payload.priority.as_deref(), Some("high"));
        assert_eq!(tender_payload.queue.as_deref(), Some("tenders"));
        assert_eq!(
            tender_payload.source_record_id.as_deref(),
            Some("TENDER-42")
        );

        let mut selected_filters = TaskCommandFilters::default();
        selected_filters.selected_id = "/tasks/task-1001?inspector=open".to_string();
        let selected_payload = task_create_command_payload(&selected_filters);

        assert_eq!(selected_payload.title, "New task");
        assert_eq!(selected_payload.source_record_kind.as_deref(), Some("task"));
        assert_eq!(
            selected_payload.source_record_id.as_deref(),
            Some("task-1001")
        );
    }

    #[test]
    fn tasks_quick_create_covers_enterprise_entry_contexts_and_route_docs() {
        let source = include_str!("tasks.rs");
        let routes = include_str!("../../../apiroutes.md");
        let docs = include_str!("../../../docs/tasks-quick-create.md");
        let script = include_str!("../../../scripts/tasks-quick-create-check.ps1");
        let package_json = include_str!("../../../package.json");

        for expected in [
            "TASK_QUICK_CREATE_ROUTE",
            "Request::post(TASK_QUICK_CREATE_ROUTE)",
            "x-sabertms-csrf",
            "idempotency-key",
            "task_quick_create_contexts",
            "task_quick_create_source_kind",
            "task_quick_create_defaults",
            "task_create_command_payload",
            "duplicate_active_task",
        ] {
            assert!(
                source.contains(expected),
                "missing quick-create frontend contract {expected}"
            );
        }

        for (context, source, task_type, priority, queue, title) in [
            (
                "global_header",
                "task",
                "general_follow_up",
                "normal",
                "general",
                "New task",
            ),
            (
                "command_center",
                "task",
                "general_follow_up",
                "normal",
                "general",
                "New task",
            ),
            (
                "loads",
                "load",
                "load_follow_up",
                "normal",
                "dispatch",
                "New load follow-up",
            ),
            (
                "tracking",
                "tracking",
                "tracking_check",
                "high",
                "tracking",
                "New tracking follow-up",
            ),
            (
                "documents",
                "document",
                "document_request",
                "normal",
                "documents",
                "New document request",
            ),
            (
                "edi_tenders",
                "edi_tender",
                "tender_follow_up",
                "high",
                "tenders",
                "New tender follow-up",
            ),
            (
                "load_boards",
                "loadboard",
                "stloads_sync_issue",
                "high",
                "stloads_exceptions",
                "New load board follow-up",
            ),
            (
                "ltl_orders",
                "ltl_order",
                "ltl_follow_up",
                "normal",
                "ltl",
                "New LTL follow-up",
            ),
            (
                "customers",
                "customer",
                "customer_update",
                "normal",
                "customer_service",
                "New customer follow-up",
            ),
            (
                "carriers",
                "carrier",
                "carrier_call",
                "normal",
                "carrier",
                "New carrier follow-up",
            ),
            (
                "shippers",
                "shipper",
                "general_follow_up",
                "normal",
                "general",
                "New shipper follow-up",
            ),
            (
                "locations",
                "location",
                "general_follow_up",
                "normal",
                "general",
                "New location follow-up",
            ),
            (
                "assets",
                "asset",
                "compliance_review",
                "high",
                "compliance",
                "New asset follow-up",
            ),
            (
                "search",
                "task",
                "general_follow_up",
                "normal",
                "general",
                "New task",
            ),
        ] {
            let mut filters = TaskCommandFilters::default();
            filters.source = context.to_string();
            filters.related = format!("{context}-123");
            let payload = task_create_command_payload(&filters);
            assert_eq!(payload.entity_type.as_deref(), Some(source), "{context}");
            assert_eq!(payload.task_type.as_deref(), Some(task_type), "{context}");
            assert_eq!(payload.priority.as_deref(), Some(priority), "{context}");
            assert_eq!(payload.queue.as_deref(), Some(queue), "{context}");
            assert_eq!(payload.title, title, "{context}");
            assert_eq!(
                payload.source_record_id.as_deref(),
                Some(format!("{context}-123").as_str()),
                "{context}"
            );
        }

        let contexts = task_quick_create_contexts();
        for expected in [
            "global header",
            "Command Center",
            "Loads",
            "Tracking",
            "Documents",
            "EDI/Tenders",
            "Load Boards",
            "LTL Orders",
            "Customers",
            "Carriers",
            "Shippers",
            "Locations",
            "Assets",
            "Search",
        ] {
            assert!(
                contexts.iter().any(|context| context.label == expected),
                "missing quick-create context {expected}"
            );
        }

        for expected in [
            "Tasks quick create:",
            "POST /api/tasks",
            "docs/tasks-quick-create.md",
            "scripts/tasks-quick-create-check.ps1",
            "npm run test:tasks:quick-create",
            "global header",
            "Command Center",
            "Load Boards",
            "duplicate_active_task",
            "task_create",
        ] {
            assert!(
                routes.contains(expected),
                "missing quick-create route doc {expected}"
            );
        }

        for expected in [
            "Tasks quick create",
            "POST /api/tasks",
            "global header",
            "Command Center",
            "Loads",
            "Tracking",
            "Documents",
            "EDI/Tenders",
            "Load Boards",
            "LTL Orders",
            "Customers",
            "Carriers",
            "Shippers",
            "Locations",
            "Assets",
            "Search",
            "required-field validation",
            "source prefill",
            "owner defaults",
            "permission denial",
            "duplicate prevention",
            "idempotency",
            "audit events",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                docs.contains(expected),
                "missing quick-create doc {expected}"
            );
        }

        for expected in [
            "Tasks quick create validation",
            "GET /api/auth/session",
            "POST /api/tasks",
            "docs/tasks-quick-create.md",
            "apiroutes.md",
            "Tasks quick create validation passed.",
        ] {
            assert!(
                script.contains(expected),
                "missing quick-create script {expected}"
            );
        }

        assert!(package_json.contains("\"test:tasks:quick-create\""));
        assert!(package_json.contains("scripts/tasks-quick-create-check.ps1"));
    }

    #[test]
    fn tasks_create_duplicate_warning_route_uses_backend_owned_rows() {
        let mut filters = TaskCommandFilters::default();
        filters.query = "Resolve STLoads 204".to_string();
        filters.task_type = "stloads_sync_issue".to_string();
        filters.source = "tasks_api".to_string();
        filters.related_type = "load".to_string();
        filters.related = "LD-1001".to_string();
        filters.selected_id = "task-1001".to_string();
        filters.inspector = "open".to_string();

        let route = task_duplicate_warning_route(&filters);

        assert!(route.starts_with("/api/tasks?"));
        assert!(route.contains("status=open"));
        assert!(route.contains("q=Resolve%20STLoads%20204"));
        assert!(route.contains("type=stloads_sync_issue"));
        assert!(route.contains("source=tasks_api"));
        assert!(route.contains("related_type=load"));
        assert!(route.contains("related=LD-1001"));
        assert!(!route.contains("selected_id="));
        assert!(!route.contains("inspector="));
    }

    #[test]
    fn tasks_frontend_interaction_tests_cover_operator_workflows_states_and_routes() {
        let source = include_str!("tasks.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for test_name in [
            "tasks_saved_views_include_required_builtin_views_and_compact_labels",
            "tasks_advanced_filters_round_trip_chips_and_clear_actions",
            "tasks_sort_options_are_stable_url_persisted_and_compact",
            "tasks_selection_round_trips_url_and_clears_missing_records",
            "tasks_inspector_drawer_sections_are_complete_and_terse",
            "tasks_action_buttons_cover_required_task_mutations_routes_idempotency_and_audit",
            "tasks_comments_show_author_timestamp_and_permissioned_delete_route",
            "tasks_bulk_actions_cover_assign_status_priority_export_routes_idempotency_and_audit",
            "tasks_empty_and_no_results_states_do_not_render_placeholder_rows",
            "tasks_loading_states_distinguish_table_inspector_comments_and_bulk_without_layout_shift",
            "tasks_error_states_are_operator_safe_scoped_and_preserve_existing_rows",
            "tasks_permission_policy_gates_controls_and_hides_restricted_data",
            "tasks_keyboard_frontend_contract_uses_page_level_shortcuts",
            "tasks_responsive_layout_keeps_dense_table_sheet_and_documented_routes",
        ] {
            assert!(
                source.contains(test_name),
                "missing task frontend interaction test {test_name}"
            );
        }

        for route in [
            "GET /api/auth/session",
            "GET /api/dashboard/tasks",
            "GET /api/tasks/data-quality",
            "GET /api/tasks/:id",
            "POST /api/tasks",
            "PATCH /api/tasks/:id/assignment",
            "PATCH /api/tasks/:id/status",
            "POST /api/tasks/:id/comments",
            "GET /api/tasks/:id/print-summary",
            "GET /api/tasks/:id/pdf-summary",
            "POST /api/tasks/bulk/review",
            "POST /api/dashboard/bulk",
            "GET /api/dashboard/export?section=tasks",
            "/tasks?selected_id={task_id}&inspector=open",
        ] {
            assert!(
                route_docs.contains(route),
                "missing task frontend interaction route documentation {route}"
            );
        }

        for expected in [
            "Tasks frontend interaction test coverage:",
            "Saved views, filters, and sorting",
            "Selection and inspector",
            "Create, assign, complete, comment, and bulk actions",
            "Empty, loading, error, partial failure, and permission-restricted states",
            "Keyboard navigation",
            "Responsive layout",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing task frontend interaction documentation {expected}"
            );
        }
    }

    #[test]
    fn tasks_permission_policy_gates_controls_and_hides_restricted_data() {
        let row = test_task_table_row("task-1001");
        let action_permissions = vec![
            ("tasks.create", "create"),
            ("tasks.update", "update_status"),
            ("tasks.assign", "assign"),
            ("tasks.status", "update_status"),
            ("tasks.priority", "change_priority"),
            ("tasks.due_date", "change_due_date"),
            ("tasks.comment", "add_comment"),
            ("tasks.link", "link_entity"),
            ("tasks.escalate", "escalate"),
            ("tasks.export", "export"),
        ];

        for (permission, action_id) in action_permissions {
            let actions = task_action_buttons(Some(&row), &[permission.to_string()]);
            assert!(
                actions
                    .iter()
                    .any(|action| action.id == action_id && action.enabled),
                "{permission} should enable {action_id}"
            );
        }

        let status_actions = task_action_buttons(Some(&row), &["tasks.status".to_string()]);
        assert!(status_actions
            .iter()
            .any(|action| action.id == "complete" && action.enabled));
        assert!(status_actions
            .iter()
            .any(|action| action.id == "cancel" && action.enabled));

        let read_only_actions = task_action_buttons(Some(&row), &["tasks.read".to_string()]);
        assert!(read_only_actions
            .iter()
            .any(|action| action.id == "refresh" && action.enabled));
        assert!(read_only_actions.iter().any(|action| action.id == "assign"
            && action.disabled_reason.as_deref() == Some("Requires task assignment permission")));
        assert!(read_only_actions.iter().any(|action| action.id == "export"
            && action.disabled_reason.as_deref() == Some("Requires task export permission")));

        let bulk_without_bulk_permission = task_bulk_actions(
            &["task-1001".to_string()],
            &["tasks.assign".to_string(), "tasks.status".to_string()],
        );
        assert!(bulk_without_bulk_permission
            .iter()
            .any(|action| action.id == "assign"
                && action.disabled_reason.as_deref() == Some("Requires task bulk permission")));

        let command = tasks_command_permissions(&["tasks.read".to_string()]);
        assert!(command.can_filter);
        assert!(!command.can_create);
        assert!(!command.can_export);
        assert!(!command.can_use_owner_filter);

        let creator = tasks_command_permissions(&["tasks.create".to_string()]);
        assert!(creator.can_create);

        assert!(!visible_task_table_columns(&[])
            .iter()
            .any(|column| column.id == "created_by"));
        assert!(visible_task_table_columns(&["tasks.admin".to_string()])
            .iter()
            .any(|column| column.id == "created_by"));

        let operator_summary = task_summary_items(&row, &["tasks.read".to_string()]);
        assert!(!operator_summary.iter().any(|(label, _)| label == "Creator"));
        let admin_summary = task_summary_items(&row, &["tasks.admin".to_string()]);
        assert!(admin_summary
            .iter()
            .any(|(label, value)| label == "Creator" && value == "dispatcher@saber.example"));

        let sensitive = TaskCommentRecord {
            id: "comment-sensitive".to_string(),
            author: "ops@saber.example".to_string(),
            created_at: "2026-05-24T13:30:00Z".to_string(),
            body: "Restricted rate note".to_string(),
            sensitive: true,
        };
        assert_eq!(
            task_comment_body_label(&sensitive, &["tasks.comment".to_string()]),
            "[redacted]"
        );
        assert_eq!(
            task_comment_body_label(&sensitive, &["tasks.admin".to_string()]),
            "[redacted]"
        );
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
                "Type",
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
                "Task ID", "Title", "Status", "Type", "Priority", "Owner", "Queue", "Due",
                "Rel Type", "Related", "Source", "Updated", "SLA"
            ]
        );
    }

    #[test]
    fn tasks_table_rows_come_only_from_backend_contract() {
        let source = include_str!("tasks.rs");
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");
        let response = TaskListContract {
            tasks: vec![TaskListRecord {
                id: "task-1001".to_string(),
                title: "Resolve STLoads sync mismatch".to_string(),
                status: "open".to_string(),
                task_type: Some("stloads sync issue".to_string()),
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
                sensitivity_labels: vec!["vip".to_string(), "payment-risk".to_string()],
                route_target: "/tasks/task-1001".to_string(),
            }],
            next_cursor: None,
            limit: None,
            cursor: None,
        };

        let rows = task_rows_from_response(response);

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, "task-1001");
        assert_eq!(rows[0].title, "Resolve STLoads sync mismatch");
        assert_eq!(rows[0].owner_label, "ops@saber.example");
        assert_eq!(rows[0].task_type_label, "STLoads sync issue");
        assert_eq!(rows[0].priority_label, "high");
        assert_eq!(rows[0].queue_label, "STLoads exceptions");
        assert_eq!(rows[0].due_label, "2026-05-24 14:00");
        assert_eq!(rows[0].related_type_label, "Load");
        assert_eq!(rows[0].related_label, "Load load-42");
        assert_eq!(rows[0].source_label, "stloads");
        assert_eq!(rows[0].created_by_label, "dispatcher@saber.example");
        assert_eq!(rows[0].updated_label, "2026-05-24 13:30");
        assert_eq!(rows[0].sla_label, "due soon");
        assert_eq!(
            rows[0].sensitivity_labels,
            vec!["VIP".to_string(), "Payment risk".to_string()]
        );
        for expected in [
            "sensitivity_labels",
            "task_visible_sensitivity_labels",
            "task_sensitivity_label",
            "tasks-sensitivity-labels",
            "tasks-sensitivity-label",
        ] {
            assert!(
                source.contains(expected),
                "missing task sensitivity frontend source {expected}"
            );
        }
        assert!(styles.contains(".tasks-sensitivity-labels"));
        assert!(styles.contains(".tasks-sensitivity-label"));
        assert!(routes.contains("GET /api/tasks/:id/sensitivity-labels"));
        assert!(routes.contains("PUT /api/tasks/:id/sensitivity-labels"));
    }

    #[test]
    fn tasks_due_date_rules_preserve_timezone_and_states() {
        assert_eq!(
            task_due_filter_tokens(),
            vec![
                "overdue",
                "due_soon",
                "today",
                "tomorrow",
                "this_week",
                "no_due_date"
            ]
        );
        assert_eq!(
            compact_date("2026-05-25T08:30:00-05:00"),
            "2026-05-25 08:30 -05:00"
        );
        assert_eq!(compact_date("2026-05-25T13:30:00Z"), "2026-05-25 13:30");
        assert_eq!(task_sla_label("no_due_date"), "no due date");
        assert_eq!(task_sla_label("due-soon"), "due soon");
        assert_eq!(task_sla_state_label("no_due_date"), "No due date");
    }

    #[test]
    fn tasks_type_taxonomy_normalizes_stable_operator_types_and_permissions() {
        assert_eq!(
            task_type_taxonomy_tokens(),
            vec![
                "load_follow_up",
                "carrier_call",
                "customer_update",
                "tracking_check",
                "document_request",
                "billing_review",
                "rate_confirmation",
                "stloads_sync_issue",
                "exception_resolution",
                "claim_osd_follow_up",
                "internal_admin",
            ]
        );
        assert_eq!(
            normalize_task_type_token("Carrier Call"),
            Some("carrier_call")
        );
        assert_eq!(
            normalize_task_type_token("claim/OS&D follow-up"),
            Some("claim_osd_follow_up")
        );
        assert_eq!(
            normalize_task_type_token("STLoads sync issue"),
            Some("stloads_sync_issue")
        );
        assert_eq!(normalize_task_type_token("mystery"), None);
        assert_eq!(task_type_label("rate_confirmation"), "Rate confirmation");
        assert_eq!(task_type_label("stloads_sync_issue"), "STLoads sync issue");

        assert!(task_type_is_permitted(
            "document_request",
            &["search.documents".to_string()]
        ));
        assert!(!task_type_is_permitted(
            "document_request",
            &["search.read".to_string()]
        ));
        assert!(task_type_is_permitted(
            "billing_review",
            &["search.accounting".to_string()]
        ));
        assert!(task_type_is_permitted(
            "stloads_sync_issue",
            &["search.loads".to_string()]
        ));
        assert!(!task_type_is_permitted(
            "internal_admin",
            &["search.read".to_string()]
        ));
        assert!(task_type_is_permitted(
            "internal_admin",
            &["search.admin".to_string()]
        ));
    }

    #[test]
    fn tasks_priority_rules_normalize_sort_and_surface_unassigned_work() {
        assert_eq!(
            task_priority_tokens(),
            vec!["critical", "high", "normal", "low"]
        );
        assert_eq!(normalize_task_priority_token("urgent"), Some("critical"));
        assert_eq!(normalize_task_priority_token("P1"), Some("high"));
        assert_eq!(normalize_task_priority_token("medium"), Some("normal"));
        assert_eq!(normalize_task_priority_token("unknown"), None);
        assert!(task_priority_rank("critical") > task_priority_rank("high"));
        assert!(task_priority_rank("high") > task_priority_rank("normal"));
        assert!(task_priority_rank("normal") > task_priority_rank("low"));
        assert_eq!(task_priority_label(Some("urgent")), "critical");
        assert_eq!(task_priority_label(Some("mystery")), "normal");

        let mut row = test_task_table_row("task-priority");
        row.priority_label = "high".to_string();
        row.owner_label = "-".to_string();
        assert!(task_is_high_priority_unassigned(&row));
        assert_eq!(
            selectable_task_row_class(&row, "task-priority"),
            "tasks-row tasks-row-unassigned tasks-row-priority-unassigned tasks-row-alert tasks-row-selected"
        );

        row.owner_label = "ops@saber.example".to_string();
        assert!(!task_is_high_priority_unassigned(&row));
    }

    #[test]
    fn tasks_unassigned_queue_workflow_surfaces_queue_ownership_and_alerts() {
        let mut unassigned = test_task_table_row("task-unassigned");
        unassigned.owner_label = "-".to_string();
        unassigned.queue_label = "STLoads exceptions".to_string();
        unassigned.priority_label = "critical".to_string();

        let assigned = test_task_table_row("task-assigned");
        let rows = vec![unassigned.clone(), assigned];

        assert!(task_is_unassigned(&unassigned));
        assert_eq!(task_queue_owner_label(&unassigned), "Unassigned");
        assert_eq!(
            task_unassigned_queue_summary(&rows),
            "Unassigned 1 | Priority 1"
        );
        assert_eq!(
            task_unassigned_alert_label(&unassigned),
            Some("Critical unassigned".to_string())
        );
        assert_eq!(
            selectable_task_row_class(&unassigned, ""),
            "tasks-row tasks-row-unassigned tasks-row-priority-unassigned tasks-row-alert"
        );

        let items = task_assignment_items(&unassigned, &["search.admin".to_string()], &[]);
        assert!(items
            .iter()
            .any(|(label, value)| label == "Queue" && value == "STLoads exceptions"));
        assert!(items
            .iter()
            .any(|(label, value)| label == "Q Owner" && value == "Unassigned"));
        assert!(items.iter().any(|(label, value)| label == "Assign"
            && value == "PATCH /api/tasks/task-unassigned/assignment"));
    }

    #[test]
    fn tasks_table_shell_css_keeps_sticky_horizontal_table() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".tasks-table-scroll"));
        assert!(styles.contains(".dense-tasks-table table"));
        assert!(styles.contains("min-width: 1840px"));
        assert!(styles.contains(".dense-tasks-table thead th"));
        assert!(styles.contains("position: sticky"));
        assert!(styles.contains(".tasks-row-unassigned"));
        assert!(styles.contains(".tasks-row-priority-unassigned"));
        assert!(styles.contains(".tasks-row-blocking"));
        assert!(styles.contains(".tasks-row-alert"));
        assert!(styles.contains(".tasks-alert-summary"));
        assert!(styles.contains(".tasks-table-stale"));
    }

    fn test_task_table_row(id: &str) -> TaskTableRow {
        TaskTableRow {
            id: id.to_string(),
            title: "Resolve STLoads exception".to_string(),
            status: "open".to_string(),
            task_type_label: "STLoads sync issue".to_string(),
            priority_label: "high".to_string(),
            owner_label: "ops@saber.example".to_string(),
            queue_label: "STLoads".to_string(),
            due_label: "2026-05-24 14:00".to_string(),
            related_record_kind: "load".to_string(),
            related_record_id: "LD-1001".to_string(),
            related_type_label: "Load".to_string(),
            related_label: "Load LD-1001".to_string(),
            source_label: "stloads".to_string(),
            created_by_label: "dispatcher@saber.example".to_string(),
            updated_label: "2026-05-24 13:30".to_string(),
            sla_label: "due soon".to_string(),
            sensitivity_labels: Vec::new(),
            route_target: format!("/tasks/{id}"),
        }
    }

    fn task_all_action_permissions() -> Vec<String> {
        vec![
            "search.read".to_string(),
            "search.admin".to_string(),
            "search.documents".to_string(),
            "search.export".to_string(),
        ]
    }

    fn test_task_activity(id: &str, event_kind: &str, timestamp: &str) -> TaskActivityRecord {
        TaskActivityRecord {
            id: id.to_string(),
            event_kind: event_kind.to_string(),
            timestamp: timestamp.to_string(),
            actor: "ops@saber.example".to_string(),
            source: "stloads".to_string(),
            detail: format!("{event_kind} from backend activity"),
            sensitive: false,
        }
    }

    fn test_task_link(
        id: &str,
        link_kind: &str,
        label: &str,
        route_target: &str,
    ) -> TaskLinkedRecord {
        TaskLinkedRecord {
            id: id.to_string(),
            link_kind: link_kind.to_string(),
            label: label.to_string(),
            route_target: route_target.to_string(),
            body: format!("{label} linked to task"),
            sensitive: false,
        }
    }

    fn test_task_assignment(
        id: &str,
        field: &str,
        from_value: &str,
        to_value: &str,
        actor: &str,
        timestamp: &str,
        reason: &str,
    ) -> TaskAssignmentRecord {
        TaskAssignmentRecord {
            id: id.to_string(),
            field: field.to_string(),
            from_value: from_value.to_string(),
            to_value: to_value.to_string(),
            actor: actor.to_string(),
            timestamp: timestamp.to_string(),
            reason: reason.to_string(),
        }
    }
}
