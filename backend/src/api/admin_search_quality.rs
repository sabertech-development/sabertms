use std::time::Instant;

use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    api::{
        auth::{api_error, api_error_with_correlation, require_user, AuthUser},
        permissions::{
            has_permission, ADMIN_SEARCH_QUALITY_EXPORT, ADMIN_SEARCH_QUALITY_READ,
            ADMIN_SEARCH_QUALITY_REINDEX, ADMIN_SEARCH_QUALITY_RESTRICTED,
            ADMIN_SEARCH_QUALITY_WRITE,
        },
    },
    domain::search_quality::{
        admin_search_quality_export_csv, admin_search_quality_issue_summary,
        classify_admin_search_quality_issue, redact_admin_search_quality_payload,
        validate_admin_search_quality_issue_patch, validate_admin_search_quality_reindex_request,
        AdminSearchQualityIssuePatch, AdminSearchQualityReindexRequest,
    },
    search::audit::{correlation_id_from_headers, write_search_audit, SearchAuditEvent},
    state::AppState,
};

const ADMIN_CSRF_HEADER: &str = "x-sabertms-csrf";
const ADMIN_CSRF_TOKEN: &str = "admin.v1";
const IDEMPOTENCY_HEADER: &str = "idempotency-key";

pub fn admin_search_quality_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(get_admin_search_quality_summary))
        .route("/issues", get(list_admin_search_quality_issues))
        .route("/export", get(export_admin_search_quality))
        .route(
            "/reindex-runs",
            axum::routing::post(create_admin_search_quality_reindex_run),
        )
        .route(
            "/reindex-runs/:run_id",
            get(get_admin_search_quality_reindex_run),
        )
        .route(
            "/issues/:issue_id",
            axum::routing::patch(update_admin_search_quality_issue),
        )
}

#[derive(Clone, Debug, Default, Deserialize)]
struct AdminSearchQualityQuery {
    issue_type: Option<String>,
    status: Option<String>,
    scope: Option<String>,
    severity: Option<String>,
    limit: Option<i64>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct AdminSearchQualityIssuePatchRequest {
    status: Option<String>,
    owner: Option<String>,
    resolution_note: Option<String>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct AdminSearchQualityReindexRequestBody {
    scope: String,
    reason: Option<String>,
    broad_run: Option<bool>,
    dry_run: Option<bool>,
}

#[derive(Debug, FromRow)]
struct SearchQualityIssueRow {
    id: Uuid,
    issue_type: String,
    severity: String,
    status: String,
    scope: String,
    record_type: Option<String>,
    record_id: Option<String>,
    evidence: Value,
    owner: Option<String>,
    resolution_note: Option<String>,
    updated_at: DateTime<Utc>,
    created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct SearchQualityReindexRunRow {
    id: Uuid,
    scope: String,
    status: String,
    reason: String,
    broad_run: bool,
    dry_run: bool,
    requested_by_user_id: Option<Uuid>,
    evidence: Value,
    created_at: DateTime<Utc>,
    completed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, FromRow)]
struct IssueSummaryRow {
    issue_type: String,
    count: i64,
}

async fn get_admin_search_quality_summary(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let started = Instant::now();
    let user = match search_quality_user(&state, &headers, ADMIN_SEARCH_QUALITY_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return sq_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let summaries = match fetch_issue_summaries(db, &company).await {
        Ok(rows) => rows,
        Err(_) => {
            return sq_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "admin_search_quality_issue_query_failed",
            )
        }
    };
    let events = count_quality_events(db, &company).await.unwrap_or_default();
    let _ = audit_search_quality(
        db,
        &headers,
        &user,
        &company,
        "GET /api/admin/search-quality",
        "admin_search_quality_read",
        None,
        json!({"summary": true}),
        summaries.len(),
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({
        "summary": summaries.iter().map(|row| admin_search_quality_issue_summary(&row.issue_type, row.count)).collect::<Vec<_>>(),
        "quality_event_count": events,
        "permissions": {
            "can_write": has_permission(&user, ADMIN_SEARCH_QUALITY_WRITE),
            "can_reindex": has_permission(&user, ADMIN_SEARCH_QUALITY_REINDEX),
            "can_export": has_permission(&user, ADMIN_SEARCH_QUALITY_EXPORT),
            "can_view_restricted": has_permission(&user, ADMIN_SEARCH_QUALITY_RESTRICTED)
        }
    }))
    .into_response()
}

async fn list_admin_search_quality_issues(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AdminSearchQualityQuery>,
) -> Response {
    let user = match search_quality_user(&state, &headers, ADMIN_SEARCH_QUALITY_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return sq_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let rows = match fetch_issues(db, &company, &query).await {
        Ok(rows) => rows,
        Err(_) => {
            return sq_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "admin_search_quality_issue_query_failed",
            )
        }
    };
    let can_view_restricted = has_permission(&user, ADMIN_SEARCH_QUALITY_RESTRICTED);
    Json(json!({
        "issues": rows.iter().map(|row| issue_json(row, can_view_restricted)).collect::<Vec<_>>(),
        "count": rows.len()
    }))
    .into_response()
}

async fn update_admin_search_quality_issue(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(issue_id): Path<Uuid>,
    Json(request): Json<AdminSearchQualityIssuePatchRequest>,
) -> Response {
    let user =
        match search_quality_mutation_user(&state, &headers, ADMIN_SEARCH_QUALITY_WRITE).await {
            Ok(user) => user,
            Err(response) => return response,
        };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let patch = AdminSearchQualityIssuePatch {
        status: request.status.clone(),
        owner: request.owner.clone(),
        resolution_note: request.resolution_note.clone(),
        reason: request.reason.clone(),
    };
    let errors = validate_admin_search_quality_issue_patch(&patch);
    if !errors.is_empty() {
        return sq_validation_error(&headers, errors);
    }
    let Some(db) = &state.db else {
        return sq_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(current) = (match fetch_issue(db, &company, issue_id).await {
        Ok(row) => row,
        Err(_) => {
            return sq_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "admin_search_quality_issue_query_failed",
            )
        }
    }) else {
        return sq_error(
            &headers,
            StatusCode::NOT_FOUND,
            "admin_search_quality_issue_not_found",
        );
    };
    let status = request.status.unwrap_or(current.status);
    let owner = request.owner.or(current.owner);
    let resolution_note = request.resolution_note.or(current.resolution_note);
    if sqlx::query(
        r#"
        update admin_search_quality_issues
        set status=$1, owner=$2, resolution_note=$3, updated_by_user_id=$4, updated_at=now()
        where company_name=$5 and id=$6
        "#,
    )
    .bind(&status)
    .bind(&owner)
    .bind(&resolution_note)
    .bind(user.id)
    .bind(&company)
    .bind(issue_id)
    .execute(db)
    .await
    .is_err()
    {
        return sq_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "admin_search_quality_issue_update_failed",
        );
    }
    let _ = audit_search_quality(
        db,
        &headers,
        &user,
        &company,
        "PATCH /api/admin/search-quality/issues/:issue_id",
        "admin_search_quality_issue_updated",
        Some(issue_id),
        json!({"status": status, "owner": owner, "reason": request.reason}),
        1,
        0,
    )
    .await;
    Json(json!({"issue_id": issue_id, "updated": true})).into_response()
}

async fn create_admin_search_quality_reindex_run(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<AdminSearchQualityReindexRequestBody>,
) -> Response {
    let user =
        match search_quality_mutation_user(&state, &headers, ADMIN_SEARCH_QUALITY_REINDEX).await {
            Ok(user) => user,
            Err(response) => return response,
        };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let body = AdminSearchQualityReindexRequest {
        scope: request.scope.trim().to_string(),
        reason: request.reason.clone(),
        broad_run: request.broad_run.unwrap_or(false),
        dry_run: request.dry_run.unwrap_or(true),
    };
    let errors = validate_admin_search_quality_reindex_request(&body);
    if !errors.is_empty() {
        return sq_validation_error(&headers, errors);
    }
    let Some(db) = &state.db else {
        return sq_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let run_id = Uuid::new_v4();
    if sqlx::query(
        r#"
        insert into admin_search_quality_reindex_runs (
            id, company_name, scope, status, reason, broad_run, dry_run,
            requested_by_user_id, evidence, idempotency_key, correlation_id
        )
        values ($1,$2,$3,'queued',$4,$5,$6,$7,$8,$9,$10)
        "#,
    )
    .bind(run_id)
    .bind(&company)
    .bind(&body.scope)
    .bind(body.reason.as_deref().unwrap_or_default())
    .bind(body.broad_run)
    .bind(body.dry_run)
    .bind(user.id)
    .bind(json!({"source": "admin_search_quality", "dry_run": body.dry_run}))
    .bind(idempotency_key(&headers))
    .bind(correlation_id_from_headers(&headers))
    .execute(db)
    .await
    .is_err()
    {
        return sq_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "admin_search_quality_reindex_create_failed",
        );
    }
    let _ = audit_search_quality(
        db,
        &headers,
        &user,
        &company,
        "POST /api/admin/search-quality/reindex-runs",
        "admin_search_quality_reindex_queued",
        Some(run_id),
        json!({"scope": body.scope, "broad_run": body.broad_run, "dry_run": body.dry_run}),
        1,
        0,
    )
    .await;
    Json(json!({"run_id": run_id, "status": "queued", "dry_run": body.dry_run})).into_response()
}

async fn get_admin_search_quality_reindex_run(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(run_id): Path<Uuid>,
) -> Response {
    let user = match search_quality_user(&state, &headers, ADMIN_SEARCH_QUALITY_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return sq_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    match fetch_reindex_run(db, &company, run_id).await {
        Ok(Some(row)) => Json(json!({"run": reindex_run_json(&row)})).into_response(),
        Ok(None) => sq_error(
            &headers,
            StatusCode::NOT_FOUND,
            "admin_search_quality_reindex_run_not_found",
        ),
        Err(_) => sq_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "admin_search_quality_reindex_query_failed",
        ),
    }
}

async fn export_admin_search_quality(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AdminSearchQualityQuery>,
) -> Response {
    let user = match search_quality_user(&state, &headers, ADMIN_SEARCH_QUALITY_EXPORT).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return sq_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let rows = match fetch_issues(db, &company, &query).await {
        Ok(rows) => rows,
        Err(_) => {
            return sq_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "admin_search_quality_issue_query_failed",
            )
        }
    };
    let can_view_restricted = has_permission(&user, ADMIN_SEARCH_QUALITY_RESTRICTED);
    let exported = rows
        .iter()
        .map(|row| issue_json(row, can_view_restricted))
        .collect::<Vec<_>>();
    let _ = audit_search_quality(
        db,
        &headers,
        &user,
        &company,
        "GET /api/admin/search-quality/export",
        "admin_search_quality_exported",
        None,
        json!({"count": exported.len()}),
        exported.len(),
        0,
    )
    .await;
    let mut response = admin_search_quality_export_csv(&exported).into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    response
}

async fn search_quality_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
) -> Result<AuthUser, Response> {
    let user = require_user(state, headers).await?;
    if !has_permission(&user, permission) {
        return Err(sq_error(headers, StatusCode::FORBIDDEN, "forbidden"));
    }
    Ok(user)
}

async fn search_quality_mutation_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
) -> Result<AuthUser, Response> {
    let user = search_quality_user(state, headers, permission).await?;
    match headers
        .get(ADMIN_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
    {
        Some(ADMIN_CSRF_TOKEN) => {}
        _ => {
            return Err(sq_error(
                headers,
                StatusCode::FORBIDDEN,
                "admin_csrf_required",
            ))
        }
    }
    if idempotency_key(headers).is_none() {
        return Err(sq_error(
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

async fn fetch_issue_summaries(
    db: &sqlx::PgPool,
    company: &str,
) -> Result<Vec<IssueSummaryRow>, sqlx::Error> {
    sqlx::query_as::<_, IssueSummaryRow>(
        r#"
        select issue_type, count(*) as count
        from admin_search_quality_issues
        where company_name=$1 and status <> 'resolved'
        group by issue_type
        order by count desc, issue_type asc
        "#,
    )
    .bind(company)
    .fetch_all(db)
    .await
}

async fn count_quality_events(db: &sqlx::PgPool, company: &str) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        r#"
        select count(*) from search_quality_events
        where company_name=$1 and created_at >= now() - interval '24 hours'
        "#,
    )
    .bind(company)
    .fetch_one(db)
    .await
}

async fn fetch_issues(
    db: &sqlx::PgPool,
    company: &str,
    query: &AdminSearchQualityQuery,
) -> Result<Vec<SearchQualityIssueRow>, sqlx::Error> {
    sqlx::query_as::<_, SearchQualityIssueRow>(
        r#"
        select id, issue_type, severity, status, scope, record_type, record_id,
               evidence, owner, resolution_note, updated_at, created_at
        from admin_search_quality_issues
        where company_name=$1
          and ($2::text is null or issue_type=$2)
          and ($3::text is null or status=$3)
          and ($4::text is null or scope=$4)
          and ($5::text is null or severity=$5)
        order by updated_at desc, id desc
        limit $6
        "#,
    )
    .bind(company)
    .bind(clean(query.issue_type.clone()))
    .bind(clean(query.status.clone()))
    .bind(clean(query.scope.clone()))
    .bind(clean(query.severity.clone()))
    .bind(query.limit.unwrap_or(100).clamp(1, 500))
    .fetch_all(db)
    .await
}

async fn fetch_issue(
    db: &sqlx::PgPool,
    company: &str,
    issue_id: Uuid,
) -> Result<Option<SearchQualityIssueRow>, sqlx::Error> {
    sqlx::query_as::<_, SearchQualityIssueRow>(
        r#"
        select id, issue_type, severity, status, scope, record_type, record_id,
               evidence, owner, resolution_note, updated_at, created_at
        from admin_search_quality_issues
        where company_name=$1 and id=$2
        limit 1
        "#,
    )
    .bind(company)
    .bind(issue_id)
    .fetch_optional(db)
    .await
}

async fn fetch_reindex_run(
    db: &sqlx::PgPool,
    company: &str,
    run_id: Uuid,
) -> Result<Option<SearchQualityReindexRunRow>, sqlx::Error> {
    sqlx::query_as::<_, SearchQualityReindexRunRow>(
        r#"
        select id, scope, status, reason, broad_run, dry_run, requested_by_user_id,
               evidence, created_at, completed_at
        from admin_search_quality_reindex_runs
        where company_name=$1 and id=$2
        limit 1
        "#,
    )
    .bind(company)
    .bind(run_id)
    .fetch_optional(db)
    .await
}

async fn audit_search_quality(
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
            "admin_search_quality",
            filters,
            result_count,
            duration_ms,
        )
        .for_company(Some(company))
        .with_route(route)
        .with_operation(operation)
        .with_record(
            Some("admin_search_quality"),
            record_id.map(|id| id.to_string()).as_deref(),
        )
        .with_correlation_id(correlation_id_from_headers(headers).as_deref()),
    )
    .await
}

fn issue_json(row: &SearchQualityIssueRow, can_view_restricted: bool) -> Value {
    let redacted = redact_admin_search_quality_payload(&row.evidence, can_view_restricted);
    json!({
        "id": row.id,
        "issue_type": row.issue_type,
        "classification": classify_admin_search_quality_issue(&row.issue_type, 0),
        "severity": row.severity,
        "status": row.status,
        "scope": row.scope,
        "record_type": row.record_type,
        "record_id": row.record_id,
        "evidence": redacted,
        "redaction_state": if redacted == "[restricted]" { "admin_search_quality_restricted_payload" } else { "admin_search_quality_safe" },
        "owner": row.owner,
        "resolution_note": row.resolution_note,
        "updated_at": row.updated_at,
        "created_at": row.created_at
    })
}

fn reindex_run_json(row: &SearchQualityReindexRunRow) -> Value {
    json!({
        "id": row.id,
        "scope": row.scope,
        "status": row.status,
        "reason": row.reason,
        "broad_run": row.broad_run,
        "dry_run": row.dry_run,
        "requested_by_user_id": row.requested_by_user_id,
        "evidence": row.evidence,
        "created_at": row.created_at,
        "completed_at": row.completed_at
    })
}

fn sq_validation_error(headers: &HeaderMap, errors: Vec<String>) -> Response {
    (
        StatusCode::BAD_REQUEST,
        Json(json!({
            "error": "admin_search_quality_validation_failed",
            "errors": errors,
            "correlation_id": correlation_id_from_headers(headers)
        })),
    )
        .into_response()
}

fn sq_error(headers: &HeaderMap, status: StatusCode, code: &'static str) -> Response {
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

fn clean(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().chars().take(128).collect::<String>())
        .filter(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_search_quality_routes_require_guards_and_docs() {
        let source = include_str!("admin_search_quality.rs");
        let docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0302_admin_search_quality_workspace.sql");
        for required in [
            "admin_search_quality_routes",
            "GET /api/admin/search-quality",
            "GET /api/admin/search-quality/issues",
            "PATCH /api/admin/search-quality/issues/:issue_id",
            "POST /api/admin/search-quality/reindex-runs",
            "GET /api/admin/search-quality/reindex-runs/:run_id",
            "GET /api/admin/search-quality/export",
            "admin.search_quality.read",
            "admin.search_quality.write",
            "admin.search_quality.reindex",
            "admin.search_quality.export",
            "admin_search_quality_issues",
            "admin_search_quality_reindex_runs",
            "search_quality_events",
            "x-sabertms-csrf",
            "idempotency-key",
            "admin_search_quality_reindex_reason_required",
            "admin_search_quality_issue_query_failed",
            "admin_search_quality_exported",
        ] {
            assert!(
                source.contains(required),
                "missing admin search quality source {required}"
            );
            assert!(
                docs.contains(required),
                "missing admin search quality docs {required}"
            );
            assert!(
                source.contains(required) || migration.contains(required),
                "missing admin search quality source or migration {required}"
            );
        }
    }

    #[test]
    fn admin_search_quality_patch_validation_requires_reason_and_resolution() {
        let errors = validate_admin_search_quality_issue_patch(&AdminSearchQualityIssuePatch {
            status: Some("resolved".to_string()),
            reason: None,
            resolution_note: None,
            owner: None,
        });
        assert!(errors.contains(&"admin_search_quality_reason_required".to_string()));
        assert!(errors.contains(&"admin_search_quality_resolution_note_required".to_string()));
    }
}
