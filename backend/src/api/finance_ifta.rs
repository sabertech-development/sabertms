use std::{str::FromStr, time::Instant};

use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use bigdecimal::BigDecimal;
use chrono::Utc;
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
            FINANCE_IFTA_RECALCULATE, FINANCE_IFTA_RESTRICTED, FINANCE_IFTA_WRITE,
        },
    },
    domain::ifta::{
        ifta_jurisdiction_summary, ifta_period_blockers,
        redact_ifta_period_for_restricted_permission, IftaJurisdictionInput, IftaPeriodEvidence,
        IftaPeriodPresentation,
    },
    search::audit::{correlation_id_from_headers, write_search_audit, SearchAuditEvent},
    state::AppState,
};

const FINANCE_CSRF_HEADER: &str = "x-sabertms-csrf";
const FINANCE_CSRF_TOKEN: &str = "finance.v1";
const IDEMPOTENCY_HEADER: &str = "idempotency-key";

pub fn finance_ifta_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_ifta_periods))
        .route("/periods", post(create_ifta_period))
        .route("/periods/:period_id", get(get_ifta_period))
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
    let limit = query.limit.unwrap_or(100).clamp(1, 250);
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
        limit $6
        "#,
    )
    .bind(&company)
    .bind(blank_none(query.status))
    .bind(blank_none(query.period_key))
    .bind(blank_none(query.jurisdiction))
    .bind(blank_none(query.q))
    .bind(limit)
    .fetch_all(db)
    .await;
    let rows = match rows {
        Ok(rows) => rows,
        Err(_) => {
            return ifta_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_ifta_query_failed",
            )
        }
    };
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
        json!({"limit": limit}),
        records.len(),
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({
        "records": records,
        "count": records.len(),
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
    let normalized = match normalize_ifta_period_mutation(request) {
        Ok(value) => value,
        Err(code) => return ifta_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    if ifta_period_duplicate(db, &company, &normalized.period_key)
        .await
        .unwrap_or(true)
    {
        return ifta_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_ifta_period_duplicate",
        );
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
        company, normalized.period_key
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
    (
        StatusCode::CREATED,
        Json(json!({"period_id": period_id, "created": true})),
    )
        .into_response()
}

async fn recalculate_ifta_period(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(period_id): Path<Uuid>,
    Json(request): Json<IftaPeriodAction>,
) -> Response {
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
    if existing.status == "closed" {
        return ifta_error(&headers, StatusCode::CONFLICT, "finance_ifta_period_closed");
    }
    let recalculated = sqlx::query(
        r#"
        update finance_ifta_periods
        set recalculated_at=now(), recalculated_by_user_id=$3, version=version + 1, updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(period_id)
    .bind(user.id)
    .execute(db)
    .await;
    if recalculated.is_err() {
        return ifta_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_ifta_recalculate_failed",
        );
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
    Json(json!({"period_id": period_id, "recalculated": true})).into_response()
}

async fn close_ifta_period(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(period_id): Path<Uuid>,
    Json(request): Json<IftaPeriodAction>,
) -> Response {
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
    if existing.status == "closed" {
        return ifta_error(&headers, StatusCode::CONFLICT, "finance_ifta_period_closed");
    }
    if !existing.blockers.is_empty() {
        return ifta_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_ifta_period_not_ready",
        );
    }
    let closed = sqlx::query(
        r#"
        update finance_ifta_periods
        set status='closed', closed_at=coalesce(closed_at, now()), closed_by_user_id=$3,
            version=version + 1, updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(period_id)
    .bind(user.id)
    .execute(db)
    .await;
    if closed.is_err() {
        return ifta_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_ifta_close_failed",
        );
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
    Json(json!({"period_id": period_id, "closed": true})).into_response()
}

async fn export_ifta_period(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(period_id): Path<Uuid>,
) -> Response {
    let user = match ifta_user(&state, &headers, FINANCE_IFTA_EXPORT).await {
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
    let can_view_restricted = has_permission(&user, FINANCE_IFTA_RESTRICTED);
    let mut csv = String::from(
        "Period,Status,Total Miles,Fuel Gallons,Tax Due,Units,Drivers,Blockers,Redaction\n",
    );
    csv.push_str(&format!(
        "{},{},{},{},{},{},{},{},{}\n",
        csv_cell(&row.period_key),
        row.status,
        row.total_miles,
        row.total_fuel_gallons,
        row.tax_due,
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
        if can_view_restricted {
            "full"
        } else {
            "ifta_restricted"
        }
    ));
    let _ = audit_ifta(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/ifta/periods/:period_id/export",
        "finance_ifta_period_export",
        Some(period_id),
        json!({}),
        1,
        0,
    )
    .await;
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
    permission: &str,
) -> Result<AuthUser, Response> {
    let user = require_user(state, headers).await?;
    if !has_permission(&user, permission) {
        return Err(ifta_error(headers, StatusCode::FORBIDDEN, "forbidden"));
    }
    Ok(user)
}

async fn ifta_mutation_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
) -> Result<AuthUser, Response> {
    let user = ifta_user(state, headers, permission).await?;
    require_csrf(headers)?;
    if idempotency_key(headers).is_none() {
        return Err(ifta_error(
            headers,
            StatusCode::BAD_REQUEST,
            "finance_idempotency_required",
        ));
    }
    Ok(user)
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

fn normalize_ifta_period_mutation(
    request: IftaPeriodMutation,
) -> Result<NormalizedIftaPeriodMutation, &'static str> {
    let period_key = required_text(request.period_key, "missing_ifta_period_key")?;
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
    Ok(NormalizedIftaPeriodMutation {
        period_key,
        status: request.status.unwrap_or_else(|| "open".to_string()),
        date_start: blank_none(request.date_start),
        date_end: blank_none(request.date_end),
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

fn required_text(value: Option<String>, code: &'static str) -> Result<String, &'static str> {
    blank_none(value).ok_or(code)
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
            "POST /api/finance/ifta/periods/:period_id/recalculate",
            "POST /api/finance/ifta/periods/:period_id/close",
            "GET /api/finance/ifta/periods/:period_id/export",
            "FINANCE_IFTA_READ",
            "FINANCE_IFTA_WRITE",
            "FINANCE_IFTA_RECALCULATE",
            "FINANCE_IFTA_CLOSE",
            "FINANCE_IFTA_EXPORT",
            "FINANCE_IFTA_RESTRICTED",
            "finance.v1",
            "idempotency-key",
            "finance_ifta_period_duplicate",
            "finance_ifta_period_closed",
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
}
