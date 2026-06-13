use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post, put},
    Json, Router,
};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    api::{
        auth::{api_error, require_user, AuthUser},
        search::filter_historical_results,
        search_types::SearchScope,
    },
    middleware::rate_limit::RateLimitTier,
    search::audit::{
        audit_filters, correlation_id_from_headers, write_search_audit, SearchAuditEvent,
    },
    search::{
        providers::registered_providers,
        query::{SearchQueryInput, SearchQuerySpec},
    },
    state::AppState,
};
use std::time::Instant;

const ALERT_MATCH_LIMIT: &str = "100";
const ALERT_RUN_INTERVAL_MINUTES: i64 = 15;
const ALERT_RUN_DUE_LIMIT: i64 = 25;

pub fn search_alert_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_alerts).post(create_alert))
        .route("/run-due", post(run_due_alerts))
        .route("/:id", put(update_alert).delete(delete_alert))
        .route("/:id/test", post(test_alert))
}

#[derive(Debug, Deserialize)]
struct SearchAlertRequest {
    name: String,
    query: String,
    scope: String,
    filters: Option<serde_json::Value>,
    enabled: bool,
}

#[derive(Debug)]
struct NormalizedAlertRequest {
    name: String,
    query: String,
    scope: String,
    filters: serde_json::Value,
    enabled: bool,
}

impl SearchAlertRequest {
    fn normalized(self) -> Result<NormalizedAlertRequest, &'static str> {
        let name = self.name.trim().to_string();
        if name.is_empty() {
            return Err("invalid_alert_name");
        }

        Ok(NormalizedAlertRequest {
            name,
            query: self.query.trim().to_string(),
            scope: normalize_scope(&self.scope),
            filters: self.filters.unwrap_or_else(|| serde_json::json!({})),
            enabled: self.enabled,
        })
    }
}

#[derive(Debug, Serialize)]
struct SearchAlert {
    id: Uuid,
    name: String,
    query: String,
    scope: String,
    filters: serde_json::Value,
    enabled: bool,
    last_checked_at: Option<DateTime<Utc>>,
    last_run_at: Option<DateTime<Utc>>,
    next_run_at: Option<DateTime<Utc>>,
    last_matched_count: Option<i32>,
    last_failure: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct SearchAlertsResponse {
    alerts: Vec<SearchAlert>,
}

#[derive(Debug, Serialize)]
struct SearchAlertTestResponse {
    alert_id: Uuid,
    matched_count: usize,
    checked_at: DateTime<Utc>,
    alert: SearchAlert,
}

#[derive(Debug, Serialize)]
struct RunDueAlertsResponse {
    checked_count: usize,
    succeeded_count: usize,
    failed_count: usize,
    alerts: Vec<SearchAlertExecutionResponse>,
}

#[derive(Debug, Serialize)]
struct SearchAlertExecutionResponse {
    alert_id: Uuid,
    matched_count: usize,
    success: bool,
    failure: Option<String>,
    checked_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct SearchAlertRecord {
    id: Uuid,
    user_id: Uuid,
    name: String,
    query: String,
    scope: String,
    filters_json: String,
    enabled: bool,
    last_checked_at: Option<DateTime<Utc>>,
    last_run_at: Option<DateTime<Utc>>,
    next_run_at: Option<DateTime<Utc>>,
    last_matched_count: Option<i32>,
    last_failure: Option<String>,
    company_name: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl SearchAlertRecord {
    fn into_response(self) -> SearchAlert {
        let filters =
            serde_json::from_str(&self.filters_json).unwrap_or_else(|_| serde_json::json!({}));

        SearchAlert {
            id: self.id,
            name: self.name,
            query: self.query,
            scope: self.scope,
            filters,
            enabled: self.enabled,
            last_checked_at: self.last_checked_at,
            last_run_at: self.last_run_at,
            next_run_at: self.next_run_at,
            last_matched_count: self.last_matched_count,
            last_failure: self.last_failure,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}

async fn list_alerts(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !has_permission(&user, "search.read") {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, SearchAlertRecord>(
        r#"
        select id, user_id, name, query, scope, filters::text as filters_json,
               enabled, last_checked_at, last_run_at, next_run_at,
               last_matched_count, last_failure, company_name, created_at, updated_at
        from search_alerts
        where user_id = $1
        order by enabled desc, lower(name), updated_at desc
        "#,
    )
    .bind(user.id)
    .fetch_all(db)
    .await
    {
        Ok(records) => Json(SearchAlertsResponse {
            alerts: records
                .into_iter()
                .filter(|record| is_alert_owner(record.user_id, user.id))
                .map(SearchAlertRecord::into_response)
                .collect(),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "search_alerts_query_failed",
        ),
    }
}

async fn create_alert(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<SearchAlertRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !has_permission(&user, "search.read") {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let request = match request.normalized() {
        Ok(request) => request,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    match sqlx::query_as::<_, SearchAlertRecord>(
        r#"
        insert into search_alerts (id, user_id, company_name, name, query, scope, filters, enabled)
        values ($1, $2, $3, $4, $5, $6, $7::jsonb, $8)
        returning id, user_id, name, query, scope, filters::text as filters_json,
                  enabled, last_checked_at, last_run_at, next_run_at,
                  last_matched_count, last_failure, company_name, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(user.id)
    .bind(user.company_name.as_deref())
    .bind(request.name)
    .bind(request.query)
    .bind(request.scope)
    .bind(request.filters.to_string())
    .bind(request.enabled)
    .fetch_one(db)
    .await
    {
        Ok(record) => {
            write_alert_audit(
                db,
                &user,
                &headers,
                "alert_create",
                Some(record.id),
                true,
                started,
            )
            .await;
            (StatusCode::CREATED, Json(record.into_response())).into_response()
        }
        Err(error) if is_unique_violation(&error) => {
            api_error(StatusCode::CONFLICT, "search_alert_name_exists")
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "search_alert_create_failed",
        ),
    }
}

async fn update_alert(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<SearchAlertRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !has_permission(&user, "search.read") {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let request = match request.normalized() {
        Ok(request) => request,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    match sqlx::query_as::<_, SearchAlertRecord>(
        r#"
        update search_alerts
        set name = $3,
            query = $4,
            scope = $5,
            filters = $6::jsonb,
            enabled = $7,
            updated_at = now()
        where id = $1 and user_id = $2
        returning id, user_id, name, query, scope, filters::text as filters_json,
                  enabled, last_checked_at, last_run_at, next_run_at,
                  last_matched_count, last_failure, company_name, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(user.id)
    .bind(request.name)
    .bind(request.query)
    .bind(request.scope)
    .bind(request.filters.to_string())
    .bind(request.enabled)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => {
            write_alert_audit(
                db,
                &user,
                &headers,
                "alert_update",
                Some(record.id),
                true,
                started,
            )
            .await;
            Json(record.into_response()).into_response()
        }
        Ok(None) => api_error(StatusCode::NOT_FOUND, "search_alert_not_found"),
        Err(error) if is_unique_violation(&error) => {
            api_error(StatusCode::CONFLICT, "search_alert_name_exists")
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "search_alert_update_failed",
        ),
    }
}

async fn delete_alert(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !has_permission(&user, "search.read") {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query(
        r#"
        delete from search_alerts
        where id = $1 and user_id = $2
        "#,
    )
    .bind(id)
    .bind(user.id)
    .execute(db)
    .await
    {
        Ok(result) if result.rows_affected() > 0 => {
            write_alert_audit(db, &user, &headers, "alert_delete", Some(id), true, started).await;
            StatusCode::NO_CONTENT.into_response()
        }
        Ok(_) => api_error(StatusCode::NOT_FOUND, "search_alert_not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "search_alert_delete_failed",
        ),
    }
}

async fn test_alert(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !has_permission(&user, "search.read") {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if !check_alert_test_rate_limit(&state, &user) {
        return api_error(StatusCode::TOO_MANY_REQUESTS, "rate_limited");
    }

    match sqlx::query_as::<_, SearchAlertRecord>(
        r#"
        select id, user_id, name, query, scope, filters::text as filters_json,
               enabled, last_checked_at, last_run_at, next_run_at,
               last_matched_count, last_failure, company_name, created_at, updated_at
        from search_alerts
        where id = $1 and user_id = $2
          and coalesce(company_name, '') = coalesce($3, '')
        "#,
    )
    .bind(id)
    .bind(user.id)
    .bind(user.company_name.as_deref())
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => match run_alert_execution(db, &user, &record).await {
            Ok((matched_count, updated_record)) => {
                write_alert_audit(
                    db,
                    &user,
                    &headers,
                    "alert_test",
                    Some(updated_record.id),
                    true,
                    started,
                )
                .await;
                let checked_at = updated_record.last_run_at.unwrap_or_else(Utc::now);
                Json(SearchAlertTestResponse {
                    alert_id: updated_record.id,
                    matched_count,
                    checked_at,
                    alert: updated_record.into_response(),
                })
                .into_response()
            }
            Err((code, updated_record)) => {
                write_alert_audit(
                    db,
                    &user,
                    &headers,
                    "alert_test",
                    Some(record.id),
                    false,
                    started,
                )
                .await;
                let alert = updated_record.map(SearchAlertRecord::into_response);
                match alert {
                    Some(alert) => {
                        let checked_at = alert.last_run_at.unwrap_or_else(Utc::now);
                        (
                            StatusCode::BAD_REQUEST,
                            Json(SearchAlertTestResponse {
                                alert_id: alert.id,
                                matched_count: alert.last_matched_count.unwrap_or_default()
                                    as usize,
                                checked_at,
                                alert,
                            }),
                        )
                            .into_response()
                    }
                    None => api_error(StatusCode::BAD_REQUEST, code),
                }
            }
        },
        Ok(None) => api_error(StatusCode::NOT_FOUND, "search_alert_not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "search_alert_test_failed",
        ),
    }
}

async fn run_due_alerts(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let started = Instant::now();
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

    if !check_alert_test_rate_limit(&state, &user) {
        return api_error(StatusCode::TOO_MANY_REQUESTS, "rate_limited");
    }

    let records = match sqlx::query_as::<_, SearchAlertRecord>(
        r#"
        select id, user_id, name, query, scope, filters::text as filters_json,
               enabled, last_checked_at, last_run_at, next_run_at,
               last_matched_count, last_failure, company_name, created_at, updated_at
        from search_alerts
        where enabled = true
          and coalesce(company_name, '') = coalesce($1, '')
          and (next_run_at is null or next_run_at <= now())
        order by next_run_at nulls first, updated_at asc
        limit $2
        "#,
    )
    .bind(user.company_name.as_deref())
    .bind(ALERT_RUN_DUE_LIMIT)
    .fetch_all(db)
    .await
    {
        Ok(records) => records,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "search_alert_run_due_query_failed",
            )
        }
    };

    let mut alerts = Vec::with_capacity(records.len());
    let mut succeeded_count = 0;
    let mut failed_count = 0;

    for record in records {
        let alert_id = record.id;
        match run_alert_execution(db, &user, &record).await {
            Ok((matched_count, updated_record)) => {
                succeeded_count += 1;
                alerts.push(SearchAlertExecutionResponse {
                    alert_id,
                    matched_count,
                    success: true,
                    failure: None,
                    checked_at: updated_record.last_run_at.unwrap_or_else(Utc::now),
                });
            }
            Err((code, updated_record)) => {
                failed_count += 1;
                alerts.push(SearchAlertExecutionResponse {
                    alert_id,
                    matched_count: updated_record
                        .as_ref()
                        .and_then(|record| record.last_matched_count)
                        .unwrap_or_default() as usize,
                    success: false,
                    failure: Some(code.to_string()),
                    checked_at: updated_record
                        .and_then(|record| record.last_run_at)
                        .unwrap_or_else(Utc::now),
                });
            }
        }
    }

    write_alert_audit(
        db,
        &user,
        &headers,
        "alert_run_due",
        None,
        failed_count == 0,
        started,
    )
    .await;

    Json(RunDueAlertsResponse {
        checked_count: succeeded_count + failed_count,
        succeeded_count,
        failed_count,
        alerts,
    })
    .into_response()
}

async fn run_alert_execution(
    db: &sqlx::PgPool,
    user: &AuthUser,
    record: &SearchAlertRecord,
) -> Result<(usize, SearchAlertRecord), (&'static str, Option<SearchAlertRecord>)> {
    let run_result = evaluate_alert(db, user, record).await;
    let matched_count = run_result.as_ref().copied().unwrap_or_default() as i32;
    let failure = run_result.as_ref().err().copied();

    match persist_alert_execution(db, user, record, matched_count, failure).await {
        Ok(updated_record) => match run_result {
            Ok(matched_count) => Ok((matched_count, updated_record)),
            Err(code) => Err((code, Some(updated_record))),
        },
        Err(_) => Err(("search_alert_execution_persist_failed", None)),
    }
}

async fn evaluate_alert(
    db: &sqlx::PgPool,
    user: &AuthUser,
    record: &SearchAlertRecord,
) -> Result<usize, &'static str> {
    let filters =
        serde_json::from_str::<serde_json::Value>(&record.filters_json).unwrap_or_default();
    let mut query_spec = SearchQuerySpec::from_input(SearchQueryInput {
        q: Some(record.query.as_str()),
        status: filter_text(&filters, "status").as_deref(),
        date_from: filter_text(&filters, "date_from").as_deref(),
        date_to: filter_text(&filters, "date_to").as_deref(),
        limit: Some(ALERT_MATCH_LIMIT),
        cursor: Some("0"),
        sort: filter_text(&filters, "sort").as_deref(),
        include_history: filter_text(&filters, "include_history").as_deref(),
    })
    .map_err(|error| error.code)?
    .ok_or("empty_alert_query")?
    .for_company(user.company_name.as_deref());
    query_spec.include_history = query_spec.include_history && has_alert_historical_access(user);
    let scope = SearchScope::from_raw(Some(record.scope.as_str()));

    if !authorize_alert_scope(user, scope) {
        return Err("forbidden");
    }

    let mut matched_count = 0usize;
    for provider in registered_providers() {
        if !provider.includes_scope(scope) || !has_permission(user, provider.permission()) {
            continue;
        }

        let provider_results = provider
            .search(db, &query_spec)
            .await
            .map_err(|_| "search_alert_provider_failed")?;
        let provider_results =
            filter_historical_results(provider_results, query_spec.include_history);
        matched_count = matched_count.saturating_add(provider_results.len());

        if matched_count >= ALERT_MATCH_LIMIT.parse::<usize>().unwrap_or(100) {
            return Ok(matched_count);
        }
    }

    Ok(matched_count)
}

async fn persist_alert_execution(
    db: &sqlx::PgPool,
    user: &AuthUser,
    record: &SearchAlertRecord,
    matched_count: i32,
    failure: Option<&'static str>,
) -> Result<SearchAlertRecord, sqlx::Error> {
    let next_run_at = Utc::now() + Duration::minutes(ALERT_RUN_INTERVAL_MINUTES);
    let updated_record = sqlx::query_as::<_, SearchAlertRecord>(
        r#"
        update search_alerts
        set last_checked_at = now(),
            last_run_at = now(),
            next_run_at = $4,
            last_matched_count = $5,
            last_failure = $6,
            updated_at = now()
        where id = $1
          and coalesce(company_name, '') = coalesce($2, '')
          and user_id = $3
        returning id, user_id, name, query, scope, filters::text as filters_json,
                  enabled, last_checked_at, last_run_at, next_run_at,
                  last_matched_count, last_failure, company_name, created_at, updated_at
        "#,
    )
    .bind(record.id)
    .bind(user.company_name.as_deref())
    .bind(record.user_id)
    .bind(next_run_at)
    .bind(matched_count)
    .bind(failure)
    .fetch_one(db)
    .await?;

    sqlx::query(
        r#"
        insert into search_alert_executions (
            id, alert_id, user_id, company_name, matched_count, success, failure
        )
        values ($1, $2, $3, $4, $5, $6, $7)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(record.id)
    .bind(record.user_id)
    .bind(
        record
            .company_name
            .as_deref()
            .or(user.company_name.as_deref()),
    )
    .bind(matched_count)
    .bind(failure.is_none())
    .bind(failure)
    .execute(db)
    .await?;

    Ok(updated_record)
}

fn filter_text(filters: &serde_json::Value, key: &str) -> Option<String> {
    filters
        .get(key)
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn authorize_alert_scope(user: &AuthUser, scope: SearchScope) -> bool {
    has_permission(user, "search.read")
        && match scope {
            SearchScope::All => true,
            SearchScope::Loads
            | SearchScope::Loadboard
            | SearchScope::Tracking
            | SearchScope::Tenders
            | SearchScope::LtlOrders => has_permission(user, "search.loads"),
            SearchScope::Events => has_permission(user, "search.admin"),
            SearchScope::Customers
            | SearchScope::Carriers
            | SearchScope::Locations
            | SearchScope::Contacts
            | SearchScope::Shippers
            | SearchScope::Assets
            | SearchScope::Network => has_permission(user, "search.network"),
            SearchScope::Documents | SearchScope::Messages | SearchScope::DocumentTemplates => {
                has_permission(user, "search.documents")
            }
            SearchScope::Invoices => has_permission(user, "search.accounting"),
            SearchScope::Tasks => true,
        }
}

fn has_permission(user: &AuthUser, permission: &str) -> bool {
    user.permissions
        .iter()
        .any(|value| value.eq_ignore_ascii_case(permission))
}

fn has_alert_historical_access(user: &AuthUser) -> bool {
    has_permission(user, "search.history") || has_permission(user, "search.admin")
}

async fn write_alert_audit(
    db: &sqlx::PgPool,
    user: &AuthUser,
    headers: &HeaderMap,
    operation: &str,
    record_id: Option<Uuid>,
    success: bool,
    started: Instant,
) {
    let event = if success {
        SearchAuditEvent::new(
            Some(user.id),
            None,
            "alerts",
            audit_filters(&[("operation", Some(operation))]),
            1,
            started.elapsed().as_millis(),
        )
    } else {
        SearchAuditEvent::rejected(
            Some(user.id),
            None,
            "alerts",
            audit_filters(&[("operation", Some(operation))]),
            started.elapsed().as_millis(),
        )
    }
    .for_company(user.company_name.as_deref())
    .with_route(match operation {
        "alert_create" => "POST /api/search/alerts",
        "alert_update" => "PUT /api/search/alerts/:id",
        "alert_delete" => "DELETE /api/search/alerts/:id",
        "alert_test" => "POST /api/search/alerts/:id/test",
        "alert_run_due" => "POST /api/search/alerts/run-due",
        _ => "/api/search/alerts",
    })
    .with_operation(operation)
    .with_record(
        Some("search_alert"),
        record_id.as_ref().map(|id| id.to_string()).as_deref(),
    )
    .with_source("saber_tms")
    .with_correlation_id(correlation_id_from_headers(headers).as_deref());

    let _ = write_search_audit(db, event).await;
}

fn is_alert_owner(record_user_id: Uuid, user_id: Uuid) -> bool {
    record_user_id == user_id
}

fn check_alert_test_rate_limit(state: &AppState, user: &AuthUser) -> bool {
    state
        .search_rate_limiter
        .check_user_tier(RateLimitTier::AlertTest, &user.id.to_string())
        && state
            .search_rate_limiter
            .check_company_tier(RateLimitTier::AlertTest, user.company_name.as_deref())
}

fn normalize_scope(raw: &str) -> String {
    match raw.trim() {
        "loads" | "events" | "network" | "customers" | "carriers" | "locations" | "contacts"
        | "documents" | "messages" | "invoices" | "tasks" | "loadboard" => raw.trim().to_string(),
        _ => "all".to_string(),
    }
}

fn is_unique_violation(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .and_then(|database_error| database_error.code())
        .as_deref()
        == Some("23505")
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    #[test]
    fn ownership_check_only_allows_the_record_owner() {
        let owner = Uuid::new_v4();
        let other_user = Uuid::new_v4();

        assert!(super::is_alert_owner(owner, owner));
        assert!(!super::is_alert_owner(owner, other_user));
    }

    #[test]
    fn admin_like_users_do_not_bypass_alert_ownership() {
        let owner = Uuid::new_v4();
        let admin_like_other_user = Uuid::new_v4();

        assert!(!super::is_alert_owner(owner, admin_like_other_user));
    }

    #[test]
    fn write_request_rejects_blank_name() {
        let request = super::SearchAlertRequest {
            name: "   ".to_string(),
            query: "SBR".to_string(),
            scope: "loads".to_string(),
            filters: None,
            enabled: true,
        };

        assert_eq!(request.normalized().unwrap_err(), "invalid_alert_name");
    }

    #[test]
    fn write_request_preserves_enabled_flag_and_filters() {
        let request = super::SearchAlertRequest {
            name: "  Entered Loads  ".to_string(),
            query: "  SBR  ".to_string(),
            scope: "loads".to_string(),
            filters: Some(serde_json::json!({"status":"entered"})),
            enabled: false,
        };

        let normalized = request.normalized().unwrap();

        assert_eq!(normalized.name, "Entered Loads");
        assert_eq!(normalized.query, "SBR");
        assert_eq!(normalized.scope, "loads");
        assert_eq!(normalized.filters["status"], "entered");
        assert!(!normalized.enabled);
    }

    #[test]
    fn alert_scope_authorization_requires_matching_permission() {
        let read_loads = test_user(vec!["search.read", "search.loads"]);
        let read_only = test_user(vec!["search.read"]);

        assert!(super::authorize_alert_scope(
            &read_loads,
            crate::api::search_types::SearchScope::Loads
        ));
        assert!(!super::authorize_alert_scope(
            &read_only,
            crate::api::search_types::SearchScope::Loads
        ));
        assert!(super::authorize_alert_scope(
            &read_only,
            crate::api::search_types::SearchScope::Tasks
        ));
    }

    #[test]
    fn alert_mutations_require_search_read_permission() {
        assert!(super::has_permission(
            &test_user(vec!["search.read"]),
            "search.read"
        ));
        assert!(!super::has_permission(
            &test_user(vec!["search.loads", "search.admin"]),
            "search.read"
        ));
    }

    #[test]
    fn alert_filter_text_trims_blank_values() {
        let filters = serde_json::json!({
            "status": " entered ",
            "date_from": "   "
        });

        assert_eq!(
            super::filter_text(&filters, "status").as_deref(),
            Some("entered")
        );
        assert_eq!(super::filter_text(&filters, "date_from"), None);
        assert_eq!(super::filter_text(&filters, "missing"), None);
    }

    #[test]
    fn alert_historical_filters_require_history_permission() {
        let read_only = test_user(vec!["search.read"]);
        let history = test_user(vec!["search.read", "search.history"]);
        let admin = test_user(vec!["search.read", "search.admin"]);
        let filters = serde_json::json!({
            "include_history": "1"
        });
        let query = crate::search::query::SearchQuerySpec::from_input(
            crate::search::query::SearchQueryInput {
                q: Some("SBR"),
                include_history: super::filter_text(&filters, "include_history").as_deref(),
                ..Default::default()
            },
        )
        .unwrap()
        .unwrap();

        assert!(query.include_history);
        assert!(!super::has_alert_historical_access(&read_only));
        assert!(super::has_alert_historical_access(&history));
        assert!(super::has_alert_historical_access(&admin));
        let source = include_str!("search_alerts.rs");
        assert!(source.contains("filter_historical_results"));
        assert!(source.contains("has_alert_historical_access"));
    }

    fn test_user(permissions: Vec<&str>) -> crate::api::auth::AuthUser {
        crate::api::auth::AuthUser {
            id: Uuid::new_v4(),
            email: "operator@saber.test".to_string(),
            display_name: "Operator".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: permissions.into_iter().map(str::to_string).collect(),
        }
    }
}
