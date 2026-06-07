use std::{collections::HashMap, str::FromStr, time::Instant};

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
            has_permission, FINANCE_RATES_APPROVE, FINANCE_RATES_EXPORT, FINANCE_RATES_MARGIN,
            FINANCE_RATES_READ, FINANCE_RATES_WRITE,
        },
    },
    search::audit::{correlation_id_from_headers, write_search_audit, SearchAuditEvent},
    state::AppState,
};

const FINANCE_CSRF_HEADER: &str = "x-sabertms-csrf";
const FINANCE_CSRF_TOKEN: &str = "finance.v1";
const IDEMPOTENCY_HEADER: &str = "idempotency-key";

pub fn finance_rate_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_finance_rates).post(create_finance_rate))
        .route("/export", get(export_finance_rates))
        .route("/import/validate", post(validate_finance_rate_import))
        .route("/import", post(import_finance_rates))
        .route(
            "/:rate_id",
            get(get_finance_rate).patch(update_finance_rate),
        )
}

#[derive(Debug, Deserialize)]
struct FinanceRateQuery {
    customer: Option<String>,
    carrier: Option<String>,
    lane: Option<String>,
    equipment: Option<String>,
    effective_status: Option<String>,
    approval_state: Option<String>,
    q: Option<String>,
    limit: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct FinanceRateMutation {
    customer_id: Option<Uuid>,
    customer_name: Option<String>,
    carrier_id: Option<Uuid>,
    carrier_name: Option<String>,
    origin: Option<String>,
    destination: Option<String>,
    equipment: Option<String>,
    mode: Option<String>,
    service_level: Option<String>,
    currency: Option<String>,
    sell_amount: Option<String>,
    cost_amount: Option<String>,
    effective_date: Option<String>,
    expiration_date: Option<String>,
    approval_state: Option<String>,
    effective_status: Option<String>,
    notes: Option<String>,
    reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FinanceRateImportRequest {
    csv: String,
    validation_token: Option<String>,
    idempotency_key: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
struct FinanceRateRow {
    id: Uuid,
    customer_name: String,
    carrier_name: Option<String>,
    origin: String,
    destination: String,
    equipment: String,
    mode: String,
    service_level: Option<String>,
    currency: String,
    sell_amount: BigDecimal,
    cost_amount: Option<BigDecimal>,
    margin_amount: Option<BigDecimal>,
    margin_percent: Option<BigDecimal>,
    effective_date: NaiveDate,
    expiration_date: Option<NaiveDate>,
    effective_status: String,
    approval_state: String,
    version: i32,
    source: String,
    notes: Option<String>,
    created_at: chrono::DateTime<Utc>,
    updated_at: chrono::DateTime<Utc>,
}

async fn list_finance_rates(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FinanceRateQuery>,
) -> Response {
    let started = Instant::now();
    let user = match finance_rates_user(&state, &headers, FINANCE_RATES_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_rates_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let limit = query.limit.unwrap_or(100).clamp(1, 250);
    let rows = sqlx::query_as::<_, FinanceRateRow>(
        r#"
        select id, customer_name, carrier_name, origin, destination, equipment, mode,
               service_level, currency, sell_amount, cost_amount, margin_amount, margin_percent,
               effective_date, expiration_date, effective_status, approval_state, version,
               source, notes, created_at, updated_at
        from finance_rates
        where company_name = $1
          and archived_at is null
          and ($2::text is null or lower(customer_name) like '%' || lower($2) || '%')
          and ($3::text is null or lower(coalesce(carrier_name, '')) like '%' || lower($3) || '%')
          and ($4::text is null or lower(origin || ' ' || destination) like '%' || lower($4) || '%')
          and ($5::text is null or lower(equipment) = lower($5))
          and ($6::text is null or effective_status = $6)
          and ($7::text is null or approval_state = $7)
          and ($8::text is null or lower(customer_name || ' ' || coalesce(carrier_name, '') || ' ' || origin || ' ' || destination || ' ' || equipment) like '%' || lower($8) || '%')
        order by effective_date desc, updated_at desc, id
        limit $9
        "#,
    )
    .bind(&company)
    .bind(blank_none(query.customer))
    .bind(blank_none(query.carrier))
    .bind(blank_none(query.lane))
    .bind(blank_none(query.equipment))
    .bind(blank_none(query.effective_status))
    .bind(blank_none(query.approval_state))
    .bind(blank_none(query.q))
    .bind(limit)
    .fetch_all(db)
    .await;

    let rows = match rows {
        Ok(rows) => rows,
        Err(_) => {
            return finance_rates_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_rate_query_failed",
            )
        }
    };

    let can_view_margin = has_permission(&user, FINANCE_RATES_MARGIN);
    let records: Vec<Value> = rows
        .iter()
        .map(|row| finance_rate_json(row, can_view_margin))
        .collect();

    let _ = audit_finance_rate(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/rates",
        "finance_rate_list",
        None,
        json!({"limit": limit}),
        records.len(),
        started.elapsed().as_millis(),
    )
    .await;

    Json(json!({
        "records": records,
        "count": records.len(),
        "permissions": {
            "can_write": has_permission(&user, FINANCE_RATES_WRITE),
            "can_approve": has_permission(&user, FINANCE_RATES_APPROVE),
            "can_view_margin": can_view_margin,
            "can_export": has_permission(&user, FINANCE_RATES_EXPORT)
        },
        "empty_state": if records.is_empty() { Some("No rates") } else { None }
    }))
    .into_response()
}

async fn get_finance_rate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(rate_id): Path<Uuid>,
) -> Response {
    let user = match finance_rates_user(&state, &headers, FINANCE_RATES_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_rates_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let row = fetch_rate_row(db, &company, rate_id).await;
    let row = match row {
        Ok(Some(row)) => row,
        Ok(None) => {
            return finance_rates_error(&headers, StatusCode::NOT_FOUND, "finance_rate_not_found")
        }
        Err(_) => {
            return finance_rates_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_rate_query_failed",
            )
        }
    };

    let versions = sqlx::query_scalar::<_, Value>(
        r#"
        select coalesce(jsonb_agg(jsonb_build_object(
            'version', version,
            'operation', operation,
            'change_reason', change_reason,
            'created_at', created_at
        ) order by version desc), '[]'::jsonb)
        from finance_rate_versions
        where company_name = $1 and rate_id = $2
        "#,
    )
    .bind(&company)
    .bind(rate_id)
    .fetch_one(db)
    .await
    .unwrap_or_else(|_| json!([]));

    Json(json!({
        "rate": finance_rate_json(&row, has_permission(&user, FINANCE_RATES_MARGIN)),
        "version_history": versions
    }))
    .into_response()
}

async fn create_finance_rate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<FinanceRateMutation>,
) -> Response {
    let started = Instant::now();
    let user = match finance_rates_mutation_user(&state, &headers, FINANCE_RATES_WRITE, true).await
    {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_rates_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let normalized = match normalize_rate_mutation(request) {
        Ok(rate) => rate,
        Err(code) => return finance_rates_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    if rate_duplicate_or_overlap(db, &company, None, &normalized)
        .await
        .unwrap_or(true)
    {
        return finance_rates_error(&headers, StatusCode::CONFLICT, "finance_rate_overlap");
    }

    let id = Uuid::new_v4();
    let margin = margin_values(
        normalized.sell_amount.clone(),
        normalized.cost_amount.clone(),
    );
    let inserted = sqlx::query(
        r#"
        insert into finance_rates (
            id, company_name, customer_id, customer_name, carrier_id, carrier_name, origin,
            destination, equipment, mode, service_level, currency, sell_amount, cost_amount,
            margin_amount, margin_percent, effective_date, expiration_date, effective_status,
            approval_state, source, notes, created_by_user_id
        )
        values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,'manual',$21,$22)
        "#,
    )
    .bind(id)
    .bind(&company)
    .bind(normalized.customer_id)
    .bind(&normalized.customer_name)
    .bind(normalized.carrier_id)
    .bind(&normalized.carrier_name)
    .bind(&normalized.origin)
    .bind(&normalized.destination)
    .bind(&normalized.equipment)
    .bind(&normalized.mode)
    .bind(&normalized.service_level)
    .bind(&normalized.currency)
    .bind(&normalized.sell_amount)
    .bind(&normalized.cost_amount)
    .bind(&margin.0)
    .bind(&margin.1)
    .bind(normalized.effective_date)
    .bind(normalized.expiration_date)
    .bind(&normalized.effective_status)
    .bind(&normalized.approval_state)
    .bind(&normalized.notes)
    .bind(user.id)
    .execute(db)
    .await;

    if inserted.is_err() {
        return finance_rates_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_rate_create_failed",
        );
    }

    let _ = insert_rate_version(
        db,
        &company,
        id,
        1,
        "finance_rate_create",
        normalized.reason.as_deref(),
        &user,
    )
    .await;
    if audit_finance_rate(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/rates",
        "finance_rate_create",
        Some(id),
        json!({"idempotency_key": idempotency_key(&headers)}),
        1,
        started.elapsed().as_millis(),
    )
    .await
    .is_err()
    {
        return finance_rates_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_rate_audit_failed",
        );
    }

    Json(json!({"rate_id": id, "created": true})).into_response()
}

async fn update_finance_rate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(rate_id): Path<Uuid>,
    Json(request): Json<FinanceRateMutation>,
) -> Response {
    let started = Instant::now();
    let user = match finance_rates_mutation_user(&state, &headers, FINANCE_RATES_WRITE, false).await
    {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_rates_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(existing) = fetch_rate_row(db, &company, rate_id).await.unwrap_or(None) else {
        return finance_rates_error(&headers, StatusCode::NOT_FOUND, "finance_rate_not_found");
    };
    if promotes_active(&request) && !has_permission(&user, FINANCE_RATES_APPROVE) {
        return finance_rates_error(
            &headers,
            StatusCode::FORBIDDEN,
            "finance_rate_approval_required",
        );
    }

    let merged = match merge_rate_mutation(&existing, request) {
        Ok(rate) => rate,
        Err(code) => return finance_rates_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    if rate_duplicate_or_overlap(db, &company, Some(rate_id), &merged)
        .await
        .unwrap_or(true)
    {
        return finance_rates_error(&headers, StatusCode::CONFLICT, "finance_rate_overlap");
    }
    let margin = margin_values(merged.sell_amount.clone(), merged.cost_amount.clone());
    let approval_user = if merged.approval_state == "approved" {
        Some(user.id)
    } else {
        None
    };

    let updated = sqlx::query(
        r#"
        update finance_rates
        set customer_id=$3, customer_name=$4, carrier_id=$5, carrier_name=$6, origin=$7,
            destination=$8, equipment=$9, mode=$10, service_level=$11, currency=$12,
            sell_amount=$13, cost_amount=$14, margin_amount=$15, margin_percent=$16,
            effective_date=$17, expiration_date=$18, effective_status=$19,
            approval_state=$20, notes=$21, approved_by_user_id=coalesce($22, approved_by_user_id),
            approved_at=case when $22::uuid is not null then now() else approved_at end,
            version=version + 1, updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(rate_id)
    .bind(merged.customer_id)
    .bind(&merged.customer_name)
    .bind(merged.carrier_id)
    .bind(&merged.carrier_name)
    .bind(&merged.origin)
    .bind(&merged.destination)
    .bind(&merged.equipment)
    .bind(&merged.mode)
    .bind(&merged.service_level)
    .bind(&merged.currency)
    .bind(&merged.sell_amount)
    .bind(&merged.cost_amount)
    .bind(&margin.0)
    .bind(&margin.1)
    .bind(merged.effective_date)
    .bind(merged.expiration_date)
    .bind(&merged.effective_status)
    .bind(&merged.approval_state)
    .bind(&merged.notes)
    .bind(approval_user)
    .execute(db)
    .await;

    if updated.is_err() {
        return finance_rates_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_rate_update_failed",
        );
    }

    let operation = if merged.approval_state == "approved" {
        "finance_rate_approve"
    } else if merged.approval_state == "rejected" {
        "finance_rate_reject"
    } else if merged.effective_status == "archived" {
        "finance_rate_archive"
    } else {
        "finance_rate_update"
    };
    let _ = insert_rate_version(
        db,
        &company,
        rate_id,
        existing.version + 1,
        operation,
        merged.reason.as_deref(),
        &user,
    )
    .await;
    if audit_finance_rate(
        db,
        &headers,
        &user,
        &company,
        "PATCH /api/finance/rates/:rate_id",
        operation,
        Some(rate_id),
        json!({"changed": true}),
        1,
        started.elapsed().as_millis(),
    )
    .await
    .is_err()
    {
        return finance_rates_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_rate_audit_failed",
        );
    }

    Json(json!({"rate_id": rate_id, "updated": true})).into_response()
}

async fn validate_finance_rate_import(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<FinanceRateImportRequest>,
) -> Response {
    let user = match finance_rates_mutation_user(&state, &headers, FINANCE_RATES_WRITE, false).await
    {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_rates_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let parsed = parse_rate_csv(&request.csv);
    let valid = parsed.errors.is_empty();
    let token = valid.then(|| validation_token(&company, &request.csv));

    if let Some(token) = &token {
        let _ = sqlx::query(
            r#"
            insert into finance_rate_import_batches (
                id, company_name, validation_token, request_hash, accepted_count,
                rejected_count, status, response_snapshot, created_by_user_id
            )
            values ($1,$2,$3,$4,$5,0,'validated',$6,$7)
            on conflict (company_name, validation_token) do update
            set accepted_count = excluded.accepted_count,
                rejected_count = excluded.rejected_count,
                response_snapshot = excluded.response_snapshot
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(&company)
        .bind(token)
        .bind(request_hash(&request.csv))
        .bind(parsed.rows.len() as i32)
        .bind(json!({"headers": parsed.headers, "accepted_count": parsed.rows.len()}))
        .bind(user.id)
        .execute(db)
        .await;
    }

    Json(json!({
        "validation_only": true,
        "valid": valid,
        "validation_token": token,
        "accepted_count": parsed.rows.len(),
        "rejected_count": parsed.errors.len(),
        "errors": parsed.errors
    }))
    .into_response()
}

async fn import_finance_rates(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<FinanceRateImportRequest>,
) -> Response {
    let started = Instant::now();
    let user = match finance_rates_mutation_user(&state, &headers, FINANCE_RATES_WRITE, true).await
    {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_rates_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(import_token) = request
        .validation_token
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    else {
        return finance_rates_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "finance_rate_validation_token_required",
        );
    };
    if import_token != validation_token(&company, &request.csv) {
        return finance_rates_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "finance_rate_validation_token_invalid",
        );
    }
    let parsed = parse_rate_csv(&request.csv);
    if !parsed.errors.is_empty() {
        return finance_rates_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "finance_rate_import_validation_failed",
        );
    }

    let mut created = Vec::new();
    for row in parsed.rows {
        if rate_duplicate_or_overlap(db, &company, None, &row)
            .await
            .unwrap_or(true)
        {
            continue;
        }
        let id = Uuid::new_v4();
        let margin = margin_values(row.sell_amount.clone(), row.cost_amount.clone());
        let inserted = sqlx::query(
            r#"
            insert into finance_rates (
                id, company_name, customer_name, carrier_name, origin, destination,
                equipment, mode, currency, sell_amount, cost_amount, margin_amount,
                margin_percent, effective_date, expiration_date, effective_status,
                approval_state, source, notes, created_by_user_id
            )
            values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,'pending','pending','import',$16,$17)
            "#,
        )
        .bind(id)
        .bind(&company)
        .bind(&row.customer_name)
        .bind(&row.carrier_name)
        .bind(&row.origin)
        .bind(&row.destination)
        .bind(&row.equipment)
        .bind(&row.mode)
        .bind(&row.currency)
        .bind(&row.sell_amount)
        .bind(&row.cost_amount)
        .bind(&margin.0)
        .bind(&margin.1)
        .bind(row.effective_date)
        .bind(row.expiration_date)
        .bind(&row.notes)
        .bind(user.id)
        .execute(db)
        .await;
        if inserted.is_ok() {
            let _ =
                insert_rate_version(db, &company, id, 1, "finance_rate_import", None, &user).await;
            created.push(id);
        }
    }

    let response = json!({
        "validation_only": false,
        "imported": true,
        "validation_token": import_token,
        "idempotency_key": idempotency_key(&headers).or(request.idempotency_key),
        "created_count": created.len(),
        "created_rate_ids": created
    });

    let _ = audit_finance_rate(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/rates/import",
        "finance_rate_import",
        None,
        json!({"validation_token": import_token, "created_count": response["created_count"]}),
        response["created_count"].as_u64().unwrap_or(0) as usize,
        started.elapsed().as_millis(),
    )
    .await;

    (StatusCode::CREATED, Json(response)).into_response()
}

async fn export_finance_rates(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FinanceRateQuery>,
) -> Response {
    let user = match finance_rates_user(&state, &headers, FINANCE_RATES_EXPORT).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_rates_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let rows = sqlx::query_as::<_, FinanceRateRow>(
        r#"
        select id, customer_name, carrier_name, origin, destination, equipment, mode,
               service_level, currency, sell_amount, cost_amount, margin_amount, margin_percent,
               effective_date, expiration_date, effective_status, approval_state, version,
               source, notes, created_at, updated_at
        from finance_rates
        where company_name = $1 and archived_at is null
        order by effective_date desc, updated_at desc, id
        limit 10000
        "#,
    )
    .bind(&company)
    .fetch_all(db)
    .await;
    let rows = match rows {
        Ok(rows) => rows,
        Err(_) => {
            return finance_rates_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_rate_export_failed",
            )
        }
    };

    let can_view_margin = has_permission(&user, FINANCE_RATES_MARGIN);
    let mut csv = String::from("Rate ID,Customer,Carrier,Origin,Destination,Equipment,Mode,Sell Amount,Cost Amount,Margin Percent,Effective Date,Expiration Date,Status,Approval,Version\n");
    for row in &rows {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}\n",
            row.id,
            csv_cell(&row.customer_name),
            csv_cell(row.carrier_name.as_deref().unwrap_or("")),
            csv_cell(&row.origin),
            csv_cell(&row.destination),
            csv_cell(&row.equipment),
            csv_cell(&row.mode),
            row.sell_amount,
            if can_view_margin {
                row.cost_amount
                    .as_ref()
                    .map(ToString::to_string)
                    .unwrap_or_default()
            } else {
                "[redacted]".to_string()
            },
            if can_view_margin {
                row.margin_percent
                    .as_ref()
                    .map(ToString::to_string)
                    .unwrap_or_default()
            } else {
                "[redacted]".to_string()
            },
            row.effective_date,
            row.expiration_date
                .map(|d| d.to_string())
                .unwrap_or_default(),
            row.effective_status,
            row.approval_state,
            row.version
        ));
    }
    let _ = audit_finance_rate(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/rates/export",
        "finance_rate_export",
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
                HeaderValue::from_static("attachment; filename=\"finance-rates.csv\""),
            ),
        ],
        csv,
    )
        .into_response()
}

#[derive(Clone)]
struct NormalizedRateMutation {
    customer_id: Option<Uuid>,
    customer_name: String,
    carrier_id: Option<Uuid>,
    carrier_name: Option<String>,
    origin: String,
    destination: String,
    equipment: String,
    mode: String,
    service_level: Option<String>,
    currency: String,
    sell_amount: BigDecimal,
    cost_amount: Option<BigDecimal>,
    effective_date: NaiveDate,
    expiration_date: Option<NaiveDate>,
    effective_status: String,
    approval_state: String,
    notes: Option<String>,
    reason: Option<String>,
}

struct ParsedRateCsv {
    headers: Vec<String>,
    rows: Vec<NormalizedRateMutation>,
    errors: Vec<Value>,
}

async fn finance_rates_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
) -> Result<AuthUser, Response> {
    let user = require_user(state, headers).await?;
    if !has_permission(&user, permission) {
        return Err(finance_rates_error(
            headers,
            StatusCode::FORBIDDEN,
            "forbidden",
        ));
    }
    Ok(user)
}

async fn finance_rates_mutation_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
    require_idempotency: bool,
) -> Result<AuthUser, Response> {
    let user = finance_rates_user(state, headers, permission).await?;
    require_csrf(headers)?;
    if require_idempotency && idempotency_key(headers).is_none() {
        return Err(finance_rates_error(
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
        .ok_or_else(|| finance_rates_error(headers, StatusCode::FORBIDDEN, "finance_csrf_required"))
}

fn company_scope(user: &AuthUser) -> Result<String, Response> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|company| !company.is_empty())
        .map(str::to_string)
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "missing_company_scope"))
}

fn finance_rates_error(headers: &HeaderMap, status: StatusCode, code: &'static str) -> Response {
    api_error_with_correlation(
        status,
        code,
        correlation_id_from_headers(headers).as_deref(),
    )
}

async fn fetch_rate_row(
    db: &sqlx::PgPool,
    company: &str,
    rate_id: Uuid,
) -> Result<Option<FinanceRateRow>, sqlx::Error> {
    sqlx::query_as::<_, FinanceRateRow>(
        r#"
        select id, customer_name, carrier_name, origin, destination, equipment, mode,
               service_level, currency, sell_amount, cost_amount, margin_amount, margin_percent,
               effective_date, expiration_date, effective_status, approval_state, version,
               source, notes, created_at, updated_at
        from finance_rates
        where company_name = $1 and id = $2 and archived_at is null
        limit 1
        "#,
    )
    .bind(company)
    .bind(rate_id)
    .fetch_optional(db)
    .await
}

fn finance_rate_json(row: &FinanceRateRow, can_view_margin: bool) -> Value {
    json!({
        "rate_id": row.id,
        "customer": row.customer_name,
        "carrier": row.carrier_name,
        "lane": format!("{} -> {}", row.origin, row.destination),
        "origin": row.origin,
        "destination": row.destination,
        "equipment": row.equipment,
        "mode": row.mode,
        "service_level": row.service_level,
        "currency": row.currency,
        "sell_amount": row.sell_amount.to_string(),
        "cost_amount": if can_view_margin { row.cost_amount.as_ref().map(ToString::to_string) } else { None },
        "margin_amount": if can_view_margin { row.margin_amount.as_ref().map(ToString::to_string) } else { None },
        "margin_percent": if can_view_margin { row.margin_percent.as_ref().map(ToString::to_string) } else { None },
        "effective_date": row.effective_date,
        "expiration_date": row.expiration_date,
        "effective_status": row.effective_status,
        "approval_state": row.approval_state,
        "version": row.version,
        "source": row.source,
        "notes": row.notes,
        "redaction_state": if can_view_margin { "full" } else { "financial_restricted" },
        "created_at": row.created_at,
        "updated_at": row.updated_at
    })
}

fn normalize_rate_mutation(
    request: FinanceRateMutation,
) -> Result<NormalizedRateMutation, &'static str> {
    let customer_name = required_text(request.customer_name, "missing_rate_customer")?;
    let origin = required_text(request.origin, "missing_rate_origin")?;
    let destination = required_text(request.destination, "missing_rate_destination")?;
    let equipment = required_text(request.equipment, "missing_rate_equipment")?;
    let sell_amount =
        parse_money(request.sell_amount.as_deref()).ok_or("missing_rate_sell_amount")?;
    let cost_amount = parse_money(request.cost_amount.as_deref());
    let effective_date =
        parse_date(request.effective_date.as_deref()).ok_or("missing_rate_effective_date")?;
    let expiration_date = parse_date(request.expiration_date.as_deref());
    if expiration_date.is_some_and(|expiration| expiration < effective_date) {
        return Err("invalid_rate_date_window");
    }
    let approval_state = request
        .approval_state
        .unwrap_or_else(|| "pending".to_string());
    if !matches!(approval_state.as_str(), "pending" | "approved" | "rejected") {
        return Err("invalid_rate_approval_state");
    }
    let effective_status = request
        .effective_status
        .unwrap_or_else(|| "pending".to_string());
    if !matches!(
        effective_status.as_str(),
        "draft" | "pending" | "active" | "expired" | "archived"
    ) {
        return Err("invalid_rate_effective_status");
    }

    Ok(NormalizedRateMutation {
        customer_id: request.customer_id,
        customer_name,
        carrier_id: request.carrier_id,
        carrier_name: blank_none(request.carrier_name),
        origin,
        destination,
        equipment,
        mode: blank_none(request.mode).unwrap_or_else(|| "truckload".to_string()),
        service_level: blank_none(request.service_level),
        currency: blank_none(request.currency).unwrap_or_else(|| "USD".to_string()),
        sell_amount,
        cost_amount,
        effective_date,
        expiration_date,
        effective_status,
        approval_state,
        notes: blank_none(request.notes),
        reason: blank_none(request.reason),
    })
}

fn merge_rate_mutation(
    existing: &FinanceRateRow,
    request: FinanceRateMutation,
) -> Result<NormalizedRateMutation, &'static str> {
    normalize_rate_mutation(FinanceRateMutation {
        customer_id: request.customer_id,
        customer_name: request
            .customer_name
            .or(Some(existing.customer_name.clone())),
        carrier_id: request.carrier_id,
        carrier_name: request.carrier_name.or(existing.carrier_name.clone()),
        origin: request.origin.or(Some(existing.origin.clone())),
        destination: request.destination.or(Some(existing.destination.clone())),
        equipment: request.equipment.or(Some(existing.equipment.clone())),
        mode: request.mode.or(Some(existing.mode.clone())),
        service_level: request.service_level.or(existing.service_level.clone()),
        currency: request.currency.or(Some(existing.currency.clone())),
        sell_amount: request
            .sell_amount
            .or(Some(existing.sell_amount.to_string())),
        cost_amount: request
            .cost_amount
            .or_else(|| existing.cost_amount.as_ref().map(ToString::to_string)),
        effective_date: request
            .effective_date
            .or(Some(existing.effective_date.to_string())),
        expiration_date: request
            .expiration_date
            .or_else(|| existing.expiration_date.map(|date| date.to_string())),
        approval_state: request
            .approval_state
            .or(Some(existing.approval_state.clone())),
        effective_status: request
            .effective_status
            .or(Some(existing.effective_status.clone())),
        notes: request.notes.or(existing.notes.clone()),
        reason: request.reason,
    })
}

async fn rate_duplicate_or_overlap(
    db: &sqlx::PgPool,
    company: &str,
    excluded_id: Option<Uuid>,
    rate: &NormalizedRateMutation,
) -> Result<bool, sqlx::Error> {
    let count: i64 = sqlx::query_scalar(
        r#"
        select count(*)
        from finance_rates
        where company_name = $1
          and archived_at is null
          and ($2::uuid is null or id <> $2)
          and lower(customer_name) = lower($3)
          and lower(coalesce(carrier_name, '')) = lower(coalesce($4, ''))
          and lower(origin) = lower($5)
          and lower(destination) = lower($6)
          and lower(equipment) = lower($7)
          and (
              effective_date = $8
              or (
                  effective_status = 'active'
                  and effective_date <= coalesce($9, date '9999-12-31')
                  and coalesce(expiration_date, date '9999-12-31') >= $8
              )
          )
        "#,
    )
    .bind(company)
    .bind(excluded_id)
    .bind(&rate.customer_name)
    .bind(&rate.carrier_name)
    .bind(&rate.origin)
    .bind(&rate.destination)
    .bind(&rate.equipment)
    .bind(rate.effective_date)
    .bind(rate.expiration_date)
    .fetch_one(db)
    .await?;

    Ok(count > 0)
}

async fn insert_rate_version(
    db: &sqlx::PgPool,
    company: &str,
    rate_id: Uuid,
    version: i32,
    operation: &str,
    reason: Option<&str>,
    user: &AuthUser,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into finance_rate_versions (
            id, company_name, rate_id, version, snapshot, changed_by_user_id,
            change_reason, operation
        )
        select $1, company_name, id, $3, to_jsonb(finance_rates.*), $4, $5, $6
        from finance_rates
        where company_name = $2 and id = $7
        on conflict (company_name, rate_id, version) do nothing
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company)
    .bind(version)
    .bind(user.id)
    .bind(reason)
    .bind(operation)
    .bind(rate_id)
    .execute(db)
    .await
    .map(|_| ())
}

async fn audit_finance_rate(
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
            "finance_rates",
            filters,
            result_count,
            duration_ms,
        )
        .for_company(Some(company))
        .with_route(route)
        .with_operation(operation)
        .with_record(
            Some("finance_rate"),
            record_id.map(|id| id.to_string()).as_deref(),
        )
        .with_correlation_id(correlation_id_from_headers(headers).as_deref()),
    )
    .await
}

fn parse_rate_csv(csv: &str) -> ParsedRateCsv {
    let mut lines = csv.lines().filter(|line| !line.trim().is_empty());
    let headers: Vec<String> = lines
        .next()
        .unwrap_or_default()
        .split(',')
        .map(|value| value.trim().to_ascii_lowercase())
        .collect();
    let mut rows = Vec::new();
    let mut errors = Vec::new();

    for (index, line) in lines.enumerate() {
        let values: Vec<&str> = line.split(',').map(str::trim).collect();
        let mut map = HashMap::new();
        for (header, value) in headers.iter().zip(values) {
            map.insert(header.as_str(), value.to_string());
        }
        let mutation = FinanceRateMutation {
            customer_id: None,
            customer_name: map
                .get("customer")
                .or_else(|| map.get("customer_name"))
                .cloned(),
            carrier_id: None,
            carrier_name: map
                .get("carrier")
                .or_else(|| map.get("carrier_name"))
                .cloned(),
            origin: map.get("origin").cloned(),
            destination: map.get("destination").cloned(),
            equipment: map.get("equipment").cloned(),
            mode: map.get("mode").cloned(),
            service_level: map.get("service_level").cloned(),
            currency: map.get("currency").cloned(),
            sell_amount: map.get("sell_amount").or_else(|| map.get("sell")).cloned(),
            cost_amount: map.get("cost_amount").or_else(|| map.get("cost")).cloned(),
            effective_date: map.get("effective_date").cloned(),
            expiration_date: map.get("expiration_date").cloned(),
            approval_state: Some("pending".to_string()),
            effective_status: Some("pending".to_string()),
            notes: map.get("notes").cloned(),
            reason: Some("rate import".to_string()),
        };
        match normalize_rate_mutation(mutation) {
            Ok(row) => rows.push(row),
            Err(code) => errors.push(json!({"row": index + 2, "code": code})),
        }
    }

    if headers.is_empty() {
        errors.push(json!({"row": 1, "code": "finance_rate_import_csv_required"}));
    }

    ParsedRateCsv {
        headers,
        rows,
        errors,
    }
}

fn margin_values(
    sell_amount: BigDecimal,
    cost_amount: Option<BigDecimal>,
) -> (Option<BigDecimal>, Option<BigDecimal>) {
    let Some(cost) = cost_amount else {
        return (None, None);
    };
    let margin = sell_amount.clone() - cost.clone();
    if sell_amount == BigDecimal::from(0) {
        return (Some(margin), None);
    }
    let percent = (margin.clone() / sell_amount) * BigDecimal::from(100);
    (Some(margin), Some(percent))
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

fn parse_date(value: Option<&str>) -> Option<NaiveDate> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .and_then(|value| NaiveDate::parse_from_str(value, "%Y-%m-%d").ok())
}

fn promotes_active(request: &FinanceRateMutation) -> bool {
    request
        .effective_status
        .as_deref()
        .is_some_and(|status| status == "active")
        || request
            .approval_state
            .as_deref()
            .is_some_and(|state| state == "approved")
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

fn validation_token(company: &str, csv: &str) -> String {
    let digest = Sha256::digest(format!("{company}:{csv}").as_bytes());
    format!("finance-rates-{}", hex::encode(digest)[..32].to_string())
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
    fn finance_rates_routes_require_production_guards() {
        let source = include_str!("finance_rates.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        for required in [
            "finance_rate_routes",
            "GET /api/finance/rates",
            "POST /api/finance/rates",
            "PATCH /api/finance/rates/:rate_id",
            "POST /api/finance/rates/import/validate",
            "POST /api/finance/rates/import",
            "GET /api/finance/rates/export",
            "FINANCE_RATES_READ",
            "FINANCE_RATES_WRITE",
            "FINANCE_RATES_APPROVE",
            "FINANCE_RATES_MARGIN",
            "FINANCE_RATES_EXPORT",
            "finance.v1",
            "idempotency-key",
            "finance_rate_approve",
            "finance_rate_export",
            "financial_restricted",
        ] {
            assert!(
                source.contains(required),
                "missing finance rates source contract {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing finance rates docs contract {required}"
            );
        }
    }

    #[test]
    fn finance_rate_import_validation_parses_rows_and_errors() {
        let parsed = parse_rate_csv(
            "customer,carrier,origin,destination,equipment,sell_amount,cost_amount,effective_date\nAtlas,Northwind,Dallas,Atlanta,van,2400,2000,2026-06-01\nAtlas,Northwind,Dallas,Atlanta,van,bad,2000,2026-06-01",
        );

        assert_eq!(parsed.rows.len(), 1);
        assert_eq!(parsed.errors.len(), 1);
        assert_eq!(parsed.errors[0]["code"], "missing_rate_sell_amount");
    }

    #[test]
    fn finance_rate_validation_token_is_company_and_content_bound() {
        let csv = "customer,origin,destination,equipment,sell_amount,effective_date\nAtlas,Dallas,Atlanta,van,2400,2026-06-01";
        assert_eq!(validation_token("A", csv), validation_token("A", csv));
        assert_ne!(validation_token("A", csv), validation_token("B", csv));
        assert!(idempotency_key(&HeaderMap::new()).is_none());
    }
}
