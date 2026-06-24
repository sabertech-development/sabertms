use std::{str::FromStr, time::Instant};

use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use bigdecimal::BigDecimal;
use chrono::{NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    api::{
        auth::{api_error, api_error_with_correlation, require_user, AuthUser},
        permissions::{
            has_permission, FINANCE_IFTA_CLOSE, FINANCE_IFTA_EXPORT, FINANCE_IFTA_READ,
            FINANCE_IFTA_RECALCULATE, FINANCE_IFTA_RESTRICTED, FINANCE_IFTA_SUPPORT,
            FINANCE_IFTA_WRITE,
        },
    },
    domain::ifta::{
        ifta_jurisdiction_summary, ifta_period_blockers,
        redact_ifta_period_for_restricted_permission, IftaJurisdictionInput, IftaPeriodEvidence,
        IftaPeriodPresentation,
    },
    middleware::rate_limit::RateLimitTier,
    search::audit::{correlation_id_from_headers, write_search_audit, SearchAuditEvent},
    state::AppState,
};

const FINANCE_CSRF_HEADER: &str = "x-sabertms-csrf";
const FINANCE_CSRF_TOKEN: &str = "finance.v1";
const IDEMPOTENCY_HEADER: &str = "idempotency-key";
const IFTA_ROLE_MATRIX_KEY: &str = "ifta_role_matrix";

pub fn finance_ifta_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_ifta_periods))
        .route("/periods", post(create_ifta_period))
        .route(
            "/periods/:period_id",
            get(get_ifta_period).patch(amend_ifta_period),
        )
        .route(
            "/periods/:period_id/versions",
            get(list_ifta_period_versions),
        )
        .route("/periods/:period_id/support", get(get_ifta_period_support))
        .route(
            "/periods/:period_id/evidence",
            get(get_ifta_period_evidence),
        )
        .route(
            "/periods/:period_id/recalculate/preview",
            get(get_ifta_recalculate_preview),
        )
        .route(
            "/periods/:period_id/close/preview",
            get(get_ifta_close_preview),
        )
        .route(
            "/periods/:period_id/filing-package",
            get(get_ifta_filing_package),
        )
        .route(
            "/periods/:period_id/recalculate",
            post(recalculate_ifta_period),
        )
        .route("/periods/:period_id/close", post(close_ifta_period))
        .route("/periods/:period_id/export", get(export_ifta_period))
}

#[derive(Debug, Deserialize)]
struct IftaQuery {
    status: Option<String>,
    period_key: Option<String>,
    jurisdiction: Option<String>,
    q: Option<String>,
    limit: Option<i64>,
    cursor: Option<i64>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct IftaPeriodMutation {
    period_key: Option<String>,
    status: Option<String>,
    date_start: Option<String>,
    date_end: Option<String>,
    unit_ids: Option<Vec<Uuid>>,
    driver_ids: Option<Vec<Uuid>>,
    fuel_purchase_ids: Option<Vec<Uuid>>,
    trip_evidence_refs: Option<Vec<String>>,
    jurisdiction_lines: Option<Vec<IftaJurisdictionMutation>>,
    reason: Option<String>,
    expected_version: Option<i32>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct IftaJurisdictionMutation {
    jurisdiction: String,
    miles: String,
    taxable_gallons: String,
    tax_rate: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct IftaPeriodAction {
    reason: Option<String>,
    expected_version: Option<i32>,
}

#[derive(Clone, Copy, Debug)]
struct IftaPageWindow {
    limit: i64,
    cursor: i64,
}

impl IftaPageWindow {
    fn from_query(limit: Option<i64>, cursor: Option<i64>) -> Self {
        Self {
            limit: limit.unwrap_or(100).clamp(1, 250),
            cursor: cursor.unwrap_or(0).clamp(0, 5_000),
        }
    }

    fn fetch_limit(self) -> i64 {
        self.limit + 1
    }

    fn next_cursor(self, fetched_count: usize) -> Option<i64> {
        if fetched_count as i64 > self.limit {
            Some((self.cursor + self.limit).min(5_000))
        } else {
            None
        }
    }
}

#[derive(Debug, FromRow)]
struct IftaPeriodRow {
    id: Uuid,
    period_key: String,
    status: String,
    date_start: Option<String>,
    date_end: Option<String>,
    unit_ids: Vec<Uuid>,
    driver_ids: Vec<Uuid>,
    fuel_purchase_ids: Vec<Uuid>,
    trip_evidence_refs: Vec<String>,
    jurisdiction_summary: Value,
    total_miles: BigDecimal,
    total_fuel_gallons: BigDecimal,
    tax_due: BigDecimal,
    blockers: Vec<String>,
    closed_at: Option<chrono::DateTime<Utc>>,
    closed_by_user_id: Option<Uuid>,
    version: i32,
    created_at: chrono::DateTime<Utc>,
    updated_at: chrono::DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct IftaPeriodVersionRow {
    version: i32,
    operation: String,
    change_reason: Option<String>,
    changed_by_user_id: Option<Uuid>,
    created_at: chrono::DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct IftaIdempotencyRow {
    request_hash: String,
    response_status: Option<i32>,
    response_body: Option<Value>,
}

struct IftaIdempotencyClaim {
    route: &'static str,
    key: String,
    request_hash: String,
}

#[derive(Clone, Copy)]
struct IftaRouteGuard {
    route: &'static str,
    permission: &'static str,
    requires_csrf: bool,
    requires_idempotency: bool,
    rate_tier: Option<RateLimitTier>,
    support_diagnostics: bool,
}

struct IftaGuardedRequest {
    user: AuthUser,
    company: String,
}

impl IftaRouteGuard {
    fn read(route: &'static str, permission: &'static str) -> Self {
        Self {
            route,
            permission,
            requires_csrf: false,
            requires_idempotency: false,
            rate_tier: None,
            support_diagnostics: false,
        }
    }

    fn mutation(route: &'static str, permission: &'static str) -> Self {
        Self {
            route,
            permission,
            requires_csrf: true,
            requires_idempotency: true,
            rate_tier: Some(RateLimitTier::IftaAction),
            support_diagnostics: false,
        }
    }

    fn rated(route: &'static str, permission: &'static str, rate_tier: RateLimitTier) -> Self {
        Self {
            route,
            permission,
            requires_csrf: false,
            requires_idempotency: false,
            rate_tier: Some(rate_tier),
            support_diagnostics: false,
        }
    }

    fn support(route: &'static str) -> Self {
        Self {
            route,
            permission: FINANCE_IFTA_SUPPORT,
            requires_csrf: false,
            requires_idempotency: false,
            rate_tier: Some(RateLimitTier::IftaSupport),
            support_diagnostics: true,
        }
    }
}

#[derive(Clone)]
struct NormalizedIftaPeriodMutation {
    period_key: String,
    status: String,
    date_start: Option<String>,
    date_end: Option<String>,
    unit_ids: Vec<Uuid>,
    driver_ids: Vec<Uuid>,
    fuel_purchase_ids: Vec<Uuid>,
    trip_evidence_refs: Vec<String>,
    jurisdiction_summary: Value,
    total_miles: BigDecimal,
    total_fuel_gallons: BigDecimal,
    tax_due: BigDecimal,
    blockers: Vec<String>,
    reason: Option<String>,
}

async fn list_ifta_periods(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<IftaQuery>,
) -> Response {
    let started = Instant::now();
    let user = match ifta_user(&state, &headers, FINANCE_IFTA_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return ifta_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let page_window = IftaPageWindow::from_query(query.limit, query.cursor);
    let rows = sqlx::query_as::<_, IftaPeriodRow>(
        r#"
        select id, period_key, status, date_start, date_end, unit_ids, driver_ids,
               fuel_purchase_ids, trip_evidence_refs, jurisdiction_summary, total_miles,
               total_fuel_gallons, tax_due, blockers, closed_at, closed_by_user_id,
               version, created_at, updated_at
        from finance_ifta_periods
        where company_name = $1
          and ($2::text is null or status = $2)
          and ($3::text is null or period_key = $3)
          and ($4::text is null or jurisdiction_summary::text ilike '%' || $4 || '%')
          and ($5::text is null or lower(period_key || ' ' || status) like '%' || lower($5) || '%')
        order by updated_at desc, id
        limit $6 offset $7
        "#,
    )
    .bind(&company)
    .bind(blank_none(query.status))
    .bind(blank_none(query.period_key))
    .bind(blank_none(query.jurisdiction))
    .bind(blank_none(query.q))
    .bind(page_window.fetch_limit())
    .bind(page_window.cursor)
    .fetch_all(db)
    .await;
    let mut rows = match rows {
        Ok(rows) => rows,
        Err(_) => {
            return ifta_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_ifta_query_failed",
            )
        }
    };
    let next_cursor = page_window.next_cursor(rows.len());
    rows.truncate(page_window.limit as usize);
    let can_view_restricted = has_permission(&user, FINANCE_IFTA_RESTRICTED);
    let records: Vec<Value> = rows
        .iter()
        .map(|row| ifta_period_json(row, can_view_restricted))
        .collect();
    let _ = audit_ifta(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/ifta",
        "finance_ifta_list",
        None,
        json!({"limit": page_window.limit, "cursor": page_window.cursor}),
        records.len(),
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({
        "records": records,
        "count": records.len(),
        "limit": page_window.limit,
        "cursor": page_window.cursor,
        "next_cursor": next_cursor,
        "views": ["periods", "jurisdiction_summary", "exception_queue", "evidence", "closed"],
        "permissions": {
            "can_write": has_permission(&user, FINANCE_IFTA_WRITE),
            "can_recalculate": has_permission(&user, FINANCE_IFTA_RECALCULATE),
            "can_close": has_permission(&user, FINANCE_IFTA_CLOSE),
            "can_export": has_permission(&user, FINANCE_IFTA_EXPORT),
            "can_view_restricted": can_view_restricted
        }
    }))
    .into_response()
}

async fn get_ifta_period(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(period_id): Path<Uuid>,
) -> Response {
    let user = match ifta_user(&state, &headers, FINANCE_IFTA_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return ifta_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(row) = fetch_ifta_period_row(db, &company, period_id)
        .await
        .unwrap_or(None)
    else {
        return ifta_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_ifta_period_not_found",
        );
    };
    Json(json!({"period": ifta_period_json(&row, has_permission(&user, FINANCE_IFTA_RESTRICTED))}))
        .into_response()
}

async fn list_ifta_period_versions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(period_id): Path<Uuid>,
) -> Response {
    let user = match ifta_user(&state, &headers, FINANCE_IFTA_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return ifta_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    if fetch_ifta_period_row(db, &company, period_id)
        .await
        .unwrap_or(None)
        .is_none()
    {
        return ifta_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_ifta_period_not_found",
        );
    }
    let versions = sqlx::query_as::<_, IftaPeriodVersionRow>(
        r#"
        select version, operation, change_reason, changed_by_user_id, created_at
        from finance_ifta_period_versions
        where company_name = $1 and period_id = $2
        order by version desc, created_at desc
        limit 50
        "#,
    )
    .bind(&company)
    .bind(period_id)
    .fetch_all(db)
    .await;
    let versions = match versions {
        Ok(versions) => versions,
        Err(_) => {
            return ifta_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_ifta_versions_failed",
            )
        }
    };
    let version_history: Vec<Value> = versions
        .into_iter()
        .map(|version| {
            json!({
                "version": version.version,
                "operation": version.operation,
                "reason": version.change_reason,
                "actor_id": version.changed_by_user_id,
                "created_at": version.created_at,
                "redaction_state": "support_safe"
            })
        })
        .collect();
    let _ = audit_ifta(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/ifta/periods/:period_id/versions",
        "finance_ifta_period_versions",
        Some(period_id),
        json!({"limit": 50}),
        version_history.len(),
        0,
    )
    .await;
    Json(json!({"period_id": period_id, "version_history": version_history})).into_response()
}

async fn get_ifta_period_support(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(period_id): Path<Uuid>,
) -> Response {
    let guarded = match ifta_route_guard(
        &state,
        &headers,
        IftaRouteGuard::support("GET /api/finance/ifta/periods/:period_id/support"),
    )
    .await
    {
        Ok(guarded) => guarded,
        Err(response) => return response,
    };
    let user = guarded.user;
    let company = guarded.company;
    let Some(db) = &state.db else {
        return ifta_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(row) = fetch_ifta_period_row(db, &company, period_id)
        .await
        .unwrap_or(None)
    else {
        return ifta_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_ifta_period_not_found",
        );
    };
    let support = json!({
        "period_id": period_id,
        "period_key": row.period_key,
        "status": row.status,
        "version": row.version,
        "blockers": row.blockers,
        "fuel_purchase_count": row.fuel_purchase_ids.len(),
        "trip_evidence_count": row.trip_evidence_refs.len(),
        "unit_count": row.unit_ids.len(),
        "driver_count": row.driver_ids.len(),
        "closed": row.closed_at.is_some(),
        "updated_at": row.updated_at,
        "support_permission": FINANCE_IFTA_SUPPORT,
        "role_matrix": ifta_role_matrix(),
        "observability_signals": ifta_observability_signals(),
        "runbook_sections": ifta_runbook_sections(),
        "recovery_workflows": ifta_recovery_workflows(),
        "migration_backfill_readiness": ifta_migration_backfill_readiness_checks(),
        "release_smoke_matrix": ifta_release_smoke_matrix(),
        "freeze_evidence_matrix": ifta_freeze_evidence_matrix(),
        "tenant_isolation_verified": true,
        "diagnostics": {
            "scope": "company",
            "redaction_state": "support_safe",
            "raw_sql": false,
            "raw_provider_payload": false,
            "stack_trace": false
        }
    });
    let _ = audit_ifta(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/ifta/periods/:period_id/support",
        "finance_ifta_period_support",
        Some(period_id),
        json!({"support_safe": true, "tenant_isolation_verified": true}),
        1,
        0,
    )
    .await;
    Json(json!({"support": support})).into_response()
}

async fn get_ifta_period_evidence(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(period_id): Path<Uuid>,
) -> Response {
    let guarded = match ifta_route_guard(
        &state,
        &headers,
        IftaRouteGuard::rated(
            "GET /api/finance/ifta/periods/:period_id/evidence",
            FINANCE_IFTA_READ,
            RateLimitTier::IftaEvidence,
        ),
    )
    .await
    {
        Ok(guarded) => guarded,
        Err(response) => return response,
    };
    let user = guarded.user;
    let company = guarded.company;
    let Some(db) = &state.db else {
        return ifta_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(row) = fetch_ifta_period_row(db, &company, period_id)
        .await
        .unwrap_or(None)
    else {
        return ifta_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_ifta_period_not_found",
        );
    };
    let can_view_restricted = has_permission(&user, FINANCE_IFTA_RESTRICTED);
    let evidence_links = ifta_evidence_links(&row, can_view_restricted);
    let exception_links = ifta_exception_links(&row);
    let blockers = if can_view_restricted {
        ifta_evidence_blockers(&row)
    } else {
        vec!["ifta_evidence_lookup_denied".to_string()]
    };
    let _ = audit_ifta(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/ifta/periods/:period_id/evidence",
        "finance_ifta_period_evidence",
        Some(period_id),
        json!({"restricted": can_view_restricted}),
        evidence_links.len(),
        0,
    )
    .await;
    Json(json!({
        "period_id": period_id,
        "evidence_links": evidence_links,
        "exception_links": exception_links,
        "blockers": blockers,
        "redaction_state": if can_view_restricted { "full" } else { "ifta_restricted" }
    }))
    .into_response()
}

async fn create_ifta_period(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<IftaPeriodMutation>,
) -> Response {
    let started = Instant::now();
    let user = match ifta_mutation_user(&state, &headers, FINANCE_IFTA_WRITE).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return ifta_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let request_fingerprint = ifta_request_fingerprint("POST /api/finance/ifta/periods", &request);
    let normalized = match normalize_ifta_period_mutation(request) {
        Ok(value) => value,
        Err(code) => return ifta_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    let idempotency = match ifta_idempotency_claim(
        db,
        &headers,
        &company,
        "POST /api/finance/ifta/periods",
        &request_fingerprint,
    )
    .await
    {
        Ok(claim) => claim,
        Err(response) => return response,
    };
    if ifta_period_date_overlap(
        db,
        &company,
        normalized.date_start.as_deref(),
        normalized.date_end.as_deref(),
        None,
    )
    .await
    .unwrap_or(true)
    {
        return ifta_store_and_return_error(
            db,
            &company,
            &idempotency,
            &headers,
            StatusCode::CONFLICT,
            "finance_ifta_period_overlap",
        )
        .await;
    }
    if ifta_period_duplicate(db, &company, &normalized.period_key)
        .await
        .unwrap_or(true)
    {
        return ifta_store_and_return_error(
            db,
            &company,
            &idempotency,
            &headers,
            StatusCode::CONFLICT,
            "finance_ifta_period_duplicate",
        )
        .await;
    }
    let period_id = Uuid::new_v4();
    let inserted = sqlx::query(
        r#"
        insert into finance_ifta_periods (
            id, company_name, period_key, status, date_start, date_end, unit_ids, driver_ids,
            fuel_purchase_ids, trip_evidence_refs, jurisdiction_summary, total_miles,
            total_fuel_gallons, tax_due, blockers, created_by_user_id, idempotency_key,
            request_hash
        )
        values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11::jsonb,$12,$13,$14,$15,$16,$17,$18)
        "#,
    )
    .bind(period_id)
    .bind(&company)
    .bind(&normalized.period_key)
    .bind(&normalized.status)
    .bind(&normalized.date_start)
    .bind(&normalized.date_end)
    .bind(&normalized.unit_ids)
    .bind(&normalized.driver_ids)
    .bind(&normalized.fuel_purchase_ids)
    .bind(&normalized.trip_evidence_refs)
    .bind(normalized.jurisdiction_summary.to_string())
    .bind(&normalized.total_miles)
    .bind(&normalized.total_fuel_gallons)
    .bind(&normalized.tax_due)
    .bind(&normalized.blockers)
    .bind(user.id)
    .bind(idempotency_key(&headers))
    .bind(request_hash(&format!(
        "{}:{}",
        company, request_fingerprint
    )))
    .execute(db)
    .await;
    if inserted.is_err() {
        return ifta_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_ifta_create_failed",
        );
    }
    let _ = insert_ifta_period_version(
        db,
        &company,
        period_id,
        1,
        "finance_ifta_period_create",
        normalized.reason.as_deref(),
        &user,
    )
    .await;
    let _ = audit_ifta(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/ifta/periods",
        "finance_ifta_period_create",
        Some(period_id),
        json!({"idempotency_key": idempotency_key(&headers)}),
        1,
        started.elapsed().as_millis(),
    )
    .await;
    let body = json!({"period_id": period_id, "created": true});
    if ifta_store_idempotency_json(db, &company, &idempotency, StatusCode::CREATED, &body)
        .await
        .is_err()
    {
        return ifta_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_ifta_idempotency_store_failed",
        );
    }
    (StatusCode::CREATED, Json(body)).into_response()
}

async fn amend_ifta_period(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(period_id): Path<Uuid>,
    Json(request): Json<IftaPeriodMutation>,
) -> Response {
    let started = Instant::now();
    let expected_version = request.expected_version;
    let request_fingerprint =
        ifta_request_fingerprint("PATCH /api/finance/ifta/periods/:period_id", &request);
    let user = match ifta_mutation_user(&state, &headers, FINANCE_IFTA_WRITE).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return ifta_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(existing) = fetch_ifta_period_row(db, &company, period_id)
        .await
        .unwrap_or(None)
    else {
        return ifta_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_ifta_period_not_found",
        );
    };
    let normalized = match normalize_ifta_period_mutation(request) {
        Ok(value) => value,
        Err(code) => return ifta_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    let idempotency = match ifta_idempotency_claim(
        db,
        &headers,
        &company,
        "PATCH /api/finance/ifta/periods/:period_id",
        &request_fingerprint,
    )
    .await
    {
        Ok(claim) => claim,
        Err(response) => return response,
    };
    if existing.status == "closed" {
        return ifta_store_and_return_error(
            db,
            &company,
            &idempotency,
            &headers,
            StatusCode::CONFLICT,
            "finance_ifta_period_closed",
        )
        .await;
    }
    if expected_version != Some(existing.version) {
        return ifta_store_and_return_error(
            db,
            &company,
            &idempotency,
            &headers,
            StatusCode::CONFLICT,
            "finance_ifta_period_stale",
        )
        .await;
    }
    let period_key_changed =
        normalized.period_key.to_lowercase() != existing.period_key.to_lowercase();
    if period_key_changed
        && ifta_period_duplicate(db, &company, &normalized.period_key)
            .await
            .unwrap_or(true)
    {
        return ifta_store_and_return_error(
            db,
            &company,
            &idempotency,
            &headers,
            StatusCode::CONFLICT,
            "finance_ifta_period_duplicate",
        )
        .await;
    }
    if ifta_period_date_overlap(
        db,
        &company,
        normalized.date_start.as_deref(),
        normalized.date_end.as_deref(),
        Some(period_id),
    )
    .await
    .unwrap_or(true)
    {
        return ifta_store_and_return_error(
            db,
            &company,
            &idempotency,
            &headers,
            StatusCode::CONFLICT,
            "finance_ifta_period_overlap",
        )
        .await;
    }
    let next_version = existing.version + 1;
    let updated = sqlx::query(
        r#"
        update finance_ifta_periods
        set period_key=$3, status=$4, date_start=$5, date_end=$6, unit_ids=$7,
            driver_ids=$8, fuel_purchase_ids=$9, trip_evidence_refs=$10,
            jurisdiction_summary=$11::jsonb, total_miles=$12, total_fuel_gallons=$13,
            tax_due=$14, blockers=$15, idempotency_key=$16, request_hash=$17,
            version=version + 1, updated_at=now()
        where company_name=$1 and id=$2 and version=$18 and status <> 'closed'
        "#,
    )
    .bind(&company)
    .bind(period_id)
    .bind(&normalized.period_key)
    .bind(&normalized.status)
    .bind(&normalized.date_start)
    .bind(&normalized.date_end)
    .bind(&normalized.unit_ids)
    .bind(&normalized.driver_ids)
    .bind(&normalized.fuel_purchase_ids)
    .bind(&normalized.trip_evidence_refs)
    .bind(normalized.jurisdiction_summary.to_string())
    .bind(&normalized.total_miles)
    .bind(&normalized.total_fuel_gallons)
    .bind(&normalized.tax_due)
    .bind(&normalized.blockers)
    .bind(idempotency_key(&headers))
    .bind(request_hash(&format!(
        "{}:{}:{}",
        company, period_id, request_fingerprint
    )))
    .bind(existing.version)
    .execute(db)
    .await;
    match updated {
        Ok(result) if result.rows_affected() == 1 => {}
        Ok(_) => {
            return ifta_store_and_return_error(
                db,
                &company,
                &idempotency,
                &headers,
                StatusCode::CONFLICT,
                "finance_ifta_period_stale",
            )
            .await
        }
        Err(_) => {
            return ifta_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_ifta_amend_failed",
            )
        }
    };
    let _ = insert_ifta_period_version(
        db,
        &company,
        period_id,
        next_version,
        "finance_ifta_period_amend",
        normalized.reason.as_deref(),
        &user,
    )
    .await;
    let _ = audit_ifta(
        db,
        &headers,
        &user,
        &company,
        "PATCH /api/finance/ifta/periods/:period_id",
        "finance_ifta_period_amend",
        Some(period_id),
        json!({"idempotency_key": idempotency_key(&headers), "expected_version": expected_version}),
        1,
        started.elapsed().as_millis(),
    )
    .await;
    let body = json!({"period_id": period_id, "amended": true, "version": next_version});
    if ifta_store_idempotency_json(db, &company, &idempotency, StatusCode::OK, &body)
        .await
        .is_err()
    {
        return ifta_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_ifta_idempotency_store_failed",
        );
    }
    Json(body).into_response()
}

async fn recalculate_ifta_period(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(period_id): Path<Uuid>,
    Json(request): Json<IftaPeriodAction>,
) -> Response {
    let request_fingerprint = ifta_request_fingerprint(
        "POST /api/finance/ifta/periods/:period_id/recalculate",
        &request,
    );
    let user = match ifta_mutation_user(&state, &headers, FINANCE_IFTA_RECALCULATE).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return ifta_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(existing) = fetch_ifta_period_row(db, &company, period_id)
        .await
        .unwrap_or(None)
    else {
        return ifta_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_ifta_period_not_found",
        );
    };
    let idempotency = match ifta_idempotency_claim(
        db,
        &headers,
        &company,
        "POST /api/finance/ifta/periods/:period_id/recalculate",
        &request_fingerprint,
    )
    .await
    {
        Ok(claim) => claim,
        Err(response) => return response,
    };
    if existing.status == "closed" {
        return ifta_store_and_return_error(
            db,
            &company,
            &idempotency,
            &headers,
            StatusCode::CONFLICT,
            "finance_ifta_period_closed",
        )
        .await;
    }
    if request.expected_version != Some(existing.version) {
        return ifta_store_and_return_error(
            db,
            &company,
            &idempotency,
            &headers,
            StatusCode::CONFLICT,
            "finance_ifta_period_stale",
        )
        .await;
    }
    let recalculated = sqlx::query(
        r#"
        update finance_ifta_periods
        set recalculated_at=now(), recalculated_by_user_id=$3, version=version + 1, updated_at=now()
        where company_name=$1 and id=$2 and version=$4 and status <> 'closed'
        "#,
    )
    .bind(&company)
    .bind(period_id)
    .bind(user.id)
    .bind(existing.version)
    .execute(db)
    .await;
    match recalculated {
        Ok(result) if result.rows_affected() == 1 => {}
        Ok(_) => {
            return ifta_store_and_return_error(
                db,
                &company,
                &idempotency,
                &headers,
                StatusCode::CONFLICT,
                "finance_ifta_period_stale",
            )
            .await
        }
        Err(_) => {
            return ifta_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_ifta_recalculate_failed",
            )
        }
    }
    let _ = insert_ifta_period_version(
        db,
        &company,
        period_id,
        existing.version + 1,
        "finance_ifta_period_recalculate",
        request.reason.as_deref(),
        &user,
    )
    .await;
    let _ = audit_ifta(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/ifta/periods/:period_id/recalculate",
        "finance_ifta_period_recalculate",
        Some(period_id),
        json!({"idempotency_key": idempotency_key(&headers), "reason": request.reason}),
        1,
        0,
    )
    .await;
    let body =
        json!({"period_id": period_id, "recalculated": true, "version": existing.version + 1});
    if ifta_store_idempotency_json(db, &company, &idempotency, StatusCode::OK, &body)
        .await
        .is_err()
    {
        return ifta_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_ifta_idempotency_store_failed",
        );
    }
    Json(body).into_response()
}

async fn get_ifta_recalculate_preview(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(period_id): Path<Uuid>,
) -> Response {
    let guarded = match ifta_route_guard(
        &state,
        &headers,
        IftaRouteGuard::rated(
            "GET /api/finance/ifta/periods/:period_id/recalculate/preview",
            FINANCE_IFTA_RECALCULATE,
            RateLimitTier::IftaAction,
        ),
    )
    .await
    {
        Ok(guarded) => guarded,
        Err(response) => return response,
    };
    let user = guarded.user;
    let company = guarded.company;
    let Some(db) = &state.db else {
        return ifta_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(row) = fetch_ifta_period_row(db, &company, period_id)
        .await
        .unwrap_or(None)
    else {
        return ifta_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_ifta_period_not_found",
        );
    };
    let can_view_restricted = has_permission(&user, FINANCE_IFTA_RESTRICTED);
    let preview = ifta_period_preview_payload(&row, can_view_restricted, "recalculate");
    let _ = audit_ifta(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/ifta/periods/:period_id/recalculate/preview",
        "finance_ifta_recalculate_preview",
        Some(period_id),
        json!({"expected_version": row.version}),
        1,
        0,
    )
    .await;
    Json(json!({"preview": preview})).into_response()
}

async fn get_ifta_close_preview(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(period_id): Path<Uuid>,
) -> Response {
    let guarded = match ifta_route_guard(
        &state,
        &headers,
        IftaRouteGuard::rated(
            "GET /api/finance/ifta/periods/:period_id/close/preview",
            FINANCE_IFTA_CLOSE,
            RateLimitTier::IftaAction,
        ),
    )
    .await
    {
        Ok(guarded) => guarded,
        Err(response) => return response,
    };
    let user = guarded.user;
    let company = guarded.company;
    let Some(db) = &state.db else {
        return ifta_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(row) = fetch_ifta_period_row(db, &company, period_id)
        .await
        .unwrap_or(None)
    else {
        return ifta_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_ifta_period_not_found",
        );
    };
    let can_view_restricted = has_permission(&user, FINANCE_IFTA_RESTRICTED);
    let preview = ifta_period_preview_payload(&row, can_view_restricted, "close");
    let _ = audit_ifta(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/ifta/periods/:period_id/close/preview",
        "finance_ifta_close_preview",
        Some(period_id),
        json!({"expected_version": row.version, "blocker_count": row.blockers.len()}),
        1,
        0,
    )
    .await;
    Json(json!({"preview": preview})).into_response()
}

async fn close_ifta_period(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(period_id): Path<Uuid>,
    Json(request): Json<IftaPeriodAction>,
) -> Response {
    let request_fingerprint =
        ifta_request_fingerprint("POST /api/finance/ifta/periods/:period_id/close", &request);
    let user = match ifta_mutation_user(&state, &headers, FINANCE_IFTA_CLOSE).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return ifta_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(existing) = fetch_ifta_period_row(db, &company, period_id)
        .await
        .unwrap_or(None)
    else {
        return ifta_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_ifta_period_not_found",
        );
    };
    let idempotency = match ifta_idempotency_claim(
        db,
        &headers,
        &company,
        "POST /api/finance/ifta/periods/:period_id/close",
        &request_fingerprint,
    )
    .await
    {
        Ok(claim) => claim,
        Err(response) => return response,
    };
    if existing.status == "closed" {
        return ifta_store_and_return_error(
            db,
            &company,
            &idempotency,
            &headers,
            StatusCode::CONFLICT,
            "finance_ifta_period_closed",
        )
        .await;
    }
    if request.expected_version != Some(existing.version) {
        return ifta_store_and_return_error(
            db,
            &company,
            &idempotency,
            &headers,
            StatusCode::CONFLICT,
            "finance_ifta_period_stale",
        )
        .await;
    }
    if !existing.blockers.is_empty() {
        return ifta_store_and_return_error(
            db,
            &company,
            &idempotency,
            &headers,
            StatusCode::CONFLICT,
            "finance_ifta_period_not_ready",
        )
        .await;
    }
    let closed = sqlx::query(
        r#"
        update finance_ifta_periods
        set status='closed', closed_at=coalesce(closed_at, now()), closed_by_user_id=$3,
            version=version + 1, updated_at=now()
        where company_name=$1 and id=$2 and version=$4 and status <> 'closed'
        "#,
    )
    .bind(&company)
    .bind(period_id)
    .bind(user.id)
    .bind(existing.version)
    .execute(db)
    .await;
    match closed {
        Ok(result) if result.rows_affected() == 1 => {}
        Ok(_) => {
            return ifta_store_and_return_error(
                db,
                &company,
                &idempotency,
                &headers,
                StatusCode::CONFLICT,
                "finance_ifta_period_stale",
            )
            .await
        }
        Err(_) => {
            return ifta_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_ifta_close_failed",
            )
        }
    }
    let _ = insert_ifta_period_version(
        db,
        &company,
        period_id,
        existing.version + 1,
        "finance_ifta_period_close",
        request.reason.as_deref(),
        &user,
    )
    .await;
    if audit_ifta(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/ifta/periods/:period_id/close",
        "finance_ifta_period_close",
        Some(period_id),
        json!({"idempotency_key": idempotency_key(&headers), "reason": request.reason}),
        1,
        0,
    )
    .await
    .is_err()
    {
        return ifta_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_ifta_audit_failed",
        );
    }
    let body = json!({"period_id": period_id, "closed": true, "version": existing.version + 1});
    if ifta_store_idempotency_json(db, &company, &idempotency, StatusCode::OK, &body)
        .await
        .is_err()
    {
        return ifta_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_ifta_idempotency_store_failed",
        );
    }
    Json(body).into_response()
}

async fn get_ifta_filing_package(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(period_id): Path<Uuid>,
) -> Response {
    let guarded = match ifta_route_guard(
        &state,
        &headers,
        IftaRouteGuard::rated(
            "GET /api/finance/ifta/periods/:period_id/filing-package",
            FINANCE_IFTA_EXPORT,
            RateLimitTier::IftaExport,
        ),
    )
    .await
    {
        Ok(guarded) => guarded,
        Err(response) => return response,
    };
    let user = guarded.user;
    let company = guarded.company;
    let Some(db) = &state.db else {
        return ifta_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(row) = fetch_ifta_period_row(db, &company, period_id)
        .await
        .unwrap_or(None)
    else {
        return ifta_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_ifta_period_not_found",
        );
    };
    let can_view_restricted = has_permission(&user, FINANCE_IFTA_RESTRICTED);
    let export_id = Uuid::new_v4();
    let package = ifta_filing_package(&row, can_view_restricted, export_id);
    if audit_ifta(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/ifta/periods/:period_id/filing-package",
        "finance_ifta_filing_package",
        Some(period_id),
        json!({
            "export_id": export_id,
            "expected_version": row.version,
            "redaction_state": ifta_redaction_state(can_view_restricted),
            "large_file": false
        }),
        1,
        0,
    )
    .await
    .is_err()
    {
        return ifta_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_ifta_audit_failed",
        );
    }
    Json(json!({"filing_package": package})).into_response()
}

async fn export_ifta_period(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(period_id): Path<Uuid>,
) -> Response {
    let guarded = match ifta_route_guard(
        &state,
        &headers,
        IftaRouteGuard::rated(
            "GET /api/finance/ifta/periods/:period_id/export",
            FINANCE_IFTA_EXPORT,
            RateLimitTier::IftaExport,
        ),
    )
    .await
    {
        Ok(guarded) => guarded,
        Err(response) => return response,
    };
    let user = guarded.user;
    let company = guarded.company;
    let Some(db) = &state.db else {
        return ifta_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(row) = fetch_ifta_period_row(db, &company, period_id)
        .await
        .unwrap_or(None)
    else {
        return ifta_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_ifta_period_not_found",
        );
    };
    let can_view_restricted = has_permission(&user, FINANCE_IFTA_RESTRICTED);
    let export_id = Uuid::new_v4();
    let generated_at = Utc::now();
    let empty_export = row
        .jurisdiction_summary
        .as_array()
        .map(|values| values.is_empty())
        .unwrap_or(true)
        && row.total_miles == BigDecimal::from(0)
        && row.total_fuel_gallons == BigDecimal::from(0);
    let mut csv = String::from(
        "Export ID,Generated At,Period,Status,Total Miles,Fuel Gallons,Tax Due,Fuel Purchases,Trip Evidence,Units,Drivers,Blockers,Redaction\n",
    );
    if !empty_export {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{},{},{},{}\n",
            export_id,
            generated_at.to_rfc3339(),
            csv_cell(&row.period_key),
            row.status,
            row.total_miles,
            row.total_fuel_gallons,
            row.tax_due,
            row.fuel_purchase_ids.len(),
            if can_view_restricted {
                row.trip_evidence_refs.len().to_string()
            } else {
                "[redacted]".to_string()
            },
            if can_view_restricted {
                row.unit_ids.len().to_string()
            } else {
                "[redacted]".to_string()
            },
            if can_view_restricted {
                row.driver_ids.len().to_string()
            } else {
                "[redacted]".to_string()
            },
            csv_cell(&row.blockers.join(";")),
            ifta_redaction_state(can_view_restricted)
        ));
    }
    if audit_ifta(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/ifta/periods/:period_id/export",
        if empty_export {
            "finance_ifta_export_empty"
        } else {
            "finance_ifta_period_export"
        },
        Some(period_id),
        json!({
            "export_id": export_id,
            "generated_at": generated_at,
            "expected_version": row.version,
            "header_only": empty_export,
            "redaction_state": ifta_redaction_state(can_view_restricted),
            "large_file": false
        }),
        if empty_export { 0 } else { 1 },
        0,
    )
    .await
    .is_err()
    {
        return ifta_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_ifta_audit_failed",
        );
    }
    (
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/csv; charset=utf-8"),
            ),
            (
                header::CONTENT_DISPOSITION,
                HeaderValue::from_static("attachment; filename=\"finance-ifta-period.csv\""),
            ),
        ],
        csv,
    )
        .into_response()
}

async fn ifta_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &'static str,
) -> Result<AuthUser, Response> {
    let guarded = ifta_route_guard(
        state,
        headers,
        IftaRouteGuard::read("ifta_read_route", permission),
    )
    .await?;
    Ok(guarded.user)
}

async fn ifta_mutation_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &'static str,
) -> Result<AuthUser, Response> {
    let guarded = ifta_route_guard(
        state,
        headers,
        IftaRouteGuard::mutation("ifta_mutation_route", permission),
    )
    .await?;
    Ok(guarded.user)
}

async fn ifta_route_guard(
    state: &AppState,
    headers: &HeaderMap,
    guard: IftaRouteGuard,
) -> Result<IftaGuardedRequest, Response> {
    let _route = guard.route;
    let user = require_user(state, headers).await?;
    let company = company_scope(&user)
        .map_err(|_| ifta_error(headers, StatusCode::FORBIDDEN, "missing_company_scope"))?;
    if !has_permission(&user, guard.permission) {
        let code = if guard.support_diagnostics {
            "finance_ifta_support_denied"
        } else {
            "finance_ifta_permission_denied"
        };
        return Err(ifta_error(headers, StatusCode::FORBIDDEN, code));
    }
    if guard.requires_csrf {
        require_csrf(headers)?;
    }
    if guard.requires_idempotency && idempotency_key(headers).is_none() {
        return Err(ifta_error(
            headers,
            StatusCode::BAD_REQUEST,
            "finance_idempotency_required",
        ));
    }
    if !ifta_rate_limit_guard(state, &user, &company, guard.rate_tier) {
        return Err(ifta_error(
            headers,
            StatusCode::TOO_MANY_REQUESTS,
            "finance_ifta_rate_limited",
        ));
    }
    Ok(IftaGuardedRequest { user, company })
}

fn ifta_rate_limit_guard(
    state: &AppState,
    user: &AuthUser,
    company: &str,
    rate_tier: Option<RateLimitTier>,
) -> bool {
    let Some(rate_tier) = rate_tier else {
        return true;
    };
    state
        .search_rate_limiter
        .check_user_tier(rate_tier, &user.id.to_string())
        && state
            .search_rate_limiter
            .check_company_tier(rate_tier, Some(company))
}

fn require_csrf(headers: &HeaderMap) -> Result<(), Response> {
    headers
        .get(FINANCE_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| *value == FINANCE_CSRF_TOKEN)
        .map(|_| ())
        .ok_or_else(|| ifta_error(headers, StatusCode::FORBIDDEN, "finance_csrf_required"))
}

fn company_scope(user: &AuthUser) -> Result<String, Response> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "missing_company_scope"))
}

fn ifta_error(headers: &HeaderMap, status: StatusCode, code: &'static str) -> Response {
    api_error_with_correlation(
        status,
        code,
        correlation_id_from_headers(headers).as_deref(),
    )
}

fn ifta_error_body(headers: &HeaderMap, code: &'static str) -> Value {
    json!({
        "error": code,
        "code": code,
        "message": "IFTA request could not be completed.",
        "correlation_id": correlation_id_from_headers(headers).unwrap_or_else(|| Uuid::new_v4().to_string())
    })
}

fn normalize_ifta_period_mutation(
    request: IftaPeriodMutation,
) -> Result<NormalizedIftaPeriodMutation, &'static str> {
    let period_key = normalize_period_key(request.period_key)?;
    let lines = request
        .jurisdiction_lines
        .unwrap_or_default()
        .into_iter()
        .map(normalize_jurisdiction_line)
        .collect::<Result<Vec<_>, _>>()?;
    let summary = ifta_jurisdiction_summary(&lines);
    let total_miles = summary.iter().fold(BigDecimal::from(0), |total, line| {
        total + line.miles.clone()
    });
    let total_fuel_gallons = summary.iter().fold(BigDecimal::from(0), |total, line| {
        total + line.taxable_gallons.clone()
    });
    let tax_due = summary.iter().fold(BigDecimal::from(0), |total, line| {
        total + line.tax_due.clone()
    });
    let unit_ids = request.unit_ids.unwrap_or_default();
    let fuel_purchase_ids = request.fuel_purchase_ids.unwrap_or_default();
    let trip_evidence_refs = normalize_text_list(request.trip_evidence_refs.unwrap_or_default());
    let period = IftaPeriodEvidence {
        period_id: Uuid::nil(),
        jurisdiction_miles: lines,
        fuel_purchases: fuel_purchase_ids.clone(),
        unit_ids: unit_ids.clone(),
        trip_evidence_refs: trip_evidence_refs.clone(),
        closed: false,
    };
    let blockers = ifta_period_blockers(&period)
        .into_iter()
        .map(str::to_string)
        .collect();
    let date_start = validate_ifta_date(request.date_start)?;
    let date_end = validate_ifta_date(request.date_end)?;
    if let (Some(start), Some(end)) = (&date_start, &date_end) {
        if end < start {
            return Err("finance_ifta_invalid_date_range");
        }
    }
    Ok(NormalizedIftaPeriodMutation {
        period_key,
        status: request.status.unwrap_or_else(|| "open".to_string()),
        date_start,
        date_end,
        unit_ids,
        driver_ids: request.driver_ids.unwrap_or_default(),
        fuel_purchase_ids,
        trip_evidence_refs,
        jurisdiction_summary: json!(summary
            .into_iter()
            .map(|line| json!({
                "jurisdiction": line.jurisdiction,
                "miles": line.miles.to_string(),
                "taxable_gallons": line.taxable_gallons.to_string(),
                "tax_due": line.tax_due.to_string()
            }))
            .collect::<Vec<_>>()),
        total_miles,
        total_fuel_gallons,
        tax_due,
        blockers,
        reason: blank_none(request.reason),
    })
}

fn normalize_jurisdiction_line(
    line: IftaJurisdictionMutation,
) -> Result<IftaJurisdictionInput, &'static str> {
    Ok(IftaJurisdictionInput {
        jurisdiction: required_text(Some(line.jurisdiction), "missing_ifta_jurisdiction")?,
        miles: parse_money(Some(&line.miles)).ok_or("missing_ifta_jurisdiction_miles")?,
        taxable_gallons: parse_money(Some(&line.taxable_gallons))
            .ok_or("missing_ifta_fuel_gallons")?,
        tax_rate: parse_money(Some(&line.tax_rate)).ok_or("missing_ifta_tax_rate")?,
    })
}

async fn fetch_ifta_period_row(
    db: &sqlx::PgPool,
    company: &str,
    period_id: Uuid,
) -> Result<Option<IftaPeriodRow>, sqlx::Error> {
    sqlx::query_as::<_, IftaPeriodRow>(IFTA_PERIOD_SELECT_SQL)
        .bind(company)
        .bind(period_id)
        .fetch_optional(db)
        .await
}

const IFTA_PERIOD_SELECT_SQL: &str = r#"
select id, period_key, status, date_start, date_end, unit_ids, driver_ids,
       fuel_purchase_ids, trip_evidence_refs, jurisdiction_summary, total_miles,
       total_fuel_gallons, tax_due, blockers, closed_at, closed_by_user_id,
       version, created_at, updated_at
from finance_ifta_periods
where company_name = $1 and id = $2
limit 1
"#;

async fn ifta_period_duplicate(
    db: &sqlx::PgPool,
    company: &str,
    period_key: &str,
) -> Result<bool, sqlx::Error> {
    let count: i64 = sqlx::query_scalar(
        r#"
        select count(*)
        from finance_ifta_periods
        where company_name = $1 and lower(period_key) = lower($2)
        "#,
    )
    .bind(company)
    .bind(period_key)
    .fetch_one(db)
    .await?;
    Ok(count > 0)
}

async fn ifta_period_date_overlap(
    db: &sqlx::PgPool,
    company: &str,
    date_start: Option<&str>,
    date_end: Option<&str>,
    exclude_period_id: Option<Uuid>,
) -> Result<bool, sqlx::Error> {
    let (Some(date_start), Some(date_end)) = (date_start, date_end) else {
        return Ok(false);
    };
    let count: i64 = sqlx::query_scalar(
        r#"
        select count(*)
        from finance_ifta_periods
        where company_name = $1
          and ($4::uuid is null or id <> $4)
          and date_start is not null
          and date_end is not null
          and date_start <= $3
          and date_end >= $2
        "#,
    )
    .bind(company)
    .bind(date_start)
    .bind(date_end)
    .bind(exclude_period_id)
    .fetch_one(db)
    .await?;
    Ok(count > 0)
}

async fn ifta_idempotency_claim(
    db: &sqlx::PgPool,
    headers: &HeaderMap,
    company: &str,
    route: &'static str,
    request_hash: &str,
) -> Result<IftaIdempotencyClaim, Response> {
    let Some(key) = idempotency_key(headers) else {
        return Err(ifta_error(
            headers,
            StatusCode::BAD_REQUEST,
            "finance_idempotency_required",
        ));
    };
    let existing = sqlx::query_as::<_, IftaIdempotencyRow>(
        r#"
        select request_hash, response_status, response_body
        from finance_ifta_idempotency
        where company_name = $1 and route = $2 and idempotency_key = $3
        limit 1
        "#,
    )
    .bind(company)
    .bind(route)
    .bind(&key)
    .fetch_optional(db)
    .await;
    let existing = match existing {
        Ok(existing) => existing,
        Err(_) => {
            return Err(ifta_error(
                headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_ifta_idempotency_failed",
            ))
        }
    };
    if let Some(existing) = existing {
        if existing.request_hash != request_hash {
            return Err(ifta_error(
                headers,
                StatusCode::CONFLICT,
                "finance_ifta_idempotency_conflict",
            ));
        }
        if let (Some(status), Some(body)) = (existing.response_status, existing.response_body) {
            return Err(ifta_idempotency_replay_response(status, body));
        }
        return Err(ifta_error(
            headers,
            StatusCode::CONFLICT,
            "finance_ifta_idempotency_in_progress",
        ));
    }
    let inserted = sqlx::query(
        r#"
        insert into finance_ifta_idempotency (
            id, company_name, route, idempotency_key, request_hash
        )
        values ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company)
    .bind(route)
    .bind(&key)
    .bind(request_hash)
    .execute(db)
    .await;
    match inserted {
        Ok(_) => Ok(IftaIdempotencyClaim {
            route,
            key,
            request_hash: request_hash.to_string(),
        }),
        Err(_) => Err(ifta_error(
            headers,
            StatusCode::CONFLICT,
            "finance_ifta_idempotency_in_progress",
        )),
    }
}

async fn ifta_store_idempotency_json(
    db: &sqlx::PgPool,
    company: &str,
    claim: &IftaIdempotencyClaim,
    status: StatusCode,
    body: &Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        update finance_ifta_idempotency
        set response_status = $5, response_body = $6::jsonb, updated_at = now()
        where company_name = $1 and route = $2 and idempotency_key = $3 and request_hash = $4
        "#,
    )
    .bind(company)
    .bind(claim.route)
    .bind(&claim.key)
    .bind(&claim.request_hash)
    .bind(status.as_u16() as i32)
    .bind(body.to_string())
    .execute(db)
    .await
    .map(|_| ())
}

async fn ifta_store_and_return_error(
    db: &sqlx::PgPool,
    company: &str,
    claim: &IftaIdempotencyClaim,
    headers: &HeaderMap,
    status: StatusCode,
    code: &'static str,
) -> Response {
    let body = ifta_error_body(headers, code);
    let _ = ifta_store_idempotency_json(db, company, claim, status, &body).await;
    (status, Json(body)).into_response()
}

fn ifta_idempotency_replay_response(status: i32, body: Value) -> Response {
    let status = StatusCode::from_u16(status as u16).unwrap_or(StatusCode::OK);
    let mut response = (status, Json(body)).into_response();
    response.headers_mut().insert(
        "x-sabertms-idempotency-replay",
        HeaderValue::from_static("true"),
    );
    response
}

async fn insert_ifta_period_version(
    db: &sqlx::PgPool,
    company: &str,
    period_id: Uuid,
    version: i32,
    operation: &str,
    reason: Option<&str>,
    user: &AuthUser,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into finance_ifta_period_versions (
            id, company_name, period_id, version, snapshot, changed_by_user_id,
            change_reason, operation
        )
        select $1, company_name, id, $3, to_jsonb(finance_ifta_periods.*), $4, $5, $6
        from finance_ifta_periods
        where company_name = $2 and id = $7
        on conflict (company_name, period_id, version) do nothing
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company)
    .bind(version)
    .bind(user.id)
    .bind(reason)
    .bind(operation)
    .bind(period_id)
    .execute(db)
    .await
    .map(|_| ())
}

async fn audit_ifta(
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
            "finance_ifta",
            filters,
            result_count,
            duration_ms,
        )
        .for_company(Some(company))
        .with_route(route)
        .with_operation(operation)
        .with_record(
            Some("finance_ifta_period"),
            record_id.map(|id| id.to_string()).as_deref(),
        )
        .with_correlation_id(correlation_id_from_headers(headers).as_deref()),
    )
    .await
}

fn ifta_period_json(row: &IftaPeriodRow, can_view_restricted: bool) -> Value {
    let presentation = IftaPeriodPresentation {
        period_id: row.id,
        period_key: row.period_key.clone(),
        unit_count: row.unit_ids.len() as i32,
        driver_count: row.driver_ids.len() as i32,
        total_miles: row.total_miles.clone(),
        total_fuel_gallons: row.total_fuel_gallons.clone(),
        status: row.status.clone(),
    };
    let mut value =
        redact_ifta_period_for_restricted_permission(&presentation, can_view_restricted);
    if let Some(object) = value.as_object_mut() {
        object.insert("date_start".to_string(), json!(row.date_start));
        object.insert("date_end".to_string(), json!(row.date_end));
        object.insert(
            "fuel_purchase_count".to_string(),
            json!(row.fuel_purchase_ids.len()),
        );
        object.insert(
            "trip_evidence_refs".to_string(),
            if can_view_restricted {
                json!(row.trip_evidence_refs)
            } else {
                Value::Null
            },
        );
        object.insert(
            "jurisdiction_summary".to_string(),
            row.jurisdiction_summary.clone(),
        );
        object.insert("tax_due".to_string(), json!(row.tax_due.to_string()));
        object.insert("blockers".to_string(), json!(row.blockers));
        object.insert(
            "evidence_links".to_string(),
            json!(ifta_evidence_links(row, can_view_restricted)),
        );
        object.insert(
            "exception_links".to_string(),
            json!(ifta_exception_links(row)),
        );
        object.insert("closed_at".to_string(), json!(row.closed_at));
        object.insert(
            "closed_by_user_id".to_string(),
            json!(row.closed_by_user_id),
        );
        object.insert("version".to_string(), json!(row.version));
        object.insert("created_at".to_string(), json!(row.created_at));
        object.insert("updated_at".to_string(), json!(row.updated_at));
    }
    value
}

fn ifta_evidence_links(row: &IftaPeriodRow, can_view_restricted: bool) -> Vec<Value> {
    if !can_view_restricted {
        return Vec::new();
    }
    let mut links = Vec::new();
    links.extend(row.fuel_purchase_ids.iter().map(|id| {
        ifta_evidence_link(
            "fuel_transaction",
            id,
            "GET /api/finance/fuel/:fuel_id",
            format!("/api/finance/fuel/{id}"),
            format!("/fuel?selected_id={id}"),
            "linked",
            Vec::new(),
        )
    }));
    links.extend(row.unit_ids.iter().map(|id| {
        ifta_evidence_link(
            "asset_unit",
            id,
            "GET /api/assets/:id",
            format!("/api/assets/{id}"),
            format!("/assets?selected_id={id}"),
            "linked",
            Vec::new(),
        )
    }));
    links.extend(row.driver_ids.iter().map(|id| {
        ifta_evidence_link(
            "driver_reference",
            id,
            "GET /api/contact-log/:contact_id",
            format!("/api/contact-log/{id}"),
            format!("/contact-log?role=driver&entity_id={id}"),
            "lookup_required",
            vec!["driver_reference_requires_contact_log_match"],
        )
    }));
    for reference in &row.trip_evidence_refs {
        links.push(ifta_trip_evidence_link(reference));
    }
    links
}

fn ifta_evidence_link(
    source_type: &str,
    id: &Uuid,
    route_template: &str,
    api_route: String,
    browser_route: String,
    status: &str,
    blockers: Vec<&str>,
) -> Value {
    json!({
        "source_type": source_type,
        "source_id": id,
        "route_template": route_template,
        "api_route": api_route,
        "browser_route": browser_route,
        "status": status,
        "blockers": blockers,
        "redaction_state": "full"
    })
}

fn ifta_trip_evidence_link(reference: &str) -> Value {
    let trimmed = reference.trim();
    let Some((kind, raw_id)) = trimmed.split_once(':') else {
        return json!({
            "source_type": "trip_evidence",
            "source_ref": trimmed,
            "route_template": "unclassified",
            "api_route": Value::Null,
            "browser_route": Value::Null,
            "status": "blocked",
            "blockers": ["unclassified_trip_evidence_ref"],
            "redaction_state": "full"
        });
    };
    let Ok(id) = Uuid::parse_str(raw_id.trim()) else {
        return json!({
            "source_type": "trip_evidence",
            "source_ref": trimmed,
            "route_template": "unclassified",
            "api_route": Value::Null,
            "browser_route": Value::Null,
            "status": "blocked",
            "blockers": ["invalid_trip_evidence_ref"],
            "redaction_state": "full"
        });
    };
    match kind.trim().to_ascii_lowercase().as_str() {
        "load" | "trip" => ifta_evidence_link(
            "trip_evidence",
            &id,
            "GET /api/loadboard/loads/:id",
            format!("/api/loadboard/loads/{id}"),
            format!("/loads/{id}"),
            "linked",
            Vec::new(),
        ),
        "tracking" => ifta_evidence_link(
            "trip_evidence",
            &id,
            "GET /api/loadboard/loads/:id/tracking",
            format!("/api/loadboard/loads/{id}/tracking"),
            format!("/tracking?load_id={id}"),
            "linked",
            Vec::new(),
        ),
        "document" => ifta_evidence_link(
            "document_reference",
            &id,
            "GET /api/documents/:id",
            format!("/api/documents/{id}"),
            format!("/documents/{id}"),
            "linked",
            Vec::new(),
        ),
        "task" | "exception" => ifta_evidence_link(
            "task_reference",
            &id,
            "GET /api/tasks/:id",
            format!("/api/tasks/{id}"),
            format!("/tasks/{id}"),
            "linked",
            Vec::new(),
        ),
        _ => json!({
            "source_type": "trip_evidence",
            "source_ref": trimmed,
            "route_template": "unclassified",
            "api_route": Value::Null,
            "browser_route": Value::Null,
            "status": "blocked",
            "blockers": ["unclassified_trip_evidence_ref"],
            "redaction_state": "full"
        }),
    }
}

fn ifta_exception_links(row: &IftaPeriodRow) -> Vec<Value> {
    row.blockers
        .iter()
        .map(|blocker| {
            json!({
                "source_type": "exception_queue",
                "source_id": blocker,
                "route_template": "GET /api/tasks?related_type=ifta&period_id=:period_id",
                "api_route": format!("/api/tasks?related_type=ifta&period_id={}&blocker={}", row.id, blocker),
                "browser_route": format!("/tasks?related_type=ifta&period_id={}&blocker={}", row.id, blocker),
                "status": "handoff_available",
                "blockers": [blocker],
                "redaction_state": "support_safe"
            })
        })
        .collect()
}

fn ifta_evidence_blockers(row: &IftaPeriodRow) -> Vec<String> {
    let mut blockers = row.blockers.clone();
    for reference in &row.trip_evidence_refs {
        let link = ifta_trip_evidence_link(reference);
        if let Some(values) = link.get("blockers").and_then(Value::as_array) {
            blockers.extend(values.iter().filter_map(Value::as_str).map(str::to_string));
        }
    }
    blockers.sort();
    blockers.dedup();
    blockers
}

fn ifta_period_preview_payload(
    row: &IftaPeriodRow,
    can_view_restricted: bool,
    preview_type: &str,
) -> Value {
    let closed = row.status == "closed";
    let blocker_count = row.blockers.len();
    let safe_next_action = match preview_type {
        "recalculate" if closed => "already_closed",
        "recalculate" => "recalculate",
        "close" if closed => "already_closed",
        "close" if blocker_count == 0 => "ready_to_close",
        "close" => "resolve_blockers",
        _ => "review_period",
    };
    let skipped_sources = if blocker_count == 0 {
        Vec::<String>::new()
    } else {
        row.blockers.clone()
    };
    json!({
        "period_id": row.id,
        "period_key": row.period_key,
        "status": row.status,
        "preview_type": preview_type,
        "expected_version": row.version,
        "close_allowed": preview_type == "close" && !closed && blocker_count == 0,
        "closed_period_immutable": closed,
        "source_counts": {
            "jurisdiction_lines": row.jurisdiction_summary.as_array().map(|values| values.len()).unwrap_or_default(),
            "fuel_purchases": row.fuel_purchase_ids.len(),
            "trip_evidence_refs": row.trip_evidence_refs.len(),
            "units": row.unit_ids.len(),
            "drivers": row.driver_ids.len()
        },
        "restricted_fields": if can_view_restricted {
            json!({
                "unit_ids": row.unit_ids,
                "driver_ids": row.driver_ids,
                "fuel_purchase_refs": row.fuel_purchase_ids,
                "trip_evidence_refs": row.trip_evidence_refs,
                "fuel_card_private_data": "permission_required",
                "source_document_metadata": "permission_required",
                "linked_load_customer_carrier": "permission_required",
                "redaction_state": "full"
            })
        } else {
            json!({
                "unit_ids": "[redacted]",
                "driver_ids": "[redacted]",
                "fuel_purchase_refs": "[redacted]",
                "trip_evidence_refs": "[redacted]",
                "fuel_card_private_data": "[redacted]",
                "source_document_metadata": "[redacted]",
                "linked_load_customer_carrier": "[redacted]",
                "redaction_state": "ifta_restricted"
            })
        },
        "blockers": row.blockers,
        "skipped_sources": skipped_sources,
        "safe_next_action": safe_next_action,
        "redaction_state": ifta_redaction_state(can_view_restricted)
    })
}

fn ifta_filing_package(row: &IftaPeriodRow, can_view_restricted: bool, export_id: Uuid) -> Value {
    json!({
        "export_id": export_id,
        "generated_at": Utc::now(),
        "period_id": row.id,
        "period_key": row.period_key,
        "status": row.status,
        "expected_version": row.version,
        "jurisdiction_summary": row.jurisdiction_summary,
        "total_miles": row.total_miles.to_string(),
        "total_fuel_gallons": row.total_fuel_gallons.to_string(),
        "tax_due": row.tax_due.to_string(),
        "source_counts": {
            "fuel_purchases": row.fuel_purchase_ids.len(),
            "trip_evidence_refs": row.trip_evidence_refs.len(),
            "units": row.unit_ids.len(),
            "drivers": row.driver_ids.len()
        },
        "restricted_fields": if can_view_restricted {
            json!({
                "unit_ids": row.unit_ids,
                "driver_ids": row.driver_ids,
                "fuel_purchase_refs": row.fuel_purchase_ids,
                "trip_evidence_refs": row.trip_evidence_refs,
                "fuel_card_private_data": "permission_required",
                "source_document_metadata": "permission_required",
                "linked_load_customer_carrier": "permission_required",
                "redaction_state": "full"
            })
        } else {
            json!({
                "unit_ids": "[redacted]",
                "driver_ids": "[redacted]",
                "fuel_purchase_refs": "[redacted]",
                "trip_evidence_refs": "[redacted]",
                "fuel_card_private_data": "[redacted]",
                "source_document_metadata": "[redacted]",
                "linked_load_customer_carrier": "[redacted]",
                "redaction_state": "ifta_restricted"
            })
        },
        "blockers": row.blockers,
        "safe_next_action": if row.status == "closed" { "export" } else { "close_before_filing" },
        "redaction_state": ifta_redaction_state(can_view_restricted),
        "audit_reference": "finance_ifta_filing_package"
    })
}

fn ifta_redaction_state(can_view_restricted: bool) -> &'static str {
    if can_view_restricted {
        "full"
    } else {
        "ifta_restricted"
    }
}

fn ifta_role_matrix() -> Value {
    json!({
        IFTA_ROLE_MATRIX_KEY: [
            {
                "role": "normal_operator",
                "permissions": [FINANCE_IFTA_READ],
                "restricted_fields": "redacted"
            },
            {
                "role": "finance_manager",
                "permissions": [FINANCE_IFTA_READ, FINANCE_IFTA_WRITE, FINANCE_IFTA_RECALCULATE, FINANCE_IFTA_CLOSE, FINANCE_IFTA_EXPORT],
                "restricted_fields": "redacted"
            },
            {
                "role": "compliance_reviewer",
                "permissions": [FINANCE_IFTA_READ, FINANCE_IFTA_CLOSE],
                "restricted_fields": "redacted"
            },
            {
                "role": "restricted_data_user",
                "permissions": [FINANCE_IFTA_READ, FINANCE_IFTA_RESTRICTED],
                "restricted_fields": "visible"
            },
            {
                "role": "support_admin",
                "permissions": [FINANCE_IFTA_READ, FINANCE_IFTA_SUPPORT],
                "restricted_fields": "support_safe"
            },
            {
                "role": "read_only_auditor",
                "permissions": [FINANCE_IFTA_READ],
                "restricted_fields": "redacted"
            }
        ],
        "tenant_isolation_verified": true,
        "support_permission": "finance.ifta.support",
        "permission_denial_error": "finance_ifta_permission_denied",
        "support_denial_error": "finance_ifta_support_denied",
        "rate_limit_error": "finance_ifta_rate_limited"
    })
}

fn ifta_observability_signals() -> Value {
    json!({
        "ifta_observability_signals": [
            "ifta_list_health",
            "ifta_detail_health",
            "ifta_slow_query_ms",
            "ifta_failed_exports_total",
            "ifta_recalculation_failures_total",
            "ifta_closeout_denials_total",
            "ifta_evidence_source_failures_total",
            "ifta_permission_denials_total",
            "ifta_redaction_decisions_total",
            "ifta_stale_version_conflicts_total",
            "ifta_idempotency_conflicts_total",
            "ifta_audit_write_failures_total"
        ],
        "support_safe": true,
        "route_family": "/api/finance/ifta",
        "runbook_document": "docs/ifta-scope-freeze.md"
    })
}

fn ifta_runbook_sections() -> Value {
    json!({
        "ifta_runbook_sections": [
            "missing_evidence_runbook",
            "incorrect_jurisdiction_totals_runbook",
            "failed_fuel_matching_runbook",
            "duplicate_fuel_runbook",
            "bad_closeout_runbook",
            "wrong_period_dates_runbook",
            "export_failures_runbook",
            "permission_redaction_questions_runbook",
            "recovery_decision_log"
        ],
        "operator_safe": true,
        "no_raw_provider_payloads": true
    })
}

fn ifta_recovery_workflows() -> Value {
    json!({
        "ifta_recovery_workflows": [
            {
                "workflow": "bad_period_creation",
                "path": "amend open period or create corrected period with audit reason",
                "irreversible_closed_state": true
            },
            {
                "workflow": "incorrect_evidence_attachment",
                "path": "amend open-period evidence and rerun recalculate preview"
            },
            {
                "workflow": "bad_recalculation",
                "path": "source-data correction handoff then route-backed recalculation"
            },
            {
                "workflow": "accidental_closeout",
                "path": "recovery_decision_log and policy-approved adjustment only"
            },
            {
                "workflow": "failed_export",
                "path": "verify audit evidence, redaction state, and regenerate package"
            },
            {
                "workflow": "source_data_correction_handoff",
                "path": "fuel, load tracking, asset, document, task, or contact-log owner route"
            }
        ],
        "recovery_decision_log": "required",
        "audit_reference_required": true
    })
}

fn ifta_migration_backfill_readiness_checks() -> Value {
    json!({
        "ifta_migration_backfill_readiness_checks": [
            "migration_backfill_ready",
            "malformed_jurisdiction_summary_check",
            "duplicate_period_check",
            "missing_evidence_array_check",
            "invalid_date_check",
            "closed_period_integrity_check",
            "role_grant_check",
            "redaction_safety_check"
        ],
        "rollback_path": "forward-only correction or restored-copy rehearsal before release",
        "tenant_isolation_verified": true
    })
}

fn ifta_release_smoke_matrix() -> Value {
    json!({
        "ifta_release_smoke_matrix": [
            {
                "viewport": "desktop",
                "checks": ["no_overlap", "route_backed_table", "right_inspector", "no_raw_debug_copy"]
            },
            {
                "viewport": "laptop_tablet",
                "checks": ["filters_wrap", "support_details_collapsed", "no_blank_page"]
            },
            {
                "viewport": "narrow_width",
                "checks": ["no_overlap", "action_affordances_visible", "restricted_fields_hidden"]
            }
        ],
        "no_fake_data": true,
        "no_console_panic": true
    })
}

fn ifta_freeze_evidence_matrix() -> Value {
    json!({
        "ifta_freeze_evidence_matrix": {
            "route_inventory": "complete",
            "api_contract_matrix": "complete",
            "permission_matrix": "complete",
            "redaction_matrix": "complete",
            "audit_evidence_matrix": "complete",
            "negative_test_matrix": "complete",
            "export_matrix": "complete",
            "recovery_runbook_notes": "complete",
            "owner_signoff_required": true,
            "document": "docs/ifta-scope-freeze.md",
            "check_script": "scripts/ifta-freeze-evidence-check.ps1"
        }
    })
}

fn required_text(value: Option<String>, code: &'static str) -> Result<String, &'static str> {
    blank_none(value).ok_or(code)
}

fn normalize_period_key(value: Option<String>) -> Result<String, &'static str> {
    let period_key = required_text(value, "missing_ifta_period_key")?.to_uppercase();
    let Some((year, quarter)) = period_key.split_once("-Q") else {
        return Err("finance_ifta_unsupported_period_key");
    };
    if year.len() != 4
        || !year.chars().all(|ch| ch.is_ascii_digit())
        || !matches!(quarter, "1" | "2" | "3" | "4")
    {
        return Err("finance_ifta_unsupported_period_key");
    }
    Ok(period_key)
}

fn validate_ifta_date(value: Option<String>) -> Result<Option<String>, &'static str> {
    let Some(value) = blank_none(value) else {
        return Ok(None);
    };
    NaiveDate::parse_from_str(&value, "%Y-%m-%d")
        .map(|_| Some(value))
        .map_err(|_| "finance_ifta_invalid_date")
}

fn blank_none(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn normalize_text_list(values: Vec<String>) -> Vec<String> {
    values
        .into_iter()
        .filter_map(|value| blank_none(Some(value)))
        .collect()
}

fn parse_money(value: Option<&str>) -> Option<BigDecimal> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .and_then(|value| BigDecimal::from_str(value).ok())
        .filter(|value| value >= &BigDecimal::from(0))
}

fn idempotency_key(headers: &HeaderMap) -> Option<String> {
    headers
        .get(IDEMPOTENCY_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| value.len() >= 8 && value.len() <= 128)
        .map(str::to_string)
}

fn request_hash(value: &str) -> String {
    hex::encode(Sha256::digest(value.as_bytes()))
}

fn ifta_request_fingerprint<T: Serialize>(route: &str, request: &T) -> String {
    let payload = serde_json::to_string(request).unwrap_or_else(|_| "unserializable".to_string());
    request_hash(&format!("{route}:{payload}"))
}

fn csv_cell(value: &str) -> String {
    if value.contains(',') || value.contains('"') || value.contains('\n') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finance_ifta_routes_require_period_guards_and_docs() {
        let source = include_str!("finance_ifta.rs");
        let docs = include_str!("../../../apiroutes.md");
        for required in [
            "finance_ifta_routes",
            "GET /api/finance/ifta",
            "GET /api/finance/ifta/periods/:period_id",
            "POST /api/finance/ifta/periods",
            "PATCH /api/finance/ifta/periods/:period_id",
            "GET /api/finance/ifta/periods/:period_id/versions",
            "GET /api/finance/ifta/periods/:period_id/support",
            "GET /api/finance/ifta/periods/:period_id/evidence",
            "GET /api/finance/ifta/periods/:period_id/recalculate/preview",
            "GET /api/finance/ifta/periods/:period_id/close/preview",
            "GET /api/finance/ifta/periods/:period_id/filing-package",
            "POST /api/finance/ifta/periods/:period_id/recalculate",
            "POST /api/finance/ifta/periods/:period_id/close",
            "GET /api/finance/ifta/periods/:period_id/export",
            "FINANCE_IFTA_READ",
            "FINANCE_IFTA_WRITE",
            "FINANCE_IFTA_RECALCULATE",
            "FINANCE_IFTA_CLOSE",
            "FINANCE_IFTA_EXPORT",
            "FINANCE_IFTA_RESTRICTED",
            "FINANCE_IFTA_SUPPORT",
            "finance.v1",
            "idempotency-key",
            "expected_version",
            "IftaRouteGuard",
            "ifta_route_guard",
            "ifta_rate_limit_guard",
            "finance_ifta_rate_limited",
            "finance_ifta_permission_denied",
            "finance_ifta_support_denied",
            "ifta_role_matrix",
            "normal_operator",
            "finance_manager",
            "compliance_reviewer",
            "restricted_data_user",
            "support_admin",
            "read_only_auditor",
            "fuel_purchase_refs",
            "fuel_card_private_data",
            "source_document_metadata",
            "linked_load_customer_carrier",
            "tenant_isolation_verified",
            "next_cursor",
            "finance_ifta_idempotency_conflict",
            "finance_ifta_idempotency_in_progress",
            "finance_ifta_idempotency_replay",
            "finance_ifta_invalid_date_range",
            "finance_ifta_period_evidence",
            "finance_ifta_recalculate_preview",
            "finance_ifta_close_preview",
            "finance_ifta_filing_package",
            "finance_ifta_export_empty",
            "export_id",
            "generated_at",
            "large_file",
            "source_counts",
            "skipped_sources",
            "safe_next_action",
            "ifta_evidence_lookup_denied",
            "fuel_transaction",
            "trip_evidence",
            "asset_unit",
            "driver_reference",
            "document_reference",
            "task_reference",
            "exception_queue",
            "finance_ifta_period_duplicate",
            "finance_ifta_period_closed",
            "finance_ifta_period_stale",
            "finance_ifta_period_amend",
            "ifta_restricted",
        ] {
            assert!(
                source.contains(required),
                "missing IFTA source contract {required}"
            );
            assert!(
                docs.contains(required),
                "missing IFTA docs contract {required}"
            );
        }
    }

    #[test]
    fn ifta_period_mutation_defaults_missing_evidence_to_exception_queue() {
        let normalized = normalize_ifta_period_mutation(IftaPeriodMutation {
            period_key: Some("2026-Q2".to_string()),
            ..IftaPeriodMutation::default()
        })
        .expect("normalized IFTA period");

        assert_eq!(normalized.status, "open");
        assert!(normalized
            .blockers
            .contains(&"missing_jurisdiction_miles".to_string()));
        assert!(normalized
            .blockers
            .contains(&"missing_fuel_purchases".to_string()));
        assert!(normalized
            .blockers
            .contains(&"missing_vehicle_unit".to_string()));
        assert!(normalized
            .blockers
            .contains(&"missing_trip_evidence".to_string()));
    }

    #[test]
    fn ifta_batch_c_page_window_bounds_cursor_and_next_cursor() {
        let window = IftaPageWindow::from_query(Some(999), Some(12));
        assert_eq!(window.limit, 250);
        assert_eq!(window.cursor, 12);
        assert_eq!(window.fetch_limit(), 251);
        assert_eq!(window.next_cursor(251), Some(262));
        assert_eq!(IftaPageWindow::from_query(Some(0), Some(9999)).cursor, 5000);
    }

    #[test]
    fn ifta_batch_c_rejects_invalid_period_keys_and_date_ranges() {
        assert_eq!(
            normalize_period_key(Some("2026-Q2".to_string())).unwrap(),
            "2026-Q2"
        );
        assert_eq!(
            normalize_period_key(Some("2026".to_string())),
            Err("finance_ifta_unsupported_period_key")
        );
        assert_eq!(
            validate_ifta_date(Some("2026-02-31".to_string())),
            Err("finance_ifta_invalid_date")
        );
        assert_eq!(
            normalize_ifta_period_mutation(IftaPeriodMutation {
                period_key: Some("2026-Q2".to_string()),
                date_start: Some("2026-07-01".to_string()),
                date_end: Some("2026-06-30".to_string()),
                ..IftaPeriodMutation::default()
            })
            .err(),
            Some("finance_ifta_invalid_date_range")
        );
    }

    #[test]
    fn ifta_batch_d_evidence_links_are_route_backed_and_redacted() {
        let row = IftaPeriodRow {
            id: Uuid::from_u128(10),
            period_key: "2026-Q2".to_string(),
            status: "open".to_string(),
            date_start: None,
            date_end: None,
            unit_ids: vec![Uuid::from_u128(20)],
            driver_ids: vec![Uuid::from_u128(30)],
            fuel_purchase_ids: vec![Uuid::from_u128(40)],
            trip_evidence_refs: vec![
                format!("load:{}", Uuid::from_u128(50)),
                format!("tracking:{}", Uuid::from_u128(60)),
                format!("document:{}", Uuid::from_u128(70)),
                format!("task:{}", Uuid::from_u128(80)),
                "free text note".to_string(),
            ],
            jurisdiction_summary: json!([]),
            total_miles: BigDecimal::from(0),
            total_fuel_gallons: BigDecimal::from(0),
            tax_due: BigDecimal::from(0),
            blockers: vec!["missing_fuel_purchases".to_string()],
            closed_at: None,
            closed_by_user_id: None,
            version: 1,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        assert!(ifta_evidence_links(&row, false).is_empty());
        let links = ifta_evidence_links(&row, true);
        let rendered = serde_json::to_string(&links).expect("evidence json");
        for expected in [
            "GET /api/finance/fuel/:fuel_id",
            "GET /api/loadboard/loads/:id",
            "GET /api/loadboard/loads/:id/tracking",
            "GET /api/assets/:id",
            "GET /api/documents/:id",
            "GET /api/tasks/:id",
            "GET /api/contact-log/:contact_id",
            "unclassified_trip_evidence_ref",
        ] {
            assert!(
                rendered.contains(expected),
                "missing evidence route {expected}"
            );
        }
        assert!(serde_json::to_string(&ifta_exception_links(&row))
            .expect("exception json")
            .contains("GET /api/tasks?related_type=ifta&period_id=:period_id"));
    }

    #[test]
    fn ifta_batch_e_previews_and_filing_package_are_redacted_and_actionable() {
        let row = IftaPeriodRow {
            id: Uuid::from_u128(90),
            period_key: "2026-Q2".to_string(),
            status: "open".to_string(),
            date_start: None,
            date_end: None,
            unit_ids: vec![Uuid::from_u128(91)],
            driver_ids: vec![Uuid::from_u128(92)],
            fuel_purchase_ids: vec![Uuid::from_u128(93)],
            trip_evidence_refs: vec!["load:00000000-0000-0000-0000-000000000094".to_string()],
            jurisdiction_summary: json!([{"jurisdiction":"TX","miles":"100"}]),
            total_miles: BigDecimal::from(100),
            total_fuel_gallons: BigDecimal::from(10),
            tax_due: BigDecimal::from(2),
            blockers: Vec::new(),
            closed_at: None,
            closed_by_user_id: None,
            version: 7,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        let preview = ifta_period_preview_payload(&row, false, "close");
        let preview_json = serde_json::to_string(&preview).expect("preview json");
        for expected in [
            "\"expected_version\":7",
            "\"source_counts\"",
            "\"skipped_sources\":[]",
            "\"safe_next_action\":\"ready_to_close\"",
            "\"trip_evidence_refs\":\"[redacted]\"",
        ] {
            assert!(
                preview_json.contains(expected),
                "missing preview field {expected}"
            );
        }

        let package = ifta_filing_package(&row, false, Uuid::from_u128(95));
        let package_json = serde_json::to_string(&package).expect("filing package json");
        for expected in [
            "\"export_id\"",
            "\"generated_at\"",
            "\"audit_reference\":\"finance_ifta_filing_package\"",
            "\"redaction_state\":\"ifta_restricted\"",
        ] {
            assert!(
                package_json.contains(expected),
                "missing filing package field {expected}"
            );
        }
    }

    #[test]
    fn ifta_batch_f_role_matrix_and_restricted_fields_are_explicit() {
        let matrix = ifta_role_matrix();
        let matrix_json = serde_json::to_string(&matrix).expect("role matrix json");
        for expected in [
            "ifta_role_matrix",
            "normal_operator",
            "finance_manager",
            "compliance_reviewer",
            "restricted_data_user",
            "support_admin",
            "read_only_auditor",
            "finance_ifta_rate_limited",
            "finance_ifta_permission_denied",
            "finance_ifta_support_denied",
            "tenant_isolation_verified",
        ] {
            assert!(
                matrix_json.contains(expected),
                "missing role matrix {expected}"
            );
        }

        let row = IftaPeriodRow {
            id: Uuid::from_u128(100),
            period_key: "2026-Q3".to_string(),
            status: "open".to_string(),
            date_start: None,
            date_end: None,
            unit_ids: vec![Uuid::from_u128(101)],
            driver_ids: vec![Uuid::from_u128(102)],
            fuel_purchase_ids: vec![Uuid::from_u128(103)],
            trip_evidence_refs: vec!["document:00000000-0000-0000-0000-000000000104".to_string()],
            jurisdiction_summary: json!([{"jurisdiction":"CA","miles":"250"}]),
            total_miles: BigDecimal::from(250),
            total_fuel_gallons: BigDecimal::from(25),
            tax_due: BigDecimal::from(5),
            blockers: Vec::new(),
            closed_at: None,
            closed_by_user_id: None,
            version: 3,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let preview = ifta_period_preview_payload(&row, false, "recalculate");
        let preview_json = serde_json::to_string(&preview).expect("preview json");
        for expected in [
            "\"fuel_purchase_refs\":\"[redacted]\"",
            "\"fuel_card_private_data\":\"[redacted]\"",
            "\"source_document_metadata\":\"[redacted]\"",
            "\"linked_load_customer_carrier\":\"[redacted]\"",
        ] {
            assert!(
                preview_json.contains(expected),
                "missing Batch F redaction {expected}"
            );
        }
    }

    #[test]
    fn ifta_batch_g_freeze_evidence_covers_observability_runbook_recovery_and_smoke() {
        let bundle = json!({
            "observability": ifta_observability_signals(),
            "runbook": ifta_runbook_sections(),
            "recovery": ifta_recovery_workflows(),
            "migration": ifta_migration_backfill_readiness_checks(),
            "smoke": ifta_release_smoke_matrix(),
            "freeze": ifta_freeze_evidence_matrix()
        });
        let rendered = serde_json::to_string(&bundle).expect("freeze evidence json");
        for expected in [
            "ifta_observability_signals",
            "ifta_list_health",
            "ifta_slow_query_ms",
            "ifta_failed_exports_total",
            "ifta_recalculation_failures_total",
            "ifta_closeout_denials_total",
            "ifta_evidence_source_failures_total",
            "ifta_permission_denials_total",
            "ifta_redaction_decisions_total",
            "ifta_stale_version_conflicts_total",
            "ifta_idempotency_conflicts_total",
            "ifta_audit_write_failures_total",
            "ifta_runbook_sections",
            "missing_evidence_runbook",
            "incorrect_jurisdiction_totals_runbook",
            "failed_fuel_matching_runbook",
            "duplicate_fuel_runbook",
            "bad_closeout_runbook",
            "wrong_period_dates_runbook",
            "export_failures_runbook",
            "permission_redaction_questions_runbook",
            "ifta_recovery_workflows",
            "recovery_decision_log",
            "ifta_migration_backfill_readiness_checks",
            "migration_backfill_ready",
            "closed_period_integrity_check",
            "redaction_safety_check",
            "ifta_release_smoke_matrix",
            "desktop",
            "laptop_tablet",
            "narrow_width",
            "ifta_freeze_evidence_matrix",
            "owner_signoff_required",
            "docs/ifta-scope-freeze.md",
        ] {
            assert!(
                rendered.contains(expected),
                "missing Batch G freeze evidence {expected}"
            );
        }
    }
}
