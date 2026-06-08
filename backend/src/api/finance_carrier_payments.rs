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
            has_permission, FINANCE_CARRIER_PAYMENTS_APPROVE, FINANCE_CARRIER_PAYMENTS_EXPORT,
            FINANCE_CARRIER_PAYMENTS_READ, FINANCE_CARRIER_PAYMENTS_RELEASE,
            FINANCE_CARRIER_PAYMENTS_RESTRICTED, FINANCE_CARRIER_PAYMENTS_WRITE,
        },
    },
    domain::carrier_payments::{
        carrier_payment_blockers, redact_carrier_payment_for_restricted_permission,
        validate_payment_run_approval_separation, CarrierPaymentEligibilityPacket,
        CarrierPaymentPresentation,
    },
    search::audit::{correlation_id_from_headers, write_search_audit, SearchAuditEvent},
    state::AppState,
};

const FINANCE_CSRF_HEADER: &str = "x-sabertms-csrf";
const FINANCE_CSRF_TOKEN: &str = "finance.v1";
const IDEMPOTENCY_HEADER: &str = "idempotency-key";

pub fn finance_carrier_payment_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_carrier_payments))
        .route("/export", get(export_carrier_payments))
        .route("/payment-runs", post(create_payment_run))
        .route("/payment-runs/:run_id", get(get_payment_run))
        .route("/payment-runs/:run_id/approve", post(approve_payment_run))
        .route("/payment-runs/:run_id/release", post(release_payment_run))
        .route("/:payment_id", get(get_carrier_payment))
}

#[derive(Debug, Deserialize)]
struct CarrierPaymentQuery {
    status: Option<String>,
    payment_state: Option<String>,
    carrier: Option<String>,
    run_id: Option<Uuid>,
    q: Option<String>,
    limit: Option<i64>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct PaymentRunMutation {
    run_key: Option<String>,
    carrier_id: Option<Uuid>,
    carrier_name: Option<String>,
    payment_ids: Option<Vec<Uuid>>,
    payment_numbers: Option<Vec<String>>,
    load_ids: Option<Vec<Uuid>>,
    load_numbers: Option<Vec<String>>,
    payment_amount: Option<String>,
    deduction_amount: Option<String>,
    deduction_reason: Option<String>,
    pod_required: Option<bool>,
    pod_received: Option<bool>,
    rate_confirmation_required: Option<bool>,
    rate_confirmation_received: Option<bool>,
    carrier_invoice_matched: Option<bool>,
    hold_reason: Option<String>,
    payment_method: Option<String>,
    payment_state: Option<String>,
    status: Option<String>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct PaymentRunAction {
    reason: Option<String>,
}

#[derive(Debug, FromRow)]
struct CarrierPaymentRow {
    id: Uuid,
    run_id: Option<Uuid>,
    carrier_id: Option<Uuid>,
    carrier_name: String,
    load_id: Option<Uuid>,
    load_number: Option<String>,
    payment_number: String,
    payment_amount: BigDecimal,
    deduction_amount: BigDecimal,
    deduction_reason: Option<String>,
    payment_method: String,
    payment_state: String,
    status: String,
    pod_required: bool,
    pod_received: bool,
    rate_confirmation_required: bool,
    rate_confirmation_received: bool,
    carrier_invoice_matched: bool,
    hold_reason: Option<String>,
    blockers: Vec<String>,
    version: i32,
    approved_at: Option<chrono::DateTime<Utc>>,
    released_at: Option<chrono::DateTime<Utc>>,
    created_at: chrono::DateTime<Utc>,
    updated_at: chrono::DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct PaymentRunRow {
    id: Uuid,
    run_key: String,
    carrier_name: Option<String>,
    status: String,
    payment_state: String,
    payment_ids: Vec<Uuid>,
    payment_count: i32,
    total_payment_amount: BigDecimal,
    total_deduction_amount: BigDecimal,
    blockers: Vec<String>,
    approved_at: Option<chrono::DateTime<Utc>>,
    approved_by_user_id: Option<Uuid>,
    released_at: Option<chrono::DateTime<Utc>>,
    released_by_user_id: Option<Uuid>,
    created_by_user_id: Option<Uuid>,
    version: i32,
    created_at: chrono::DateTime<Utc>,
    updated_at: chrono::DateTime<Utc>,
}

#[derive(Clone)]
struct NormalizedPaymentRunMutation {
    run_key: String,
    carrier_id: Option<Uuid>,
    carrier_name: String,
    payment_ids: Vec<Uuid>,
    payment_numbers: Vec<String>,
    load_ids: Vec<Uuid>,
    load_numbers: Vec<String>,
    payment_amount: BigDecimal,
    deduction_amount: BigDecimal,
    deduction_reason: Option<String>,
    payment_method: String,
    payment_state: String,
    status: String,
    pod_required: bool,
    pod_received: bool,
    rate_confirmation_required: bool,
    rate_confirmation_received: bool,
    carrier_invoice_matched: bool,
    hold_reason: Option<String>,
    blockers: Vec<String>,
    reason: Option<String>,
}

async fn list_carrier_payments(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CarrierPaymentQuery>,
) -> Response {
    let started = Instant::now();
    let user = match carrier_payment_user(&state, &headers, FINANCE_CARRIER_PAYMENTS_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return carrier_payment_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let limit = query.limit.unwrap_or(100).clamp(1, 250);
    let rows = sqlx::query_as::<_, CarrierPaymentRow>(
        r#"
        select id, run_id, carrier_id, carrier_name, load_id, load_number, payment_number,
               payment_amount, deduction_amount, deduction_reason, payment_method, payment_state,
               status, pod_required, pod_received, rate_confirmation_required,
               rate_confirmation_received, carrier_invoice_matched, hold_reason, blockers,
               version, approved_at, released_at, created_at, updated_at
        from finance_carrier_payments
        where company_name = $1
          and ($2::text is null or status = $2)
          and ($3::text is null or payment_state = $3)
          and ($4::text is null or lower(carrier_name) like '%' || lower($4) || '%')
          and ($5::uuid is null or run_id = $5)
          and ($6::text is null or lower(carrier_name || ' ' || payment_number || ' ' || coalesce(load_number, '')) like '%' || lower($6) || '%')
        order by case when array_length(blockers, 1) is not null then 0 else 1 end,
                 updated_at desc,
                 id
        limit $7
        "#,
    )
    .bind(&company)
    .bind(blank_none(query.status))
    .bind(blank_none(query.payment_state))
    .bind(blank_none(query.carrier))
    .bind(query.run_id)
    .bind(blank_none(query.q))
    .bind(limit)
    .fetch_all(db)
    .await;
    let rows = match rows {
        Ok(rows) => rows,
        Err(_) => {
            return carrier_payment_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_carrier_payment_query_failed",
            )
        }
    };
    let can_view_restricted = has_permission(&user, FINANCE_CARRIER_PAYMENTS_RESTRICTED);
    let records: Vec<Value> = rows
        .iter()
        .map(|row| carrier_payment_json(row, can_view_restricted))
        .collect();
    let _ = audit_carrier_payment(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/carrier-payments",
        "finance_carrier_payment_list",
        "finance_carrier_payment",
        None,
        json!({"limit": limit}),
        records.len(),
        started.elapsed().as_millis(),
    )
    .await;

    Json(json!({
        "records": records,
        "count": records.len(),
        "views": ["payable_queue", "missing_docs", "hold", "approved", "released", "payment_runs"],
        "permissions": {
            "can_write": has_permission(&user, FINANCE_CARRIER_PAYMENTS_WRITE),
            "can_approve": has_permission(&user, FINANCE_CARRIER_PAYMENTS_APPROVE),
            "can_release": has_permission(&user, FINANCE_CARRIER_PAYMENTS_RELEASE),
            "can_export": has_permission(&user, FINANCE_CARRIER_PAYMENTS_EXPORT),
            "can_view_restricted": can_view_restricted
        }
    }))
    .into_response()
}

async fn get_carrier_payment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(payment_id): Path<Uuid>,
) -> Response {
    let user = match carrier_payment_user(&state, &headers, FINANCE_CARRIER_PAYMENTS_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return carrier_payment_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(row) = fetch_carrier_payment_row(db, &company, payment_id)
        .await
        .unwrap_or(None)
    else {
        return carrier_payment_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_carrier_payment_not_found",
        );
    };
    Json(json!({"payment": carrier_payment_json(&row, has_permission(&user, FINANCE_CARRIER_PAYMENTS_RESTRICTED))})).into_response()
}

async fn create_payment_run(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<PaymentRunMutation>,
) -> Response {
    let started = Instant::now();
    let user = match carrier_payment_mutation_user(&state, &headers, FINANCE_CARRIER_PAYMENTS_WRITE)
        .await
    {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return carrier_payment_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let normalized = match normalize_payment_run_mutation(request) {
        Ok(value) => value,
        Err(code) => return carrier_payment_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    if payment_run_duplicate(db, &company, &normalized.run_key)
        .await
        .unwrap_or(true)
    {
        return carrier_payment_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_carrier_payment_duplicate",
        );
    }
    let run_id = Uuid::new_v4();
    let payment_ids = if normalized.payment_ids.is_empty() {
        vec![Uuid::new_v4()]
    } else {
        normalized.payment_ids.clone()
    };
    let payment_count = payment_ids.len() as i32;
    let inserted = sqlx::query(
        r#"
        insert into finance_carrier_payment_runs (
            id, company_name, run_key, carrier_id, carrier_name, status, payment_state,
            payment_ids, payment_count, total_payment_amount, total_deduction_amount,
            blockers, created_by_user_id, idempotency_key, request_hash
        )
        values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15)
        "#,
    )
    .bind(run_id)
    .bind(&company)
    .bind(&normalized.run_key)
    .bind(normalized.carrier_id)
    .bind(&normalized.carrier_name)
    .bind(&normalized.status)
    .bind(&normalized.payment_state)
    .bind(&payment_ids)
    .bind(payment_count)
    .bind(&normalized.payment_amount)
    .bind(&normalized.deduction_amount)
    .bind(&normalized.blockers)
    .bind(user.id)
    .bind(idempotency_key(&headers))
    .bind(request_hash(&format!("{}:{}", company, normalized.run_key)))
    .execute(db)
    .await;
    if inserted.is_err() {
        return carrier_payment_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_carrier_payment_create_failed",
        );
    }
    let payment_number = normalized
        .payment_numbers
        .first()
        .cloned()
        .unwrap_or_else(|| normalized.run_key.clone());
    let inserted_payment = sqlx::query(
        r#"
        insert into finance_carrier_payments (
            id, company_name, run_id, carrier_id, carrier_name, load_id, load_number,
            payment_number, payment_amount, deduction_amount, deduction_reason, payment_method,
            payment_state, status, pod_required, pod_received, rate_confirmation_required,
            rate_confirmation_received, carrier_invoice_matched, hold_reason, blockers,
            approved_at, released_at
        )
        values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,$21,null,null)
        on conflict (company_name, (lower(payment_number))) do nothing
        "#,
    )
    .bind(payment_ids[0])
    .bind(&company)
    .bind(run_id)
    .bind(normalized.carrier_id)
    .bind(&normalized.carrier_name)
    .bind(normalized.load_ids.first().copied())
    .bind(normalized.load_numbers.first().map(String::as_str))
    .bind(&payment_number)
    .bind(&normalized.payment_amount)
    .bind(&normalized.deduction_amount)
    .bind(&normalized.deduction_reason)
    .bind(&normalized.payment_method)
    .bind(&normalized.payment_state)
    .bind(&normalized.status)
    .bind(normalized.pod_required)
    .bind(normalized.pod_received)
    .bind(normalized.rate_confirmation_required)
    .bind(normalized.rate_confirmation_received)
    .bind(normalized.carrier_invoice_matched)
    .bind(&normalized.hold_reason)
    .bind(&normalized.blockers)
    .execute(db)
    .await;
    if inserted_payment.is_err() {
        return carrier_payment_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_carrier_payment_create_failed",
        );
    }
    let _ = insert_payment_run_version(
        db,
        &company,
        run_id,
        1,
        "finance_carrier_payment_run_create",
        normalized.reason.as_deref(),
        &user,
    )
    .await;
    let _ = audit_carrier_payment(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/carrier-payments/payment-runs",
        "finance_carrier_payment_run_create",
        "finance_carrier_payment_run",
        Some(run_id),
        json!({"idempotency_key": idempotency_key(&headers)}),
        1,
        started.elapsed().as_millis(),
    )
    .await;
    (
        StatusCode::CREATED,
        Json(json!({"run_id": run_id, "payment_ids": payment_ids, "created": true})),
    )
        .into_response()
}

async fn get_payment_run(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(run_id): Path<Uuid>,
) -> Response {
    let user = match carrier_payment_user(&state, &headers, FINANCE_CARRIER_PAYMENTS_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return carrier_payment_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(run) = fetch_payment_run_row(db, &company, run_id)
        .await
        .unwrap_or(None)
    else {
        return carrier_payment_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_carrier_payment_run_not_found",
        );
    };
    Json(json!({"payment_run": payment_run_json(&run)})).into_response()
}

async fn approve_payment_run(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(run_id): Path<Uuid>,
    Json(request): Json<PaymentRunAction>,
) -> Response {
    let user =
        match carrier_payment_mutation_user(&state, &headers, FINANCE_CARRIER_PAYMENTS_APPROVE)
            .await
        {
            Ok(user) => user,
            Err(response) => return response,
        };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return carrier_payment_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(existing) = fetch_payment_run_row(db, &company, run_id)
        .await
        .unwrap_or(None)
    else {
        return carrier_payment_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_carrier_payment_run_not_found",
        );
    };
    if let Err(code) =
        validate_payment_run_approval_separation(user.id, existing.created_by_user_id)
    {
        return carrier_payment_error(&headers, StatusCode::CONFLICT, code);
    }
    if !existing.blockers.is_empty() {
        return carrier_payment_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_carrier_payment_not_eligible",
        );
    }
    let approved = sqlx::query(
        r#"
        update finance_carrier_payment_runs
        set status='approved', payment_state='approved', approved_at=coalesce(approved_at, now()),
            approved_by_user_id=$3, version=version + 1, updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(run_id)
    .bind(user.id)
    .execute(db)
    .await;
    if approved.is_err() {
        return carrier_payment_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_carrier_payment_approve_failed",
        );
    }
    let _ = sqlx::query(
        r#"
        update finance_carrier_payments
        set status='approved', payment_state='approved', approved_at=coalesce(approved_at, now()),
            version=version + 1, updated_at=now()
        where company_name=$1 and run_id=$2
        "#,
    )
    .bind(&company)
    .bind(run_id)
    .execute(db)
    .await;
    let _ = insert_payment_run_version(
        db,
        &company,
        run_id,
        existing.version + 1,
        "finance_carrier_payment_approve",
        request.reason.as_deref(),
        &user,
    )
    .await;
    let _ = audit_carrier_payment(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/carrier-payments/payment-runs/:run_id/approve",
        "finance_carrier_payment_approve",
        "finance_carrier_payment_run",
        Some(run_id),
        json!({"idempotency_key": idempotency_key(&headers), "reason": request.reason}),
        1,
        0,
    )
    .await;
    Json(json!({"run_id": run_id, "approved": true})).into_response()
}

async fn release_payment_run(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(run_id): Path<Uuid>,
    Json(request): Json<PaymentRunAction>,
) -> Response {
    let user =
        match carrier_payment_mutation_user(&state, &headers, FINANCE_CARRIER_PAYMENTS_RELEASE)
            .await
        {
            Ok(user) => user,
            Err(response) => return response,
        };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return carrier_payment_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(existing) = fetch_payment_run_row(db, &company, run_id)
        .await
        .unwrap_or(None)
    else {
        return carrier_payment_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_carrier_payment_run_not_found",
        );
    };
    if existing.status != "approved" {
        return carrier_payment_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_carrier_payment_release_blocked",
        );
    }
    let released = sqlx::query(
        r#"
        update finance_carrier_payment_runs
        set status='released', payment_state='released', released_at=coalesce(released_at, now()),
            released_by_user_id=$3, version=version + 1, updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(run_id)
    .bind(user.id)
    .execute(db)
    .await;
    if released.is_err() {
        return carrier_payment_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_carrier_payment_release_failed",
        );
    }
    let _ = sqlx::query(
        r#"
        update finance_carrier_payments
        set status='released', payment_state='released', released_at=coalesce(released_at, now()),
            version=version + 1, updated_at=now()
        where company_name=$1 and run_id=$2
        "#,
    )
    .bind(&company)
    .bind(run_id)
    .execute(db)
    .await;
    let _ = insert_payment_run_version(
        db,
        &company,
        run_id,
        existing.version + 1,
        "finance_carrier_payment_release",
        request.reason.as_deref(),
        &user,
    )
    .await;
    if audit_carrier_payment(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/carrier-payments/payment-runs/:run_id/release",
        "finance_carrier_payment_release",
        "finance_carrier_payment_run",
        Some(run_id),
        json!({"idempotency_key": idempotency_key(&headers), "reason": request.reason}),
        1,
        0,
    )
    .await
    .is_err()
    {
        return carrier_payment_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_carrier_payment_audit_failed",
        );
    }
    Json(json!({"run_id": run_id, "released": true})).into_response()
}

async fn export_carrier_payments(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CarrierPaymentQuery>,
) -> Response {
    let user = match carrier_payment_user(&state, &headers, FINANCE_CARRIER_PAYMENTS_EXPORT).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return carrier_payment_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let rows = fetch_carrier_payment_rows(db, &company, query.limit.unwrap_or(500).clamp(1, 1000))
        .await
        .unwrap_or_default();
    let can_view_restricted = has_permission(&user, FINANCE_CARRIER_PAYMENTS_RESTRICTED);
    let mut csv = String::from(
        "Payment,Carrier,Load,Status,Payment State,Method,Amount,Deductions,Hold,Blockers,Redaction\n",
    );
    for row in &rows {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{},{}\n",
            csv_cell(&row.payment_number),
            csv_cell(&row.carrier_name),
            csv_cell(row.load_number.as_deref().unwrap_or_default()),
            row.status,
            row.payment_state,
            row.payment_method,
            if can_view_restricted {
                row.payment_amount.to_string()
            } else {
                "[redacted]".to_string()
            },
            if can_view_restricted {
                row.deduction_amount.to_string()
            } else {
                "[redacted]".to_string()
            },
            csv_cell(row.hold_reason.as_deref().unwrap_or_default()),
            csv_cell(&row.blockers.join(";")),
            if can_view_restricted {
                "full"
            } else {
                "payables_restricted"
            }
        ));
    }
    let _ = audit_carrier_payment(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/carrier-payments/export",
        "finance_carrier_payment_export",
        "finance_carrier_payment",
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
                HeaderValue::from_static("attachment; filename=\"finance-carrier-payments.csv\""),
            ),
        ],
        csv,
    )
        .into_response()
}

async fn carrier_payment_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
) -> Result<AuthUser, Response> {
    let user = require_user(state, headers).await?;
    if !has_permission(&user, permission) {
        return Err(carrier_payment_error(
            headers,
            StatusCode::FORBIDDEN,
            "forbidden",
        ));
    }
    Ok(user)
}

async fn carrier_payment_mutation_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
) -> Result<AuthUser, Response> {
    let user = carrier_payment_user(state, headers, permission).await?;
    require_csrf(headers)?;
    if idempotency_key(headers).is_none() {
        return Err(carrier_payment_error(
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
        .ok_or_else(|| {
            carrier_payment_error(headers, StatusCode::FORBIDDEN, "finance_csrf_required")
        })
}

fn company_scope(user: &AuthUser) -> Result<String, Response> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "missing_company_scope"))
}

fn carrier_payment_error(headers: &HeaderMap, status: StatusCode, code: &'static str) -> Response {
    api_error_with_correlation(
        status,
        code,
        correlation_id_from_headers(headers).as_deref(),
    )
}

fn normalize_payment_run_mutation(
    request: PaymentRunMutation,
) -> Result<NormalizedPaymentRunMutation, &'static str> {
    let run_key = required_text(request.run_key, "missing_carrier_payment_run_key")?;
    let carrier_name = required_text(request.carrier_name, "missing_carrier_payment_carrier")?;
    let payment_amount =
        parse_money(request.payment_amount.as_deref()).ok_or("missing_carrier_payment_amount")?;
    let deduction_amount =
        parse_money(request.deduction_amount.as_deref()).unwrap_or_else(|| BigDecimal::from(0));
    let pod_required = request.pod_required.unwrap_or(true);
    let pod_received = request.pod_received.unwrap_or(false);
    let rate_confirmation_required = request.rate_confirmation_required.unwrap_or(true);
    let rate_confirmation_received = request.rate_confirmation_received.unwrap_or(false);
    let carrier_invoice_matched = request.carrier_invoice_matched.unwrap_or(false);
    let hold_reason = blank_none(request.hold_reason);
    let payment_ids = request.payment_ids.unwrap_or_default();
    let packet = CarrierPaymentEligibilityPacket {
        payment_id: payment_ids.first().copied().unwrap_or_else(Uuid::nil),
        carrier_name: carrier_name.clone(),
        load_id: request
            .load_ids
            .as_ref()
            .and_then(|load_ids| load_ids.first().copied()),
        payment_amount: payment_amount.clone(),
        pod_required,
        pod_received,
        rate_confirmation_required,
        rate_confirmation_received,
        carrier_invoice_matched,
        hold_reason: hold_reason.clone(),
    };
    let blockers = carrier_payment_blockers(&packet)
        .into_iter()
        .map(str::to_string)
        .collect();
    Ok(NormalizedPaymentRunMutation {
        run_key,
        carrier_id: request.carrier_id,
        carrier_name,
        payment_ids,
        payment_numbers: normalize_text_list(request.payment_numbers.unwrap_or_default()),
        load_ids: request.load_ids.unwrap_or_default(),
        load_numbers: normalize_text_list(request.load_numbers.unwrap_or_default()),
        payment_amount,
        deduction_amount,
        deduction_reason: blank_none(request.deduction_reason),
        payment_method: blank_none(request.payment_method).unwrap_or_else(|| "ach".to_string()),
        payment_state: request
            .payment_state
            .unwrap_or_else(|| "pending".to_string()),
        status: request.status.unwrap_or_else(|| "draft".to_string()),
        pod_required,
        pod_received,
        rate_confirmation_required,
        rate_confirmation_received,
        carrier_invoice_matched,
        hold_reason,
        blockers,
        reason: blank_none(request.reason),
    })
}

async fn fetch_carrier_payment_row(
    db: &sqlx::PgPool,
    company: &str,
    payment_id: Uuid,
) -> Result<Option<CarrierPaymentRow>, sqlx::Error> {
    sqlx::query_as::<_, CarrierPaymentRow>(CARRIER_PAYMENT_SELECT_SQL)
        .bind(company)
        .bind(payment_id)
        .fetch_optional(db)
        .await
}

async fn fetch_carrier_payment_rows(
    db: &sqlx::PgPool,
    company: &str,
    limit: i64,
) -> Result<Vec<CarrierPaymentRow>, sqlx::Error> {
    sqlx::query_as::<_, CarrierPaymentRow>(
        r#"
        select id, run_id, carrier_id, carrier_name, load_id, load_number, payment_number,
               payment_amount, deduction_amount, deduction_reason, payment_method, payment_state,
               status, pod_required, pod_received, rate_confirmation_required,
               rate_confirmation_received, carrier_invoice_matched, hold_reason, blockers,
               version, approved_at, released_at, created_at, updated_at
        from finance_carrier_payments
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

const CARRIER_PAYMENT_SELECT_SQL: &str = r#"
select id, run_id, carrier_id, carrier_name, load_id, load_number, payment_number,
       payment_amount, deduction_amount, deduction_reason, payment_method, payment_state,
       status, pod_required, pod_received, rate_confirmation_required,
       rate_confirmation_received, carrier_invoice_matched, hold_reason, blockers,
       version, approved_at, released_at, created_at, updated_at
from finance_carrier_payments
where company_name = $1 and id = $2
limit 1
"#;

async fn fetch_payment_run_row(
    db: &sqlx::PgPool,
    company: &str,
    run_id: Uuid,
) -> Result<Option<PaymentRunRow>, sqlx::Error> {
    sqlx::query_as::<_, PaymentRunRow>(
        r#"
        select id, run_key, carrier_name, status, payment_state, payment_ids, payment_count,
               total_payment_amount, total_deduction_amount, blockers, approved_at,
               approved_by_user_id, released_at, released_by_user_id, created_by_user_id,
               version, created_at, updated_at
        from finance_carrier_payment_runs
        where company_name = $1 and id = $2
        limit 1
        "#,
    )
    .bind(company)
    .bind(run_id)
    .fetch_optional(db)
    .await
}

async fn payment_run_duplicate(
    db: &sqlx::PgPool,
    company: &str,
    run_key: &str,
) -> Result<bool, sqlx::Error> {
    let count: i64 = sqlx::query_scalar(
        r#"
        select count(*)
        from finance_carrier_payment_runs
        where company_name = $1 and lower(run_key) = lower($2)
        "#,
    )
    .bind(company)
    .bind(run_key)
    .fetch_one(db)
    .await?;
    Ok(count > 0)
}

async fn insert_payment_run_version(
    db: &sqlx::PgPool,
    company: &str,
    run_id: Uuid,
    version: i32,
    operation: &str,
    reason: Option<&str>,
    user: &AuthUser,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into finance_carrier_payment_run_versions (
            id, company_name, run_id, version, snapshot, changed_by_user_id,
            change_reason, operation
        )
        select $1, company_name, id, $3, to_jsonb(finance_carrier_payment_runs.*), $4, $5, $6
        from finance_carrier_payment_runs
        where company_name = $2 and id = $7
        on conflict (company_name, run_id, version) do nothing
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company)
    .bind(version)
    .bind(user.id)
    .bind(reason)
    .bind(operation)
    .bind(run_id)
    .execute(db)
    .await
    .map(|_| ())
}

async fn audit_carrier_payment(
    db: &sqlx::PgPool,
    headers: &HeaderMap,
    user: &AuthUser,
    company: &str,
    route: &str,
    operation: &str,
    record_type: &str,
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
            "finance_carrier_payments",
            filters,
            result_count,
            duration_ms,
        )
        .for_company(Some(company))
        .with_route(route)
        .with_operation(operation)
        .with_record(
            Some(record_type),
            record_id.map(|id| id.to_string()).as_deref(),
        )
        .with_correlation_id(correlation_id_from_headers(headers).as_deref()),
    )
    .await
}

fn carrier_payment_json(row: &CarrierPaymentRow, can_view_restricted: bool) -> Value {
    let presentation = CarrierPaymentPresentation {
        payment_id: row.id,
        run_id: row.run_id,
        carrier_name: row.carrier_name.clone(),
        load_number: row.load_number.clone(),
        payment_amount: row.payment_amount.clone(),
        deduction_amount: row.deduction_amount.clone(),
        payment_state: row.payment_state.clone(),
    };
    let mut value =
        redact_carrier_payment_for_restricted_permission(&presentation, can_view_restricted);
    if let Some(object) = value.as_object_mut() {
        object.insert("carrier_id".to_string(), json!(row.carrier_id));
        object.insert("load_id".to_string(), json!(row.load_id));
        object.insert("payment_number".to_string(), json!(row.payment_number));
        object.insert("payment_method".to_string(), json!(row.payment_method));
        object.insert("status".to_string(), json!(row.status));
        object.insert("deduction_reason".to_string(), json!(row.deduction_reason));
        object.insert("pod_required".to_string(), json!(row.pod_required));
        object.insert("pod_received".to_string(), json!(row.pod_received));
        object.insert(
            "rate_confirmation_required".to_string(),
            json!(row.rate_confirmation_required),
        );
        object.insert(
            "rate_confirmation_received".to_string(),
            json!(row.rate_confirmation_received),
        );
        object.insert(
            "carrier_invoice_matched".to_string(),
            json!(row.carrier_invoice_matched),
        );
        object.insert("hold_reason".to_string(), json!(row.hold_reason));
        object.insert("blockers".to_string(), json!(row.blockers));
        object.insert("approved_at".to_string(), json!(row.approved_at));
        object.insert("released_at".to_string(), json!(row.released_at));
        object.insert("version".to_string(), json!(row.version));
        object.insert("created_at".to_string(), json!(row.created_at));
        object.insert("updated_at".to_string(), json!(row.updated_at));
    }
    value
}

fn payment_run_json(row: &PaymentRunRow) -> Value {
    json!({
        "id": row.id,
        "run_key": row.run_key,
        "carrier_name": row.carrier_name,
        "status": row.status,
        "payment_state": row.payment_state,
        "payment_ids": row.payment_ids,
        "payment_count": row.payment_count,
        "total_payment_amount": row.total_payment_amount.to_string(),
        "total_deduction_amount": row.total_deduction_amount.to_string(),
        "blockers": row.blockers,
        "approved_at": row.approved_at,
        "approved_by_user_id": row.approved_by_user_id,
        "released_at": row.released_at,
        "released_by_user_id": row.released_by_user_id,
        "created_by_user_id": row.created_by_user_id,
        "version": row.version,
        "created_at": row.created_at,
        "updated_at": row.updated_at
    })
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
    fn finance_carrier_payment_routes_require_payment_run_guards_and_docs() {
        let source = include_str!("finance_carrier_payments.rs");
        let docs = include_str!("../../../apiroutes.md");
        for required in [
            "finance_carrier_payment_routes",
            "GET /api/finance/carrier-payments",
            "GET /api/finance/carrier-payments/:payment_id",
            "POST /api/finance/carrier-payments/payment-runs",
            "GET /api/finance/carrier-payments/payment-runs/:run_id",
            "POST /api/finance/carrier-payments/payment-runs/:run_id/approve",
            "POST /api/finance/carrier-payments/payment-runs/:run_id/release",
            "GET /api/finance/carrier-payments/export",
            "FINANCE_CARRIER_PAYMENTS_READ",
            "FINANCE_CARRIER_PAYMENTS_WRITE",
            "FINANCE_CARRIER_PAYMENTS_APPROVE",
            "FINANCE_CARRIER_PAYMENTS_RELEASE",
            "FINANCE_CARRIER_PAYMENTS_EXPORT",
            "FINANCE_CARRIER_PAYMENTS_RESTRICTED",
            "finance.v1",
            "idempotency-key",
            "finance_carrier_payment_duplicate",
            "finance_carrier_payment_release",
            "payables_restricted",
        ] {
            assert!(
                source.contains(required),
                "missing carrier payment source contract {required}"
            );
            assert!(
                docs.contains(required),
                "missing carrier payment docs contract {required}"
            );
        }
    }

    #[test]
    fn carrier_payment_run_mutation_defaults_missing_documents_to_hold() {
        let normalized = normalize_payment_run_mutation(PaymentRunMutation {
            run_key: Some("RUN-1".to_string()),
            carrier_name: Some("Blue Line".to_string()),
            payment_amount: Some("1500.00".to_string()),
            ..PaymentRunMutation::default()
        })
        .expect("normalized carrier payment run");

        assert_eq!(normalized.status, "draft");
        assert_eq!(normalized.payment_state, "pending");
        assert_eq!(normalized.payment_method, "ach");
        assert!(normalized.blockers.contains(&"missing_pod".to_string()));
        assert!(normalized
            .blockers
            .contains(&"missing_rate_confirmation".to_string()));
        assert!(normalized
            .blockers
            .contains(&"carrier_invoice_unmatched".to_string()));
    }
}
