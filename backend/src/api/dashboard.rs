use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{
    api::{
        auth::{api_error, require_user, AuthUser},
        dashboard_types::{
            DashboardActivity, DashboardBulkResponse, DashboardException, DashboardHealth,
            DashboardLoad, DashboardPreferences, DashboardResponse, DashboardSummary,
            DashboardTask,
        },
        permissions::has_permission,
    },
    state::AppState,
};

pub(crate) const DASHBOARD_ROUTE: &str = "/";
pub(crate) const DASHBOARD_SUMMARY_ROUTE: &str = "/summary";
pub(crate) const DASHBOARD_LOADS_ROUTE: &str = "/loads";
pub(crate) const DASHBOARD_EXCEPTIONS_ROUTE: &str = "/exceptions";
pub(crate) const DASHBOARD_TASKS_ROUTE: &str = "/tasks";
pub(crate) const DASHBOARD_HEALTH_ROUTE: &str = "/health";
const DASHBOARD_LIMIT: i64 = 25;
const DASHBOARD_MAX_LIMIT: i64 = 100;
const DASHBOARD_MAX_CURSOR: i64 = 5_000;

pub fn dashboard_routes() -> Router<AppState> {
    Router::new()
        .route(DASHBOARD_ROUTE, get(dashboard))
        .route(DASHBOARD_SUMMARY_ROUTE, get(dashboard_summary_endpoint))
        .route(DASHBOARD_LOADS_ROUTE, get(dashboard_loads_endpoint))
        .route(
            DASHBOARD_EXCEPTIONS_ROUTE,
            get(dashboard_exceptions_endpoint),
        )
        .route(DASHBOARD_TASKS_ROUTE, get(dashboard_tasks_endpoint))
        .route(DASHBOARD_HEALTH_ROUTE, get(dashboard_health_endpoint))
}

async fn dashboard(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match dashboard_response_from_db(&state, db, &user).await {
        Ok(response) => Json(response).into_response(),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "dashboard_query_failed"),
    }
}

async fn dashboard_summary_endpoint(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match dashboard_summary(db, user.company_name.as_deref()).await {
        Ok(summary) => Json(summary).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_summary_query_failed",
        ),
    }
}

async fn dashboard_loads_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<DashboardLoadsQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let query = match normalize_dashboard_loads_query(query) {
        Ok(query) => query,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    match dashboard_loads(db, user.company_name.as_deref(), &query).await {
        Ok((loads, next_cursor)) => {
            let mut response = empty_dashboard_response_for_user(&user);
            response.loads = loads;
            response.next_cursor = next_cursor;
            Json(response).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_loads_query_failed",
        ),
    }
}

async fn dashboard_exceptions_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<DashboardExceptionsQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let query = match normalize_dashboard_exceptions_query(query) {
        Ok(query) => query,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    match dashboard_exceptions(db, user.company_name.as_deref(), &query).await {
        Ok((exceptions, next_cursor)) => {
            let mut response = empty_dashboard_response_for_user(&user);
            response.exceptions = exceptions;
            response.next_cursor = next_cursor;
            Json(response).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_exceptions_query_failed",
        ),
    }
}

async fn dashboard_tasks_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<DashboardTasksQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let query = match normalize_dashboard_tasks_query(query) {
        Ok(query) => query,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    match dashboard_tasks(db, user.company_name.as_deref(), &user, &query).await {
        Ok((tasks, next_cursor)) => {
            let mut response = empty_dashboard_response_for_user(&user);
            response.tasks = tasks;
            response.next_cursor = next_cursor;
            Json(response).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_tasks_query_failed",
        ),
    }
}

async fn dashboard_health_endpoint(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !has_permission(&user, "search.admin") {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match dashboard_health(db, &state).await {
        Ok(health) => {
            let mut response = empty_dashboard_response_for_user(&user);
            response.health = health;
            Json(response).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "dashboard_health_query_failed",
        ),
    }
}

async fn dashboard_response_from_db(
    state: &AppState,
    db: &PgPool,
    user: &AuthUser,
) -> Result<DashboardResponse, sqlx::Error> {
    let company_name = user.company_name.as_deref();
    let mut response = empty_dashboard_response_for_user(user);

    response.summary = dashboard_summary(db, company_name).await?;
    response.loads = dashboard_loads(db, company_name, &DashboardLoadsQuerySpec::default())
        .await?
        .0;
    response.exceptions =
        dashboard_exceptions(db, company_name, &DashboardExceptionsQuerySpec::default())
            .await?
            .0;
    response.tasks = dashboard_tasks(db, company_name, user, &DashboardTasksQuerySpec::default())
        .await?
        .0;
    response.health = dashboard_health(db, state).await?;
    response.activity = dashboard_activity(db, company_name).await?;

    Ok(filter_dashboard_response_for_user(response, user))
}

fn empty_dashboard_response_for_user(_user: &AuthUser) -> DashboardResponse {
    DashboardResponse {
        preferences: DashboardPreferences::default(),
        bulk: None::<DashboardBulkResponse>,
        ..DashboardResponse::empty()
    }
}

fn filter_dashboard_response_for_user(
    mut response: DashboardResponse,
    user: &AuthUser,
) -> DashboardResponse {
    if !has_permission(user, "search.admin") {
        response.health.clear();
    }
    response
}

async fn dashboard_summary(
    db: &PgPool,
    company_name: Option<&str>,
) -> Result<DashboardSummary, sqlx::Error> {
    let counts = sqlx::query_as::<_, DashboardSummaryCounts>(
        r#"
        select
            count(*) filter (where status not in ('delivered', 'cancelled'))::bigint as active_loads,
            count(*) filter (where status in ('entered', 'uncovered'))::bigint as uncovered_loads,
            (
                select count(*)::bigint
                from tasks
                where status not in ('done', 'closed', 'cancelled')
                  and lower(title) like '%late pickup%'
                  and ($1::text is null or company_name = $1)
            ) as late_pickups,
            (
                select count(*)::bigint
                from tasks
                where status not in ('done', 'closed', 'cancelled')
                  and lower(title) like '%late delivery%'
                  and ($1::text is null or company_name = $1)
            ) as late_deliveries,
            (
                select count(*)::bigint
                from tasks
                where status not in ('done', 'closed', 'cancelled')
                  and entity_type in ('load', 'exception', 'health')
                  and ($1::text is null or company_name = $1)
            ) as open_exceptions,
            (
                select count(*)::bigint
                from tasks
                where status not in ('done', 'closed', 'cancelled')
                  and due_at is not null
                  and due_at < now()
                  and ($1::text is null or company_name = $1)
            ) as overdue_tasks,
            max(updated_at) as last_refreshed_at
        from loads
        where ($1::text is null or company_name = $1)
        "#,
    )
    .bind(company_name)
    .fetch_one(db)
    .await?;

    Ok(DashboardSummary {
        active_loads: counts.active_loads,
        uncovered_loads: counts.uncovered_loads,
        late_pickups: counts.late_pickups,
        late_deliveries: counts.late_deliveries,
        open_exceptions: counts.open_exceptions,
        overdue_tasks: counts.overdue_tasks,
        last_refreshed_at: counts.last_refreshed_at,
    })
}

async fn dashboard_loads(
    db: &PgPool,
    company_name: Option<&str>,
    query: &DashboardLoadsQuerySpec,
) -> Result<(Vec<DashboardLoad>, Option<String>), sqlx::Error> {
    let limit_plus_one = query.limit + 1;
    let rows = sqlx::query_as::<_, DashboardLoadRow>(
        r#"
        select
            loads.id,
            loads.load_number,
            loads.status,
            coalesce(customers.name, '') as customer,
            coalesce(origin.city || ', ' || origin.state, origin.name, '') as origin,
            coalesce(destination.city || ', ' || destination.state, destination.name, '') as destination,
            null::timestamptz as pickup_at,
            null::timestamptz as delivery_at,
            carrier_event.carrier,
            null::text as owner,
            loads.updated_at,
            null::text as loadboard_source_id,
            null::text as push_status
        from loads
        left join customers on customers.id = loads.customer_id
        left join locations origin on origin.id = loads.origin_location_id
        left join locations destination on destination.id = loads.destination_location_id
        left join lateral (
            select load_events.event_data->>'carrier' as carrier
            from load_events
            where load_events.load_id = loads.id
              and load_events.event_data ? 'carrier'
            order by load_events.created_at desc
            limit 1
        ) carrier_event on true
        where ($1::text is null or loads.company_name = $1)
          and ($2::text is null or loads.status ilike $2 escape '\')
          and ($3::text is null or customers.name ilike $3 escape '\')
          and ($4::text is null or (
              loads.load_number ilike $4 escape '\'
              or loads.status ilike $4 escape '\'
              or customers.name ilike $4 escape '\'
              or origin.name ilike $4 escape '\'
              or destination.name ilike $4 escape '\'
              or origin.city ilike $4 escape '\'
              or destination.city ilike $4 escape '\'
              or carrier_event.carrier ilike $4 escape '\'
          ))
          and ($9::text is null or carrier_event.carrier ilike $9 escape '\')
        order by
            case when $5::uuid is not null and loads.id = $5 then 0 else 1 end,
            case when $8::text = 'load_asc' then loads.load_number end asc,
            case when $8::text = 'load_desc' then loads.load_number end desc,
            case when $8::text = 'status' then loads.status end asc,
            case when $8::text = 'customer' then customers.name end asc,
            case when $8::text = 'updated_asc' then loads.updated_at end asc,
            loads.updated_at desc,
            loads.id asc
        limit $6
        offset $7
        "#,
    )
    .bind(company_name)
    .bind(query.status_pattern.as_deref())
    .bind(query.customer_pattern.as_deref())
    .bind(query.query_pattern.as_deref())
    .bind(query.selected_id)
    .bind(limit_plus_one)
    .bind(query.cursor)
    .bind(query.sort.as_str())
    .bind(query.carrier_pattern.as_deref())
    .fetch_all(db)
    .await?;

    let mut loads: Vec<DashboardLoad> = rows.into_iter().map(DashboardLoad::from).collect();
    let next_cursor = if loads.len() > query.limit as usize {
        loads.truncate(query.limit as usize);
        Some((query.cursor + query.limit).to_string())
    } else {
        None
    };

    Ok((loads, next_cursor))
}

async fn dashboard_exceptions(
    db: &PgPool,
    company_name: Option<&str>,
    query: &DashboardExceptionsQuerySpec,
) -> Result<(Vec<DashboardException>, Option<String>), sqlx::Error> {
    let limit_plus_one = query.limit + 1;
    let rows = sqlx::query_as::<_, DashboardExceptionRow>(
        r#"
        select
            tasks.id,
            tasks.title as exception_type,
            case
                when lower(tasks.title) like '%billing hold%' then 'critical'
                when lower(tasks.title) like '%missing document%' then 'high'
                when lower(tasks.title) like '%carrier issue%' then 'high'
                when lower(tasks.title) like '%late pickup%' then 'high'
                when lower(tasks.title) like '%late delivery%' then 'high'
                else 'medium'
            end as severity,
            coalesce(tasks.entity_id::text, tasks.id::text) as source_record_id,
            tasks.entity_type as source_record_kind,
            users.email as owner,
            tasks.status,
            tasks.updated_at
        from tasks
        left join users on users.id = tasks.assigned_user_id
        where tasks.status not in ('done', 'closed', 'cancelled')
          and tasks.entity_type in ('load', 'exception', 'health')
          and ($1::text is null or tasks.company_name = $1)
          and ($2::text is null or tasks.status ilike $2 escape '\')
          and ($3::text is null or users.email ilike $3 escape '\')
          and ($4::text is null or lower(tasks.title) like $4 escape '\')
          and ($5::text is null or (
              tasks.title ilike $5 escape '\'
              or tasks.status ilike $5 escape '\'
              or users.email ilike $5 escape '\'
              or tasks.entity_type ilike $5 escape '\'
          ))
        order by tasks.updated_at desc
        limit $6
        offset $7
        "#,
    )
    .bind(company_name)
    .bind(query.status_pattern.as_deref())
    .bind(query.owner_pattern.as_deref())
    .bind(query.exception_pattern.as_deref())
    .bind(query.query_pattern.as_deref())
    .bind(limit_plus_one)
    .bind(query.cursor)
    .fetch_all(db)
    .await?;

    let mut exceptions: Vec<DashboardException> =
        rows.into_iter().map(DashboardException::from).collect();
    let next_cursor = if exceptions.len() > query.limit as usize {
        exceptions.truncate(query.limit as usize);
        Some((query.cursor + query.limit).to_string())
    } else {
        None
    };

    Ok((exceptions, next_cursor))
}

async fn dashboard_tasks(
    db: &PgPool,
    company_name: Option<&str>,
    user: &AuthUser,
    query: &DashboardTasksQuerySpec,
) -> Result<(Vec<DashboardTask>, Option<String>), sqlx::Error> {
    let limit_plus_one = query.limit + 1;
    let admin_owner_filter = has_permission(user, "search.admin") && query.owner_pattern.is_some();
    let rows = sqlx::query_as::<_, DashboardTaskRow>(
        r#"
        select
            tasks.id,
            tasks.title,
            tasks.status,
            users.email as owner,
            tasks.due_at,
            tasks.entity_id as source_record_id,
            tasks.entity_type as source_record_kind
        from tasks
        left join users on users.id = tasks.assigned_user_id
        where tasks.status not in ('done', 'closed', 'cancelled')
          and (tasks.assigned_user_id = $2 or ($3::bool and $4::text is not null))
          and ($4::text is null or ($3::bool and users.email ilike $4 escape '\'))
          and ($5::text is null or tasks.status ilike $5 escape '\')
          and ($6::text is null or (
              tasks.title ilike $6 escape '\'
              or tasks.status ilike $6 escape '\'
              or users.email ilike $6 escape '\'
              or tasks.entity_type ilike $6 escape '\'
          ))
          and ($1::text is null or tasks.company_name = $1)
        order by tasks.due_at asc nulls last, tasks.updated_at desc
        limit $7
        offset $8
        "#,
    )
    .bind(company_name)
    .bind(user.id)
    .bind(admin_owner_filter)
    .bind(query.owner_pattern.as_deref())
    .bind(query.status_pattern.as_deref())
    .bind(query.query_pattern.as_deref())
    .bind(limit_plus_one)
    .bind(query.cursor)
    .fetch_all(db)
    .await?;

    let mut tasks: Vec<DashboardTask> = rows.into_iter().map(DashboardTask::from).collect();
    let next_cursor = if tasks.len() > query.limit as usize {
        tasks.truncate(query.limit as usize);
        Some((query.cursor + query.limit).to_string())
    } else {
        None
    };

    Ok((tasks, next_cursor))
}

async fn dashboard_health(
    db: &PgPool,
    state: &AppState,
) -> Result<Vec<DashboardHealth>, sqlx::Error> {
    sqlx::query_scalar::<_, i64>("select 1")
        .fetch_one(db)
        .await?;

    let checked_at = Utc::now();
    let loadboard_state = if state.config.loadboard_base_url.trim().is_empty() {
        ("offline", Some("loadboard_url_unconfigured"))
    } else {
        ("online", None)
    };

    Ok(vec![
        provider_health("database", "online", checked_at, None),
        provider_health(
            "loadboard",
            loadboard_state.0,
            checked_at,
            loadboard_state.1,
        ),
        provider_health("search", "online", checked_at, None),
        provider_health("document", "online", checked_at, None),
        provider_health("auth", "online", checked_at, None),
        provider_health(
            "queue",
            "unconfigured",
            checked_at,
            Some("queue_unconfigured"),
        ),
    ])
}

fn provider_health(
    provider: &str,
    state: &str,
    checked_at: DateTime<Utc>,
    failure_reason: Option<&str>,
) -> DashboardHealth {
    DashboardHealth {
        provider: provider.to_string(),
        state: state.to_string(),
        latency_ms: None,
        last_checked_at: Some(checked_at),
        failure_reason: failure_reason.map(str::to_string),
    }
}

async fn dashboard_activity(
    db: &PgPool,
    company_name: Option<&str>,
) -> Result<Vec<DashboardActivity>, sqlx::Error> {
    let rows = sqlx::query_as::<_, DashboardActivityRow>(
        r#"
        select
            load_events.id,
            load_events.event_type as activity_type,
            users.email as actor,
            load_events.load_id as source_record_id,
            'load'::text as source_record_kind,
            load_events.event_type as message,
            load_events.created_at as occurred_at
        from load_events
        join loads on loads.id = load_events.load_id
        left join users on users.id = load_events.actor_user_id
        where ($1::text is null or loads.company_name = $1)
        order by load_events.created_at desc
        limit $2
        "#,
    )
    .bind(company_name)
    .bind(DASHBOARD_LIMIT)
    .fetch_all(db)
    .await?;

    Ok(rows.into_iter().map(DashboardActivity::from).collect())
}

#[derive(Debug, FromRow)]
struct DashboardSummaryCounts {
    active_loads: i64,
    uncovered_loads: i64,
    late_pickups: i64,
    late_deliveries: i64,
    open_exceptions: i64,
    overdue_tasks: i64,
    last_refreshed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Default, Deserialize)]
struct DashboardLoadsQuery {
    q: Option<String>,
    status: Option<String>,
    customer: Option<String>,
    carrier: Option<String>,
    limit: Option<String>,
    cursor: Option<String>,
    sort: Option<String>,
    selected_id: Option<String>,
}

#[derive(Debug)]
struct DashboardLoadsQuerySpec {
    query_pattern: Option<String>,
    status_pattern: Option<String>,
    customer_pattern: Option<String>,
    carrier_pattern: Option<String>,
    limit: i64,
    cursor: i64,
    sort: DashboardLoadsSort,
    selected_id: Option<Uuid>,
}

impl Default for DashboardLoadsQuerySpec {
    fn default() -> Self {
        Self {
            query_pattern: None,
            status_pattern: None,
            customer_pattern: None,
            carrier_pattern: None,
            limit: DASHBOARD_LIMIT,
            cursor: 0,
            sort: DashboardLoadsSort::UpdatedDesc,
            selected_id: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DashboardLoadsSort {
    UpdatedDesc,
    UpdatedAsc,
    LoadAsc,
    LoadDesc,
    Status,
    Customer,
}

impl DashboardLoadsSort {
    fn from_raw(raw: Option<&str>) -> Result<Self, &'static str> {
        match raw.unwrap_or("updated_desc").trim() {
            "" | "updated_desc" => Ok(Self::UpdatedDesc),
            "updated_asc" => Ok(Self::UpdatedAsc),
            "load_asc" => Ok(Self::LoadAsc),
            "load_desc" => Ok(Self::LoadDesc),
            "status" => Ok(Self::Status),
            "customer" => Ok(Self::Customer),
            _ => Err("invalid_sort"),
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::UpdatedDesc => "updated_desc",
            Self::UpdatedAsc => "updated_asc",
            Self::LoadAsc => "load_asc",
            Self::LoadDesc => "load_desc",
            Self::Status => "status",
            Self::Customer => "customer",
        }
    }
}

fn normalize_dashboard_loads_query(
    query: DashboardLoadsQuery,
) -> Result<DashboardLoadsQuerySpec, &'static str> {
    let limit = parse_dashboard_limit(query.limit.as_deref())?;
    let cursor = parse_dashboard_cursor(query.cursor.as_deref())?;
    let selected_id = query
        .selected_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| Uuid::parse_str(value).map_err(|_| "invalid_selected_id"))
        .transpose()?;

    Ok(DashboardLoadsQuerySpec {
        query_pattern: like_filter(query.q.as_deref()),
        status_pattern: like_filter(query.status.as_deref()),
        customer_pattern: like_filter(query.customer.as_deref()),
        carrier_pattern: like_filter(query.carrier.as_deref()),
        limit,
        cursor,
        sort: DashboardLoadsSort::from_raw(query.sort.as_deref())?,
        selected_id,
    })
}

fn parse_dashboard_limit(raw: Option<&str>) -> Result<i64, &'static str> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| {
            value
                .parse::<i64>()
                .map(|limit| limit.clamp(1, DASHBOARD_MAX_LIMIT))
                .map_err(|_| "invalid_limit")
        })
        .transpose()
        .map(|limit| limit.unwrap_or(DASHBOARD_LIMIT))
}

fn parse_dashboard_cursor(raw: Option<&str>) -> Result<i64, &'static str> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| {
            value
                .parse::<i64>()
                .map(|cursor| cursor.clamp(0, DASHBOARD_MAX_CURSOR))
                .map_err(|_| "invalid_cursor")
        })
        .transpose()
        .map(|cursor| cursor.unwrap_or(0))
}

fn like_filter(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| {
            let escaped = value
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_");
            format!("%{escaped}%")
        })
}

#[derive(Debug, Default, Deserialize)]
struct DashboardExceptionsQuery {
    q: Option<String>,
    exception: Option<String>,
    status: Option<String>,
    owner: Option<String>,
    limit: Option<String>,
    cursor: Option<String>,
}

#[derive(Debug)]
struct DashboardExceptionsQuerySpec {
    query_pattern: Option<String>,
    exception_pattern: Option<String>,
    status_pattern: Option<String>,
    owner_pattern: Option<String>,
    limit: i64,
    cursor: i64,
}

impl Default for DashboardExceptionsQuerySpec {
    fn default() -> Self {
        Self {
            query_pattern: None,
            exception_pattern: None,
            status_pattern: None,
            owner_pattern: None,
            limit: DASHBOARD_LIMIT,
            cursor: 0,
        }
    }
}

fn normalize_dashboard_exceptions_query(
    query: DashboardExceptionsQuery,
) -> Result<DashboardExceptionsQuerySpec, &'static str> {
    Ok(DashboardExceptionsQuerySpec {
        query_pattern: like_filter(query.q.as_deref()),
        exception_pattern: exception_filter(query.exception.as_deref()),
        status_pattern: like_filter(query.status.as_deref()),
        owner_pattern: like_filter(query.owner.as_deref()),
        limit: parse_dashboard_limit(query.limit.as_deref())?,
        cursor: parse_dashboard_cursor(query.cursor.as_deref())?,
    })
}

fn exception_filter(raw: Option<&str>) -> Option<String> {
    let value = raw?.trim();
    let normalized = match value {
        "late_pickup" | "late-pickup" => "late pickup",
        "late_delivery" | "late-delivery" => "late delivery",
        "missing_document" | "missing-document" => "missing document",
        "billing_hold" | "billing-hold" => "billing hold",
        "carrier_issue" | "carrier-issue" => "carrier issue",
        "" => return None,
        other => other,
    };

    let escaped = normalized
        .to_ascii_lowercase()
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    Some(format!("%{escaped}%"))
}

#[derive(Debug, Default, Deserialize)]
struct DashboardTasksQuery {
    q: Option<String>,
    status: Option<String>,
    owner: Option<String>,
    limit: Option<String>,
    cursor: Option<String>,
}

#[derive(Debug)]
struct DashboardTasksQuerySpec {
    query_pattern: Option<String>,
    status_pattern: Option<String>,
    owner_pattern: Option<String>,
    limit: i64,
    cursor: i64,
}

impl Default for DashboardTasksQuerySpec {
    fn default() -> Self {
        Self {
            query_pattern: None,
            status_pattern: None,
            owner_pattern: None,
            limit: DASHBOARD_LIMIT,
            cursor: 0,
        }
    }
}

fn normalize_dashboard_tasks_query(
    query: DashboardTasksQuery,
) -> Result<DashboardTasksQuerySpec, &'static str> {
    Ok(DashboardTasksQuerySpec {
        query_pattern: like_filter(query.q.as_deref()),
        status_pattern: like_filter(query.status.as_deref()),
        owner_pattern: like_filter(query.owner.as_deref()),
        limit: parse_dashboard_limit(query.limit.as_deref())?,
        cursor: parse_dashboard_cursor(query.cursor.as_deref())?,
    })
}

#[derive(Debug, FromRow)]
struct DashboardLoadRow {
    id: Uuid,
    load_number: String,
    status: String,
    customer: String,
    origin: String,
    destination: String,
    pickup_at: Option<DateTime<Utc>>,
    delivery_at: Option<DateTime<Utc>>,
    carrier: Option<String>,
    owner: Option<String>,
    updated_at: DateTime<Utc>,
    loadboard_source_id: Option<String>,
    push_status: Option<String>,
}

impl From<DashboardLoadRow> for DashboardLoad {
    fn from(row: DashboardLoadRow) -> Self {
        let id = row.id.to_string();
        Self {
            id: id.clone(),
            load_number: row.load_number,
            status: row.status,
            customer: row.customer,
            origin: row.origin,
            destination: row.destination,
            pickup_at: row.pickup_at,
            delivery_at: row.delivery_at,
            carrier: row.carrier,
            owner: row.owner,
            updated_at: row.updated_at,
            route_target: format!("/loads/{id}"),
            loadboard_source_id: row.loadboard_source_id,
            push_status: row.push_status,
        }
    }
}

#[derive(Debug, FromRow)]
struct DashboardExceptionRow {
    id: Uuid,
    exception_type: String,
    severity: String,
    source_record_id: String,
    source_record_kind: String,
    owner: Option<String>,
    status: String,
    updated_at: Option<DateTime<Utc>>,
}

impl From<DashboardExceptionRow> for DashboardException {
    fn from(row: DashboardExceptionRow) -> Self {
        let id = row.id.to_string();
        let route_target = route_for_record(&row.source_record_kind, &row.source_record_id);
        Self {
            id,
            exception_type: row.exception_type,
            severity: row.severity,
            source_record_id: row.source_record_id,
            source_record_kind: row.source_record_kind,
            owner: row.owner,
            status: row.status,
            route_target,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Debug, FromRow)]
struct DashboardTaskRow {
    id: Uuid,
    title: String,
    status: String,
    owner: Option<String>,
    due_at: Option<DateTime<Utc>>,
    source_record_id: Option<Uuid>,
    source_record_kind: Option<String>,
}

impl From<DashboardTaskRow> for DashboardTask {
    fn from(row: DashboardTaskRow) -> Self {
        let id = row.id.to_string();
        Self {
            id: id.clone(),
            title: row.title,
            status: row.status,
            owner: row.owner,
            due_at: row.due_at,
            source_record_id: row.source_record_id.map(|id| id.to_string()),
            source_record_kind: row.source_record_kind,
            route_target: format!("/tasks/{id}"),
        }
    }
}

#[derive(Debug, FromRow)]
struct DashboardActivityRow {
    id: Uuid,
    activity_type: String,
    actor: Option<String>,
    source_record_id: Uuid,
    source_record_kind: String,
    message: String,
    occurred_at: DateTime<Utc>,
}

impl From<DashboardActivityRow> for DashboardActivity {
    fn from(row: DashboardActivityRow) -> Self {
        let source_record_id = row.source_record_id.to_string();
        let route_target = route_for_record(&row.source_record_kind, &source_record_id);
        Self {
            id: row.id.to_string(),
            activity_type: row.activity_type,
            actor: row.actor,
            source_record_id: Some(source_record_id),
            source_record_kind: Some(row.source_record_kind),
            message: row.message,
            occurred_at: row.occurred_at,
            route_target: Some(route_target),
        }
    }
}

fn route_for_record(record_kind: &str, record_id: &str) -> String {
    match record_kind {
        "load" => format!("/loads/{record_id}"),
        "task" => format!("/tasks/{record_id}"),
        "document" => format!("/documents/{record_id}"),
        "message" => format!("/messages/{record_id}"),
        "invoice" => format!("/accounting/invoices/{record_id}"),
        _ => "/dashboard".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn dashboard_data_route_is_root_get() {
        assert_eq!(DASHBOARD_ROUTE, "/");
    }

    #[test]
    fn dashboard_summary_route_is_summary_get() {
        assert_eq!(DASHBOARD_SUMMARY_ROUTE, "/summary");
    }

    #[test]
    fn dashboard_loads_route_is_loads_get() {
        assert_eq!(DASHBOARD_LOADS_ROUTE, "/loads");
    }

    #[test]
    fn dashboard_exceptions_route_is_exceptions_get() {
        assert_eq!(DASHBOARD_EXCEPTIONS_ROUTE, "/exceptions");
    }

    #[test]
    fn dashboard_tasks_route_is_tasks_get() {
        assert_eq!(DASHBOARD_TASKS_ROUTE, "/tasks");
    }

    #[test]
    fn dashboard_health_route_is_health_get() {
        assert_eq!(DASHBOARD_HEALTH_ROUTE, "/health");
    }

    #[test]
    fn dashboard_queries_are_company_scoped() {
        let source = include_str!("dashboard.rs");

        assert!(source.contains("user.company_name.as_deref()"));
        assert!(source.matches("company_name = $1").count() >= 5);
    }

    #[test]
    fn dashboard_summary_counts_are_backend_queries_not_static_placeholders() {
        let source = include_str!("dashboard.rs");
        let summary_query = source
            .split("async fn dashboard_summary(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_loads").next())
            .expect("summary query section");

        assert!(!summary_query.contains("0::bigint as late_pickups"));
        assert!(!summary_query.contains("0::bigint as late_deliveries"));
        assert!(!summary_query.contains("0::bigint as open_exceptions"));
        assert!(summary_query.contains("late pickup"));
        assert!(summary_query.contains("late delivery"));
        assert!(summary_query.contains("entity_type in ('load', 'exception', 'health')"));
    }

    #[test]
    fn dashboard_loads_query_supports_paging_sorting_filters_and_selected_hydration() {
        let source = include_str!("dashboard.rs");
        let loads_query = source
            .split("async fn dashboard_loads(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_exceptions").next())
            .expect("loads query section");

        assert!(source.contains("struct DashboardLoadsQuery"));
        assert!(source.contains("fn normalize_dashboard_loads_query"));
        assert!(loads_query.contains("limit $"));
        assert!(loads_query.contains("offset $"));
        assert!(loads_query.contains("case when $"));
        assert!(loads_query.contains("loads.status ilike"));
        assert!(loads_query.contains("customers.name ilike"));
        assert!(loads_query.contains("carrier_event.carrier ilike"));
        assert!(loads_query.contains("loads.id = $"));
    }

    #[test]
    fn dashboard_exceptions_query_returns_owner_severity_route_data_and_filters() {
        let source = include_str!("dashboard.rs");
        let exceptions_query = source
            .split("async fn dashboard_exceptions(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_tasks").next())
            .expect("exceptions query section");

        assert!(source.contains("struct DashboardExceptionsQuery"));
        assert!(source.contains("fn normalize_dashboard_exceptions_query"));
        assert!(exceptions_query.contains("users.email as owner"));
        assert!(exceptions_query.contains("case"));
        assert!(exceptions_query.contains("missing document"));
        assert!(exceptions_query.contains("billing hold"));
        assert!(exceptions_query.contains("carrier issue"));
        assert!(exceptions_query.contains("late pickup"));
        assert!(exceptions_query.contains("late delivery"));
        assert!(exceptions_query.contains("tasks.status ilike"));
        assert!(exceptions_query.contains("limit $"));
        assert!(exceptions_query.contains("offset $"));
    }

    #[test]
    fn dashboard_tasks_query_defaults_to_signed_in_user_and_allows_admin_owner_filters() {
        let source = include_str!("dashboard.rs");
        let tasks_query = source
            .split("async fn dashboard_tasks(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_health").next())
            .expect("tasks query section");

        assert!(source.contains("struct DashboardTasksQuery"));
        assert!(source.contains("fn normalize_dashboard_tasks_query"));
        assert!(tasks_query.contains("tasks.assigned_user_id = $2"));
        assert!(tasks_query.contains("$3::bool"));
        assert!(tasks_query.contains("users.email ilike"));
        assert!(tasks_query.contains("tasks.status ilike"));
        assert!(tasks_query.contains("tasks.title ilike"));
        assert!(tasks_query.contains("limit $"));
        assert!(tasks_query.contains("offset $"));
    }

    #[test]
    fn dashboard_health_route_requires_admin_and_reports_required_providers() {
        let source = include_str!("dashboard.rs");
        let health_route = source
            .split("async fn dashboard_health_endpoint")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_response_from_db").next())
            .expect("health route section");
        let health_query = source
            .split("async fn dashboard_health(")
            .nth(1)
            .and_then(|body| body.split("async fn dashboard_activity").next())
            .expect("health query section");

        assert!(health_route.contains("has_permission(&user, \"search.admin\")"));
        assert!(health_route.contains("StatusCode::FORBIDDEN"));
        for provider in [
            "database",
            "loadboard",
            "search",
            "document",
            "auth",
            "queue",
        ] {
            assert!(health_query.contains(provider), "{provider}");
        }
    }

    #[test]
    fn dashboard_response_hides_admin_health_without_permission() {
        let mut response = empty_dashboard_response_for_user(&user(vec!["search.read"]));
        response
            .health
            .push(crate::api::dashboard_types::DashboardHealth {
                provider: "database".to_string(),
                state: "online".to_string(),
                latency_ms: None,
                last_checked_at: None,
                failure_reason: None,
            });

        let response = filter_dashboard_response_for_user(response, &user(vec!["search.read"]));

        assert!(response.health.is_empty());
    }

    fn user(permissions: Vec<&str>) -> crate::api::auth::AuthUser {
        crate::api::auth::AuthUser {
            id: Uuid::new_v4(),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: permissions.into_iter().map(str::to_string).collect(),
        }
    }
}
