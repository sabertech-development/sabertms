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
            has_permission, FINANCE_FUEL_EXPORT, FINANCE_FUEL_IMPORT, FINANCE_FUEL_READ,
            FINANCE_FUEL_RESTRICTED, FINANCE_FUEL_WRITE,
        },
    },
    domain::fuel::{
        fuel_transaction_blockers, redact_fuel_transaction_for_restricted_permission,
        validate_fuel_import_rows, FuelTransactionEvidence, FuelTransactionPresentation,
    },
    search::audit::{correlation_id_from_headers, write_search_audit, SearchAuditEvent},
    state::AppState,
};

const FINANCE_CSRF_HEADER: &str = "x-sabertms-csrf";
const FINANCE_CSRF_TOKEN: &str = "finance.v1";
const IDEMPOTENCY_HEADER: &str = "idempotency-key";

pub fn finance_fuel_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_fuel_transactions))
        .route("/export", get(export_fuel_transactions))
        .route("/import/validate", post(validate_fuel_import))
        .route("/import", post(import_fuel_transactions))
        .route(
            "/:fuel_id",
            get(get_fuel_transaction).patch(update_fuel_transaction),
        )
}

#[derive(Debug, Deserialize)]
struct FuelQuery {
    status: Option<String>,
    unit: Option<String>,
    jurisdiction: Option<String>,
    ifta_ready: Option<bool>,
    q: Option<String>,
    limit: Option<i64>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct FuelImportRequest {
    csv: Option<String>,
    validation_token: Option<String>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct FuelMutation {
    transaction_number: Option<String>,
    fuel_card_transaction_id: Option<String>,
    fuel_card_last_four: Option<String>,
    unit_id: Option<Uuid>,
    unit_number: Option<String>,
    driver_id: Option<Uuid>,
    driver_name: Option<String>,
    load_id: Option<Uuid>,
    load_number: Option<String>,
    transaction_date: Option<String>,
    jurisdiction: Option<String>,
    gallons: Option<String>,
    total_amount: Option<String>,
    status: Option<String>,
    source: Option<String>,
    receipt_attached: Option<bool>,
    ifta_ready: Option<bool>,
    reason: Option<String>,
}

#[derive(Debug, FromRow)]
struct FuelRow {
    id: Uuid,
    transaction_number: String,
    fuel_card_transaction_id: Option<String>,
    fuel_card_last_four: Option<String>,
    unit_id: Option<Uuid>,
    unit_number: Option<String>,
    driver_id: Option<Uuid>,
    driver_name: Option<String>,
    load_id: Option<Uuid>,
    load_number: Option<String>,
    transaction_date: Option<String>,
    jurisdiction: Option<String>,
    gallons: BigDecimal,
    total_amount: BigDecimal,
    status: String,
    source: String,
    receipt_attached: bool,
    ifta_ready: bool,
    blockers: Vec<String>,
    version: i32,
    created_at: chrono::DateTime<Utc>,
    updated_at: chrono::DateTime<Utc>,
}

#[derive(Clone)]
struct NormalizedFuelMutation {
    transaction_number: String,
    fuel_card_transaction_id: Option<String>,
    fuel_card_last_four: Option<String>,
    unit_id: Option<Uuid>,
    unit_number: Option<String>,
    driver_id: Option<Uuid>,
    driver_name: Option<String>,
    load_id: Option<Uuid>,
    load_number: Option<String>,
    transaction_date: Option<String>,
    jurisdiction: Option<String>,
    gallons: BigDecimal,
    total_amount: BigDecimal,
    status: String,
    source: String,
    receipt_attached: bool,
    ifta_ready: bool,
    blockers: Vec<String>,
    reason: Option<String>,
}

async fn list_fuel_transactions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FuelQuery>,
) -> Response {
    let started = Instant::now();
    let user = match fuel_user(&state, &headers, FINANCE_FUEL_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return fuel_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let limit = query.limit.unwrap_or(100).clamp(1, 250);
    let rows = sqlx::query_as::<_, FuelRow>(
        r#"
        select id, transaction_number, fuel_card_transaction_id, fuel_card_last_four,
               unit_id, unit_number, driver_id, driver_name, load_id, load_number,
               transaction_date, jurisdiction, gallons, total_amount, status, source,
               receipt_attached, ifta_ready, blockers, version, created_at, updated_at
        from finance_fuel_transactions
        where company_name = $1
          and ($2::text is null or status = $2)
          and ($3::text is null or lower(coalesce(unit_number, '')) like '%' || lower($3) || '%')
          and ($4::text is null or jurisdiction = $4)
          and ($5::bool is null or ifta_ready = $5)
          and ($6::text is null or lower(transaction_number || ' ' || coalesce(unit_number, '') || ' ' || coalesce(load_number, '')) like '%' || lower($6) || '%')
        order by updated_at desc, id
        limit $7
        "#,
    )
    .bind(&company)
    .bind(blank_none(query.status))
    .bind(blank_none(query.unit))
    .bind(blank_none(query.jurisdiction))
    .bind(query.ifta_ready)
    .bind(blank_none(query.q))
    .bind(limit)
    .fetch_all(db)
    .await;
    let rows = match rows {
        Ok(rows) => rows,
        Err(_) => {
            return fuel_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_fuel_query_failed",
            )
        }
    };
    let can_view_restricted = has_permission(&user, FINANCE_FUEL_RESTRICTED);
    let records: Vec<_> = rows
        .iter()
        .map(|row| fuel_json(row, can_view_restricted))
        .collect();
    let _ = audit_fuel(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/fuel",
        "finance_fuel_list",
        None,
        json!({"limit": limit}),
        records.len(),
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({
        "records": records,
        "count": records.len(),
        "views": ["transactions", "import_validation", "unmatched", "duplicates", "ifta_ready"],
        "permissions": {
            "can_write": has_permission(&user, FINANCE_FUEL_WRITE),
            "can_import": has_permission(&user, FINANCE_FUEL_IMPORT),
            "can_export": has_permission(&user, FINANCE_FUEL_EXPORT),
            "can_view_restricted": can_view_restricted
        }
    }))
    .into_response()
}

async fn get_fuel_transaction(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(fuel_id): Path<Uuid>,
) -> Response {
    let user = match fuel_user(&state, &headers, FINANCE_FUEL_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return fuel_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(row) = fetch_fuel_row(db, &company, fuel_id).await.unwrap_or(None) else {
        return fuel_error(&headers, StatusCode::NOT_FOUND, "finance_fuel_not_found");
    };
    Json(json!({"transaction": fuel_json(&row, has_permission(&user, FINANCE_FUEL_RESTRICTED))}))
        .into_response()
}

async fn validate_fuel_import(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<FuelImportRequest>,
) -> Response {
    let user = match fuel_user(&state, &headers, FINANCE_FUEL_IMPORT).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let csv = request.csv.unwrap_or_default();
    let rows = validate_fuel_import_rows(&csv);
    let error_count = rows.iter().filter(|row| !row.errors.is_empty()).count();
    Json(json!({
        "validation_token": request_hash(&format!("{}:{csv}", company)),
        "rows": rows,
        "error_count": error_count,
        "valid": error_count == 0,
        "created_count": 0
    }))
    .into_response()
}

async fn import_fuel_transactions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<FuelImportRequest>,
) -> Response {
    let started = Instant::now();
    let user = match fuel_mutation_user(&state, &headers, FINANCE_FUEL_IMPORT).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return fuel_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let csv = request.csv.unwrap_or_default();
    let rows = validate_fuel_import_rows(&csv);
    if rows.iter().any(|row| !row.errors.is_empty()) {
        return fuel_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "finance_fuel_import_validation_failed",
        );
    }
    if request.validation_token.is_none() {
        return fuel_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "finance_fuel_validation_token_required",
        );
    }
    let mut created = 0usize;
    for row in rows {
        let transaction_number = row
            .transaction_id
            .unwrap_or_else(|| Uuid::new_v4().to_string());
        if fuel_duplicate(db, &company, None, &transaction_number)
            .await
            .unwrap_or(true)
        {
            return fuel_error(
                &headers,
                StatusCode::CONFLICT,
                "finance_fuel_duplicate_transaction",
            );
        }
        let normalized = NormalizedFuelMutation {
            transaction_number,
            fuel_card_transaction_id: None,
            fuel_card_last_four: None,
            unit_id: None,
            unit_number: row.unit_number,
            driver_id: None,
            driver_name: None,
            load_id: None,
            load_number: None,
            transaction_date: None,
            jurisdiction: row.jurisdiction,
            gallons: parse_money(row.gallons.as_deref()).unwrap_or_else(|| BigDecimal::from(0)),
            total_amount: BigDecimal::from(0),
            status: "imported".to_string(),
            source: "fuel_card_import".to_string(),
            receipt_attached: false,
            ifta_ready: false,
            blockers: vec![
                "missing_load_match".to_string(),
                "missing_receipt_evidence".to_string(),
            ],
            reason: request.reason.clone(),
        };
        let id = Uuid::new_v4();
        if insert_fuel_row(db, &company, id, &normalized, &headers, &user)
            .await
            .is_err()
        {
            return fuel_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_fuel_import_failed",
            );
        }
        created += 1;
    }
    let _ = audit_fuel(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/fuel/import",
        "finance_fuel_import",
        None,
        json!({"idempotency_key": idempotency_key(&headers), "created_count": created}),
        created,
        started.elapsed().as_millis(),
    )
    .await;
    (StatusCode::CREATED, Json(json!({"created_count": created}))).into_response()
}

async fn update_fuel_transaction(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(fuel_id): Path<Uuid>,
    Json(request): Json<FuelMutation>,
) -> Response {
    let user = match fuel_mutation_user(&state, &headers, FINANCE_FUEL_WRITE).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return fuel_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(existing) = fetch_fuel_row(db, &company, fuel_id).await.unwrap_or(None) else {
        return fuel_error(&headers, StatusCode::NOT_FOUND, "finance_fuel_not_found");
    };
    let normalized = match merge_fuel_mutation(&existing, request) {
        Ok(value) => value,
        Err(code) => return fuel_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    if fuel_duplicate(db, &company, Some(fuel_id), &normalized.transaction_number)
        .await
        .unwrap_or(true)
    {
        return fuel_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_fuel_duplicate_transaction",
        );
    }
    let updated = sqlx::query(
        r#"
        update finance_fuel_transactions
        set transaction_number=$3, fuel_card_transaction_id=$4, fuel_card_last_four=$5,
            unit_id=$6, unit_number=$7, driver_id=$8, driver_name=$9, load_id=$10,
            load_number=$11, transaction_date=$12, jurisdiction=$13, gallons=$14,
            total_amount=$15, status=$16, source=$17, receipt_attached=$18,
            ifta_ready=$19, blockers=$20, version=version + 1, updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(fuel_id)
    .bind(&normalized.transaction_number)
    .bind(&normalized.fuel_card_transaction_id)
    .bind(&normalized.fuel_card_last_four)
    .bind(normalized.unit_id)
    .bind(&normalized.unit_number)
    .bind(normalized.driver_id)
    .bind(&normalized.driver_name)
    .bind(normalized.load_id)
    .bind(&normalized.load_number)
    .bind(&normalized.transaction_date)
    .bind(&normalized.jurisdiction)
    .bind(&normalized.gallons)
    .bind(&normalized.total_amount)
    .bind(&normalized.status)
    .bind(&normalized.source)
    .bind(normalized.receipt_attached)
    .bind(normalized.ifta_ready)
    .bind(&normalized.blockers)
    .execute(db)
    .await;
    if updated.is_err() {
        return fuel_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_fuel_update_failed",
        );
    }
    let _ = insert_fuel_version(
        db,
        &company,
        fuel_id,
        existing.version + 1,
        "finance_fuel_update",
        normalized.reason.as_deref(),
        &user,
    )
    .await;
    let _ = audit_fuel(
        db,
        &headers,
        &user,
        &company,
        "PATCH /api/finance/fuel/:fuel_id",
        "finance_fuel_update",
        Some(fuel_id),
        json!({"idempotency_key": idempotency_key(&headers)}),
        1,
        0,
    )
    .await;
    Json(json!({"fuel_id": fuel_id, "updated": true})).into_response()
}

async fn export_fuel_transactions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FuelQuery>,
) -> Response {
    let user = match fuel_user(&state, &headers, FINANCE_FUEL_EXPORT).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return fuel_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let rows = fetch_fuel_rows(db, &company, query.limit.unwrap_or(500).clamp(1, 1000))
        .await
        .unwrap_or_default();
    let can_view_restricted = has_permission(&user, FINANCE_FUEL_RESTRICTED);
    let mut csv = String::from(
        "Transaction,Unit,Load,Jurisdiction,Gallons,Amount,Status,IFTA Ready,Redaction\n",
    );
    for row in &rows {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{},{}\n",
            csv_cell(&row.transaction_number),
            csv_cell(row.unit_number.as_deref().unwrap_or_default()),
            csv_cell(row.load_number.as_deref().unwrap_or_default()),
            csv_cell(row.jurisdiction.as_deref().unwrap_or_default()),
            row.gallons,
            if can_view_restricted {
                row.total_amount.to_string()
            } else {
                "[redacted]".to_string()
            },
            row.status,
            row.ifta_ready,
            if can_view_restricted {
                "full"
            } else {
                "fuel_restricted"
            }
        ));
    }
    let _ = audit_fuel(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/fuel/export",
        "finance_fuel_export",
        None,
        json!({"filters": query.q}),
        rows.len(),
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
                HeaderValue::from_static("attachment; filename=\"finance-fuel.csv\""),
            ),
        ],
        csv,
    )
        .into_response()
}

async fn fuel_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
) -> Result<AuthUser, Response> {
    let user = require_user(state, headers).await?;
    if !has_permission(&user, permission) {
        return Err(fuel_error(headers, StatusCode::FORBIDDEN, "forbidden"));
    }
    Ok(user)
}

async fn fuel_mutation_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
) -> Result<AuthUser, Response> {
    let user = fuel_user(state, headers, permission).await?;
    require_csrf(headers)?;
    if idempotency_key(headers).is_none() {
        return Err(fuel_error(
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
        .ok_or_else(|| fuel_error(headers, StatusCode::FORBIDDEN, "finance_csrf_required"))
}

fn company_scope(user: &AuthUser) -> Result<String, Response> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "missing_company_scope"))
}

fn fuel_error(headers: &HeaderMap, status: StatusCode, code: &'static str) -> Response {
    api_error_with_correlation(
        status,
        code,
        correlation_id_from_headers(headers).as_deref(),
    )
}

fn normalize_fuel_mutation(request: FuelMutation) -> Result<NormalizedFuelMutation, &'static str> {
    let transaction_number = required_text(request.transaction_number, "missing_fuel_transaction")?;
    let gallons = parse_money(request.gallons.as_deref()).ok_or("missing_fuel_gallons")?;
    let total_amount =
        parse_money(request.total_amount.as_deref()).unwrap_or_else(|| BigDecimal::from(0));
    let evidence = FuelTransactionEvidence {
        fuel_id: Uuid::nil(),
        fuel_card_transaction_id: request.fuel_card_transaction_id.clone(),
        unit_id: request.unit_id,
        driver_id: request.driver_id,
        load_id: request.load_id,
        jurisdiction: blank_none(request.jurisdiction.clone()),
        gallons: gallons.clone(),
        duplicate: false,
        receipt_attached: request.receipt_attached.unwrap_or(false),
    };
    let blockers: Vec<String> = fuel_transaction_blockers(&evidence)
        .into_iter()
        .map(str::to_string)
        .collect();
    Ok(NormalizedFuelMutation {
        transaction_number,
        fuel_card_transaction_id: blank_none(request.fuel_card_transaction_id),
        fuel_card_last_four: blank_none(request.fuel_card_last_four),
        unit_id: request.unit_id,
        unit_number: blank_none(request.unit_number),
        driver_id: request.driver_id,
        driver_name: blank_none(request.driver_name),
        load_id: request.load_id,
        load_number: blank_none(request.load_number),
        transaction_date: blank_none(request.transaction_date),
        jurisdiction: evidence.jurisdiction,
        gallons,
        total_amount,
        status: request.status.unwrap_or_else(|| {
            if blockers.is_empty() {
                "ifta_ready".to_string()
            } else {
                "exception".to_string()
            }
        }),
        source: blank_none(request.source).unwrap_or_else(|| "manual_receipt".to_string()),
        receipt_attached: evidence.receipt_attached,
        ifta_ready: request.ifta_ready.unwrap_or_else(|| blockers.is_empty()),
        blockers,
        reason: blank_none(request.reason),
    })
}

fn merge_fuel_mutation(
    existing: &FuelRow,
    request: FuelMutation,
) -> Result<NormalizedFuelMutation, &'static str> {
    normalize_fuel_mutation(FuelMutation {
        transaction_number: request
            .transaction_number
            .or(Some(existing.transaction_number.clone())),
        fuel_card_transaction_id: request
            .fuel_card_transaction_id
            .or(existing.fuel_card_transaction_id.clone()),
        fuel_card_last_four: request
            .fuel_card_last_four
            .or(existing.fuel_card_last_four.clone()),
        unit_id: request.unit_id.or(existing.unit_id),
        unit_number: request.unit_number.or(existing.unit_number.clone()),
        driver_id: request.driver_id.or(existing.driver_id),
        driver_name: request.driver_name.or(existing.driver_name.clone()),
        load_id: request.load_id.or(existing.load_id),
        load_number: request.load_number.or(existing.load_number.clone()),
        transaction_date: request
            .transaction_date
            .or(existing.transaction_date.clone()),
        jurisdiction: request.jurisdiction.or(existing.jurisdiction.clone()),
        gallons: request.gallons.or(Some(existing.gallons.to_string())),
        total_amount: request
            .total_amount
            .or(Some(existing.total_amount.to_string())),
        status: request.status.or(Some(existing.status.clone())),
        source: request.source.or(Some(existing.source.clone())),
        receipt_attached: request.receipt_attached.or(Some(existing.receipt_attached)),
        ifta_ready: request.ifta_ready,
        reason: request.reason,
    })
}

async fn insert_fuel_row(
    db: &sqlx::PgPool,
    company: &str,
    id: Uuid,
    normalized: &NormalizedFuelMutation,
    headers: &HeaderMap,
    user: &AuthUser,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into finance_fuel_transactions (
            id, company_name, transaction_number, fuel_card_transaction_id, fuel_card_last_four,
            unit_id, unit_number, driver_id, driver_name, load_id, load_number, transaction_date,
            jurisdiction, gallons, total_amount, status, source, receipt_attached, ifta_ready,
            blockers, created_by_user_id, idempotency_key, request_hash
        )
        values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,$21,$22,$23)
        "#,
    )
    .bind(id)
    .bind(company)
    .bind(&normalized.transaction_number)
    .bind(&normalized.fuel_card_transaction_id)
    .bind(&normalized.fuel_card_last_four)
    .bind(normalized.unit_id)
    .bind(&normalized.unit_number)
    .bind(normalized.driver_id)
    .bind(&normalized.driver_name)
    .bind(normalized.load_id)
    .bind(&normalized.load_number)
    .bind(&normalized.transaction_date)
    .bind(&normalized.jurisdiction)
    .bind(&normalized.gallons)
    .bind(&normalized.total_amount)
    .bind(&normalized.status)
    .bind(&normalized.source)
    .bind(normalized.receipt_attached)
    .bind(normalized.ifta_ready)
    .bind(&normalized.blockers)
    .bind(user.id)
    .bind(idempotency_key(headers))
    .bind(request_hash(&format!(
        "{}:{}",
        company, normalized.transaction_number
    )))
    .execute(db)
    .await?;
    insert_fuel_version(
        db,
        company,
        id,
        1,
        "finance_fuel_import",
        normalized.reason.as_deref(),
        user,
    )
    .await
}

async fn fetch_fuel_row(
    db: &sqlx::PgPool,
    company: &str,
    id: Uuid,
) -> Result<Option<FuelRow>, sqlx::Error> {
    sqlx::query_as::<_, FuelRow>(FUEL_SELECT_SQL)
        .bind(company)
        .bind(id)
        .fetch_optional(db)
        .await
}

async fn fetch_fuel_rows(
    db: &sqlx::PgPool,
    company: &str,
    limit: i64,
) -> Result<Vec<FuelRow>, sqlx::Error> {
    sqlx::query_as::<_, FuelRow>(
        r#"
        select id, transaction_number, fuel_card_transaction_id, fuel_card_last_four,
               unit_id, unit_number, driver_id, driver_name, load_id, load_number,
               transaction_date, jurisdiction, gallons, total_amount, status, source,
               receipt_attached, ifta_ready, blockers, version, created_at, updated_at
        from finance_fuel_transactions
        where company_name = $1
        order by updated_at desc, id
        limit $2
        "#,
    )
    .bind(company)
    .bind(limit)
    .fetch_all(db)
    .await
}

const FUEL_SELECT_SQL: &str = r#"
select id, transaction_number, fuel_card_transaction_id, fuel_card_last_four,
       unit_id, unit_number, driver_id, driver_name, load_id, load_number,
       transaction_date, jurisdiction, gallons, total_amount, status, source,
       receipt_attached, ifta_ready, blockers, version, created_at, updated_at
from finance_fuel_transactions
where company_name = $1 and id = $2
limit 1
"#;

async fn fuel_duplicate(
    db: &sqlx::PgPool,
    company: &str,
    excluded_id: Option<Uuid>,
    transaction_number: &str,
) -> Result<bool, sqlx::Error> {
    let count: i64 = sqlx::query_scalar(
        r#"
        select count(*)
        from finance_fuel_transactions
        where company_name=$1 and lower(transaction_number)=lower($2)
          and ($3::uuid is null or id <> $3)
        "#,
    )
    .bind(company)
    .bind(transaction_number)
    .bind(excluded_id)
    .fetch_one(db)
    .await?;
    Ok(count > 0)
}

async fn insert_fuel_version(
    db: &sqlx::PgPool,
    company: &str,
    fuel_id: Uuid,
    version: i32,
    operation: &str,
    reason: Option<&str>,
    user: &AuthUser,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into finance_fuel_transaction_versions (
            id, company_name, fuel_id, version, snapshot, changed_by_user_id,
            change_reason, operation
        )
        select $1, company_name, id, $3, to_jsonb(finance_fuel_transactions.*), $4, $5, $6
        from finance_fuel_transactions
        where company_name=$2 and id=$7
        on conflict (company_name, fuel_id, version) do nothing
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company)
    .bind(version)
    .bind(user.id)
    .bind(reason)
    .bind(operation)
    .bind(fuel_id)
    .execute(db)
    .await
    .map(|_| ())
}

async fn audit_fuel(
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
            "finance_fuel",
            filters,
            result_count,
            duration_ms,
        )
        .for_company(Some(company))
        .with_route(route)
        .with_operation(operation)
        .with_record(
            Some("finance_fuel_transaction"),
            record_id.map(|id| id.to_string()).as_deref(),
        )
        .with_correlation_id(correlation_id_from_headers(headers).as_deref()),
    )
    .await
}

fn fuel_json(row: &FuelRow, can_view_restricted: bool) -> Value {
    let presentation = FuelTransactionPresentation {
        fuel_id: row.id,
        transaction_number: row.transaction_number.clone(),
        unit_number: row.unit_number.clone(),
        driver_name: row.driver_name.clone(),
        fuel_card_last_four: row.fuel_card_last_four.clone(),
        gallons: row.gallons.clone(),
        total_amount: row.total_amount.clone(),
        status: row.status.clone(),
    };
    let mut value =
        redact_fuel_transaction_for_restricted_permission(&presentation, can_view_restricted);
    if let Some(object) = value.as_object_mut() {
        object.insert(
            "fuel_card_transaction_id".to_string(),
            if can_view_restricted {
                json!(row.fuel_card_transaction_id)
            } else {
                Value::Null
            },
        );
        object.insert("unit_id".to_string(), json!(row.unit_id));
        object.insert(
            "driver_id".to_string(),
            if can_view_restricted {
                json!(row.driver_id)
            } else {
                Value::Null
            },
        );
        object.insert("load_id".to_string(), json!(row.load_id));
        object.insert("load_number".to_string(), json!(row.load_number));
        object.insert("transaction_date".to_string(), json!(row.transaction_date));
        object.insert("jurisdiction".to_string(), json!(row.jurisdiction));
        object.insert("source".to_string(), json!(row.source));
        object.insert("receipt_attached".to_string(), json!(row.receipt_attached));
        object.insert("ifta_ready".to_string(), json!(row.ifta_ready));
        object.insert("blockers".to_string(), json!(row.blockers));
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
    fn finance_fuel_routes_require_import_update_guards_and_docs() {
        let source = include_str!("finance_fuel.rs");
        let docs = include_str!("../../../apiroutes.md");
        for required in [
            "finance_fuel_routes",
            "GET /api/finance/fuel",
            "GET /api/finance/fuel/:fuel_id",
            "POST /api/finance/fuel/import/validate",
            "POST /api/finance/fuel/import",
            "PATCH /api/finance/fuel/:fuel_id",
            "GET /api/finance/fuel/export",
            "FINANCE_FUEL_READ",
            "FINANCE_FUEL_WRITE",
            "FINANCE_FUEL_IMPORT",
            "FINANCE_FUEL_EXPORT",
            "FINANCE_FUEL_RESTRICTED",
            "finance.v1",
            "idempotency-key",
            "finance_fuel_duplicate_transaction",
            "finance_fuel_import_validation_failed",
            "fuel_restricted",
        ] {
            assert!(
                source.contains(required),
                "missing Fuel source contract {required}"
            );
            assert!(
                docs.contains(required),
                "missing Fuel docs contract {required}"
            );
        }
    }

    #[test]
    fn fuel_mutation_defaults_unmatched_rows_to_exceptions() {
        let normalized = normalize_fuel_mutation(FuelMutation {
            transaction_number: Some("TXN-1".to_string()),
            gallons: Some("25".to_string()),
            jurisdiction: Some("TX".to_string()),
            ..FuelMutation::default()
        })
        .expect("normalized fuel transaction");

        assert_eq!(normalized.status, "exception");
        assert!(normalized
            .blockers
            .contains(&"missing_unit_match".to_string()));
        assert!(normalized
            .blockers
            .contains(&"missing_load_match".to_string()));
        assert!(normalized
            .blockers
            .contains(&"missing_receipt_evidence".to_string()));
    }
}
