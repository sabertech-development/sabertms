use std::time::Instant;

use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    api::{
        auth::{api_error, api_error_with_correlation, require_user, AuthUser},
        permissions::{
            has_permission, ADMIN_AUDIT_EXPORT, ADMIN_AUDIT_READ, ADMIN_AUDIT_RESTRICTED,
        },
    },
    domain::audit::{
        admin_audit_export_csv, bounded_admin_audit_limit, redact_admin_audit_event,
        validate_admin_audit_query, AdminAuditEvent, AdminAuditQuery,
    },
    search::audit::{correlation_id_from_headers, write_search_audit, SearchAuditEvent},
    state::AppState,
};

const ADMIN_CSRF_HEADER: &str = "x-sabertms-csrf";
const ADMIN_CSRF_TOKEN: &str = "admin.v1";
const IDEMPOTENCY_HEADER: &str = "idempotency-key";

pub fn admin_audit_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_admin_audit_events))
        .route("/export", axum::routing::post(export_admin_audit_events))
        .route(
            "/subjects/:subject_type/:subject_id",
            get(list_admin_audit_subject_timeline),
        )
        .route("/:audit_id", get(get_admin_audit_event))
}

#[derive(Clone, Debug, Default, Deserialize)]
struct AdminAuditQueryParams {
    module: Option<String>,
    actor: Option<String>,
    route: Option<String>,
    operation: Option<String>,
    subject_type: Option<String>,
    subject_id: Option<String>,
    date_from: Option<String>,
    date_to: Option<String>,
    limit: Option<i64>,
}

#[derive(Debug, FromRow)]
struct AdminAuditRow {
    id: Uuid,
    user_id: Option<Uuid>,
    actor_email: Option<String>,
    company_name: Option<String>,
    route: String,
    operation: String,
    result_type: Option<String>,
    record_id: Option<String>,
    source: String,
    success: bool,
    correlation_id: Option<String>,
    query: String,
    scope: String,
    filters: Value,
    result_count: i32,
    duration_ms: i32,
    created_at: DateTime<Utc>,
}

async fn list_admin_audit_events(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<AdminAuditQueryParams>,
) -> Response {
    let started = Instant::now();
    let user = match audit_user(&state, &headers, ADMIN_AUDIT_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let query = audit_query(params);
    let errors = validate_admin_audit_query(&query, false);
    if !errors.is_empty() {
        return audit_validation_error(&headers, errors);
    }
    let Some(db) = &state.db else {
        return audit_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let rows = match fetch_audit_rows(
        db,
        &company,
        &query,
        bounded_admin_audit_limit(query.limit, false),
    )
    .await
    {
        Ok(rows) => rows,
        Err(_) => {
            return audit_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "admin_audit_query_failed",
            )
        }
    };
    let can_view_restricted = has_permission(&user, ADMIN_AUDIT_RESTRICTED);
    let events = rows
        .iter()
        .map(|row| audit_row_json(row, can_view_restricted))
        .collect::<Vec<_>>();
    let _ = audit_admin_audit(
        db,
        &headers,
        &user,
        &company,
        "GET /api/admin/audit",
        "admin_audit_read",
        None,
        query_json(&query),
        events.len(),
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({
        "events": events,
        "count": events.len(),
        "permissions": {
            "can_export": has_permission(&user, ADMIN_AUDIT_EXPORT),
            "can_view_restricted": can_view_restricted
        },
        "ordering": "immutable event ordering"
    }))
    .into_response()
}

async fn get_admin_audit_event(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(audit_id): Path<Uuid>,
) -> Response {
    let user = match audit_user(&state, &headers, ADMIN_AUDIT_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return audit_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let row = match fetch_audit_row(db, &company, audit_id).await {
        Ok(Some(row)) => row,
        Ok(None) => return audit_error(&headers, StatusCode::NOT_FOUND, "admin_audit_not_found"),
        Err(_) => {
            return audit_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "admin_audit_query_failed",
            )
        }
    };
    let can_view_restricted = has_permission(&user, ADMIN_AUDIT_RESTRICTED);
    Json(json!({"event": audit_row_json(&row, can_view_restricted)})).into_response()
}

async fn export_admin_audit_events(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<AdminAuditQueryParams>,
) -> Response {
    let started = Instant::now();
    let user = match audit_mutation_user(&state, &headers, ADMIN_AUDIT_EXPORT).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let query = audit_query(params);
    let errors = validate_admin_audit_query(&query, true);
    if !errors.is_empty() {
        return audit_validation_error(&headers, errors);
    }
    let Some(db) = &state.db else {
        return audit_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let rows = match fetch_audit_rows(
        db,
        &company,
        &query,
        bounded_admin_audit_limit(query.limit, true),
    )
    .await
    {
        Ok(rows) => rows,
        Err(_) => {
            return audit_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "admin_audit_query_failed",
            )
        }
    };
    let can_view_restricted = has_permission(&user, ADMIN_AUDIT_RESTRICTED);
    let events = rows
        .iter()
        .map(|row| audit_row_json(row, can_view_restricted))
        .collect::<Vec<_>>();
    let _ = audit_admin_audit(
        db,
        &headers,
        &user,
        &company,
        "POST /api/admin/audit/export",
        "admin_audit_exported",
        None,
        query_json(&query),
        events.len(),
        started.elapsed().as_millis(),
    )
    .await;
    let mut response = admin_audit_export_csv(&events).into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    response
}

async fn list_admin_audit_subject_timeline(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((subject_type, subject_id)): Path<(String, String)>,
    Query(params): Query<AdminAuditQueryParams>,
) -> Response {
    let user = match audit_user(&state, &headers, ADMIN_AUDIT_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let query = audit_query(AdminAuditQueryParams {
        subject_type: Some(subject_type.clone()),
        subject_id: Some(subject_id.clone()),
        ..params
    });
    let errors = validate_admin_audit_query(&query, false);
    if !errors.is_empty() {
        return audit_validation_error(&headers, errors);
    }
    let Some(db) = &state.db else {
        return audit_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let rows = match fetch_audit_rows(
        db,
        &company,
        &query,
        bounded_admin_audit_limit(query.limit, false),
    )
    .await
    {
        Ok(rows) => rows,
        Err(_) => {
            return audit_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "admin_audit_query_failed",
            )
        }
    };
    let can_view_restricted = has_permission(&user, ADMIN_AUDIT_RESTRICTED);
    Json(json!({
        "subject_type": subject_type,
        "subject_id": subject_id,
        "timeline": rows.iter().map(|row| audit_row_json(row, can_view_restricted)).collect::<Vec<_>>(),
        "ordering": "immutable event ordering"
    }))
    .into_response()
}

async fn audit_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
) -> Result<AuthUser, Response> {
    let user = require_user(state, headers).await?;
    if !has_permission(&user, permission) {
        return Err(audit_error(headers, StatusCode::FORBIDDEN, "forbidden"));
    }
    Ok(user)
}

async fn audit_mutation_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
) -> Result<AuthUser, Response> {
    let user = audit_user(state, headers, permission).await?;
    match headers
        .get(ADMIN_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
    {
        Some(ADMIN_CSRF_TOKEN) => {}
        _ => {
            return Err(audit_error(
                headers,
                StatusCode::FORBIDDEN,
                "admin_csrf_required",
            ))
        }
    }
    if idempotency_key(headers).is_none() {
        return Err(audit_error(
            headers,
            StatusCode::BAD_REQUEST,
            "admin_idempotency_required",
        ));
    }
    Ok(user)
}

fn company_scope(user: &AuthUser) -> Result<String, Response> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "missing_company_scope"))
}

async fn fetch_audit_rows(
    db: &sqlx::PgPool,
    company: &str,
    query: &AdminAuditQuery,
    limit: i64,
) -> Result<Vec<AdminAuditRow>, sqlx::Error> {
    sqlx::query_as::<_, AdminAuditRow>(
        r#"
        select a.id, a.user_id, u.email as actor_email, a.company_name, a.route,
               a.operation, a.result_type, a.record_id, a.source, a.success,
               a.correlation_id, a.query, a.scope, a.filters, a.result_count,
               a.duration_ms, a.created_at
        from search_audit_log a
        left join users u on u.id=a.user_id
        where a.company_name=$1
          and ($2::text is null or a.scope=$2 or a.source=$2)
          and ($3::text is null or u.email ilike '%' || $3 || '%')
          and ($4::text is null or a.route ilike '%' || $4 || '%')
          and ($5::text is null or a.operation=$5)
          and ($6::text is null or a.result_type=$6)
          and ($7::text is null or a.record_id=$7)
          and ($8::timestamptz is null or a.created_at >= $8)
          and ($9::timestamptz is null or a.created_at <= $9)
        order by a.created_at desc, a.id desc
        limit $10
        "#,
    )
    .bind(company)
    .bind(query.module.as_deref())
    .bind(query.actor.as_deref())
    .bind(query.route.as_deref())
    .bind(query.operation.as_deref())
    .bind(query.subject_type.as_deref())
    .bind(query.subject_id.as_deref())
    .bind(query.date_from.as_deref())
    .bind(query.date_to.as_deref())
    .bind(limit)
    .fetch_all(db)
    .await
}

async fn fetch_audit_row(
    db: &sqlx::PgPool,
    company: &str,
    audit_id: Uuid,
) -> Result<Option<AdminAuditRow>, sqlx::Error> {
    sqlx::query_as::<_, AdminAuditRow>(
        r#"
        select a.id, a.user_id, u.email as actor_email, a.company_name, a.route,
               a.operation, a.result_type, a.record_id, a.source, a.success,
               a.correlation_id, a.query, a.scope, a.filters, a.result_count,
               a.duration_ms, a.created_at
        from search_audit_log a
        left join users u on u.id=a.user_id
        where a.company_name=$1 and a.id=$2
        limit 1
        "#,
    )
    .bind(company)
    .bind(audit_id)
    .fetch_optional(db)
    .await
}

async fn audit_admin_audit(
    db: &sqlx::PgPool,
    headers: &HeaderMap,
    user: &AuthUser,
    company: &str,
    route: &str,
    operation: &str,
    record_id: Option<Uuid>,
    filters: Value,
    result_count: usize,
    duration_ms: u128,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        SearchAuditEvent::new(
            Some(user.id),
            None,
            "admin_audit",
            filters,
            result_count,
            duration_ms,
        )
        .for_company(Some(company))
        .with_route(route)
        .with_operation(operation)
        .with_record(
            Some("admin_audit"),
            record_id.map(|id| id.to_string()).as_deref(),
        )
        .with_correlation_id(correlation_id_from_headers(headers).as_deref()),
    )
    .await
}

fn audit_row_json(row: &AdminAuditRow, can_view_restricted: bool) -> Value {
    let restricted = row_contains_restricted(row);
    let redacted = redact_admin_audit_event(
        &AdminAuditEvent {
            route: row.route.clone(),
            operation: row.operation.clone(),
            subject_type: row.result_type.clone(),
            subject_id: row.record_id.clone(),
            query: row.query.clone(),
            filters: row.filters.clone(),
            restricted,
        },
        can_view_restricted,
    );
    json!({
        "id": row.id,
        "actor_user_id": row.user_id,
        "actor": row.actor_email.clone().unwrap_or_else(|| "System".to_string()),
        "company_name": row.company_name,
        "route": redacted["route"],
        "operation": redacted["operation"],
        "subject_type": redacted["subject_type"],
        "subject_id": redacted["subject_id"],
        "source": row.source,
        "success": row.success,
        "correlation_id": row.correlation_id,
        "query": redacted["query"],
        "scope": row.scope,
        "filters": redacted["filters"],
        "result_count": row.result_count,
        "duration_ms": row.duration_ms,
        "redaction_state": redacted["redaction_state"],
        "created_at": row.created_at
    })
}

fn row_contains_restricted(row: &AdminAuditRow) -> bool {
    let joined = format!(
        "{} {} {} {}",
        row.route, row.operation, row.query, row.filters
    )
    .to_ascii_lowercase();
    [
        "password",
        "credential",
        "secret",
        "token",
        "cookie",
        "database_url",
        "private_note",
        "provider_payload",
        "impersonation",
    ]
    .into_iter()
    .any(|needle| joined.contains(needle))
}

fn audit_query(params: AdminAuditQueryParams) -> AdminAuditQuery {
    AdminAuditQuery {
        module: clean(params.module),
        actor: clean(params.actor),
        route: clean(params.route),
        operation: clean(params.operation),
        subject_type: clean(params.subject_type),
        subject_id: clean(params.subject_id),
        date_from: clean(params.date_from),
        date_to: clean(params.date_to),
        limit: params.limit,
    }
}

fn query_json(query: &AdminAuditQuery) -> Value {
    json!({
        "module": query.module,
        "actor": query.actor,
        "route": query.route,
        "operation": query.operation,
        "subject_type": query.subject_type,
        "subject_id": query.subject_id,
        "date_from": query.date_from,
        "date_to": query.date_to,
        "limit": query.limit
    })
}

fn clean(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().chars().take(256).collect::<String>())
        .filter(|value| !value.is_empty())
}

fn audit_validation_error(headers: &HeaderMap, errors: Vec<String>) -> Response {
    (
        StatusCode::BAD_REQUEST,
        Json(json!({
            "error": "admin_audit_validation_failed",
            "errors": errors,
            "correlation_id": correlation_id_from_headers(headers)
        })),
    )
        .into_response()
}

fn audit_error(headers: &HeaderMap, status: StatusCode, code: &'static str) -> Response {
    if let Some(correlation_id) = correlation_id_from_headers(headers) {
        api_error_with_correlation(status, code, Some(&correlation_id)).into_response()
    } else {
        api_error(status, code).into_response()
    }
}

fn idempotency_key(headers: &HeaderMap) -> Option<String> {
    headers
        .get(IDEMPOTENCY_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| value.len() >= 8 && value.len() <= 128)
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_audit_routes_require_guards_and_docs() {
        let source = include_str!("admin_audit.rs");
        let docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0301_admin_audit_workspace.sql");
        for required in [
            "admin_audit_routes",
            "GET /api/admin/audit",
            "GET /api/admin/audit/:audit_id",
            "POST /api/admin/audit/export",
            "GET /api/admin/audit/subjects/:subject_type/:subject_id",
            "admin.audit.read",
            "admin.audit.export",
            "admin.audit.restricted",
            "admin_audit_events",
            "search_audit_log",
            "x-sabertms-csrf",
            "idempotency-key",
            "admin_audit_date_range_invalid",
            "admin_audit_query_failed",
            "admin_audit_exported",
        ] {
            assert!(source.contains(required), "missing audit source {required}");
            assert!(docs.contains(required), "missing audit docs {required}");
            assert!(
                source.contains(required) || migration.contains(required),
                "missing audit source or migration {required}"
            );
        }
    }

    #[test]
    fn admin_audit_query_validation_blocks_unsafe_filters() {
        let query = AdminAuditQuery {
            subject_type: Some("bad subject".to_string()),
            subject_id: Some("bad id with spaces".to_string()),
            date_from: Some("not-a-date".to_string()),
            ..AdminAuditQuery::default()
        };
        let errors = validate_admin_audit_query(&query, false);
        assert!(errors.contains(&"admin_audit_subject_invalid".to_string()));
        assert!(errors.contains(&"admin_audit_date_range_invalid".to_string()));
    }

    #[test]
    fn admin_audit_csv_export_uses_redacted_events() {
        let row = AdminAuditRow {
            id: Uuid::from_u128(1),
            user_id: None,
            actor_email: Some("ops@saber.test".to_string()),
            company_name: Some("Saber".to_string()),
            route: "GET /api/admin/audit".to_string(),
            operation: "admin_audit_read".to_string(),
            result_type: Some("load".to_string()),
            record_id: Some("SBR-1".to_string()),
            source: "saber_tms".to_string(),
            success: true,
            correlation_id: Some("req-1".to_string()),
            query: "password=abc".to_string(),
            scope: "admin_audit".to_string(),
            filters: json!({"private_note": "hidden"}),
            result_count: 1,
            duration_ms: 2,
            created_at: Utc::now(),
        };
        let json = audit_row_json(&row, false);
        assert_eq!(json["query"], "[restricted]");
        assert_eq!(json["redaction_state"], "admin_audit_restricted_payload");
        assert!(admin_audit_export_csv(&[json]).contains("admin_audit_restricted_payload"));
    }
}
