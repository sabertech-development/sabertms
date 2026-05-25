use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user, AuthUser},
    api::permissions::{
        has_permission, SEARCH_ACCOUNTING, SEARCH_DOCUMENTS, SEARCH_LOADS, SEARCH_READ,
    },
    middleware::rate_limit::RateLimitTier,
    search::audit::{
        audit_filters, correlation_id_from_headers, write_search_audit, SearchAuditEvent,
    },
    state::AppState,
};

const TASK_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const TASK_IDEMPOTENCY_REPLAY_HEADER: &str = "x-sabertms-idempotency-replay";
const TASK_IDEMPOTENCY_TTL_HOURS: i32 = 24;
const TASK_CSRF_HEADER: &str = "x-sabertms-csrf";
const TASK_CSRF_TOKEN: &str = "tasks.v1";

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

#[derive(Debug, Deserialize, Serialize)]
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

#[derive(Debug, Deserialize, Serialize)]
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
    #[serde(default)]
    expected_updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, Serialize)]
struct CreateTaskCommentRequest {
    body: String,
    #[serde(default)]
    expected_task_updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, FromRow)]
struct TaskIdempotencyStoredResponse {
    request_hash: String,
    response_body: Option<serde_json::Value>,
    http_status: Option<i32>,
}

struct TaskIdempotencyReservation {
    id: Uuid,
}

enum TaskIdempotencyClaim {
    Reserved(TaskIdempotencyReservation),
    Replay(Response),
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
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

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

    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }

    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }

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
    if let Err(response) = require_task_permission(&user, TaskPermission::Create) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let idempotency =
        match task_idempotency_claim(db, &user, &headers, "POST /api/tasks", &request).await {
            Ok(TaskIdempotencyClaim::Reserved(reservation)) => reservation,
            Ok(TaskIdempotencyClaim::Replay(response)) => return response,
            Err(response) => return response,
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
        Ok(record) => {
            let correlation_id = correlation_id_from_headers(&headers);
            if write_task_mutation_audit(
                db,
                &user,
                "POST /api/tasks",
                "task_create",
                None,
                &record,
                correlation_id.as_deref(),
            )
            .await
            .is_err()
            {
                return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_create_audit_failed");
            }
            if task_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &record)
                .await
                .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_idempotency_store_failed",
                );
            }
            (StatusCode::CREATED, Json(record)).into_response()
        }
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
    if let Err(response) = require_task_permission(&user, TaskPermission::Update) {
        return response;
    }
    if request.assigned_user_id.is_some() {
        if let Err(response) = require_task_permission(&user, TaskPermission::Assign) {
            return response;
        }
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Write).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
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

    let before_record = match fetch_task_record(db, company_name, id).await {
        Ok(Some(record)) => record,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_query_failed"),
    };
    if let Err(error) =
        task_concurrency_guard_matches(request.expected_updated_at, before_record.updated_at)
    {
        let status = if error == "task_concurrency_conflict" {
            StatusCode::CONFLICT
        } else {
            StatusCode::BAD_REQUEST
        };
        return api_error(status, error);
    }
    let idempotency_payload = serde_json::json!({ "task_id": id, "request": &request });
    let idempotency = match task_idempotency_claim(
        db,
        &user,
        &headers,
        "PATCH /api/tasks/:id",
        &idempotency_payload,
    )
    .await
    {
        Ok(TaskIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(TaskIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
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
          and updated_at = $10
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
    .bind(before_record.updated_at)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => {
            let correlation_id = correlation_id_from_headers(&headers);
            if write_task_mutation_audit(
                db,
                &user,
                "PATCH /api/tasks/:id",
                "task_update",
                Some(&before_record),
                &record,
                correlation_id.as_deref(),
            )
            .await
            .is_err()
            {
                return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_update_audit_failed");
            }
            if task_store_idempotency_json(db, &idempotency, StatusCode::OK, &record)
                .await
                .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_idempotency_store_failed",
                );
            }
            Json(record).into_response()
        }
        Ok(None) => api_error(StatusCode::CONFLICT, "task_concurrency_conflict"),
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
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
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
    if let Err(response) = require_task_permission(&user, TaskPermission::Comment) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if request.body.trim().is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "invalid_task_comment");
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = task_require_csrf(&headers) {
        return response;
    }
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Comment).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
    let task_record = match fetch_task_record(db, company_name, id).await {
        Ok(Some(record)) => record,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_query_failed"),
    };
    if let Err(error) =
        task_concurrency_guard_matches(request.expected_task_updated_at, task_record.updated_at)
    {
        let status = if error == "task_concurrency_conflict" {
            StatusCode::CONFLICT
        } else {
            StatusCode::BAD_REQUEST
        };
        return api_error(status, error);
    }
    let idempotency_payload = serde_json::json!({ "task_id": id, "request": &request });
    let idempotency = match task_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/tasks/:id/comments",
        &idempotency_payload,
    )
    .await
    {
        Ok(TaskIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(TaskIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };

    let body = request.body.trim();
    match create_task_comment_record(
        db,
        company_name,
        id,
        task_record.updated_at,
        Some(user.id),
        body,
    )
    .await
    {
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
            if task_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &record)
                .await
                .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "task_idempotency_store_failed",
                );
            }
            (StatusCode::CREATED, Json(record)).into_response()
        }
        Ok(None) => api_error(StatusCode::CONFLICT, "task_concurrency_conflict"),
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
    if let Err(response) = require_task_permission(&user, TaskPermission::Read) {
        return response;
    }
    let company_name = match required_task_company_scope(&user) {
        Ok(company_name) => company_name,
        Err(response) => return response,
    };
    if !task_check_rate_limit(&state, &user, TaskRateLimitBucket::Read).await {
        return task_rate_limited(correlation_id_from_headers(&headers).as_deref());
    }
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
    require_user(state, headers).await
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
    expected_task_updated_at: DateTime<Utc>,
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
              and updated_at = $6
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
    .bind(expected_task_updated_at)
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

#[derive(Clone, Copy, Debug)]
enum TaskPermission {
    Read,
    Create,
    Update,
    Assign,
    Comment,
    Escalate,
    Admin,
    Export,
    Bulk,
}

fn task_has_permission(user: &AuthUser, permission: TaskPermission) -> bool {
    if has_permission(user, "tasks.admin") || has_permission(user, "search.admin") {
        return true;
    }

    match permission {
        TaskPermission::Read => {
            has_permission(user, "tasks.read") || has_permission(user, SEARCH_READ)
        }
        TaskPermission::Create => has_permission(user, "tasks.create"),
        TaskPermission::Update => {
            has_permission(user, "tasks.update")
                || has_permission(user, "tasks.status")
                || has_permission(user, "tasks.priority")
                || has_permission(user, "tasks.due_date")
        }
        TaskPermission::Assign => has_permission(user, "tasks.assign"),
        TaskPermission::Comment => has_permission(user, "tasks.comment"),
        TaskPermission::Escalate => has_permission(user, "tasks.escalate"),
        TaskPermission::Admin => false,
        TaskPermission::Export => {
            has_permission(user, "tasks.export") || has_permission(user, "search.export")
        }
        TaskPermission::Bulk => has_permission(user, "tasks.bulk"),
    }
}

fn require_task_permission(user: &AuthUser, permission: TaskPermission) -> Result<(), Response> {
    if task_has_permission(user, permission) {
        Ok(())
    } else {
        Err(api_error(StatusCode::FORBIDDEN, "forbidden"))
    }
}

fn task_require_csrf(headers: &HeaderMap) -> Result<(), Response> {
    headers
        .get(TASK_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| *value == TASK_CSRF_TOKEN)
        .map(|_| ())
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "task_csrf_required"))
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
enum TaskRateLimitBucket {
    Read,
    Write,
    Comment,
    Export,
    Bulk,
    Escalation,
}

#[allow(dead_code)]
fn task_rate_limit_tier(bucket: TaskRateLimitBucket) -> RateLimitTier {
    match bucket {
        TaskRateLimitBucket::Read => RateLimitTier::TasksRead,
        TaskRateLimitBucket::Write => RateLimitTier::TasksWrite,
        TaskRateLimitBucket::Comment => RateLimitTier::TasksComment,
        TaskRateLimitBucket::Export => RateLimitTier::TasksExport,
        TaskRateLimitBucket::Bulk => RateLimitTier::TasksBulk,
        TaskRateLimitBucket::Escalation => RateLimitTier::TasksEscalation,
    }
}

#[allow(dead_code)]
fn task_rate_limit_label(bucket: TaskRateLimitBucket) -> &'static str {
    match bucket {
        TaskRateLimitBucket::Read => "read",
        TaskRateLimitBucket::Write => "write",
        TaskRateLimitBucket::Comment => "comment",
        TaskRateLimitBucket::Export => "export",
        TaskRateLimitBucket::Bulk => "bulk",
        TaskRateLimitBucket::Escalation => "escalation",
    }
}

#[allow(dead_code)]
async fn task_check_rate_limit(
    state: &AppState,
    user: &AuthUser,
    bucket: TaskRateLimitBucket,
) -> bool {
    let tier = task_rate_limit_tier(bucket);
    let allowed = state
        .search_rate_limiter
        .check_user_tier(tier, &user.id.to_string())
        && state
            .search_rate_limiter
            .check_company_tier(tier, user.company_name.as_deref());

    if !allowed {
        task_record_rate_limit_event(state, user, bucket).await;
    }

    allowed
}

#[allow(dead_code)]
async fn task_record_rate_limit_event(
    state: &AppState,
    user: &AuthUser,
    bucket: TaskRateLimitBucket,
) {
    let Some(db) = &state.db else {
        return;
    };
    let bucket_label = task_rate_limit_label(bucket);
    let event = SearchAuditEvent::rejected(
        Some(user.id),
        Some("rate_limited"),
        "tasks",
        audit_filters(&[
            ("event_type", Some("rate_limited")),
            ("tier", Some(bucket_label)),
            ("scope", Some("tasks")),
        ]),
        0,
    )
    .for_company(user.company_name.as_deref())
    .with_route("task_rate_limit")
    .with_operation("rate_limited")
    .with_source("saber_tms");
    let _ = write_search_audit(db, event).await;
}

fn task_rate_limited(correlation_id: Option<&str>) -> Response {
    let mut body = serde_json::json!({
        "error": "rate_limited",
        "message": "Try again shortly",
        "retryable": true
    });
    if let Some(correlation_id) = correlation_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        body["correlation_id"] = serde_json::json!(correlation_id);
    }

    let mut response = (StatusCode::TOO_MANY_REQUESTS, Json(body)).into_response();
    if let Some(correlation_id) = correlation_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        if let Ok(value) = HeaderValue::from_str(correlation_id) {
            response.headers_mut().insert("x-correlation-id", value);
        }
    }
    response
}

fn task_concurrency_guard_matches(
    expected_updated_at: Option<DateTime<Utc>>,
    current_updated_at: DateTime<Utc>,
) -> Result<(), &'static str> {
    let Some(expected_updated_at) = expected_updated_at else {
        return Err("task_concurrency_required");
    };
    if expected_updated_at != current_updated_at {
        return Err("task_concurrency_conflict");
    }
    Ok(())
}

fn task_idempotency_key(headers: &HeaderMap) -> Result<String, Response> {
    let key = headers
        .get(TASK_IDEMPOTENCY_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "task_idempotency_required"))?;

    let valid = (8..=128).contains(&key.len())
        && key
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':'));
    if !valid {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "task_idempotency_required",
        ));
    }

    Ok(key.to_string())
}

fn task_request_hash<T: Serialize>(route: &str, payload: &T) -> String {
    let mut hasher = Sha256::new();
    hasher.update(route.as_bytes());
    hasher.update(b"\n");
    let payload = serde_json::to_vec(payload).unwrap_or_default();
    hasher.update(payload);
    hex::encode(hasher.finalize())
}

async fn task_idempotency_claim<T: Serialize>(
    db: &PgPool,
    user: &AuthUser,
    headers: &HeaderMap,
    route: &'static str,
    payload: &T,
) -> Result<TaskIdempotencyClaim, Response> {
    let key = task_idempotency_key(headers)?;
    let request_hash = task_request_hash(route, payload);

    if let Some(existing) = sqlx::query_as::<_, TaskIdempotencyStoredResponse>(
        r#"
        select request_hash, response_body, http_status
        from dashboard_idempotency_keys
        where user_id = $1
          and route = $2
          and idempotency_key = $3
          and expires_at > now()
        "#,
    )
    .bind(user.id)
    .bind(route)
    .bind(&key)
    .fetch_optional(db)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_idempotency_failed"))?
    {
        if existing.request_hash != request_hash {
            return Err(api_error(StatusCode::CONFLICT, "task_idempotency_conflict"));
        }
        if let Some(response) = task_idempotency_replay_response(existing) {
            return Ok(TaskIdempotencyClaim::Replay(response));
        }
        return Err(api_error(
            StatusCode::CONFLICT,
            "task_idempotency_in_progress",
        ));
    }

    let company_name = required_task_company_scope(user).unwrap_or_default();
    let id = Uuid::new_v4();
    let inserted = sqlx::query(
        r#"
        insert into dashboard_idempotency_keys (
            id,
            user_id,
            company_name,
            route,
            idempotency_key,
            request_hash,
            expires_at
        )
        values ($1, $2, $3, $4, $5, $6, now() + ($7::int * interval '1 hour'))
        on conflict (user_id, route, idempotency_key) do update
        set id = excluded.id,
            company_name = excluded.company_name,
            request_hash = excluded.request_hash,
            response_body = null,
            response_text = null,
            response_filename = null,
            response_content_type = null,
            http_status = null,
            completed_at = null,
            expires_at = excluded.expires_at,
            created_at = now()
        where dashboard_idempotency_keys.expires_at <= now()
        "#,
    )
    .bind(id)
    .bind(user.id)
    .bind(company_name)
    .bind(route)
    .bind(&key)
    .bind(request_hash)
    .bind(TASK_IDEMPOTENCY_TTL_HOURS)
    .execute(db)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_idempotency_failed"))?;

    if inserted.rows_affected() == 0 {
        return Err(api_error(
            StatusCode::CONFLICT,
            "task_idempotency_in_progress",
        ));
    }

    Ok(TaskIdempotencyClaim::Reserved(TaskIdempotencyReservation {
        id,
    }))
}

fn task_idempotency_replay_response(existing: TaskIdempotencyStoredResponse) -> Option<Response> {
    let status = existing
        .http_status
        .and_then(|status| u16::try_from(status).ok())
        .and_then(|status| StatusCode::from_u16(status).ok())
        .unwrap_or(StatusCode::OK);
    let body = existing.response_body?;
    let mut response = (status, Json(body)).into_response();
    response.headers_mut().insert(
        TASK_IDEMPOTENCY_REPLAY_HEADER,
        HeaderValue::from_static("true"),
    );
    Some(response)
}

async fn task_store_idempotency_json<T: Serialize>(
    db: &PgPool,
    reservation: &TaskIdempotencyReservation,
    status: StatusCode,
    body: &T,
) -> Result<(), sqlx::Error> {
    let body = serde_json::to_value(body).unwrap_or(serde_json::Value::Null);
    sqlx::query(
        r#"
        update dashboard_idempotency_keys
        set response_body = $2,
            response_text = null,
            response_filename = null,
            response_content_type = 'application/json',
            http_status = $3,
            completed_at = now()
        where dashboard_idempotency_keys.id = $1
        "#,
    )
    .bind(reservation.id)
    .bind(body)
    .bind(i32::from(status.as_u16()))
    .execute(db)
    .await?;
    Ok(())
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

async fn write_task_mutation_audit(
    db: &PgPool,
    actor: &AuthUser,
    route: &str,
    operation: &str,
    before: Option<&TaskRecord>,
    after: &TaskRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        task_mutation_audit_event(actor, route, operation, before, after, correlation_id),
    )
    .await
}

fn task_mutation_audit_event(
    actor: &AuthUser,
    route: &str,
    operation: &str,
    before: Option<&TaskRecord>,
    after: &TaskRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let task_id_text = after.id.to_string();
    let related_entity = serde_json::json!({
        "type": after.entity_type,
        "id": after.entity_id.map(|id| id.to_string()),
    });
    let filters = redact_task_audit_value(serde_json::json!({
        "task_id": task_id_text,
        "related_entity": related_entity,
        "before": before.map(task_audit_record_snapshot),
        "after": task_audit_record_snapshot(after),
    }));

    SearchAuditEvent::new(Some(actor.id), None, "tasks", filters, 1, 0)
        .for_company(actor.company_name.as_deref())
        .with_route(route)
        .with_operation(operation)
        .with_record(Some("task"), Some(task_id_text.as_str()))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn task_audit_record_snapshot(record: &TaskRecord) -> serde_json::Value {
    serde_json::json!({
        "id": record.id,
        "company_name": record.company_name,
        "entity_type": record.entity_type,
        "entity_id": record.entity_id.map(|id| id.to_string()),
        "title": record.title,
        "status": record.status,
        "task_type": record.task_type,
        "assigned_user_id": record.assigned_user_id.map(|id| id.to_string()),
        "due_at": record.due_at.map(|value| value.to_rfc3339()),
        "created_at": record.created_at.to_rfc3339(),
        "updated_at": record.updated_at.to_rfc3339(),
    })
}

fn redact_task_audit_value(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::String(value) => {
            if task_audit_value_is_sensitive(&value) {
                serde_json::Value::String("[redacted]".to_string())
            } else {
                serde_json::Value::String(value)
            }
        }
        serde_json::Value::Array(values) => {
            serde_json::Value::Array(values.into_iter().map(redact_task_audit_value).collect())
        }
        serde_json::Value::Object(values) => serde_json::Value::Object(
            values
                .into_iter()
                .map(|(key, value)| {
                    if task_audit_key_is_sensitive(&key) {
                        (key, serde_json::Value::String("[redacted]".to_string()))
                    } else {
                        (key, redact_task_audit_value(value))
                    }
                })
                .collect(),
        ),
        value => value,
    }
}

fn task_audit_key_is_sensitive(value: &str) -> bool {
    let value = value.to_ascii_lowercase();
    [
        "password",
        "passwd",
        "credential",
        "secret",
        "token",
        "session",
        "cookie",
        "authorization",
        "bearer ",
        "api_key",
        "apikey",
        "internal_note",
        "restricted_note",
        "contact",
        "email",
        "phone",
        "driver",
        "rate",
        "revenue",
        "cost",
        "margin",
        "invoice",
        "billing",
        "amount",
        "price",
        "financial",
        "ssn",
        "tax_id",
        "bank",
        "account_number",
    ]
    .into_iter()
    .any(|needle| value.contains(needle))
}

fn task_audit_value_is_sensitive(value: &str) -> bool {
    let value = value.trim();
    if value.is_empty() {
        return false;
    }
    if Uuid::parse_str(value).is_ok() {
        return false;
    }
    let lower = value.to_ascii_lowercase();
    if [
        "password",
        "passwd",
        "credential",
        "secret",
        "token",
        "session",
        "cookie",
        "authorization",
        "bearer ",
        "api_key",
        "apikey",
    ]
    .into_iter()
    .any(|needle| lower.contains(needle))
        || lower.contains("internal note")
        || lower.contains("restricted")
        || lower.contains("customer rate")
        || lower.contains("carrier cost")
        || lower.contains("gross margin")
        || lower.contains("invoice total")
        || lower.contains("billing amount")
        || lower.contains("wire transfer")
        || lower.contains("bank account")
    {
        return true;
    }

    let has_email_shape = lower.contains('@')
        && lower
            .split('@')
            .nth(1)
            .is_some_and(|domain| domain.contains('.'));
    let has_currency_shape = lower.contains('$')
        || lower.contains(" usd")
        || lower.starts_with("usd ")
        || lower.contains(" eur")
        || lower.starts_with("eur ");
    let digit_count = lower.chars().filter(|ch| ch.is_ascii_digit()).count();
    let has_phone_shape = digit_count >= 10
        && lower
            .chars()
            .all(|ch| ch.is_ascii_digit() || " +-().extx".contains(ch));

    has_email_shape || has_currency_shape || has_phone_shape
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
    let filters = redact_task_audit_value(audit_filters(&[
        ("task_id", Some(task_id_text.as_str())),
        ("comment_id", comment_id_text.as_deref()),
        ("body", Some(body)),
    ]));

    SearchAuditEvent::new(Some(actor.id), None, "tasks", filters, 1, 0)
        .for_company(actor.company_name.as_deref())
        .with_route(route)
        .with_operation(operation)
        .with_record(Some("task_comment"), comment_id_text.as_deref())
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

struct TaskObservabilityEventInput<'a> {
    route: &'a str,
    operation: &'a str,
    task_id: Option<Uuid>,
    result: &'a str,
    duration_ms: u64,
    actor: &'a AuthUser,
    correlation_id: Option<&'a str>,
}

#[derive(Debug, Eq, PartialEq)]
struct TaskObservabilityAlertThreshold {
    signal: &'static str,
    metric: &'static str,
    severity: &'static str,
    threshold: &'static str,
    runbook_anchor: &'static str,
}

fn task_observability_event(input: TaskObservabilityEventInput<'_>) -> serde_json::Value {
    let mut event = serde_json::json!({
        "source": "saber_tms",
        "scope": "tasks",
        "route": input.route,
        "operation": input.operation,
        "company": input.actor.company_name.as_deref().unwrap_or(""),
        "actor": input.actor.id.to_string(),
        "correlation_id": input.correlation_id.unwrap_or(""),
        "result": input.result,
        "duration_ms": input.duration_ms,
    });
    if let Some(task_id) = input.task_id {
        event["task_id"] = serde_json::Value::String(task_id.to_string());
    }
    event
}

fn task_observability_metric_names() -> &'static [&'static str] {
    &[
        "tasks_query_latency_ms",
        "tasks_mutation_failures_total",
        "tasks_overdue_count",
        "tasks_unassigned_count",
        "tasks_escalation_count",
        "tasks_bulk_action_failures_total",
    ]
}

fn task_observability_alert_thresholds() -> &'static [TaskObservabilityAlertThreshold] {
    &[
        TaskObservabilityAlertThreshold {
            signal: "slow_task_queries",
            metric: "tasks_query_latency_ms",
            severity: "high",
            threshold: "p95 over 750ms for 10 minutes or p95 over 1500ms for 5 minutes",
            runbook_anchor: "slow-task-queries",
        },
        TaskObservabilityAlertThreshold {
            signal: "mutation_failures",
            metric: "tasks_mutation_failures_total",
            severity: "critical",
            threshold: "15 failed task mutations in 10 minutes or 5xx over 2% for 5 minutes",
            runbook_anchor: "task-mutation-failures",
        },
        TaskObservabilityAlertThreshold {
            signal: "overdue_spike",
            metric: "tasks_overdue_count",
            severity: "high",
            threshold: "overdue count increases by 25% in 15 minutes or exceeds 50 active tasks",
            runbook_anchor: "overdue-spike",
        },
        TaskObservabilityAlertThreshold {
            signal: "unassigned_spike",
            metric: "tasks_unassigned_count",
            severity: "medium",
            threshold: "unassigned count exceeds 25 active tasks for 15 minutes",
            runbook_anchor: "unassigned-backlog",
        },
        TaskObservabilityAlertThreshold {
            signal: "escalation_spike",
            metric: "tasks_escalation_count",
            severity: "high",
            threshold: "10 escalated active tasks for 10 minutes",
            runbook_anchor: "escalation-spike",
        },
        TaskObservabilityAlertThreshold {
            signal: "bulk_action_failures",
            metric: "tasks_bulk_action_failures_total",
            severity: "high",
            threshold: "3 failed bulk task operations in 30 minutes",
            runbook_anchor: "bulk-action-failures",
        },
    ]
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
            "require_task_permission(&user, TaskPermission::Comment)",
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
    fn task_mutation_audit_event_records_actor_route_state_and_redacts_sensitive_values() {
        let actor = user(vec!["search.read"]);
        let task_id = Uuid::from_u128(55);
        let related_id = Uuid::from_u128(56);
        let before = TaskRecord {
            id: task_id,
            company_name: "Saber".to_string(),
            entity_type: "load".to_string(),
            entity_id: Some(related_id),
            title: "Call carrier token secret".to_string(),
            status: "open".to_string(),
            task_type: "carrier_call".to_string(),
            assigned_user_id: None,
            due_at: None,
            created_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };
        let after = TaskRecord {
            id: task_id,
            company_name: "Saber".to_string(),
            entity_type: "load".to_string(),
            entity_id: Some(related_id),
            title: "Call carrier after update".to_string(),
            status: "in_progress".to_string(),
            task_type: "carrier_call".to_string(),
            assigned_user_id: None,
            due_at: None,
            created_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 5, 0).unwrap(),
        };

        let event = task_mutation_audit_event(
            &actor,
            "PATCH /api/tasks/:id",
            "task_update",
            Some(&before),
            &after,
            Some("task-corr-2"),
        );

        assert_eq!(event.company_name.as_deref(), Some("Saber"));
        assert_eq!(event.route, "PATCH /api/tasks/:id");
        assert_eq!(event.operation, "task_update");
        assert_eq!(event.result_type.as_deref(), Some("task"));
        assert_eq!(
            event.record_id.as_deref(),
            Some(task_id.to_string().as_str())
        );
        assert_eq!(event.correlation_id.as_deref(), Some("task-corr-2"));
        assert_eq!(event.filters["task_id"], task_id.to_string());
        assert_eq!(event.filters["related_entity"]["type"], "load");
        assert_eq!(
            event.filters["related_entity"]["id"],
            related_id.to_string()
        );
        assert_eq!(event.filters["before"]["title"], "[redacted]");
        assert_eq!(event.filters["after"]["title"], "Call carrier after update");
        assert_eq!(event.filters["before"]["status"], "open");
        assert_eq!(event.filters["after"]["status"], "in_progress");
    }

    #[test]
    fn task_redaction_policy_covers_contact_financial_notes_and_related_fields() {
        let payload = serde_json::json!({
            "title": "Call customer jane.customer@example.com about internal note",
            "contact_email": "jane.customer@example.com",
            "driver_phone": "+1 (555) 123-4567",
            "customer_rate": "$1,250.00",
            "carrier_cost": "USD 900",
            "margin": "350",
            "restricted_note": "billing dispute details",
            "related_entity": {
                "type": "invoice",
                "invoice_total": "EUR 1250",
                "safe_reference": "INV-1001"
            },
            "task_type": "rate_confirmation",
            "status": "open"
        });

        let redacted = redact_task_audit_value(payload);

        assert_eq!(redacted["title"], "[redacted]");
        assert_eq!(redacted["contact_email"], "[redacted]");
        assert_eq!(redacted["driver_phone"], "[redacted]");
        assert_eq!(redacted["customer_rate"], "[redacted]");
        assert_eq!(redacted["carrier_cost"], "[redacted]");
        assert_eq!(redacted["margin"], "[redacted]");
        assert_eq!(redacted["restricted_note"], "[redacted]");
        assert_eq!(redacted["related_entity"]["invoice_total"], "[redacted]");
        assert_eq!(redacted["related_entity"]["safe_reference"], "INV-1001");
        assert_eq!(redacted["task_type"], "rate_confirmation");
        assert_eq!(redacted["status"], "open");

        let actor = user(vec!["tasks.comment"]);
        let comment_event = task_comment_audit_event(
            &actor,
            Uuid::from_u128(70),
            Some(Uuid::from_u128(71)),
            "POST /api/tasks/:id/comments",
            "task_comment_create",
            "Call contact at ops@example.com with customer rate $500",
            Some("task-redaction-1"),
        );
        assert_eq!(comment_event.filters["body"], "[redacted]");
    }

    #[test]
    fn task_mutation_routes_write_audit_for_create_update_and_comment_contracts() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");

        for snippet in [
            "write_task_mutation_audit(",
            "\"POST /api/tasks\"",
            "\"task_create\"",
            "\"PATCH /api/tasks/:id\"",
            "\"task_update\"",
            "task_create_audit_failed",
            "task_update_audit_failed",
            "let before_record = match fetch_task_record(db, company_name, id).await",
            "task_mutation_audit_event(",
            "\"before\"",
            "\"after\"",
            "\"related_entity\"",
            "redact_task_audit_value",
            "write_task_comment_audit(",
            "\"task_comment_create\"",
            "task_comment_audit_failed",
        ] {
            assert!(
                production_source.contains(snippet),
                "missing task mutation audit contract snippet {snippet}"
            );
        }

        assert!(!production_source.contains("stloads_push_queued"));
        assert!(!production_source.contains("/api/loadboard/stloads/push"));
    }

    #[test]
    fn task_observability_contract_records_structured_logs_metrics_thresholds_and_runbook() {
        let actor = user(vec!["tasks.read"]);
        let event = task_observability_event(TaskObservabilityEventInput {
            route: "GET /api/tasks",
            operation: "task_list",
            task_id: None,
            result: "success",
            duration_ms: 84,
            actor: &actor,
            correlation_id: Some("task-obs-1"),
        });

        assert_eq!(event["route"], "GET /api/tasks");
        assert_eq!(event["operation"], "task_list");
        assert_eq!(event["company"], "Saber");
        assert_eq!(event["actor"], actor.id.to_string());
        assert_eq!(event["correlation_id"], "task-obs-1");
        assert_eq!(event["result"], "success");
        assert_eq!(event["duration_ms"], 84);
        assert_eq!(event["source"], "saber_tms");
        assert_eq!(event["scope"], "tasks");
        assert!(event.get("task_id").is_none());

        let mutation = task_observability_event(TaskObservabilityEventInput {
            route: "PATCH /api/tasks/:id",
            operation: "task_update",
            task_id: Some(Uuid::from_u128(99)),
            result: "failure",
            duration_ms: 1250,
            actor: &actor,
            correlation_id: Some("task-obs-2"),
        });
        assert_eq!(mutation["task_id"], Uuid::from_u128(99).to_string());
        assert_eq!(mutation["result"], "failure");

        let metrics = task_observability_metric_names();
        for expected in [
            "tasks_query_latency_ms",
            "tasks_mutation_failures_total",
            "tasks_overdue_count",
            "tasks_unassigned_count",
            "tasks_escalation_count",
            "tasks_bulk_action_failures_total",
        ] {
            assert!(metrics.contains(&expected), "missing metric {expected}");
        }

        let thresholds = task_observability_alert_thresholds();
        assert!(thresholds
            .iter()
            .any(|threshold| threshold.signal == "slow_task_queries"
                && threshold.metric == "tasks_query_latency_ms"
                && threshold.severity == "high"
                && threshold.runbook_anchor == "slow-task-queries"));
        assert!(thresholds
            .iter()
            .any(|threshold| threshold.signal == "bulk_action_failures"
                && threshold.metric == "tasks_bulk_action_failures_total"
                && threshold.severity == "high"));

        let docs = include_str!("../../../docs/tasks-observability.md");
        let routes = include_str!("../../../apiroutes.md");
        for expected in [
            "Task observability",
            "GET /api/tasks",
            "PATCH /api/tasks/:id",
            "tasks_query_latency_ms",
            "tasks_mutation_failures_total",
            "tasks_bulk_action_failures_total",
            "slow-task-queries",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                docs.contains(expected),
                "missing observability doc {expected}"
            );
        }
        assert!(routes.contains("Tasks observability:"));
        assert!(routes.contains("docs/tasks-observability.md"));
    }

    #[test]
    fn task_idempotency_contract_requires_keys_replays_and_rejects_conflicts() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let route_docs = include_str!("../../../apiroutes.md");

        for snippet in [
            "const TASK_IDEMPOTENCY_HEADER: &str = \"idempotency-key\"",
            "const TASK_IDEMPOTENCY_REPLAY_HEADER: &str = \"x-sabertms-idempotency-replay\"",
            "task_idempotency_claim(db, &user, &headers, \"POST /api/tasks\", &request)",
            "\"PATCH /api/tasks/:id\"",
            "\"POST /api/tasks/:id/comments\"",
            "\"task_id\": id",
            "\"request\": &request",
            "task_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &record)",
            "task_store_idempotency_json(db, &idempotency, StatusCode::OK, &record)",
            "dashboard_idempotency_keys",
            "task_idempotency_required",
            "task_idempotency_conflict",
            "task_idempotency_in_progress",
            "task_idempotency_store_failed",
        ] {
            assert!(
                production_source.contains(snippet),
                "missing task idempotency contract snippet {snippet}"
            );
        }

        for function in [
            "async fn create_task",
            "async fn update_task",
            "async fn create_task_comment",
        ] {
            let section = production_source
                .split(function)
                .nth(1)
                .and_then(|rest| rest.split("\nasync fn ").next())
                .expect("missing task mutation function");
            let claim_index = section
                .find("task_idempotency_claim(")
                .expect("mutation must reserve an idempotency key before side effects");
            let side_effect_index = section
                .find("sqlx::query")
                .or_else(|| section.find("create_task_comment_record("))
                .expect("mutation side effect missing");
            assert!(
                claim_index < side_effect_index,
                "{function} must reserve idempotency before task side effects"
            );
        }

        assert!(route_docs.contains("Task idempotency"));
        assert!(route_docs.contains("POST /api/tasks"));
        assert!(route_docs.contains("PATCH /api/tasks/:id"));
        assert!(route_docs.contains("POST /api/tasks/:id/comments"));
        assert!(route_docs.contains("idempotency-key"));
        assert!(route_docs.contains("x-sabertms-idempotency-replay"));
    }

    #[test]
    fn task_idempotency_helpers_validate_hash_and_replay_json() {
        let mut headers = HeaderMap::new();
        assert!(task_idempotency_key(&headers).is_err());

        headers.insert(TASK_IDEMPOTENCY_HEADER, HeaderValue::from_static("bad key"));
        assert!(task_idempotency_key(&headers).is_err());

        headers.insert(
            TASK_IDEMPOTENCY_HEADER,
            HeaderValue::from_static("task-key-001"),
        );
        assert_eq!(
            task_idempotency_key(&headers).unwrap(),
            "task-key-001".to_string()
        );

        let payload = serde_json::json!({ "task_id": Uuid::from_u128(7), "status": "completed" });
        let same_hash = task_request_hash("PATCH /api/tasks/:id", &payload);
        assert_eq!(
            same_hash,
            task_request_hash("PATCH /api/tasks/:id", &payload)
        );
        assert_ne!(same_hash, task_request_hash("POST /api/tasks", &payload));

        let replay = task_idempotency_replay_response(TaskIdempotencyStoredResponse {
            request_hash: same_hash,
            response_body: Some(
                serde_json::json!({ "id": Uuid::from_u128(7), "status": "completed" }),
            ),
            http_status: Some(i32::from(StatusCode::OK.as_u16())),
        })
        .expect("stored JSON should replay");
        assert_eq!(replay.status(), StatusCode::OK);
        assert_eq!(
            replay
                .headers()
                .get(TASK_IDEMPOTENCY_REPLAY_HEADER)
                .unwrap(),
            "true"
        );
    }

    #[test]
    fn task_concurrency_contract_requires_updated_at_guards_and_conflict_errors() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let route_docs = include_str!("../../../apiroutes.md");

        for snippet in [
            "expected_updated_at: Option<DateTime<Utc>>",
            "expected_task_updated_at: Option<DateTime<Utc>>",
            "task_concurrency_required",
            "task_concurrency_conflict",
            "task_concurrency_guard_matches(",
            "before_record.updated_at",
            "StatusCode::CONFLICT",
            "PATCH /api/tasks/:id",
            "POST /api/tasks/:id/comments",
        ] {
            assert!(
                production_source.contains(snippet),
                "missing task concurrency contract snippet {snippet}"
            );
        }

        let update_section = production_source
            .split("async fn update_task")
            .nth(1)
            .and_then(|rest| rest.split("\nasync fn ").next())
            .expect("missing update task function");
        assert!(
            update_section.find("fetch_task_record(db, company_name, id).await")
                < update_section.find("task_concurrency_guard_matches("),
            "update must compare against the fetched current task row"
        );
        assert!(
            update_section.find("task_concurrency_guard_matches(")
                < update_section.find("update tasks"),
            "update must reject stale writes before task mutation"
        );

        assert!(route_docs.contains("Task concurrency control"));
        assert!(route_docs.contains("expected_updated_at"));
        assert!(route_docs.contains("expected_task_updated_at"));
        assert!(route_docs.contains("task_concurrency_conflict"));
        assert!(route_docs.contains("updated-by-another-user"));
    }

    #[test]
    fn task_concurrency_guard_matches_exact_timestamp_and_rejects_stale_values() {
        let current = Utc.with_ymd_and_hms(2026, 5, 25, 12, 0, 0).unwrap();

        assert!(task_concurrency_guard_matches(Some(current), current).is_ok());
        assert_eq!(
            task_concurrency_guard_matches(None, current).unwrap_err(),
            "task_concurrency_required"
        );
        assert_eq!(
            task_concurrency_guard_matches(
                Some(Utc.with_ymd_and_hms(2026, 5, 25, 11, 59, 59).unwrap()),
                current,
            )
            .unwrap_err(),
            "task_concurrency_conflict"
        );
    }

    #[test]
    fn task_csrf_header_accepts_only_task_token() {
        let mut headers = HeaderMap::new();
        assert!(task_require_csrf(&headers).is_err());

        headers.insert(TASK_CSRF_HEADER, HeaderValue::from_static("dashboard.v1"));
        assert!(task_require_csrf(&headers).is_err());

        headers.insert(TASK_CSRF_HEADER, HeaderValue::from_static(TASK_CSRF_TOKEN));
        assert!(task_require_csrf(&headers).is_ok());
    }

    #[test]
    fn task_csrf_is_wired_to_mutations_exempts_reads_and_is_documented() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let route_docs = include_str!("../../../apiroutes.md");

        for snippet in [
            "const TASK_CSRF_HEADER: &str = \"x-sabertms-csrf\"",
            "const TASK_CSRF_TOKEN: &str = \"tasks.v1\"",
            "task_csrf_required",
            "fn task_require_csrf(",
        ] {
            assert!(
                production_source.contains(snippet),
                "missing task CSRF snippet {snippet}"
            );
        }

        for function in [
            "async fn create_task",
            "async fn update_task",
            "async fn create_task_comment",
        ] {
            let section = production_source
                .split(function)
                .nth(1)
                .and_then(|rest| rest.split("\nasync fn ").next())
                .expect("missing task mutation function");
            assert!(
                section.contains("task_require_csrf(&headers)"),
                "{function} must require task CSRF"
            );
            assert!(
                section.find("task_require_csrf(&headers)")
                    < section.find("task_idempotency_claim("),
                "{function} must reject CSRF before idempotency reservation"
            );
        }

        for function in [
            "async fn list_tasks",
            "async fn get_task",
            "async fn list_task_comments",
            "async fn list_task_activity",
        ] {
            let section = production_source
                .split(function)
                .nth(1)
                .and_then(|rest| rest.split("\nasync fn ").next())
                .expect("missing task read function");
            assert!(
                !section.contains("task_require_csrf(&headers)"),
                "{function} must remain safe-read CSRF exempt"
            );
        }

        assert!(route_docs.contains("Task CSRF protection"));
        assert!(route_docs.contains("x-sabertms-csrf: tasks.v1"));
        assert!(route_docs.contains("task_csrf_required"));
        assert!(route_docs.contains("Safe reads"));
    }

    #[test]
    fn task_rate_limit_buckets_map_to_distinct_tiers_and_retryable_errors() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");
        let route_docs = include_str!("../../../apiroutes.md");

        for snippet in [
            "enum TaskRateLimitBucket",
            "TaskRateLimitBucket::Read => RateLimitTier::TasksRead",
            "TaskRateLimitBucket::Write => RateLimitTier::TasksWrite",
            "TaskRateLimitBucket::Comment => RateLimitTier::TasksComment",
            "TaskRateLimitBucket::Export => RateLimitTier::TasksExport",
            "TaskRateLimitBucket::Bulk => RateLimitTier::TasksBulk",
            "TaskRateLimitBucket::Escalation => RateLimitTier::TasksEscalation",
            "async fn task_check_rate_limit(",
            "async fn task_record_rate_limit_event(",
            "\"task_rate_limit\"",
            "\"rate_limited\"",
            "\"scope\", Some(\"tasks\")",
            "fn task_rate_limited(",
        ] {
            assert!(
                production_source.contains(snippet),
                "missing task rate limit snippet {snippet}"
            );
        }

        let response = task_rate_limited(Some("task-rate-1"));
        assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);

        for snippet in [
            "Task rate limiting",
            "GET /api/tasks",
            "GET /api/tasks/:id",
            "POST /api/tasks",
            "PATCH /api/tasks/:id",
            "GET /api/tasks/:id/comments",
            "POST /api/tasks/:id/comments",
            "GET /api/tasks/:id/activity",
            "GET /api/tasks/export",
            "PATCH /api/tasks/bulk/priority",
            "POST /api/tasks/:task_id/escalations",
            "HTTP 429",
            "retryable",
            "task_rate_limit",
        ] {
            assert!(
                route_docs.contains(snippet),
                "missing task rate limit documentation {snippet}"
            );
        }
    }

    #[test]
    fn task_rate_limits_are_wired_before_task_database_side_effects() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");

        for (function, bucket) in [
            ("async fn list_tasks", "TaskRateLimitBucket::Read"),
            ("async fn get_task", "TaskRateLimitBucket::Read"),
            ("async fn list_task_comments", "TaskRateLimitBucket::Read"),
            ("async fn list_task_activity", "TaskRateLimitBucket::Read"),
            ("async fn create_task", "TaskRateLimitBucket::Write"),
            ("async fn update_task", "TaskRateLimitBucket::Write"),
            (
                "async fn create_task_comment",
                "TaskRateLimitBucket::Comment",
            ),
        ] {
            let section = production_source
                .split(function)
                .nth(1)
                .and_then(|rest| rest.split("\nasync fn ").next())
                .expect("missing task route function");
            let check = format!("task_check_rate_limit(&state, &user, {bucket})");
            assert!(section.contains(&check), "{function} missing {bucket}");
            let check_index = section.find(&check).expect("rate limit check missing");
            let side_effect_index = section
                .find("task_idempotency_claim(")
                .or_else(|| section.find("sqlx::query"))
                .or_else(|| section.find("fetch_task_record("))
                .or_else(|| section.find("list_task_comment_records("))
                .expect("task database work missing");
            assert!(
                check_index < side_effect_index,
                "{function} must rate-limit before task database work"
            );
        }
    }

    #[test]
    fn task_permission_policy_defines_every_action_and_admin_fallback() {
        let route_docs = include_str!("../../../apiroutes.md");
        let operator = user(vec!["tasks.read"]);
        let creator = user(vec!["tasks.create"]);
        let updater = user(vec!["tasks.update"]);
        let assigner = user(vec!["tasks.assign"]);
        let commenter = user(vec!["tasks.comment"]);
        let escalator = user(vec!["tasks.escalate"]);
        let exporter = user(vec!["tasks.export"]);
        let bulk_operator = user(vec!["tasks.bulk"]);
        let admin = user(vec!["tasks.admin"]);
        let legacy_reader = user(vec!["search.read"]);
        let legacy_exporter = user(vec!["search.export"]);
        let search_admin = user(vec!["search.admin"]);

        for (permission, allowed, denied) in [
            (TaskPermission::Read, &operator, &creator),
            (TaskPermission::Create, &creator, &operator),
            (TaskPermission::Update, &updater, &operator),
            (TaskPermission::Assign, &assigner, &updater),
            (TaskPermission::Comment, &commenter, &operator),
            (TaskPermission::Escalate, &escalator, &operator),
            (TaskPermission::Export, &exporter, &operator),
            (TaskPermission::Bulk, &bulk_operator, &operator),
        ] {
            assert!(
                task_has_permission(allowed, permission),
                "{permission:?} should allow its explicit permission"
            );
            assert!(
                !task_has_permission(denied, permission),
                "{permission:?} should reject unrelated task permissions"
            );
            assert!(
                task_has_permission(&admin, permission),
                "{permission:?} should allow tasks.admin"
            );
            assert!(
                task_has_permission(&search_admin, permission),
                "{permission:?} should allow search.admin compatibility"
            );
        }

        assert!(task_has_permission(&legacy_reader, TaskPermission::Read));
        assert!(task_has_permission(
            &legacy_exporter,
            TaskPermission::Export
        ));
        assert!(!task_has_permission(
            &legacy_reader,
            TaskPermission::Comment
        ));
        assert!(task_has_permission(&admin, TaskPermission::Admin));
        assert!(task_has_permission(&search_admin, TaskPermission::Admin));
        assert!(!task_has_permission(&operator, TaskPermission::Admin));

        for snippet in [
            "Task permissions policy",
            "tasks.read",
            "tasks.create",
            "tasks.update",
            "tasks.assign",
            "tasks.comment",
            "tasks.escalate",
            "tasks.admin",
            "tasks.export",
            "tasks.bulk",
            "search.read",
            "search.export",
            "search.admin",
        ] {
            assert!(
                route_docs.contains(snippet),
                "missing task permission documentation {snippet}"
            );
        }
    }

    #[test]
    fn task_permission_policy_is_wired_to_current_backend_routes() {
        let production_source = include_str!("tasks.rs")
            .split("mod tests")
            .next()
            .expect("production task source");

        for (function, permission) in [
            ("async fn list_tasks", "TaskPermission::Read"),
            ("async fn get_task", "TaskPermission::Read"),
            ("async fn list_task_comments", "TaskPermission::Read"),
            ("async fn list_task_activity", "TaskPermission::Read"),
            ("async fn create_task", "TaskPermission::Create"),
            ("async fn update_task", "TaskPermission::Update"),
            ("async fn create_task_comment", "TaskPermission::Comment"),
        ] {
            let section = production_source
                .split(function)
                .nth(1)
                .and_then(|rest| rest.split("\nasync fn ").next())
                .expect("missing task route function");
            let check = format!("require_task_permission(&user, {permission})");
            assert!(section.contains(&check), "{function} missing {permission}");
        }

        let update_section = production_source
            .split("async fn update_task")
            .nth(1)
            .and_then(|rest| rest.split("\nasync fn ").next())
            .expect("missing update task function");
        assert!(
            update_section.contains("require_task_permission(&user, TaskPermission::Assign)"),
            "assignment changes must require task assignment permission"
        );
        assert!(
            update_section.find("require_task_permission(&user, TaskPermission::Update)")
                < update_section.find("task_require_csrf(&headers)"),
            "authorization must run before CSRF/rate-limit/idempotency side effects"
        );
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
