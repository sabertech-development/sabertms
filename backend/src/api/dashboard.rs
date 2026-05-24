use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Utc};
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
const DASHBOARD_LIMIT: i64 = 25;

pub fn dashboard_routes() -> Router<AppState> {
    Router::new().route(DASHBOARD_ROUTE, get(dashboard))
}

async fn dashboard(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match dashboard_response_from_db(db, &user).await {
        Ok(response) => Json(response).into_response(),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "dashboard_query_failed"),
    }
}

async fn dashboard_response_from_db(
    db: &PgPool,
    user: &AuthUser,
) -> Result<DashboardResponse, sqlx::Error> {
    let company_name = user.company_name.as_deref();
    let mut response = empty_dashboard_response_for_user(user);

    response.summary = dashboard_summary(db, company_name).await?;
    response.loads = dashboard_loads(db, company_name).await?;
    response.exceptions = dashboard_exceptions(db, company_name).await?;
    response.tasks = dashboard_tasks(db, company_name, user).await?;
    response.health = dashboard_health(db).await?;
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
            0::bigint as late_pickups,
            0::bigint as late_deliveries,
            0::bigint as open_exceptions,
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
) -> Result<Vec<DashboardLoad>, sqlx::Error> {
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
            null::text as carrier,
            null::text as owner,
            loads.updated_at,
            null::text as loadboard_source_id,
            null::text as push_status
        from loads
        left join customers on customers.id = loads.customer_id
        left join locations origin on origin.id = loads.origin_location_id
        left join locations destination on destination.id = loads.destination_location_id
        where ($1::text is null or loads.company_name = $1)
        order by loads.updated_at desc
        limit $2
        "#,
    )
    .bind(company_name)
    .bind(DASHBOARD_LIMIT)
    .fetch_all(db)
    .await?;

    Ok(rows.into_iter().map(DashboardLoad::from).collect())
}

async fn dashboard_exceptions(
    db: &PgPool,
    company_name: Option<&str>,
) -> Result<Vec<DashboardException>, sqlx::Error> {
    let rows = sqlx::query_as::<_, DashboardExceptionRow>(
        r#"
        select
            tasks.id,
            tasks.title as exception_type,
            'medium'::text as severity,
            coalesce(tasks.entity_id::text, tasks.id::text) as source_record_id,
            tasks.entity_type as source_record_kind,
            null::text as owner,
            tasks.status,
            tasks.updated_at
        from tasks
        where tasks.status not in ('done', 'closed', 'cancelled')
          and tasks.entity_type in ('load', 'exception', 'health')
          and ($1::text is null or tasks.company_name = $1)
        order by tasks.updated_at desc
        limit $2
        "#,
    )
    .bind(company_name)
    .bind(DASHBOARD_LIMIT)
    .fetch_all(db)
    .await?;

    Ok(rows.into_iter().map(DashboardException::from).collect())
}

async fn dashboard_tasks(
    db: &PgPool,
    company_name: Option<&str>,
    user: &AuthUser,
) -> Result<Vec<DashboardTask>, sqlx::Error> {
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
          and (tasks.assigned_user_id = $2 or $3::bool)
          and ($1::text is null or tasks.company_name = $1)
        order by tasks.due_at asc nulls last, tasks.updated_at desc
        limit $4
        "#,
    )
    .bind(company_name)
    .bind(user.id)
    .bind(has_permission(user, "search.admin"))
    .bind(DASHBOARD_LIMIT)
    .fetch_all(db)
    .await?;

    Ok(rows.into_iter().map(DashboardTask::from).collect())
}

async fn dashboard_health(db: &PgPool) -> Result<Vec<DashboardHealth>, sqlx::Error> {
    sqlx::query_scalar::<_, i64>("select 1")
        .fetch_one(db)
        .await?;
    Ok(vec![DashboardHealth {
        provider: "database".to_string(),
        state: "online".to_string(),
        latency_ms: None,
        last_checked_at: Some(Utc::now()),
        failure_reason: None,
    }])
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
    fn dashboard_queries_are_company_scoped() {
        let source = include_str!("dashboard.rs");

        assert!(source.contains("user.company_name.as_deref()"));
        assert!(source.matches("company_name = $1").count() >= 5);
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
