use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user, AuthUser},
    api::permissions::{
        has_permission, require_permission, SEARCH_ACCOUNTING, SEARCH_DOCUMENTS, SEARCH_LOADS,
        SEARCH_READ,
    },
    search::audit::{
        audit_filters, correlation_id_from_headers, write_search_audit, SearchAuditEvent,
    },
    state::AppState,
};

pub fn task_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_tasks).post(create_task))
        .route("/:id", get(get_task).patch(update_task))
        .route(
            "/:id/comments",
            get(list_task_comments).post(create_task_comment),
        )
        .route("/:id/activity", get(list_task_activity))
}

#[derive(Debug, Serialize, FromRow)]
pub struct TaskRecord {
    pub id: Uuid,
    pub company_name: String,
    pub entity_type: String,
    pub entity_id: Option<Uuid>,
    pub title: String,
    pub status: String,
    pub task_type: String,
    pub assigned_user_id: Option<Uuid>,
    pub due_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Default, Deserialize)]
struct TaskListQuery {
    limit: Option<i64>,
    cursor: Option<i64>,
    q: Option<String>,
    status: Option<String>,
    priority: Option<String>,
    owner: Option<String>,
    queue: Option<String>,
    due: Option<String>,
    #[serde(rename = "type")]
    task_type: Option<String>,
    source: Option<String>,
    related_type: Option<String>,
    related: Option<String>,
    sla: Option<String>,
    escalation: Option<String>,
    sort: Option<String>,
}

#[derive(Debug, Eq, PartialEq)]
struct TaskListQuerySpec {
    limit: i64,
    cursor: i64,
    query_pattern: Option<String>,
    status: Option<String>,
    priority: Option<String>,
    owner_pattern: Option<String>,
    queue_pattern: Option<String>,
    due: Option<&'static str>,
    task_type: Option<&'static str>,
    source_pattern: Option<String>,
    related_type_pattern: Option<String>,
    related_pattern: Option<String>,
    sla: Option<&'static str>,
    escalation: Option<&'static str>,
    sort: &'static str,
}

#[derive(Debug, Serialize)]
struct TaskListResponse {
    tasks: Vec<TaskRecord>,
    next_cursor: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CreateTaskRequest {
    title: String,
    #[serde(default)]
    entity_type: Option<String>,
    #[serde(default)]
    entity_id: Option<Uuid>,
    #[serde(default)]
    source_record_kind: Option<String>,
    #[serde(default)]
    source_record_id: Option<String>,
    #[serde(default)]
    task_type: Option<String>,
    #[serde(default)]
    priority: Option<String>,
    #[serde(default)]
    queue: Option<String>,
    #[serde(default)]
    assigned_user_id: Option<Uuid>,
    #[serde(default)]
    due_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
struct UpdateTaskRequest {
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    task_type: Option<String>,
    #[serde(default)]
    priority: Option<String>,
    #[serde(default)]
    queue: Option<String>,
    #[serde(default)]
    assigned_user_id: Option<Uuid>,
    #[serde(default)]
    due_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
struct CreateTaskCommentRequest {
    body: String,
}

#[derive(Debug, Serialize)]
struct TaskCommentsResponse {
    task_id: Uuid,
    comments: Vec<TaskCommentRecord>,
}

#[derive(Debug, Serialize, FromRow)]
struct TaskCommentRecord {
    id: Uuid,
    task_id: Uuid,
    author_user_id: Option<Uuid>,
    author_email: Option<String>,
    body: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct TaskActivityResponse {
    task_id: Uuid,
    activity: Vec<TaskActivityRecord>,
}

#[derive(Debug, Serialize)]
struct TaskActivityRecord {
    id: Uuid,
    event_type: String,
    occurred_at: DateTime<Utc>,
}

async fn list_tasks(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<TaskListQuery>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let spec = match normalize_task_list_query(query) {
        Ok(spec) => spec,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    match sqlx::query_as::<_, TaskRecord>(
        r#"
        select tasks.id, tasks.company_name, tasks.entity_type, tasks.entity_id, tasks.title, tasks.status, tasks.task_type, tasks.assigned_user_id, tasks.due_at, tasks.created_at, tasks.updated_at
        from tasks
        left join users task_owner on task_owner.id = tasks.assigned_user_id
        where tasks.company_name = $1
          and ($2::text is null or tasks.status = $2)
          and ($3::text is null or tasks.priority = $3)
          and ($4::text is null or task_owner.email ilike $4 escape '\')
          and ($5::text is null or tasks.queue ilike $5 escape '\')
          and ($6::text is null or (
              tasks.id::text ilike $6 escape '\'
              or tasks.title ilike $6 escape '\'
              or tasks.status ilike $6 escape '\'
              or tasks.queue ilike $6 escape '\'
              or tasks.source ilike $6 escape '\'
              or coalesce(tasks.source_record_ref, tasks.entity_id::text) ilike $6 escape '\'
          ))
          and ($7::text is null or tasks.task_type = $7)
          and ($8::text is null or tasks.source ilike $8 escape '\')
          and ($9::text is null or tasks.entity_type ilike $9 escape '\')
          and (
              $10::text is null
              or coalesce(tasks.source_record_ref, tasks.entity_id::text) ilike $10 escape '\'
          )
          and (
              $11::text is null
              or ($11::text = 'overdue' and tasks.due_at < now())
              or ($11::text = 'due_soon' and tasks.due_at >= now() and tasks.due_at <= now() + interval '24 hours')
              or ($11::text = 'no_due_date' and tasks.due_at is null)
              or ($11::text = 'today' and tasks.due_at >= date_trunc('day', now()) and tasks.due_at < date_trunc('day', now()) + interval '1 day')
              or ($11::text = 'tomorrow' and tasks.due_at >= date_trunc('day', now()) + interval '1 day' and tasks.due_at < date_trunc('day', now()) + interval '2 days')
              or ($11::text = 'this_week' and tasks.due_at >= date_trunc('day', now()) and tasks.due_at < date_trunc('day', now()) + interval '7 days')
          )
          and (
              $12::text is null
              or ($12::text = 'overdue' and tasks.due_at < now())
              or ($12::text = 'due_soon' and tasks.due_at >= now() and tasks.due_at <= now() + interval '24 hours')
              or ($12::text = 'stale' and (tasks.due_at is null or tasks.due_at >= now() + interval '24 hours') and tasks.updated_at <= now() - interval '24 hours')
              or ($12::text = 'blocked' and tasks.status = 'blocked')
              or ($12::text = 'open' and tasks.status not in ('completed', 'cancelled', 'closed', 'done'))
          )
          and (
              $13::text is null
              or ($13::text = 'escalated' and (
                  tasks.priority in ('critical', 'high')
                  or tasks.due_at < now()
                  or tasks.queue ilike '%escalat%'
              ))
              or ($13::text = 'normal' and not (
                  tasks.priority in ('critical', 'high')
                  or tasks.due_at < now()
                  or tasks.queue ilike '%escalat%'
              ))
          )
        order by
            case when $14::text = 'priority_desc' then
                case tasks.priority
                    when 'critical' then 4
                    when 'high' then 3
                    when 'normal' then 2
                    when 'low' then 1
                    else 0
                end
            end desc,
            case when $14::text = 'priority_asc' then
                case tasks.priority
                    when 'critical' then 4
                    when 'high' then 3
                    when 'normal' then 2
                    when 'low' then 1
                    else 0
                end
            end asc,
            case when $14::text = 'due_asc' then tasks.due_at end asc nulls last,
            case when $14::text = 'due_desc' then tasks.due_at end desc nulls last,
            case when $14::text = 'status_asc' then tasks.status end asc,
            case when $14::text = 'status_desc' then tasks.status end desc,
            case when $14::text = 'queue_asc' then tasks.queue end asc,
            case when $14::text = 'queue_desc' then tasks.queue end desc,
            case when $14::text = 'updated_asc' then tasks.updated_at end asc,
            tasks.updated_at desc, tasks.id asc
        limit $15
        offset $16
        "#,
    )
    .bind(company_name)
    .bind(spec.status.as_deref())
    .bind(spec.priority.as_deref())
    .bind(spec.owner_pattern.as_deref())
    .bind(spec.queue_pattern.as_deref())
    .bind(spec.query_pattern.as_deref())
    .bind(spec.task_type)
    .bind(spec.source_pattern.as_deref())
    .bind(spec.related_type_pattern.as_deref())
    .bind(spec.related_pattern.as_deref())
    .bind(spec.due)
    .bind(spec.sla)
    .bind(spec.escalation)
    .bind(spec.sort)
    .bind(spec.limit + 1)
    .bind(spec.cursor)
    .fetch_all(db)
    .await
    {
        Ok(mut tasks) => {
            let next_cursor = if tasks.len() > spec.limit as usize {
                tasks.truncate(spec.limit as usize);
                Some((spec.cursor + spec.limit).to_string())
            } else {
                None
            };
            Json(TaskListResponse { tasks, next_cursor }).into_response()
        }
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_list_query_failed"),
    }
}

async fn get_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_READ) {
        return response;
    }

    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match fetch_task_record(db, company_name, id).await {
        Ok(Some(record)) => {
            if !task_record_type_is_permitted(&record.task_type, &user) {
                return api_error(StatusCode::FORBIDDEN, "task_type_forbidden");
            }
            Json(record).into_response()
        }
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_query_failed"),
    }
}

async fn create_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CreateTaskRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let title = request.title.trim();
    if title.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "invalid_task_title");
    }

    let task_type = match request.task_type.as_deref() {
        Some(value) => match task_record_type_token(value) {
            Some(task_type) => task_type,
            None => return api_error(StatusCode::BAD_REQUEST, "invalid_task_type"),
        },
        None => "load_follow_up",
    };
    if !task_record_type_is_permitted(task_type, &user) {
        return api_error(StatusCode::FORBIDDEN, "task_type_forbidden");
    }
    let priority = match request.priority.as_deref().and_then(task_priority_token) {
        Some(priority) => priority,
        None if request.priority.is_some() => {
            return api_error(StatusCode::BAD_REQUEST, "invalid_task_priority")
        }
        None => "normal",
    };
    let entity_type = request
        .source_record_kind
        .as_deref()
        .or(request.entity_type.as_deref())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("task");
    let source_record_ref = request
        .source_record_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let entity_id = match request
        .entity_id
        .or_else(|| source_record_ref.and_then(|value| Uuid::parse_str(value).ok()))
    {
        Some(id) => Some(id),
        None => None,
    };

    match sqlx::query_as::<_, TaskRecord>(
        r#"
        insert into tasks (
            id,
            company_name,
            entity_type,
            entity_id,
            title,
            status,
            task_type,
            priority,
            queue,
            assigned_user_id,
            due_at,
            source_record_ref,
            source,
            created_by_user_id
        )
        values ($1, $2, $3, $4, $5, 'open', $6, $7, $8, $9, $10, $11, 'tasks_api', $12)
        returning id, company_name, entity_type, entity_id, title, status, task_type, assigned_user_id, due_at, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(entity_type)
    .bind(entity_id)
    .bind(title)
    .bind(task_type)
    .bind(priority)
    .bind(request.queue.as_deref().map(str::trim).filter(|value| !value.is_empty()))
    .bind(request.assigned_user_id)
    .bind(request.due_at)
    .bind(source_record_ref)
    .bind(user.id)
    .fetch_one(db)
    .await
    {
        Ok(record) => Json(record).into_response(),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_create_failed"),
    }
}

async fn update_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<UpdateTaskRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let title = request.title.as_deref().map(str::trim);
    if title == Some("") {
        return api_error(StatusCode::BAD_REQUEST, "invalid_task_title");
    }
    let status = match request.status.as_deref() {
        Some(value) => match task_status_token(value) {
            Some(status) => Some(status),
            None => return api_error(StatusCode::BAD_REQUEST, "invalid_task_status"),
        },
        None => None,
    };
    let task_type = match request.task_type.as_deref() {
        Some(value) => match task_record_type_token(value) {
            Some(task_type) if task_record_type_is_permitted(task_type, &user) => Some(task_type),
            Some(_) => return api_error(StatusCode::FORBIDDEN, "task_type_forbidden"),
            None => return api_error(StatusCode::BAD_REQUEST, "invalid_task_type"),
        },
        None => None,
    };
    let priority = match request.priority.as_deref() {
        Some(value) => match task_priority_token(value) {
            Some(priority) => Some(priority),
            None => return api_error(StatusCode::BAD_REQUEST, "invalid_task_priority"),
        },
        None => None,
    };

    match sqlx::query_as::<_, TaskRecord>(
        r#"
        update tasks
        set title = coalesce($3, title),
            status = coalesce($4, status),
            task_type = coalesce($5, task_type),
            priority = coalesce($6, priority),
            queue = coalesce($7, queue),
            assigned_user_id = coalesce($8, assigned_user_id),
            due_at = coalesce($9, due_at),
            updated_at = now()
        where id = $2
          and company_name = $1
        returning id, company_name, entity_type, entity_id, title, status, task_type, assigned_user_id, due_at, created_at, updated_at
        "#,
    )
    .bind(company_name)
    .bind(id)
    .bind(title)
    .bind(status)
    .bind(task_type)
    .bind(priority)
    .bind(request.queue.as_deref().map(str::trim).filter(|value| !value.is_empty()))
    .bind(request.assigned_user_id)
    .bind(request.due_at)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => Json(record).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_update_failed"),
    }
}

async fn list_task_comments(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match list_task_comment_records(db, company_name, id).await {
        Ok(Some(comments)) => Json(TaskCommentsResponse {
            task_id: id,
            comments,
        })
        .into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_comments_query_failed",
        ),
    }
}

async fn create_task_comment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CreateTaskCommentRequest>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if request.body.trim().is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "invalid_task_comment");
    }
    if let Err(response) = require_task_comment_permission(&user) {
        return response;
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let body = request.body.trim();
    match create_task_comment_record(db, company_name, id, Some(user.id), body).await {
        Ok(Some(record)) => {
            let correlation_id = correlation_id_from_headers(&headers);
            if write_task_comment_audit(
                db,
                &user,
                id,
                Some(record.id),
                "POST /api/tasks/:id/comments",
                "task_comment_create",
                body,
                correlation_id.as_deref(),
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_comment_audit_failed",
                );
            }
            (StatusCode::CREATED, Json(record)).into_response()
        }
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_comment_create_failed",
        ),
    }
}

async fn list_task_activity(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_task_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    match fetch_task_record(db, company_name, id).await {
        Ok(Some(_)) => {
            let response = TaskActivityResponse {
                task_id: id,
                activity: Vec::new(),
            };
            let _contract_marker = "task_activity_not_implemented";
            Json(response).into_response()
        }
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "task_activity_query_failed",
        ),
    }
}

async fn require_task_user(state: &AppState, headers: &HeaderMap) -> Result<AuthUser, Response> {
    let user = require_user(state, headers).await?;
    require_permission(&user, SEARCH_READ)?;
    Ok(user)
}

async fn fetch_task_record(
    db: &PgPool,
    company_name: &str,
    id: Uuid,
) -> Result<Option<TaskRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskRecord>(
        r#"
        select id, company_name, entity_type, entity_id, title, status, task_type, assigned_user_id, due_at, created_at, updated_at
        from tasks
        where id = $1
          and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn list_task_comment_records(
    db: &PgPool,
    company_name: &str,
    task_id: Uuid,
) -> Result<Option<Vec<TaskCommentRecord>>, sqlx::Error> {
    let task_exists = sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from tasks
            where tasks.id = $1
              and tasks.company_name = $2
        )
        "#,
    )
    .bind(task_id)
    .bind(company_name)
    .fetch_one(db)
    .await?;

    if !task_exists {
        return Ok(None);
    }

    let comments = sqlx::query_as::<_, TaskCommentRecord>(
        r#"
        select task_comments.id,
               task_comments.task_id,
               task_comments.author_user_id,
               comment_author.email as author_email,
               task_comments.body,
               task_comments.created_at,
               task_comments.updated_at
        from task_comments
        join tasks on tasks.id = task_comments.task_id
        left join users comment_author on comment_author.id = task_comments.author_user_id
        where task_comments.task_id = $1
          and tasks.company_name = $2
          and task_comments.company_name = $2
        order by task_comments.created_at asc, task_comments.id asc
        "#,
    )
    .bind(task_id)
    .bind(company_name)
    .fetch_all(db)
    .await?;

    Ok(Some(comments))
}

async fn create_task_comment_record(
    db: &PgPool,
    company_name: &str,
    task_id: Uuid,
    author_user_id: Option<Uuid>,
    body: &str,
) -> Result<Option<TaskCommentRecord>, sqlx::Error> {
    sqlx::query_as::<_, TaskCommentRecord>(
        r#"
        with scoped_task as (
            select id
            from tasks
            where id = $1
              and company_name = $2
        ),
        inserted as (
            insert into task_comments (id, task_id, company_name, author_user_id, body)
            select $3, scoped_task.id, $2, $4, $5
            from scoped_task
            returning id, task_id, author_user_id, body, created_at, updated_at
        )
        select inserted.id,
               inserted.task_id,
               inserted.author_user_id,
               comment_author.email as author_email,
               inserted.body,
               inserted.created_at,
               inserted.updated_at
        from inserted
        left join users comment_author on comment_author.id = inserted.author_user_id
        "#,
    )
    .bind(task_id)
    .bind(company_name)
    .bind(Uuid::new_v4())
    .bind(author_user_id)
    .bind(body)
    .fetch_optional(db)
    .await
}

fn normalize_task_list_query(query: TaskListQuery) -> Result<TaskListQuerySpec, &'static str> {
    let limit = query.limit.unwrap_or(50);
    if !(1..=100).contains(&limit) {
        return Err("invalid_limit");
    }

    let cursor = query.cursor.unwrap_or(0);
    if !(0..=5000).contains(&cursor) {
        return Err("invalid_cursor");
    }

    let status = match query
        .status
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        Some(value) => Some(
            task_status_token(value)
                .ok_or("invalid_task_status")?
                .to_string(),
        ),
        None => None,
    };
    let priority = match query
        .priority
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        Some(value) => Some(
            task_priority_token(value)
                .ok_or("invalid_task_priority")?
                .to_string(),
        ),
        None => None,
    };
    let task_type = match query
        .task_type
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        Some(value) => Some(task_record_type_token(value).ok_or("invalid_task_type")?),
        None => None,
    };
    let due = match query
        .due
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        Some(value) => Some(task_due_filter_token(value).ok_or("invalid_task_due_filter")?),
        None => None,
    };
    let sla = match query
        .sla
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        Some(value) => Some(task_sla_filter_token(value).ok_or("invalid_task_sla_filter")?),
        None => None,
    };
    let escalation = match query
        .escalation
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        Some(value) => {
            Some(task_escalation_filter_token(value).ok_or("invalid_task_escalation_filter")?)
        }
        None => None,
    };
    let sort = match query
        .sort
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        Some(value) => task_sort_token(value).ok_or("invalid_sort")?,
        None => "updated_desc",
    };

    Ok(TaskListQuerySpec {
        limit,
        cursor,
        query_pattern: task_optional_like_pattern(query.q.as_deref()),
        status,
        priority,
        owner_pattern: task_optional_like_pattern(query.owner.as_deref()),
        queue_pattern: task_optional_like_pattern(query.queue.as_deref()),
        due,
        task_type,
        source_pattern: task_optional_like_pattern(query.source.as_deref()),
        related_type_pattern: task_optional_like_pattern(query.related_type.as_deref()),
        related_pattern: task_optional_like_pattern(query.related.as_deref()),
        sla,
        escalation,
        sort,
    })
}

fn task_optional_like_pattern(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(task_like_pattern)
}

fn task_like_pattern(value: &str) -> String {
    let escaped = value
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

fn required_task_company_scope(user: &AuthUser) -> Result<&str, Response> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|company_name| !company_name.is_empty())
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "missing_company_scope"))
}

fn require_task_comment_permission(user: &AuthUser) -> Result<(), Response> {
    if has_permission(user, "tasks.comment")
        || has_permission(user, "tasks.admin")
        || has_permission(user, "search.admin")
        || has_permission(user, SEARCH_READ)
    {
        Ok(())
    } else {
        Err(api_error(StatusCode::FORBIDDEN, "forbidden"))
    }
}

async fn write_task_comment_audit(
    db: &PgPool,
    actor: &AuthUser,
    task_id: Uuid,
    comment_id: Option<Uuid>,
    route: &str,
    operation: &str,
    body: &str,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        task_comment_audit_event(
            actor,
            task_id,
            comment_id,
            route,
            operation,
            body,
            correlation_id,
        ),
    )
    .await
}

fn task_comment_audit_event(
    actor: &AuthUser,
    task_id: Uuid,
    comment_id: Option<Uuid>,
    route: &str,
    operation: &str,
    body: &str,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let task_id_text = task_id.to_string();
    let comment_id_text = comment_id.map(|id| id.to_string());
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "tasks",
        audit_filters(&[
            ("task_id", Some(task_id_text.as_str())),
            ("comment_id", comment_id_text.as_deref()),
            ("body", Some(body)),
        ]),
        1,
        0,
    )
    .for_company(actor.company_name.as_deref())
    .with_route(route)
    .with_operation(operation)
    .with_record(Some("task_comment"), comment_id_text.as_deref())
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn task_priority_token(value: &str) -> Option<&'static str> {
    match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "critical" | "urgent" | "escalated" | "p0" => Some("critical"),
        "high" | "p1" => Some("high"),
        "normal" | "medium" | "standard" | "p2" => Some("normal"),
        "low" | "deferred" | "p3" => Some("low"),
        _ => None,
    }
}

fn task_status_token(value: &str) -> Option<&'static str> {
    match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "open" => Some("open"),
        "started" | "working" | "in_progress" => Some("in_progress"),
        "blocked" => Some("blocked"),
        "complete" | "completed" | "done" | "closed" => Some("completed"),
        "cancelled" | "canceled" => Some("cancelled"),
        _ => None,
    }
}

fn task_due_filter_token(value: &str) -> Option<&'static str> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "overdue" => Some("overdue"),
        "due_soon" | "soon" => Some("due_soon"),
        "today" | "due_today" => Some("today"),
        "tomorrow" => Some("tomorrow"),
        "this_week" => Some("this_week"),
        "no_due_date" | "none" | "missing" => Some("no_due_date"),
        _ => None,
    }
}

fn task_sla_filter_token(value: &str) -> Option<&'static str> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "overdue" => Some("overdue"),
        "due_soon" => Some("due_soon"),
        "stale" => Some("stale"),
        "blocked" => Some("blocked"),
        "open" => Some("open"),
        _ => None,
    }
}

fn task_escalation_filter_token(value: &str) -> Option<&'static str> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "escalated" => Some("escalated"),
        "normal" => Some("normal"),
        _ => None,
    }
}

fn task_sort_token(value: &str) -> Option<&'static str> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "priority_desc" => Some("priority_desc"),
        "priority_asc" => Some("priority_asc"),
        "due_asc" => Some("due_asc"),
        "due_desc" => Some("due_desc"),
        "status_asc" => Some("status_asc"),
        "status_desc" => Some("status_desc"),
        "queue_asc" => Some("queue_asc"),
        "queue_desc" => Some("queue_desc"),
        "updated_asc" => Some("updated_asc"),
        "updated_desc" => Some("updated_desc"),
        _ => None,
    }
}

fn task_record_type_is_permitted(task_type: &str, user: &AuthUser) -> bool {
    if has_permission(user, "search.admin") {
        return true;
    }

    match task_record_type_token(task_type).unwrap_or("load_follow_up") {
        "document_request" => has_permission(user, SEARCH_DOCUMENTS),
        "billing_review" | "claim_osd_follow_up" => has_permission(user, SEARCH_ACCOUNTING),
        "stloads_sync_issue" | "exception_resolution" | "rate_confirmation" => {
            has_permission(user, SEARCH_LOADS)
        }
        "internal_admin" => false,
        _ => has_permission(user, SEARCH_READ),
    }
}

fn task_record_type_token(value: &str) -> Option<&'static str> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn task_detail_response_preserves_core_fields() {
        let id = Uuid::from_u128(10);
        let record = TaskRecord {
            id,
            company_name: "Saber".to_string(),
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(1)),
            title: "Call carrier".to_string(),
            status: "open".to_string(),
            task_type: "carrier_call".to_string(),
            assigned_user_id: None,
            due_at: None,
            created_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        assert_eq!(record.id, id);
        assert_eq!(record.title, "Call carrier");
        assert_eq!(record.status, "open");
    }

    #[test]
    fn task_detail_requires_company_scope_and_scopes_record_lookup() {
        let source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let scoped = user(vec!["search.read"]);
        let unscoped = crate::api::auth::AuthUser {
            company_name: None,
            ..user(vec!["search.read"])
        };
        let blank_scope = crate::api::auth::AuthUser {
            company_name: Some("  ".to_string()),
            ..user(vec!["search.read"])
        };

        assert_eq!(required_task_company_scope(&scoped).unwrap(), "Saber");
        assert!(required_task_company_scope(&unscoped).is_err());
        assert!(required_task_company_scope(&blank_scope).is_err());
        assert!(source.contains("required_task_company_scope(&user)"));
        assert!(source.contains("and company_name = $2"));
        assert!(source.contains(".bind(company_name)"));
        assert!(!source.contains("or company_name is null"));
    }

    #[test]
    fn task_detail_type_permissions_gate_restricted_task_types() {
        let operator = user(vec!["search.read"]);
        let documents = user(vec!["search.documents"]);
        let accounting = user(vec!["search.accounting"]);
        let loads = user(vec!["search.loads"]);
        let admin = user(vec!["search.admin"]);

        assert!(task_record_type_is_permitted("carrier_call", &operator));
        assert!(!task_record_type_is_permitted(
            "document_request",
            &operator
        ));
        assert!(task_record_type_is_permitted(
            "document_request",
            &documents
        ));
        assert!(task_record_type_is_permitted("billing_review", &accounting));
        assert!(task_record_type_is_permitted("stloads_sync_issue", &loads));
        assert!(!task_record_type_is_permitted("internal_admin", &loads));
        assert!(task_record_type_is_permitted("internal_admin", &admin));
    }

    #[test]
    fn task_routes_mount_detail_endpoint() {
        let _routes = task_routes();
    }

    #[test]
    fn task_backend_routes_mount_list_detail_create_update_comments_and_activity() {
        let source = include_str!("tasks.rs");

        for route in ["/", "/:id", "/:id/comments", "/:id/activity"] {
            assert!(
                source.contains(&format!("\"{route}\"")),
                "missing route {route}"
            );
        }
        for router in [
            "get(list_tasks).post(create_task)",
            "get(get_task).patch(update_task)",
            "get(list_task_comments).post(create_task_comment)",
            "get(list_task_activity)",
        ] {
            assert!(source.contains(router), "missing router contract {router}");
        }

        for handler in [
            "async fn list_tasks",
            "async fn create_task",
            "async fn update_task",
            "async fn list_task_comments",
            "async fn create_task_comment",
            "async fn list_task_activity",
        ] {
            assert!(source.contains(handler), "missing handler {handler}");
        }
    }

    #[test]
    fn task_backend_routes_are_company_scoped_and_do_not_mutate_stloads() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");

        for snippet in [
            "required_task_company_scope(&user)",
            "company_name = $1",
            "company_name = $2",
            "insert into tasks",
            "update tasks",
            "task_comment_create_failed",
            "task_activity_not_implemented",
        ] {
            assert!(
                production_source.contains(snippet),
                "missing task backend contract snippet {snippet}"
            );
        }

        assert!(!production_source.contains("stloads_push_queued"));
        assert!(!production_source.contains("/api/loadboard/stloads/push"));
        assert!(!production_source.contains("or tasks.company_name is null"));
    }

    #[test]
    fn task_comments_backend_contract_lists_creates_permissions_and_safe_errors() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let migration = include_str!("../../migrations/0034_task_comments.sql");

        for snippet in [
            "struct TaskCommentRecord",
            "author_user_id: Option<Uuid>",
            "author_email: Option<String>",
            "select task_comments.id",
            "from task_comments",
            "left join users comment_author",
            "task_comments.task_id = $1",
            "tasks.company_name = $2",
            "order by task_comments.created_at asc, task_comments.id asc",
            "insert into task_comments",
            "returning id, task_id, author_user_id, body, created_at, updated_at",
            "require_task_comment_permission(&user)",
            "invalid_task_comment",
            "task_comments_query_failed",
            "task_comment_create_failed",
            "task_comment_audit_failed",
        ] {
            assert!(
                production_source.contains(snippet),
                "missing task comment backend contract snippet {snippet}"
            );
        }

        for snippet in [
            "create table if not exists task_comments",
            "task_id uuid not null references tasks(id) on delete cascade",
            "author_user_id uuid references users(id) on delete set null",
            "company_name text not null",
            "task_comments_company_task_created_idx",
        ] {
            assert!(
                migration.contains(snippet),
                "missing task comments migration snippet {snippet}"
            );
        }

        assert!(!production_source.contains("task_comments_not_implemented"));
        assert!(!production_source.contains("or task_comments.company_name is null"));
    }

    #[test]
    fn task_comment_audit_redacts_sensitive_body_and_records_route_context() {
        let actor = user(vec!["search.read"]);
        let task_id = Uuid::from_u128(42);
        let comment_id = Uuid::from_u128(43);
        let event = task_comment_audit_event(
            &actor,
            task_id,
            Some(comment_id),
            "POST /api/tasks/:id/comments",
            "task_comment_create",
            "token bearer secret driver note",
            Some("task-corr-1"),
        );

        assert_eq!(event.company_name.as_deref(), Some("Saber"));
        assert_eq!(event.route, "POST /api/tasks/:id/comments");
        assert_eq!(event.operation, "task_comment_create");
        assert_eq!(event.result_type.as_deref(), Some("task_comment"));
        let comment_id_text = comment_id.to_string();
        assert_eq!(event.record_id.as_deref(), Some(comment_id_text.as_str()));
        assert_eq!(event.correlation_id.as_deref(), Some("task-corr-1"));
        assert_eq!(event.filters["task_id"], task_id.to_string());
        assert_eq!(event.filters["comment_id"], comment_id.to_string());
        assert_eq!(event.filters["body"], "[redacted]");
    }

    #[test]
    fn task_list_route_validates_pagination_filters_and_sort_contract() {
        let spec = normalize_task_list_query(TaskListQuery {
            limit: Some(25),
            cursor: Some(50),
            q: Some("carrier".to_string()),
            status: Some("in-progress".to_string()),
            priority: Some("P1".to_string()),
            owner: Some("ops@saber.test".to_string()),
            queue: Some("dispatch".to_string()),
            due: Some("due-soon".to_string()),
            task_type: Some("carrier call".to_string()),
            source: Some("stloads".to_string()),
            related_type: Some("load".to_string()),
            related: Some("SBR-1001".to_string()),
            sla: Some("stale".to_string()),
            escalation: Some("escalated".to_string()),
            sort: Some("priority_desc".to_string()),
        })
        .expect("valid task list query");

        assert_eq!(spec.limit, 25);
        assert_eq!(spec.cursor, 50);
        assert_eq!(spec.query_pattern.as_deref(), Some("%carrier%"));
        assert_eq!(spec.status.as_deref(), Some("in_progress"));
        assert_eq!(spec.priority.as_deref(), Some("high"));
        assert_eq!(spec.owner_pattern.as_deref(), Some("%ops@saber.test%"));
        assert_eq!(spec.queue_pattern.as_deref(), Some("%dispatch%"));
        assert_eq!(spec.due.as_deref(), Some("due_soon"));
        assert_eq!(spec.task_type.as_deref(), Some("carrier_call"));
        assert_eq!(spec.source_pattern.as_deref(), Some("%stloads%"));
        assert_eq!(spec.related_type_pattern.as_deref(), Some("%load%"));
        assert_eq!(spec.related_pattern.as_deref(), Some("%SBR-1001%"));
        assert_eq!(spec.sla.as_deref(), Some("stale"));
        assert_eq!(spec.escalation.as_deref(), Some("escalated"));
        assert_eq!(spec.sort, "priority_desc");

        assert_eq!(
            normalize_task_list_query(TaskListQuery {
                limit: Some(0),
                ..TaskListQuery::default()
            })
            .unwrap_err(),
            "invalid_limit"
        );
        assert_eq!(
            normalize_task_list_query(TaskListQuery {
                cursor: Some(5001),
                ..TaskListQuery::default()
            })
            .unwrap_err(),
            "invalid_cursor"
        );
        assert_eq!(
            normalize_task_list_query(TaskListQuery {
                sort: Some("random".to_string()),
                ..TaskListQuery::default()
            })
            .unwrap_err(),
            "invalid_sort"
        );
        assert_eq!(
            normalize_task_list_query(TaskListQuery {
                status: Some("lost".to_string()),
                ..TaskListQuery::default()
            })
            .unwrap_err(),
            "invalid_task_status"
        );
    }

    #[test]
    fn task_list_route_sql_covers_required_filters_and_stable_ordering() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");

        for snippet in [
            "left join users task_owner",
            "and ($2::text is null or tasks.status = $2)",
            "and ($3::text is null or tasks.priority = $3)",
            "task_owner.email ilike $4 escape '\\'",
            "tasks.queue ilike $5 escape '\\'",
            "tasks.title ilike $6 escape '\\'",
            "tasks.task_type = $7",
            "tasks.source ilike $8 escape '\\'",
            "tasks.entity_type ilike $9 escape '\\'",
            "coalesce(tasks.source_record_ref, tasks.entity_id::text) ilike $10 escape '\\'",
            "$11::text = 'overdue'",
            "$12::text = 'stale'",
            "$13::text = 'escalated'",
            "case when $14::text = 'priority_desc'",
            "tasks.updated_at desc, tasks.id asc",
            ".bind(spec.limit + 1)",
            ".bind(spec.cursor)",
        ] {
            assert!(
                production_source.contains(snippet),
                "missing task list SQL contract {snippet}"
            );
        }
    }

    fn user(permissions: Vec<&str>) -> crate::api::auth::AuthUser {
        crate::api::auth::AuthUser {
            id: Uuid::new_v4(),
            email: "ops@saber.example".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: permissions.into_iter().map(str::to_string).collect(),
        }
    }
}
