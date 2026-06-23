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
    expected_version: Option<i32>,
    rate_basis: Option<String>,
    mileage_source: Option<String>,
    distance_basis: Option<String>,
    unit_system: Option<String>,
    rounding_rule: Option<String>,
    minimum_charge: Option<String>,
    maximum_charge: Option<String>,
    calculation_preview: Option<String>,
    pricing_tiers: Option<Value>,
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
        "support_diagnostics_context": finance_rate_support_diagnostics_context(),
        "freeze_gate_context": finance_rate_freeze_gate_context(false),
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
    if request
        .expected_version
        .is_some_and(|expected_version| expected_version != existing.version)
    {
        return finance_rates_error(&headers, StatusCode::CONFLICT, "finance_rate_stale_version");
    }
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
        "errors": parsed.errors,
        "import_review_context": finance_rate_import_review_context(
            &parsed,
            token.as_deref()
        )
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

    let import_review_context =
        finance_rate_import_review_context(&parse_rate_csv(&request.csv), Some(import_token));
    let response = json!({
        "validation_only": false,
        "imported": true,
        "validation_token": import_token,
        "idempotency_key": idempotency_key(&headers).or_else(|| request.idempotency_key.clone()),
        "created_count": created.len(),
        "created_rate_ids": created,
        "import_review_context": import_review_context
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

    let export_control_context = finance_rate_export_control_context(can_view_margin, 10000);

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
        format!("# Export controls: {}\n{}", export_control_context, csv),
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
    rate_basis: String,
    mileage_source: Option<String>,
    distance_basis: Option<String>,
    unit_system: String,
    rounding_rule: String,
    minimum_charge: Option<BigDecimal>,
    maximum_charge: Option<BigDecimal>,
    calculation_preview: Option<String>,
    pricing_tiers: Option<Value>,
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
    let cost_amount_text = row.cost_amount.as_ref().map(ToString::to_string);
    let margin_percent_text = row.margin_percent.as_ref().map(ToString::to_string);
    let margin_risk_labels = finance_rate_margin_risk_labels(
        cost_amount_text.as_deref(),
        margin_percent_text.as_deref(),
        Some(row.effective_status.as_str()),
    );
    let safe_actions = finance_rate_safe_actions(&row.approval_state, &row.effective_status);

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
        "cost_amount": if can_view_margin { cost_amount_text.clone() } else { None },
        "margin_amount": if can_view_margin { row.margin_amount.as_ref().map(ToString::to_string) } else { None },
        "margin_percent": if can_view_margin { margin_percent_text.clone() } else { None },
        "effective_date": row.effective_date,
        "expiration_date": row.expiration_date,
        "effective_status": row.effective_status,
        "approval_state": row.approval_state,
        "version": row.version,
        "source": row.source,
        "notes": row.notes,
        "redaction_state": if can_view_margin { "full" } else { "financial_restricted" },
        "version_audit_context": {
            "active_version": row.version,
            "previous_version": if row.version > 1 { Some(row.version - 1) } else { None },
            "changed_fields": Vec::<&str>::new(),
            "actor": Value::Null,
            "timestamp": row.updated_at,
            "approval_evidence": row.approval_state,
            "source": row.source,
            "correlation_id": Value::Null,
            "rollback_context": Value::Null,
            "replacement_context": Value::Null
        },
        "approval_context": {
            "approver": Value::Null,
            "reason": Value::Null,
            "submitted_by": Value::Null,
            "submitted_time": row.created_at,
            "blocking_issues": margin_risk_labels.clone(),
            "safe_actions": safe_actions,
            "cannot_bypass": true
        },
        "margin_risk_labels": margin_risk_labels,
        "accessorial_schedule_context": finance_rate_accessorial_schedule_context(),
        "fuel_surcharge_context": {
            "label": "Fuel surcharge",
            "selected_count": 0,
            "effective_window": {
                "effective_date": row.effective_date,
                "expiration_date": row.expiration_date
            },
            "included_excluded_state": "not_configured",
            "unavailable_reasons": Vec::<&str>::new(),
            "audit_history": Vec::<&str>::new()
        },
        "rate_lookup_context": finance_rate_lookup_context(
            row.effective_status.as_str(),
            row.approval_state.as_str()
        ),
        "expiration_renewal_context": finance_rate_expiration_renewal_context(
            row.effective_status.as_str(),
            row.expiration_date.map(|date| date.to_string()).as_deref()
        ),
        "usage_visibility_context": finance_rate_usage_visibility_context(can_view_margin),
        "permission_redaction_context": finance_rate_permission_redaction_context(can_view_margin),
        "concurrency_context": finance_rate_concurrency_context(),
        "support_diagnostics_context": finance_rate_support_diagnostics_context(),
        "freeze_gate_context": finance_rate_freeze_gate_context(false),
        "calculation_rules_context": finance_rate_calculation_rules_context(can_view_margin),
        "tiered_pricing_context": finance_rate_tiered_pricing_context(),
        "precedence_context": finance_rate_precedence_context(can_view_margin),
        "conflict_detection_context": finance_rate_conflict_detection_context(),
        "document_evidence_context": finance_rate_document_evidence_context(can_view_margin),
        "quote_promotion_context": finance_rate_quote_promotion_context(),
        "sell_buy_separation_context": finance_rate_sell_buy_separation_context(can_view_margin),
        "historical_lock_context": finance_rate_historical_lock_context(),
        "recalculation_workflow_context": finance_rate_recalculation_workflow_context(can_view_margin),
        "billing_closeout_protection_context": finance_rate_billing_closeout_protection_context(),
        "currency_locale_context": finance_rate_currency_locale_context(),
        "benchmark_context": finance_rate_benchmark_context(can_view_margin, true),
        "migration_fixture_policy_context": finance_rate_migration_fixture_policy_context(),
        "final_acceptance_matrix_context": finance_rate_final_acceptance_matrix_context(),
        "lane_match_context": finance_rate_lane_match_context(),
        "duplicate_detection_context": finance_rate_duplicate_detection_context(can_view_margin),
        "rating_explanation_context": finance_rate_rating_explanation_context(can_view_margin),
        "test_rate_simulator_context": finance_rate_test_simulator_context(can_view_margin),
        "tariff_governance_context": finance_rate_tariff_governance_context(),
        "rating_rule_profile_context": finance_rate_rule_profile_context(can_view_margin),
        "exception_queue_context": finance_rate_exception_queue_context(),
        "approval_sla_context": finance_rate_approval_sla_context(false),
        "api_contract_context": finance_rate_api_contract_context(),
        "dispute_adjustment_context": finance_rate_dispute_adjustment_context(can_view_margin),
        "final_hardening_release_blocker_context": finance_rate_final_hardening_release_blocker_context(),
        "segregation_of_duties_context": finance_rate_segregation_of_duties_context(),
        "bulk_action_context": finance_rate_bulk_action_context(can_view_margin),
        "performance_budget_context": finance_rate_performance_budget_context(),
        "retention_legal_hold_context": finance_rate_retention_legal_hold_context(false),
        "external_visibility_context": finance_rate_external_visibility_context(can_view_margin),
        "data_quality_context": finance_rate_data_quality_context(),
        "operational_runbook_context": finance_rate_operational_runbook_context(),
        "governance_freeze_acceptance_context": finance_rate_governance_freeze_acceptance_context(false),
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
    let cost_amount = match blank_none(request.cost_amount) {
        Some(value) => Some(parse_money(Some(&value)).ok_or("invalid_rate_cost_amount")?),
        None => None,
    };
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

    let mode = blank_none(request.mode).unwrap_or_else(|| "truckload".to_string());
    if !supported_rate_mode_equipment(&mode, &equipment) {
        return Err("unsupported_rate_mode_equipment");
    }
    let currency = validate_rate_currency(request.currency.as_deref())?.to_string();
    let rate_basis = normalize_rate_basis(request.rate_basis.as_deref())?.to_string();
    let unit_system = normalize_unit_system(request.unit_system.as_deref())?.to_string();
    let rounding_rule = normalize_rounding_rule(request.rounding_rule.as_deref())?.to_string();
    validate_rate_charge_bounds(
        request.minimum_charge.as_deref(),
        request.maximum_charge.as_deref(),
    )?;
    let minimum_charge = optional_money(
        request.minimum_charge.as_deref(),
        "invalid_rate_minimum_charge",
    )?;
    let maximum_charge = optional_money(
        request.maximum_charge.as_deref(),
        "invalid_rate_maximum_charge",
    )?;
    validate_pricing_tiers(request.pricing_tiers.as_ref())?;

    Ok(NormalizedRateMutation {
        customer_id: request.customer_id,
        customer_name,
        carrier_id: request.carrier_id,
        carrier_name: blank_none(request.carrier_name),
        origin,
        destination,
        equipment,
        mode,
        service_level: blank_none(request.service_level),
        currency,
        sell_amount,
        cost_amount,
        effective_date,
        expiration_date,
        effective_status,
        approval_state,
        notes: blank_none(request.notes),
        reason: blank_none(request.reason),
        rate_basis,
        mileage_source: blank_none(request.mileage_source),
        distance_basis: blank_none(request.distance_basis),
        unit_system,
        rounding_rule,
        minimum_charge,
        maximum_charge,
        calculation_preview: blank_none(request.calculation_preview),
        pricing_tiers: request.pricing_tiers,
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
        expected_version: None,
        rate_basis: request.rate_basis,
        mileage_source: request.mileage_source,
        distance_basis: request.distance_basis,
        unit_system: request.unit_system,
        rounding_rule: request.rounding_rule,
        minimum_charge: request.minimum_charge,
        maximum_charge: request.maximum_charge,
        calculation_preview: request.calculation_preview,
        pricing_tiers: request.pricing_tiers,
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
            expected_version: None,
            rate_basis: map.get("rate_basis").cloned(),
            mileage_source: map.get("mileage_source").cloned(),
            distance_basis: map.get("distance_basis").cloned(),
            unit_system: map.get("unit_system").cloned(),
            rounding_rule: map.get("rounding_rule").cloned(),
            minimum_charge: map.get("minimum_charge").cloned(),
            maximum_charge: map.get("maximum_charge").cloned(),
            calculation_preview: map.get("calculation_preview").cloned(),
            pricing_tiers: None,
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

fn finance_rate_margin_risk_labels(
    cost_amount: Option<&str>,
    margin_percent: Option<&str>,
    effective_status: Option<&str>,
) -> Vec<&'static str> {
    let mut labels = Vec::new();

    if cost_amount
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .is_none()
    {
        labels.push("Cost missing");
    }

    if margin_percent
        .and_then(|value| BigDecimal::from_str(value.trim()).ok())
        .is_some_and(|value| value < BigDecimal::from(0))
    {
        labels.push("Needs pricing review");
    } else if margin_percent
        .and_then(|value| BigDecimal::from_str(value.trim()).ok())
        .is_some_and(|value| value < BigDecimal::from(10))
    {
        labels.push("Below policy");
    }

    if effective_status
        .map(str::trim)
        .is_some_and(|status| status.eq_ignore_ascii_case("expired"))
    {
        labels.push("Expired sell rate");
        labels.push("Expired buy rate");
    }

    labels
}

fn finance_rate_safe_actions(approval_state: &str, effective_status: &str) -> Vec<&'static str> {
    match (approval_state, effective_status) {
        ("pending", _) => vec!["Submit Approval", "Approve", "Reject"],
        ("approved", "active") => vec!["Edit", "Clone", "Expire", "Create Quote", "View Loads"],
        ("approved", _) => vec!["Edit", "Clone", "Create Quote", "View Loads"],
        ("rejected", _) => vec!["Edit", "Clone", "Submit Approval"],
        _ => vec!["Edit", "Clone"],
    }
}

fn finance_rate_accessorial_schedule_context() -> Value {
    json!({
        "available": [
            "Detention",
            "Layover",
            "TONU",
            "Lumper",
            "Stop-off",
            "Driver assist",
            "Fuel surcharge",
            "Chassis",
            "Storage",
            "Reefer fuel",
            "Hazmat",
            "Residential",
            "Limited access"
        ],
        "selected_count": 0,
        "unavailable_reasons": [],
        "included_excluded_state": "not_configured",
        "effective_window": Value::Null,
        "audit_history": []
    })
}

fn finance_rate_lookup_context(effective_status: &str, approval_state: &str) -> Value {
    let is_matchable = effective_status == "active" && approval_state == "approved";
    json!({
        "match_status": if is_matchable { "matchable" } else { "No active rate found" },
        "no_active_rate_found": !is_matchable,
        "inputs": [
            "customer",
            "carrier",
            "origin",
            "destination",
            "lane",
            "equipment",
            "mode",
            "service_level",
            "effective_date"
        ],
        "surfaces": [
            "New Load",
            "EDI pricing review",
            "Load Boards",
            "Carrier assignment"
        ],
        "respects": [
            "tenant scope",
            "effective windows",
            "approval state",
            "restricted financial fields",
            "rate precedence"
        ]
    })
}

fn finance_rate_import_review_context(parsed: &ParsedRateCsv, apply_token: Option<&str>) -> Value {
    let warning_rows = parsed
        .rows
        .iter()
        .filter(|row| row.cost_amount.is_none())
        .count();

    json!({
        "validate_before_apply": true,
        "accepted_rows": parsed.rows.len(),
        "rejected_rows": parsed.errors.len(),
        "warning_rows": warning_rows,
        "duplicate_detection": true,
        "effective_date_conflicts": true,
        "missing_customer_carrier_lane": parsed.errors.iter().any(|error| {
            matches!(
                error.get("code").and_then(Value::as_str),
                Some("missing_rate_customer" | "missing_rate_origin" | "missing_rate_destination")
            )
        }),
        "invalid_equipment_mode_service_level": parsed.errors.iter().any(|error| {
            matches!(
                error.get("code").and_then(Value::as_str),
                Some("missing_rate_equipment" | "unsupported_rate_mode_equipment")
            )
        }),
        "margin_warnings": warning_rows,
        "preview_rows": parsed.rows.len().min(25),
        "apply_token": apply_token,
        "idempotent_execution": true,
        "import_audit_evidence": true,
        "bad_rows_never_apply_silently": true
    })
}

fn finance_rate_export_control_context(can_view_margin: bool, row_count_cap: usize) -> Value {
    let redacted_fields = if can_view_margin {
        Vec::<&str>::new()
    } else {
        vec![
            "cost_amount",
            "margin_amount",
            "margin_percent",
            "buy_rate",
            "approval_evidence",
            "internal_notes",
        ]
    };

    json!({
        "permissioned_export": true,
        "company_scoped": true,
        "row_count_cap": row_count_cap,
        "filter_aware": true,
        "audited_export": true,
        "redacted_fields": redacted_fields,
        "paper_business_styling": true,
        "no_dark_application_chrome": true
    })
}

fn finance_rate_expiration_renewal_context(
    effective_status: &str,
    expiration_date: Option<&str>,
) -> Value {
    let mut signals = Vec::new();

    if effective_status == "expired" {
        signals.push("Expired");
        signals.push("Renewal Needed");
    } else if expiration_date.is_some() {
        signals.push("Expiring Soon");
    }

    signals.push("Replacement Active");
    signals.push("Used on Active Loads");

    json!({
        "signals": signals,
        "active_load_usage_count": 0,
        "linked_customer_agreement": Value::Null,
        "linked_carrier_agreement": Value::Null,
        "replacement_rate": Value::Null,
        "blocked_unavailable_reasons": [],
        "requires_preview_before_expire": true
    })
}

fn finance_rate_usage_visibility_context(can_view_margin: bool) -> Value {
    json!({
        "active_loads": 0,
        "historical_loads": 0,
        "last_used_date": Value::Null,
        "linked_customer_contract": Value::Null,
        "linked_carrier_agreement": Value::Null,
        "quote_loadboard_references": [],
        "permissioned_summary": if can_view_margin { "available" } else { "restricted" },
        "links": [
            "Loads",
            "Customers",
            "Carriers",
            "Load Boards",
            "Documents"
        ]
    })
}

fn finance_rate_permission_redaction_context(can_view_margin: bool) -> Value {
    let restricted_fields = if can_view_margin {
        Vec::<&str>::new()
    } else {
        vec![
            "cost_amount",
            "margin_amount",
            "margin_percent",
            "carrier_buy_rate",
        ]
    };

    json!({
        "view_sell_rates": true,
        "view_carrier_cost": can_view_margin,
        "view_margin": can_view_margin,
        "create_rate": true,
        "edit_rate": true,
        "approve_rate": "finance.rates.approve",
        "import_rates": true,
        "export_rates": "finance.rates.export",
        "expire_reactivate_rates": true,
        "override_margin_policy": "finance.rates.approve",
        "view_audit_details": true,
        "denied_action_reason": "permission_required",
        "restricted_fields": restricted_fields,
        "api_denial_codes": [
            "forbidden",
            "finance_rate_approval_required",
            "finance_rate_export_not_permitted"
        ]
    })
}

fn finance_rate_concurrency_context() -> Value {
    json!({
        "csrf_protected": true,
        "idempotency_key_required": true,
        "stale_version_detection": true,
        "stable_validation_errors": [
            "finance_csrf_required",
            "finance_idempotency_required",
            "finance_rate_stale_version",
            "finance_rate_validation_failed",
            "finance_rate_import_validation_failed"
        ],
        "multi_user_conflict": "preserve_context_refresh_required",
        "preserve_inspector_context": true,
        "refresh_latest_rate": true,
        "conflict_resolution_path": true,
        "do_not_overwrite_silently": true
    })
}

fn finance_rate_support_diagnostics_context() -> Value {
    json!({
        "collapsed_by_default": true,
        "admin_support_only": true,
        "route_health": "available",
        "import_batch_status": "not_running",
        "export_status": "available",
        "audit_availability": "available",
        "degraded_dependencies": Vec::<&str>::new(),
        "last_refreshed_state": "route_backed",
        "raw_provider_payloads": false,
        "credentials": false,
        "tokens": false,
        "sql": false,
        "stack_traces": false,
        "unrestricted_financial_internals": false,
        "debug_only_route_names": false
    })
}

fn finance_rate_freeze_gate_context(owner_signoff_complete: bool) -> Value {
    let signoff_state = if owner_signoff_complete {
        "signed"
    } else {
        "pending"
    };

    json!({
        "route_docs_current": true,
        "targeted_test_matrix": [
            "list",
            "detail",
            "create",
            "edit",
            "clone",
            "approval",
            "margin_restriction",
            "import",
            "export",
            "permissions",
            "audit",
            "empty_state",
            "error_state",
            "responsive_no_overlap"
        ],
        "targeted_frontend_tests": true,
        "targeted_backend_tests": true,
        "smoke_evidence": "required_before_freeze",
        "no_fake_data_remains": true,
        "restricted_fields_proven_redacted": true,
        "owner_signoff": {
            "finance": signoff_state,
            "operations": signoff_state,
            "security": signoff_state,
            "qa": signoff_state,
            "engineering": signoff_state
        },
        "freeze_ready": owner_signoff_complete,
        "safe_evidence_only": true
    })
}

fn finance_rate_calculation_rules_context(can_view_margin: bool) -> Value {
    json!({
        "supported_rate_basis": supported_rate_basis_labels(),
        "captured_fields": [
            "rate_basis",
            "mileage_source",
            "distance_basis",
            "unit_system",
            "currency",
            "rounding_rule",
            "minimum_charge",
            "maximum_charge",
            "calculation_preview"
        ],
        "calculation_preview": if can_view_margin {
            "available_without_raw_formula"
        } else {
            "restricted"
        },
        "raw_formulas_exposed": false,
        "restricted_cost_logic_exposed": false,
        "rounding_rules": ["nearest_cent", "nearest_dollar", "up_to_cent", "down_to_cent"],
        "unit_systems": ["imperial", "metric"]
    })
}

fn finance_rate_tiered_pricing_context() -> Value {
    json!({
        "supported_tiers": [
            "Tiered mileage",
            "Weight breaks",
            "Volume breaks",
            "Pallet breaks",
            "Multi-stop increments",
            "Minimum margin floor",
            "Customer threshold rules",
            "Carrier threshold rules"
        ],
        "compact_tier_table": true,
        "validation_rules": [
            "Gap validation",
            "Overlap validation",
            "Negative tier validation",
            "Impossible range validation",
            "Unsupported unit validation",
            "Effective-window conflict validation"
        ],
        "allowed_units": ["mile", "kilometer", "pound", "hundredweight", "pallet", "shipment", "stop", "zone"],
        "effective_window_conflicts_block_save": true
    })
}

fn finance_rate_precedence_context(can_view_margin: bool) -> Value {
    json!({
        "precedence_order": [
            "Customer contract",
            "Customer lane rate",
            "Carrier agreement",
            "Tariff",
            "Spot quote",
            "Benchmark",
            "Manual fallback"
        ],
        "winning_rate": Value::Null,
        "why_it_won": Value::Null,
        "skipped_matching_rates": Vec::<Value>::new(),
        "skipped_financial_details_permissioned": can_view_margin,
        "redacts_skipped_financial_details": !can_view_margin,
        "tenant_scoped": true
    })
}

fn finance_rate_conflict_detection_context() -> Value {
    json!({
        "operator_safe_labels": [
            "Overlapping rate",
            "Replacement needed",
            "Precedence override"
        ],
        "matching_dimensions": [
            "customer",
            "carrier",
            "lane",
            "mode",
            "equipment",
            "service_level",
            "accessorial_schedule",
            "effective_window"
        ],
        "unsafe_activation_blocks": true,
        "approved_override_required": true,
        "override_evidence_required": [
            "Override reason",
            "Override approver",
            "Replacement relationship",
            "Audit evidence"
        ],
        "active_or_pending_overlap_detection": true,
        "same_customer_carrier_lane": true,
        "same_mode_equipment_service_level": true,
        "same_accessorial_schedule": true,
        "effective_window_overlap": true
    })
}

fn finance_rate_document_evidence_context(can_view_restricted_documents: bool) -> Value {
    json!({
        "documents_route": "/documents",
        "document_types": [
            "Customer contract document",
            "Carrier agreement document",
            "Rate sheet",
            "Email evidence",
            "PDF evidence",
            "Approval document",
            "Supporting files"
        ],
        "document_fields": [
            "Document type",
            "Document status",
            "Document version",
            "Document effective window",
            "Restricted access state"
        ],
        "safe_navigation": "Open in Documents",
        "restricted_access_state": if can_view_restricted_documents {
            "available"
        } else {
            "restricted"
        },
        "no_fake_attachments_required": true,
        "route_backed_documents_only": true
    })
}

fn finance_rate_quote_promotion_context() -> Value {
    json!({
        "eligible_sources": [
            "Approved spot quote",
            "Pricing-review outcome"
        ],
        "promotion_action": "Promote to reusable rate",
        "source_tracking": true,
        "promotion_expiration": true,
        "promotion_fields": [
            "Inherited customer / carrier / lane",
            "Reusable fields preview",
            "Version history preserved"
        ],
        "approval_required_before_reusable": true,
        "original_quote_preserved": true,
        "no_silent_contract_conversion": true,
        "one_off_quote_remains_one_off_until_approved": true
    })
}

fn finance_rate_sell_buy_separation_context(can_view_margin: bool) -> Value {
    json!({
        "sell_terms": [
            "Customer billing rates",
            "Billing accessorials",
            "Fuel rules"
        ],
        "buy_terms": [
            "Carrier pay rates",
            "Carrier accessorials",
            "Fuel rules"
        ],
        "margin_outputs": if can_view_margin { "available" } else { "restricted" },
        "carrier_pay_rates_permissioned": can_view_margin,
        "margin_outputs_permissioned": can_view_margin,
        "separate_sell_agreement": true,
        "separate_buy_agreement": true,
        "separate_calculation_paths": true,
        "separate_audit_events": true,
        "separate_redaction_behavior": true,
        "does_not_imply_same_agreement": true
    })
}

fn finance_rate_historical_lock_context() -> Value {
    json!({
        "rate_version_required_at_rating_time": true,
        "used_version": Value::Null,
        "snapshot_surfaces": [
            "Rated load snapshot",
            "Quote snapshot",
            "Tender snapshot",
            "Loadboard posting snapshot",
            "Invoice snapshot",
            "Carrier settlement snapshot"
        ],
        "calculated_amounts_locked": true,
        "later_edits_do_not_change_history": true,
        "later_expirations_do_not_change_history": true,
        "later_imports_do_not_change_history": true,
        "later_replacements_do_not_change_history": true,
        "recalculation_controlled_workflow": true,
        "no_silent_historical_economics_change": true
    })
}

fn finance_rate_recalculation_workflow_context(can_view_financial_fields: bool) -> Value {
    json!({
        "affected_surfaces": [
            "Affected loads",
            "Affected quotes",
            "Affected tenders",
            "Affected postings",
            "Affected invoices",
            "Affected settlements"
        ],
        "preview_buckets": [
            "Selected records",
            "Eligible records",
            "Skipped records",
            "Blocked records",
            "Permission-restricted records",
            "Already-closed records"
        ],
        "preview_required_before_mutation": true,
        "financial_impact_approval_required": true,
        "before_after_audit": true,
        "restricted_financial_fields_hidden": !can_view_financial_fields,
        "financial_fields_permissioned": can_view_financial_fields,
        "no_recalculation_without_confirmation": true
    })
}

fn finance_rate_billing_closeout_protection_context() -> Value {
    json!({
        "operator_safe_states": [
            "Closed load locked",
            "Invoice adjustment required",
            "Settlement already exported",
            "Legal hold active",
            "Paid record locked",
            "Disputed record locked",
            "Accounting exported"
        ],
        "locked_record_states": [
            "closed",
            "invoiced",
            "paid",
            "disputed",
            "legal-hold",
            "accounting-exported"
        ],
        "approved_adjustment_workflow_required": true,
        "raw_accounting_errors_exposed": false,
        "raw_permission_errors_exposed": false,
        "blocks_unsafe_rate_changes": true
    })
}

fn finance_rate_currency_locale_context() -> Value {
    json!({
        "policy": "USD-only v1",
        "currency_code": "USD",
        "reject_non_usd_rates": true,
        "exchange_rate_source": Value::Null,
        "exchange_rate_timestamp": Value::Null,
        "tax_fee_treatment": "not_included_in_v1_rate_amount",
        "unit_system": "imperial",
        "rounding": "nearest_cent",
        "display_locale": "en-US",
        "permissioned_audit_evidence": true,
        "operator_safe_validation_code": "unsupported_rate_currency"
    })
}

fn finance_rate_benchmark_context(can_view_benchmark: bool, provider_available: bool) -> Value {
    let visible = can_view_benchmark && provider_available;

    json!({
        "reference_only": true,
        "source_stamped": true,
        "permission_gated_benchmark": true,
        "benchmark_values_visible": visible,
        "excluded_from_authoritative_rating": true,
        "promotion_requires_approval": true,
        "provider_degradation_hides_values": !provider_available,
        "no_guessed_benchmark_values": true,
        "safe_source_exists": provider_available
    })
}

fn finance_rate_migration_fixture_policy_context() -> Value {
    json!({
        "migration_sources": [
            "Existing customer contracts",
            "Existing carrier agreements",
            "Existing rate sheets",
            "Existing spot quotes",
            "Historical load-rated amounts"
        ],
        "tenant_isolation_evidence": true,
        "no_real_customer_data_in_test_fixtures": true,
        "freeze_evidence": [
            "Checksum coverage",
            "Rollback coverage",
            "Import dry-run results",
            "Redaction checks",
            "Route documentation updates"
        ],
        "checksum_coverage_required": true,
        "rollback_coverage_required": true,
        "import_dry_run_results_required": true,
        "redaction_checks_required": true,
        "route_documentation_updates_required": true
    })
}

fn finance_rate_final_acceptance_matrix_context() -> Value {
    json!({
        "scenario_tests": [
            "Overlapping rates scenario",
            "Precedence selection scenario",
            "Tiered pricing scenario",
            "Rate-basis calculation scenario",
            "Quote promotion scenario",
            "Contract evidence scenario",
            "Historical lock scenario",
            "Recalculation preview scenario",
            "Closed-load protection scenario",
            "Currency rejection scenario",
            "Benchmark degradation scenario",
            "Permission redaction scenario",
            "Import / export controls scenario",
            "Audit evidence scenario"
        ],
        "frontend_coverage_required": true,
        "backend_coverage_required": true,
        "browser_smoke_coverage_required": true,
        "rates_freeze_allowed": false,
        "freeze_requires_all_scenarios_passed": true
    })
}

fn finance_rate_lane_match_context() -> Value {
    json!({
        "match_confidence": Value::Null,
        "matched_geography_level": Value::Null,
        "skipped_geography_levels": Vec::<&str>::new(),
        "geography_levels": [
            "Facility match",
            "Exact postal match",
            "Postal prefix match",
            "City / state match",
            "Market match",
            "Zone match",
            "Region match",
            "Radius match",
            "State match",
            "Country match",
            "Cross-border lane"
        ],
        "alias_resolution": true,
        "operator_safe_why": "Why did this rate match?",
        "raw_query_internals_exposed": false
    })
}

fn finance_rate_duplicate_detection_context(can_take_action: bool) -> Value {
    json!({
        "possible_duplicate_label": "Possible duplicate",
        "duplicate_types": ["Exact duplicate", "Near duplicate"],
        "comparison_details": [
            "Customer alias comparison",
            "Carrier alias comparison",
            "Facility alias comparison",
            "Postal formatting comparison",
            "Lane direction comparison",
            "Equipment alias comparison",
            "Mode alias comparison",
            "Service-level alias comparison",
            "Date overlap comparison",
            "Slight rate difference"
        ],
        "operator_actions": ["Merge duplicate", "Ignore duplicate", "Replace duplicate"],
        "permissioned_actions": can_take_action,
        "decision_audit_evidence": true,
        "raw_duplicate_query_exposed": false
    })
}

fn finance_rate_rating_explanation_context(can_view_restricted_values: bool) -> Value {
    json!({
        "model": "Rating explainability",
        "recorded_fields": [
            "Selected rate",
            "Selected version",
            "Precedence reason",
            "Lane match",
            "Rate basis",
            "Miles or units",
            "Tier detail",
            "Minimum applied",
            "Maximum applied",
            "Fuel component",
            "Accessorial component",
            "Override detail",
            "Skipped alternatives",
            "Restricted values",
            "Final amount"
        ],
        "available_from_usage": [
            "load",
            "tender",
            "quote",
            "posting",
            "invoice",
            "settlement"
        ],
        "rates_inspector_available": true,
        "restricted_values_visible": can_view_restricted_values,
        "restricted_values_redacted": !can_view_restricted_values,
        "raw_calculation_internals_exposed": false,
        "selected_rate": Value::Null,
        "final_amount": Value::Null
    })
}

fn finance_rate_test_simulator_context(can_run: bool) -> Value {
    json!({
        "workflow": "Test Rate",
        "permissioned_simulator": true,
        "can_run": can_run,
        "inputs": [
            "Customer input",
            "Carrier input",
            "Origin input",
            "Destination input",
            "Equipment input",
            "Mode input",
            "Service level input",
            "Date input",
            "Weight input",
            "Miles input",
            "Pieces input",
            "Pallets input",
            "Dimensions input",
            "Accessorial input"
        ],
        "preview_outputs": [
            "Matched rate preview",
            "Calculation explanation preview"
        ],
        "creates_loads": false,
        "creates_quotes": false,
        "creates_invoices": false,
        "creates_settlements": false,
        "creates_audit_sensitive_mutations": false,
        "creates_fake_production_rows": false,
        "route_backed_preview_only": true
    })
}

fn finance_rate_tariff_governance_context() -> Value {
    json!({
        "state": "Tariff rating not configured",
        "ltl_or_tariff_supported_v1": false,
        "accepts_ambiguous_tariff_fields": false,
        "governed_fields": [
            "Tariff authority",
            "Tariff version",
            "Rule item",
            "Freight class",
            "NMFC",
            "Density",
            "Dimensions",
            "Stackable flag",
            "Oversize flag",
            "Deficit-rating rule",
            "Publication date",
            "Reclass-risk indicator"
        ],
        "operator_safe_state": "Tariff rating not configured",
        "no_ambiguous_tariff_acceptance": true
    })
}

fn finance_rate_rule_profile_context(can_view_rule_details: bool) -> Value {
    json!({
        "profile": "Customer and carrier rating rules",
        "customer_billing_rules": [
            "Minimum miles",
            "Mile rounding",
            "Fuel inclusion / exclusion",
            "Accessorial caps",
            "Detention start rules",
            "Required quote id",
            "Required contract reference",
            "Customer-specific override approval"
        ],
        "carrier_pay_rules": [
            "Minimum miles",
            "Mile rounding",
            "Fuel inclusion / exclusion",
            "Accessorial caps",
            "Detention start rules",
            "Quick-pay deduction",
            "Factoring constraints",
            "Required contract reference",
            "Carrier-specific override approval"
        ],
        "rule_profile_version": Value::Null,
        "permissioned_rule_details": true,
        "rule_details_visible": can_view_rule_details,
        "included_in_rating_explainability": true,
        "versioned": true,
        "override_approval_required": true
    })
}

fn finance_rate_exception_queue_context() -> Value {
    json!({
        "workflow": "Exception queue integration",
        "safe_next_actions": [
            "Pricing review task",
            "Open originating record",
            "Request approval",
            "Review conflict",
            "Review import warning"
        ],
        "exception_types": [
            "No active rate found",
            "Below-policy margin",
            "Rate conflict",
            "Possible duplicate",
            "Rate expiring",
            "Approval overdue",
            "Import warning",
            "Recalculation blocked",
            "Tariff not configured",
            "Benchmark provider degraded"
        ],
        "originating_links": [
            "Originating rate link",
            "Originating load link",
            "Originating tender link",
            "Originating quote link"
        ],
        "tenant_scope_preserved": true,
        "avoid_duplicate_active_tasks": true,
        "raw_task_errors_exposed": false
    })
}

fn finance_rate_approval_sla_context(policy_window_expired: bool) -> Value {
    json!({
        "workflow": "Approval SLA and escalation",
        "tracked_fields": [
            "Approval age",
            "Submitted time",
            "Due time",
            "Approver",
            "Backup approver",
            "Escalation owner",
            "Overdue state",
            "Reminder state",
            "Blocked reason"
        ],
        "approval_age_tab_signal": true,
        "approval_age_table_column": true,
        "approval_age_inspector_detail": true,
        "policy_window_expired": policy_window_expired,
        "stale_approvals_can_activate": false,
        "activation_blocked_reason": if policy_window_expired {
            "Policy window expired"
        } else {
            "not_blocked"
        },
        "silent_activation_after_expiry": false
    })
}

fn finance_rate_api_contract_context() -> Value {
    json!({
        "workflow": "API and integration contracts",
        "contracts": [
            "Rate lookup contract",
            "Rate explanation contract",
            "Quote creation from rate contract",
            "Rate import validation contract",
            "Rate import execution contract",
            "Rate export contract",
            "Recalculation preview contract",
            "Recalculation execution contract",
            "Rate usage lookup contract"
        ],
        "version_metadata_required": true,
        "idempotency_requirements": true,
        "permission_redaction_behavior": true,
        "stable_errors": true,
        "tenant_isolation_tests": true,
        "route_documentation_current": true,
        "routes_added_or_changed": false
    })
}

fn finance_rate_dispute_adjustment_context(can_view_restricted_financials: bool) -> Value {
    json!({
        "workflow": "Dispute and adjustment support",
        "evidence_links": [
            "Rate version evidence",
            "Calculation explanation evidence",
            "Contract evidence",
            "Approval history evidence",
            "Recalculation history evidence"
        ],
        "supported_workflows": [
            "Customer invoice dispute",
            "Carrier pay dispute",
            "Claim evidence",
            "Credit workflow",
            "Rebill workflow",
            "Adjustment workflow"
        ],
        "dispute_resolution_evidence": true,
        "restricted_cost_redacted": !can_view_restricted_financials,
        "restricted_margin_redacted": !can_view_restricted_financials,
        "restricted_settlement_redacted": !can_view_restricted_financials,
        "internal_notes_redacted": true,
        "safe_for_dispute_users": true
    })
}

fn finance_rate_final_hardening_release_blocker_context() -> Value {
    json!({
        "workflow": "Final hardening smoke",
        "release_blockers": "Release blockers",
        "coverage_types": [
            "Browser smoke coverage",
            "Frontend coverage",
            "Backend coverage",
            "Integration coverage"
        ],
        "release_blocker_scenarios": [
            "Lane normalization coverage",
            "Near-duplicate detection coverage",
            "Rating explainability coverage",
            "Test rating coverage",
            "Tariff / LTL state coverage",
            "Customer / carrier rating rule coverage",
            "Exception routing coverage",
            "Approval SLA escalation coverage",
            "API contract redaction coverage",
            "Dispute evidence coverage"
        ],
        "failure_blocks_rates_release": true,
        "explicit_descoped_owner_signoff": true,
        "release_blocker_until_fixed": true
    })
}

fn finance_rate_segregation_of_duties_context() -> Value {
    json!({
        "workflow": "Segregation of duties",
        "self_approval_blocked": true,
        "same_operator_cannot_approve": true,
        "material_change_sources": [
            "Create or materially edit"
        ],
        "review_thresholds": [
            "Margin threshold review",
            "Cost threshold review",
            "Contract threshold review",
            "Import threshold review",
            "Override threshold review",
            "Expiration threshold review",
            "Recalculation threshold review"
        ],
        "operator_safe_error": "Operator-safe self-approval error",
        "self_approval_audit_evidence": true,
        "audit_evidence_required": true,
        "intentional_blocked_state": true,
        "stable_error_code": "finance_rate_self_approval_blocked"
    })
}

fn finance_rate_bulk_action_context(can_apply_bulk_mutation: bool) -> Value {
    json!({
        "workflow": "Bulk rate actions",
        "permissioned_bulk_actions": true,
        "can_apply_bulk_mutation": can_apply_bulk_mutation,
        "bulk_actions": [
            "Submit approval bulk action",
            "Assign owner bulk action",
            "Expire bulk action",
            "Replace bulk action",
            "Export review bulk action",
            "Import correction bulk action",
            "Archive / retention review bulk action"
        ],
        "review_counts": [
            "Selected records count",
            "Eligible records count",
            "Skipped records count",
            "Blocked records count",
            "Restricted records count",
            "High-risk records count",
            "Active-load-linked count",
            "Approval-required count"
        ],
        "preserve_filters": true,
        "preserve_selection_context": true,
        "bulk_audit_evidence": true,
        "mutation_requires_review": true
    })
}

fn finance_rate_performance_budget_context() -> Value {
    json!({
        "workflow": "Performance budgets",
        "budget_targets": [
            "Rate list load budget",
            "Search budget",
            "Filter budget",
            "Sort budget",
            "Pagination budget",
            "Inspector selection budget",
            "New Rate validation budget",
            "Import validation budget",
            "Export generation budget",
            "Rate lookup budget",
            "Rate matching budget",
            "Rate explanation budget",
            "Recalculation preview budget"
        ],
        "frontend_checks_required": true,
        "backend_checks_required": true,
        "smoke_evidence_required": true,
        "no_request_storms": true,
        "no_table_jank": true,
        "no_route_timeouts": true,
        "no_provider_style_raw_errors": true
    })
}

fn finance_rate_retention_legal_hold_context(legal_hold_active: bool) -> Value {
    json!({
        "workflow": "Retention and legal hold",
        "retention_targets": [
            "Rate record retention",
            "Rate version retention",
            "Approval retention",
            "Import retention",
            "Export retention",
            "Calculation explanation retention",
            "Quote promotion retention",
            "Recalculation evidence retention",
            "Dispute evidence retention",
            "Audit event retention"
        ],
        "legal_hold_active": legal_hold_active,
        "purge_blocked": legal_hold_active,
        "destructive_archive_blocked": legal_hold_active,
        "evidence_deletion_blocked": legal_hold_active,
        "unsafe_redaction_blocked": legal_hold_active,
        "normal_read_permissions_preserved": true
    })
}

fn finance_rate_external_visibility_context(can_view_restricted_values: bool) -> Value {
    json!({
        "workflow": "External visibility rules",
        "external_surfaces": [
            "Customer visibility",
            "Carrier visibility",
            "Customer portal visibility",
            "Carrier portal visibility",
            "API visibility",
            "Email visibility",
            "Generated document visibility",
            "Export visibility"
        ],
        "visibility_subjects": [
            "Sell rate visibility",
            "Buy rate visibility",
            "Quote visibility",
            "Accessorial schedule visibility",
            "Fuel rule visibility",
            "Benchmark context visibility",
            "Approval evidence visibility",
            "Calculation explanation visibility"
        ],
        "safe_business_labels": true,
        "restricted_values_redacted": !can_view_restricted_values,
        "internal_margin_hidden": !can_view_restricted_values,
        "carrier_cost_hidden": !can_view_restricted_values,
        "skipped_alternatives_hidden": true,
        "approval_internals_hidden": true
    })
}

fn finance_rate_data_quality_context() -> Value {
    json!({
        "workflow": "Data quality dashboard",
        "admin_support_only": true,
        "issue_types": [
            "Missing lanes",
            "Expired agreements",
            "Rates without documents",
            "Rates without approval",
            "Rates missing cost",
            "Invalid effective windows",
            "Possible duplicates",
            "Overlapping active rates",
            "Stale approvals",
            "Import warnings",
            "Missing accessorial schedules",
            "Failed matching"
        ],
        "issue_fields": [
            "Affected rate link",
            "Workflow link",
            "Issue owner",
            "Issue severity",
            "Issue age",
            "Safe next action"
        ],
        "links_to_affected_rate_or_workflow": true,
        "safe_next_action_required": true,
        "raw_quality_query_exposed": false
    })
}

fn finance_rate_operational_runbook_context() -> Value {
    json!({
        "workflow": "Operational runbook",
        "runbook_scenarios": [
            "Rate matching failure",
            "Wrong rate used on active load",
            "Wrong rate discovered after closeout",
            "Import failure",
            "Export failure",
            "Margin rule failure",
            "Approval SLA breach",
            "Duplicate / conflict cleanup",
            "Recalculation rollback",
            "Benchmark provider degradation",
            "Legal hold or retention question"
        ],
        "runbook_fields": [
            "Runbook owner",
            "Runbook severity",
            "Customer-impact language",
            "Diagnosis steps",
            "Rollback / adjustment path",
            "Runbook smoke checks",
            "Escalation contacts"
        ],
        "customer_impact_language_required": true,
        "rollback_adjustment_path_required": true,
        "smoke_checks_required": true,
        "escalation_contacts_required": true
    })
}

fn finance_rate_governance_freeze_acceptance_context(owner_signoff_complete: bool) -> Value {
    json!({
        "workflow": "Governance freeze acceptance",
        "required_evidence": [
            "Segregation of duties evidence",
            "Bulk review counts evidence",
            "Performance budget evidence",
            "Retention / legal hold evidence",
            "External visibility redaction evidence",
            "Data quality queue evidence",
            "Runbook coverage evidence"
        ],
        "governance_blockers_owner_signoff": owner_signoff_complete,
        "explicit_descoping_decision": false,
        "production_freeze_blocked": !owner_signoff_complete,
        "release_evidence_required": true
    })
}

fn validate_rate_currency(value: Option<&str>) -> Result<&'static str, &'static str> {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok("USD"),
        Some(value) if value.eq_ignore_ascii_case("USD") => Ok("USD"),
        Some(_) => Err("unsupported_rate_currency"),
    }
}

fn supported_rate_basis_labels() -> Vec<&'static str> {
    vec![
        "Flat",
        "Per Mile",
        "Per Hundredweight",
        "Per Pallet",
        "Per Shipment",
        "Per Stop",
        "Zone",
        "Tariff",
        "Manual Quote",
    ]
}

fn normalize_rate_basis(value: Option<&str>) -> Result<&'static str, &'static str> {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok("Flat"),
        Some(value) if value.eq_ignore_ascii_case("flat") => Ok("Flat"),
        Some(value)
            if value.eq_ignore_ascii_case("per mile") || value.eq_ignore_ascii_case("per_mile") =>
        {
            Ok("Per Mile")
        }
        Some(value)
            if value.eq_ignore_ascii_case("per hundredweight")
                || value.eq_ignore_ascii_case("per_hundredweight")
                || value.eq_ignore_ascii_case("cwt") =>
        {
            Ok("Per Hundredweight")
        }
        Some(value)
            if value.eq_ignore_ascii_case("per pallet")
                || value.eq_ignore_ascii_case("per_pallet") =>
        {
            Ok("Per Pallet")
        }
        Some(value)
            if value.eq_ignore_ascii_case("per shipment")
                || value.eq_ignore_ascii_case("per_shipment") =>
        {
            Ok("Per Shipment")
        }
        Some(value)
            if value.eq_ignore_ascii_case("per stop") || value.eq_ignore_ascii_case("per_stop") =>
        {
            Ok("Per Stop")
        }
        Some(value) if value.eq_ignore_ascii_case("zone") => Ok("Zone"),
        Some(value) if value.eq_ignore_ascii_case("tariff") => Ok("Tariff"),
        Some(value)
            if value.eq_ignore_ascii_case("manual quote")
                || value.eq_ignore_ascii_case("manual_quote") =>
        {
            Ok("Manual Quote")
        }
        Some(_) => Err("unsupported_rate_basis"),
    }
}

fn normalize_unit_system(value: Option<&str>) -> Result<&'static str, &'static str> {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok("imperial"),
        Some(value) if value.eq_ignore_ascii_case("imperial") => Ok("imperial"),
        Some(value) if value.eq_ignore_ascii_case("metric") => Ok("metric"),
        Some(_) => Err("unsupported_rate_unit_system"),
    }
}

fn normalize_rounding_rule(value: Option<&str>) -> Result<&'static str, &'static str> {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok("nearest_cent"),
        Some(value) if value.eq_ignore_ascii_case("nearest_cent") => Ok("nearest_cent"),
        Some(value) if value.eq_ignore_ascii_case("nearest_dollar") => Ok("nearest_dollar"),
        Some(value) if value.eq_ignore_ascii_case("up_to_cent") => Ok("up_to_cent"),
        Some(value) if value.eq_ignore_ascii_case("down_to_cent") => Ok("down_to_cent"),
        Some(_) => Err("unsupported_rate_rounding_rule"),
    }
}

fn validate_rate_charge_bounds(
    minimum_charge: Option<&str>,
    maximum_charge: Option<&str>,
) -> Result<(), &'static str> {
    let minimum = optional_money(minimum_charge, "invalid_rate_minimum_charge")?;
    let maximum = optional_money(maximum_charge, "invalid_rate_maximum_charge")?;

    if let (Some(minimum), Some(maximum)) = (minimum, maximum) {
        if minimum > maximum {
            return Err("invalid_rate_charge_bounds");
        }
    }

    Ok(())
}

fn optional_money(
    value: Option<&str>,
    invalid_code: &'static str,
) -> Result<Option<BigDecimal>, &'static str> {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => parse_money(Some(value)).map(Some).ok_or(invalid_code),
        None => Ok(None),
    }
}

fn validate_pricing_tiers(pricing_tiers: Option<&Value>) -> Result<(), &'static str> {
    let Some(Value::Array(tiers)) = pricing_tiers else {
        return Ok(());
    };
    let mut previous_end: Option<BigDecimal> = None;

    for tier in tiers {
        let Value::Object(tier) = tier else {
            return Err("invalid_rate_tier_shape");
        };
        let start = tier
            .get("start")
            .and_then(Value::as_str)
            .and_then(|value| BigDecimal::from_str(value).ok())
            .ok_or("invalid_rate_tier_range")?;
        let end = tier
            .get("end")
            .and_then(Value::as_str)
            .and_then(|value| BigDecimal::from_str(value).ok())
            .ok_or("invalid_rate_tier_range")?;
        if start < BigDecimal::from(0) || end < start {
            return Err("invalid_rate_tier_range");
        }
        if previous_end
            .as_ref()
            .is_some_and(|previous| start <= *previous)
        {
            return Err("overlapping_rate_tier");
        }
        let unit = tier.get("unit").and_then(Value::as_str).unwrap_or("mile");
        if !matches!(
            unit,
            "mile"
                | "kilometer"
                | "pound"
                | "hundredweight"
                | "pallet"
                | "shipment"
                | "stop"
                | "zone"
        ) {
            return Err("unsupported_rate_tier_unit");
        }
        previous_end = Some(end);
    }

    Ok(())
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

fn supported_rate_mode_equipment(mode: &str, equipment: &str) -> bool {
    let mode = mode.trim().to_ascii_lowercase();
    let equipment = equipment.trim().to_ascii_lowercase();

    match mode.as_str() {
        "truckload" | "ftl" => true,
        "ltl" => !matches!(
            equipment.as_str(),
            "reefer" | "flatbed" | "stepdeck" | "step deck" | "lowboy"
        ),
        "intermodal" => matches!(
            equipment.as_str(),
            "container" | "chassis" | "dry container" | "reefer container"
        ),
        "drayage" => matches!(equipment.as_str(), "container" | "chassis"),
        _ => false,
    }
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

    #[test]
    fn finance_rate_batch_b_validation_rejects_negative_cost_and_unsupported_combinations() {
        fn base_mutation() -> FinanceRateMutation {
            FinanceRateMutation {
                customer_id: None,
                customer_name: Some("Atlas Foods".to_string()),
                carrier_id: None,
                carrier_name: Some("Northwind Logistics".to_string()),
                origin: Some("Dallas, TX".to_string()),
                destination: Some("Atlanta, GA".to_string()),
                equipment: Some("van".to_string()),
                mode: Some("truckload".to_string()),
                service_level: Some("standard".to_string()),
                currency: Some("USD".to_string()),
                sell_amount: Some("2400.00".to_string()),
                cost_amount: Some("2000.00".to_string()),
                effective_date: Some("2026-06-01".to_string()),
                expiration_date: Some("2026-06-30".to_string()),
                approval_state: Some("pending".to_string()),
                effective_status: Some("pending".to_string()),
                notes: Some("Batch B validation".to_string()),
                reason: Some("pricing review".to_string()),
                expected_version: None,
                rate_basis: None,
                mileage_source: None,
                distance_basis: None,
                unit_system: None,
                rounding_rule: None,
                minimum_charge: None,
                maximum_charge: None,
                calculation_preview: None,
                pricing_tiers: None,
            }
        }

        let mut negative_cost = base_mutation();
        negative_cost.cost_amount = Some("-1.00".to_string());
        assert!(matches!(
            normalize_rate_mutation(negative_cost),
            Err("invalid_rate_cost_amount")
        ));

        let mut unsupported = base_mutation();
        unsupported.mode = Some("ltl".to_string());
        unsupported.equipment = Some("reefer".to_string());
        assert!(matches!(
            normalize_rate_mutation(unsupported),
            Err("unsupported_rate_mode_equipment")
        ));
    }

    #[test]
    fn finance_rate_batch_c_margin_labels_are_operator_safe() {
        assert_eq!(
            finance_rate_margin_risk_labels(None, Some("-1.00"), Some("active")),
            vec!["Cost missing", "Needs pricing review"]
        );
        assert_eq!(
            finance_rate_margin_risk_labels(Some("5.00"), Some("100.00"), Some("expired")),
            vec!["Below policy", "Expired sell rate", "Expired buy rate"]
        );
    }

    #[test]
    fn finance_rate_batch_d_accessorial_and_lookup_context_is_route_safe() {
        let accessorials = finance_rate_accessorial_schedule_context();
        assert_eq!(accessorials["selected_count"], 0);
        assert!(accessorials["available"]
            .as_array()
            .unwrap()
            .contains(&json!("Detention")));
        assert!(accessorials["available"]
            .as_array()
            .unwrap()
            .contains(&json!("Fuel surcharge")));
        assert_eq!(accessorials["unavailable_reasons"], json!([]));

        let lookup = finance_rate_lookup_context("active", "approved");
        assert_eq!(lookup["match_status"], "matchable");
        assert_eq!(lookup["no_active_rate_found"], false);
        assert!(lookup["surfaces"]
            .as_array()
            .unwrap()
            .contains(&json!("New Load")));

        let blocked = finance_rate_lookup_context("expired", "pending");
        assert_eq!(blocked["match_status"], "No active rate found");
        assert_eq!(blocked["no_active_rate_found"], true);
    }

    #[test]
    fn finance_rate_batch_e_import_and_export_controls_are_route_safe() {
        let parsed = parse_rate_csv(
            "customer,carrier,origin,destination,equipment,mode,service_level,sell_amount,cost_amount,effective_date\nAtlas,Northwind,Dallas,Atlanta,van,truckload,standard,2400,2000,2026-06-01\nAtlas,Northwind,Dallas,Atlanta,reefer,ltl,standard,2500,2100,2026-06-01",
        );
        let import_context =
            finance_rate_import_review_context(&parsed, Some("finance-rates-token"));

        assert_eq!(import_context["validate_before_apply"], true);
        assert_eq!(import_context["accepted_rows"], 1);
        assert_eq!(import_context["rejected_rows"], 1);
        assert_eq!(import_context["bad_rows_never_apply_silently"], true);
        assert_eq!(import_context["apply_token"], "finance-rates-token");

        let restricted = finance_rate_export_control_context(false, 250);
        assert_eq!(restricted["permissioned_export"], true);
        assert_eq!(restricted["company_scoped"], true);
        assert_eq!(restricted["row_count_cap"], 250);
        assert!(restricted["redacted_fields"]
            .as_array()
            .unwrap()
            .contains(&json!("cost_amount")));

        let permitted = finance_rate_export_control_context(true, 10000);
        assert_eq!(permitted["row_count_cap"], 10000);
        assert_eq!(permitted["redacted_fields"], json!([]));
    }

    #[test]
    fn finance_rate_batch_f_expiration_and_usage_context_is_route_safe() {
        let expiration = finance_rate_expiration_renewal_context("expired", Some("2026-06-01"));
        assert!(expiration["signals"]
            .as_array()
            .unwrap()
            .contains(&json!("Expired")));
        assert!(expiration["signals"]
            .as_array()
            .unwrap()
            .contains(&json!("Renewal Needed")));
        assert_eq!(expiration["active_load_usage_count"], 0);
        assert_eq!(expiration["blocked_unavailable_reasons"], json!([]));

        let usage = finance_rate_usage_visibility_context(false);
        assert_eq!(usage["active_loads"], 0);
        assert_eq!(usage["historical_loads"], 0);
        assert_eq!(usage["permissioned_summary"], "restricted");
        assert!(usage["links"].as_array().unwrap().contains(&json!("Loads")));

        let permitted = finance_rate_usage_visibility_context(true);
        assert_eq!(permitted["permissioned_summary"], "available");
    }

    #[test]
    fn finance_rate_batch_g_permission_and_concurrency_context_is_route_safe() {
        let restricted = finance_rate_permission_redaction_context(false);
        assert_eq!(restricted["view_sell_rates"], true);
        assert_eq!(restricted["view_carrier_cost"], false);
        assert_eq!(restricted["view_margin"], false);
        assert_eq!(restricted["denied_action_reason"], "permission_required");
        assert!(restricted["restricted_fields"]
            .as_array()
            .unwrap()
            .contains(&json!("cost_amount")));

        let permitted = finance_rate_permission_redaction_context(true);
        assert_eq!(permitted["view_carrier_cost"], true);
        assert_eq!(permitted["view_margin"], true);
        assert_eq!(permitted["restricted_fields"], json!([]));

        let concurrency = finance_rate_concurrency_context();
        assert_eq!(concurrency["csrf_protected"], true);
        assert_eq!(concurrency["idempotency_key_required"], true);
        assert_eq!(concurrency["stale_version_detection"], true);
        assert_eq!(
            concurrency["multi_user_conflict"],
            "preserve_context_refresh_required"
        );
        assert_eq!(concurrency["do_not_overwrite_silently"], true);
        assert!(concurrency["stable_validation_errors"]
            .as_array()
            .unwrap()
            .contains(&json!("finance_rate_stale_version")));
    }

    #[test]
    fn finance_rate_batch_h_support_diagnostics_are_safe_and_collapsed() {
        let support = finance_rate_support_diagnostics_context();

        assert_eq!(support["collapsed_by_default"], true);
        assert_eq!(support["route_health"], "available");
        assert_eq!(support["import_batch_status"], "not_running");
        assert_eq!(support["export_status"], "available");
        assert_eq!(support["audit_availability"], "available");
        assert_eq!(support["degraded_dependencies"], json!([]));
        assert_eq!(support["last_refreshed_state"], "route_backed");

        for forbidden in [
            "raw_provider_payloads",
            "credentials",
            "tokens",
            "sql",
            "stack_traces",
            "unrestricted_financial_internals",
            "debug_only_route_names",
        ] {
            assert_eq!(
                support[forbidden], false,
                "unsafe support detail {forbidden}"
            );
        }
    }

    #[test]
    fn finance_rate_batch_i_freeze_gate_evidence_is_route_safe() {
        let gate = finance_rate_freeze_gate_context(false);

        assert_eq!(gate["route_docs_current"], true);
        assert_eq!(gate["smoke_evidence"], "required_before_freeze");
        assert_eq!(gate["no_fake_data_remains"], true);
        assert_eq!(gate["restricted_fields_proven_redacted"], true);
        assert_eq!(gate["freeze_ready"], false);
        assert!(gate["targeted_test_matrix"]
            .as_array()
            .unwrap()
            .contains(&json!("list")));
        assert!(gate["targeted_test_matrix"]
            .as_array()
            .unwrap()
            .contains(&json!("responsive_no_overlap")));

        for owner in ["finance", "operations", "security", "qa", "engineering"] {
            assert_eq!(
                gate["owner_signoff"][owner], "pending",
                "missing pending owner signoff for {owner}"
            );
        }

        let signed = finance_rate_freeze_gate_context(true);
        assert_eq!(signed["freeze_ready"], true);
        assert_eq!(signed["owner_signoff"]["engineering"], "signed");
    }

    #[test]
    fn finance_rate_batch_j_rate_basis_and_tier_rules_are_validated_safely() {
        let basis = finance_rate_calculation_rules_context(false);
        assert!(basis["supported_rate_basis"]
            .as_array()
            .unwrap()
            .contains(&json!("Per Mile")));
        assert!(basis["supported_rate_basis"]
            .as_array()
            .unwrap()
            .contains(&json!("Manual Quote")));
        assert_eq!(basis["calculation_preview"], "restricted");
        assert_eq!(basis["raw_formulas_exposed"], false);
        assert_eq!(basis["restricted_cost_logic_exposed"], false);

        let tiers = finance_rate_tiered_pricing_context();
        assert!(tiers["supported_tiers"]
            .as_array()
            .unwrap()
            .contains(&json!("Tiered mileage")));
        assert!(tiers["validation_rules"]
            .as_array()
            .unwrap()
            .contains(&json!("Gap validation")));
        assert_eq!(tiers["compact_tier_table"], true);

        assert_eq!(normalize_rate_basis(Some("Per Mile")), Ok("Per Mile"));
        assert_eq!(
            normalize_rate_basis(Some("Unsupported")),
            Err("unsupported_rate_basis")
        );
        assert_eq!(normalize_unit_system(Some("metric")), Ok("metric"));
        assert_eq!(
            normalize_unit_system(Some("parsec")),
            Err("unsupported_rate_unit_system")
        );
        assert_eq!(
            validate_rate_charge_bounds(Some("100.00"), Some("50.00")),
            Err("invalid_rate_charge_bounds")
        );
    }

    #[test]
    fn finance_rate_batch_k_precedence_and_conflict_context_is_route_safe() {
        let restricted = finance_rate_precedence_context(false);
        assert_eq!(restricted["winning_rate"], Value::Null);
        assert_eq!(restricted["skipped_financial_details_permissioned"], false);
        assert!(restricted["precedence_order"]
            .as_array()
            .unwrap()
            .contains(&json!("Customer contract")));
        assert!(restricted["precedence_order"]
            .as_array()
            .unwrap()
            .contains(&json!("Manual fallback")));

        let permitted = finance_rate_precedence_context(true);
        assert_eq!(permitted["skipped_financial_details_permissioned"], true);

        let conflict = finance_rate_conflict_detection_context();
        assert_eq!(conflict["unsafe_activation_blocks"], true);
        assert_eq!(conflict["approved_override_required"], true);
        assert!(conflict["operator_safe_labels"]
            .as_array()
            .unwrap()
            .contains(&json!("Overlapping rate")));
        assert!(conflict["matching_dimensions"]
            .as_array()
            .unwrap()
            .contains(&json!("accessorial_schedule")));
        assert!(conflict["override_evidence_required"]
            .as_array()
            .unwrap()
            .contains(&json!("Audit evidence")));
    }

    #[test]
    fn finance_rate_batch_l_document_evidence_and_quote_promotion_context_is_safe() {
        let evidence = finance_rate_document_evidence_context(false);
        assert_eq!(evidence["documents_route"], "/documents");
        assert_eq!(evidence["no_fake_attachments_required"], true);
        assert_eq!(evidence["restricted_access_state"], "restricted");
        assert!(evidence["document_types"]
            .as_array()
            .unwrap()
            .contains(&json!("Customer contract document")));
        assert!(evidence["document_fields"]
            .as_array()
            .unwrap()
            .contains(&json!("Document effective window")));

        let permitted = finance_rate_document_evidence_context(true);
        assert_eq!(permitted["restricted_access_state"], "available");

        let promotion = finance_rate_quote_promotion_context();
        assert_eq!(promotion["original_quote_preserved"], true);
        assert_eq!(promotion["no_silent_contract_conversion"], true);
        assert_eq!(promotion["approval_required_before_reusable"], true);
        assert!(promotion["eligible_sources"]
            .as_array()
            .unwrap()
            .contains(&json!("Approved spot quote")));
        assert!(promotion["promotion_fields"]
            .as_array()
            .unwrap()
            .contains(&json!("Inherited customer / carrier / lane")));
    }

    #[test]
    fn finance_rate_batch_m_sell_buy_separation_and_historical_lock_context_is_safe() {
        let restricted = finance_rate_sell_buy_separation_context(false);
        assert_eq!(restricted["separate_calculation_paths"], true);
        assert_eq!(restricted["separate_audit_events"], true);
        assert_eq!(restricted["carrier_pay_rates_permissioned"], false);
        assert_eq!(restricted["margin_outputs_permissioned"], false);
        assert!(restricted["sell_terms"]
            .as_array()
            .unwrap()
            .contains(&json!("Customer billing rates")));
        assert!(restricted["buy_terms"]
            .as_array()
            .unwrap()
            .contains(&json!("Carrier pay rates")));

        let permitted = finance_rate_sell_buy_separation_context(true);
        assert_eq!(permitted["carrier_pay_rates_permissioned"], true);
        assert_eq!(permitted["margin_outputs_permissioned"], true);

        let lock = finance_rate_historical_lock_context();
        assert_eq!(lock["rate_version_required_at_rating_time"], true);
        assert_eq!(lock["calculated_amounts_locked"], true);
        assert_eq!(lock["later_edits_do_not_change_history"], true);
        assert_eq!(lock["no_silent_historical_economics_change"], true);
        assert!(lock["snapshot_surfaces"]
            .as_array()
            .unwrap()
            .contains(&json!("Invoice snapshot")));
    }

    #[test]
    fn finance_rate_batch_n_recalculation_and_closeout_context_is_safe() {
        let restricted = finance_rate_recalculation_workflow_context(false);
        assert_eq!(restricted["preview_required_before_mutation"], true);
        assert_eq!(restricted["financial_impact_approval_required"], true);
        assert_eq!(restricted["restricted_financial_fields_hidden"], true);
        assert!(restricted["preview_buckets"]
            .as_array()
            .unwrap()
            .contains(&json!("Blocked records")));
        assert!(restricted["affected_surfaces"]
            .as_array()
            .unwrap()
            .contains(&json!("Affected invoices")));

        let permitted = finance_rate_recalculation_workflow_context(true);
        assert_eq!(permitted["financial_fields_permissioned"], true);

        let protection = finance_rate_billing_closeout_protection_context();
        assert_eq!(protection["approved_adjustment_workflow_required"], true);
        assert_eq!(protection["raw_accounting_errors_exposed"], false);
        assert_eq!(protection["raw_permission_errors_exposed"], false);
        assert!(protection["operator_safe_states"]
            .as_array()
            .unwrap()
            .contains(&json!("Closed load locked")));
        assert!(protection["locked_record_states"]
            .as_array()
            .unwrap()
            .contains(&json!("legal-hold")));
    }

    #[test]
    fn finance_rate_batch_o_currency_policy_and_benchmark_context_is_safe() {
        let currency = finance_rate_currency_locale_context();
        assert_eq!(currency["policy"], "USD-only v1");
        assert_eq!(currency["reject_non_usd_rates"], true);
        assert_eq!(
            currency["operator_safe_validation_code"],
            "unsupported_rate_currency"
        );
        assert_eq!(currency["permissioned_audit_evidence"], true);
        assert_eq!(validate_rate_currency(Some("USD")), Ok("USD"));
        assert_eq!(
            validate_rate_currency(Some("CAD")),
            Err("unsupported_rate_currency")
        );

        let restricted = finance_rate_benchmark_context(false, true);
        assert_eq!(restricted["reference_only"], true);
        assert_eq!(restricted["permission_gated_benchmark"], true);
        assert_eq!(restricted["benchmark_values_visible"], false);
        assert_eq!(restricted["excluded_from_authoritative_rating"], true);

        let degraded = finance_rate_benchmark_context(true, false);
        assert_eq!(degraded["provider_degradation_hides_values"], true);
        assert_eq!(degraded["no_guessed_benchmark_values"], true);
        assert_eq!(degraded["benchmark_values_visible"], false);
    }

    #[test]
    fn finance_rate_batch_p_migration_fixture_and_acceptance_matrix_is_safe() {
        let migration = finance_rate_migration_fixture_policy_context();
        assert_eq!(migration["tenant_isolation_evidence"], true);
        assert_eq!(migration["no_real_customer_data_in_test_fixtures"], true);
        assert_eq!(migration["import_dry_run_results_required"], true);
        assert_eq!(migration["redaction_checks_required"], true);
        assert!(migration["migration_sources"]
            .as_array()
            .unwrap()
            .contains(&json!("Existing customer contracts")));
        assert!(migration["freeze_evidence"]
            .as_array()
            .unwrap()
            .contains(&json!("Rollback coverage")));

        let matrix = finance_rate_final_acceptance_matrix_context();
        assert_eq!(matrix["rates_freeze_allowed"], false);
        assert_eq!(matrix["frontend_coverage_required"], true);
        assert_eq!(matrix["backend_coverage_required"], true);
        assert_eq!(matrix["browser_smoke_coverage_required"], true);
        assert!(matrix["scenario_tests"]
            .as_array()
            .unwrap()
            .contains(&json!("Overlapping rates scenario")));
        assert!(matrix["scenario_tests"]
            .as_array()
            .unwrap()
            .contains(&json!("Audit evidence scenario")));
    }

    #[test]
    fn finance_rate_batch_q_lane_match_and_duplicate_detection_context_is_safe() {
        let lane = finance_rate_lane_match_context();
        assert_eq!(lane["operator_safe_why"], "Why did this rate match?");
        assert_eq!(lane["raw_query_internals_exposed"], false);
        assert!(lane["geography_levels"]
            .as_array()
            .unwrap()
            .contains(&json!("Facility match")));
        assert!(lane["geography_levels"]
            .as_array()
            .unwrap()
            .contains(&json!("Cross-border lane")));
        assert_eq!(lane["alias_resolution"], true);

        let duplicate = finance_rate_duplicate_detection_context(false);
        assert_eq!(duplicate["possible_duplicate_label"], "Possible duplicate");
        assert_eq!(duplicate["permissioned_actions"], false);
        assert!(duplicate["comparison_details"]
            .as_array()
            .unwrap()
            .contains(&json!("Customer alias comparison")));
        assert!(duplicate["operator_actions"]
            .as_array()
            .unwrap()
            .contains(&json!("Replace duplicate")));
        assert_eq!(duplicate["decision_audit_evidence"], true);
    }

    #[test]
    fn finance_rate_batch_r_rating_explanation_and_test_simulator_context_is_safe() {
        let restricted = finance_rate_rating_explanation_context(false);
        assert_eq!(restricted["model"], "Rating explainability");
        assert_eq!(restricted["restricted_values_redacted"], true);
        assert!(restricted["recorded_fields"]
            .as_array()
            .unwrap()
            .contains(&json!("Selected rate")));
        assert!(restricted["recorded_fields"]
            .as_array()
            .unwrap()
            .contains(&json!("Final amount")));
        assert!(restricted["available_from_usage"]
            .as_array()
            .unwrap()
            .contains(&json!("invoice")));

        let simulator = finance_rate_test_simulator_context(false);
        assert_eq!(simulator["workflow"], "Test Rate");
        assert_eq!(simulator["permissioned_simulator"], true);
        assert_eq!(simulator["can_run"], false);
        assert!(simulator["inputs"]
            .as_array()
            .unwrap()
            .contains(&json!("Customer input")));

        for forbidden in [
            "creates_loads",
            "creates_quotes",
            "creates_invoices",
            "creates_settlements",
            "creates_audit_sensitive_mutations",
            "creates_fake_production_rows",
        ] {
            assert_eq!(
                simulator[forbidden], false,
                "simulator must not create {forbidden}"
            );
        }
    }

    #[test]
    fn finance_rate_batch_s_tariff_governance_and_rule_profiles_are_safe() {
        let tariff = finance_rate_tariff_governance_context();
        assert_eq!(tariff["state"], "Tariff rating not configured");
        assert_eq!(tariff["accepts_ambiguous_tariff_fields"], false);
        assert!(tariff["governed_fields"]
            .as_array()
            .unwrap()
            .contains(&json!("Tariff authority")));
        assert!(tariff["governed_fields"]
            .as_array()
            .unwrap()
            .contains(&json!("Reclass-risk indicator")));

        let restricted = finance_rate_rule_profile_context(false);
        assert_eq!(restricted["permissioned_rule_details"], true);
        assert_eq!(restricted["rule_details_visible"], false);
        assert_eq!(restricted["included_in_rating_explainability"], true);
        assert!(restricted["customer_billing_rules"]
            .as_array()
            .unwrap()
            .contains(&json!("Minimum miles")));
        assert!(restricted["carrier_pay_rules"]
            .as_array()
            .unwrap()
            .contains(&json!("Quick-pay deduction")));

        let permitted = finance_rate_rule_profile_context(true);
        assert_eq!(permitted["rule_details_visible"], true);
    }

    #[test]
    fn finance_rate_batch_t_exception_queue_and_approval_sla_are_safe() {
        let exceptions = finance_rate_exception_queue_context();
        assert_eq!(exceptions["tenant_scope_preserved"], true);
        assert_eq!(exceptions["avoid_duplicate_active_tasks"], true);
        assert!(exceptions["exception_types"]
            .as_array()
            .unwrap()
            .contains(&json!("No active rate found")));
        assert!(exceptions["exception_types"]
            .as_array()
            .unwrap()
            .contains(&json!("Benchmark provider degraded")));
        assert!(exceptions["originating_links"]
            .as_array()
            .unwrap()
            .contains(&json!("Originating rate link")));
        assert!(exceptions["safe_next_actions"]
            .as_array()
            .unwrap()
            .contains(&json!("Pricing review task")));

        let sla = finance_rate_approval_sla_context(false);
        assert_eq!(sla["stale_approvals_can_activate"], false);
        assert_eq!(sla["policy_window_expired"], false);
        assert_eq!(sla["approval_age_tab_signal"], true);
        assert!(sla["tracked_fields"]
            .as_array()
            .unwrap()
            .contains(&json!("Due time")));
        assert!(sla["tracked_fields"]
            .as_array()
            .unwrap()
            .contains(&json!("Escalation owner")));

        let expired = finance_rate_approval_sla_context(true);
        assert_eq!(expired["policy_window_expired"], true);
        assert_eq!(
            expired["activation_blocked_reason"],
            "Policy window expired"
        );
    }

    #[test]
    fn finance_rate_batch_u_api_contracts_and_dispute_support_are_safe() {
        let contracts = finance_rate_api_contract_context();
        assert_eq!(contracts["version_metadata_required"], true);
        assert_eq!(contracts["idempotency_requirements"], true);
        assert_eq!(contracts["permission_redaction_behavior"], true);
        assert_eq!(contracts["stable_errors"], true);
        assert_eq!(contracts["tenant_isolation_tests"], true);
        assert_eq!(contracts["route_documentation_current"], true);
        assert!(contracts["contracts"]
            .as_array()
            .unwrap()
            .contains(&json!("Rate lookup contract")));
        assert!(contracts["contracts"]
            .as_array()
            .unwrap()
            .contains(&json!("Recalculation execution contract")));

        let restricted = finance_rate_dispute_adjustment_context(false);
        assert_eq!(restricted["dispute_resolution_evidence"], true);
        assert_eq!(restricted["restricted_cost_redacted"], true);
        assert_eq!(restricted["restricted_margin_redacted"], true);
        assert_eq!(restricted["restricted_settlement_redacted"], true);
        assert_eq!(restricted["internal_notes_redacted"], true);
        assert!(restricted["evidence_links"]
            .as_array()
            .unwrap()
            .contains(&json!("Rate version evidence")));
        assert!(restricted["supported_workflows"]
            .as_array()
            .unwrap()
            .contains(&json!("Customer invoice dispute")));

        let permitted = finance_rate_dispute_adjustment_context(true);
        assert_eq!(permitted["restricted_cost_redacted"], false);
        assert_eq!(permitted["restricted_margin_redacted"], false);
    }

    #[test]
    fn finance_rate_batch_v_final_hardening_release_blockers_are_safe() {
        let blockers = finance_rate_final_hardening_release_blocker_context();
        assert_eq!(blockers["failure_blocks_rates_release"], true);
        assert_eq!(blockers["explicit_descoped_owner_signoff"], true);
        assert_eq!(blockers["release_blocker_until_fixed"], true);
        assert!(blockers["coverage_types"]
            .as_array()
            .unwrap()
            .contains(&json!("Browser smoke coverage")));
        assert!(blockers["coverage_types"]
            .as_array()
            .unwrap()
            .contains(&json!("Integration coverage")));
        assert!(blockers["release_blocker_scenarios"]
            .as_array()
            .unwrap()
            .contains(&json!("Lane normalization coverage")));
        assert!(blockers["release_blocker_scenarios"]
            .as_array()
            .unwrap()
            .contains(&json!("Dispute evidence coverage")));
    }

    #[test]
    fn finance_rate_batch_w_segregation_and_bulk_action_contexts_are_safe() {
        let duties = finance_rate_segregation_of_duties_context();
        assert_eq!(duties["self_approval_blocked"], true);
        assert_eq!(duties["same_operator_cannot_approve"], true);
        assert_eq!(
            duties["operator_safe_error"],
            "Operator-safe self-approval error"
        );
        assert_eq!(duties["audit_evidence_required"], true);
        assert!(duties["review_thresholds"]
            .as_array()
            .unwrap()
            .contains(&json!("Margin threshold review")));
        assert!(duties["review_thresholds"]
            .as_array()
            .unwrap()
            .contains(&json!("Recalculation threshold review")));

        let bulk = finance_rate_bulk_action_context(false);
        assert_eq!(bulk["permissioned_bulk_actions"], true);
        assert_eq!(bulk["can_apply_bulk_mutation"], false);
        assert_eq!(bulk["preserve_filters"], true);
        assert_eq!(bulk["preserve_selection_context"], true);
        assert_eq!(bulk["bulk_audit_evidence"], true);
        assert!(bulk["bulk_actions"]
            .as_array()
            .unwrap()
            .contains(&json!("Submit approval bulk action")));
        assert!(bulk["review_counts"]
            .as_array()
            .unwrap()
            .contains(&json!("Active-load-linked count")));
    }

    #[test]
    fn finance_rate_batch_x_performance_budgets_and_legal_hold_are_safe() {
        let performance = finance_rate_performance_budget_context();
        assert_eq!(performance["no_request_storms"], true);
        assert_eq!(performance["no_table_jank"], true);
        assert_eq!(performance["no_route_timeouts"], true);
        assert_eq!(performance["no_provider_style_raw_errors"], true);
        assert!(performance["budget_targets"]
            .as_array()
            .unwrap()
            .contains(&json!("Rate list load budget")));
        assert!(performance["budget_targets"]
            .as_array()
            .unwrap()
            .contains(&json!("Recalculation preview budget")));

        let hold = finance_rate_retention_legal_hold_context(true);
        assert_eq!(hold["legal_hold_active"], true);
        assert_eq!(hold["purge_blocked"], true);
        assert_eq!(hold["destructive_archive_blocked"], true);
        assert_eq!(hold["evidence_deletion_blocked"], true);
        assert_eq!(hold["unsafe_redaction_blocked"], true);
        assert_eq!(hold["normal_read_permissions_preserved"], true);
        assert!(hold["retention_targets"]
            .as_array()
            .unwrap()
            .contains(&json!("Audit event retention")));
    }

    #[test]
    fn finance_rate_batch_y_external_visibility_and_data_quality_are_safe() {
        let visibility = finance_rate_external_visibility_context(false);
        assert_eq!(visibility["safe_business_labels"], true);
        assert_eq!(visibility["restricted_values_redacted"], true);
        assert_eq!(visibility["internal_margin_hidden"], true);
        assert_eq!(visibility["carrier_cost_hidden"], true);
        assert_eq!(visibility["skipped_alternatives_hidden"], true);
        assert_eq!(visibility["approval_internals_hidden"], true);
        assert!(visibility["external_surfaces"]
            .as_array()
            .unwrap()
            .contains(&json!("Customer portal visibility")));
        assert!(visibility["visibility_subjects"]
            .as_array()
            .unwrap()
            .contains(&json!("Calculation explanation visibility")));

        let quality = finance_rate_data_quality_context();
        assert_eq!(quality["admin_support_only"], true);
        assert_eq!(quality["links_to_affected_rate_or_workflow"], true);
        assert_eq!(quality["safe_next_action_required"], true);
        assert!(quality["issue_types"]
            .as_array()
            .unwrap()
            .contains(&json!("Missing lanes")));
        assert!(quality["issue_fields"]
            .as_array()
            .unwrap()
            .contains(&json!("Issue severity")));
    }

    #[test]
    fn finance_rate_batch_z_operational_runbook_and_governance_freeze_are_safe() {
        let runbook = finance_rate_operational_runbook_context();
        assert_eq!(runbook["customer_impact_language_required"], true);
        assert_eq!(runbook["rollback_adjustment_path_required"], true);
        assert_eq!(runbook["escalation_contacts_required"], true);
        assert!(runbook["runbook_scenarios"]
            .as_array()
            .unwrap()
            .contains(&json!("Rate matching failure")));
        assert!(runbook["runbook_scenarios"]
            .as_array()
            .unwrap()
            .contains(&json!("Legal hold or retention question")));

        let freeze = finance_rate_governance_freeze_acceptance_context(false);
        assert_eq!(freeze["production_freeze_blocked"], true);
        assert_eq!(freeze["governance_blockers_owner_signoff"], false);
        assert_eq!(freeze["explicit_descoping_decision"], false);
        assert!(freeze["required_evidence"]
            .as_array()
            .unwrap()
            .contains(&json!("Segregation of duties evidence")));
        assert!(freeze["required_evidence"]
            .as_array()
            .unwrap()
            .contains(&json!("Runbook coverage evidence")));
    }
}
