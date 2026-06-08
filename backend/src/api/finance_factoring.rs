use std::{str::FromStr, time::Instant};

use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, patch, post},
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
            has_permission, FINANCE_FACTORING_EXPORT, FINANCE_FACTORING_FUNDING,
            FINANCE_FACTORING_READ, FINANCE_FACTORING_RESTRICTED, FINANCE_FACTORING_WRITE,
        },
    },
    domain::factoring::{
        factoring_eligibility_blockers, redact_factoring_for_restricted_permission,
        FactoringEligibilityPacket, FactoringSubmissionPresentation,
    },
    search::audit::{correlation_id_from_headers, write_search_audit, SearchAuditEvent},
    state::AppState,
};

const FINANCE_CSRF_HEADER: &str = "x-sabertms-csrf";
const FINANCE_CSRF_TOKEN: &str = "finance.v1";
const IDEMPOTENCY_HEADER: &str = "idempotency-key";

pub fn finance_factoring_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_factoring))
        .route("/export", get(export_factoring))
        .route("/submissions", post(create_submission))
        .route("/submissions/:submission_id", patch(update_submission))
        .route("/submissions/:submission_id/send", post(send_submission))
        .route("/:factoring_id", get(get_factoring_submission))
}

#[derive(Debug, Deserialize)]
struct FactoringQuery {
    status: Option<String>,
    funding_status: Option<String>,
    factor: Option<String>,
    q: Option<String>,
    limit: Option<i64>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct FactoringMutation {
    factor_name: Option<String>,
    factor_account_ref: Option<String>,
    customer_name: Option<String>,
    invoice_ids: Option<Vec<Uuid>>,
    invoice_numbers: Option<Vec<String>>,
    batch_key: Option<String>,
    status: Option<String>,
    funding_status: Option<String>,
    advance_rate: Option<String>,
    reserve_rate: Option<String>,
    invoice_amount: Option<String>,
    advance_amount: Option<String>,
    reserve_amount: Option<String>,
    rejection_reason: Option<String>,
    document_packet_refs: Option<Vec<String>>,
    eligibility_snapshot: Option<Value>,
    reason: Option<String>,
}

#[derive(Debug, FromRow)]
struct FactoringRow {
    id: Uuid,
    factor_name: String,
    factor_account_ref: Option<String>,
    customer_name: Option<String>,
    invoice_ids: Vec<Uuid>,
    invoice_numbers: Vec<String>,
    batch_key: String,
    status: String,
    funding_status: String,
    advance_rate: BigDecimal,
    reserve_rate: BigDecimal,
    invoice_amount: BigDecimal,
    advance_amount: BigDecimal,
    reserve_amount: BigDecimal,
    rejection_reason: Option<String>,
    document_packet_refs: Vec<String>,
    eligibility_snapshot: Value,
    blockers: Vec<String>,
    sent_at: Option<chrono::DateTime<Utc>>,
    funded_at: Option<chrono::DateTime<Utc>>,
    paid_at: Option<chrono::DateTime<Utc>>,
    version: i32,
    created_at: chrono::DateTime<Utc>,
    updated_at: chrono::DateTime<Utc>,
}

#[derive(Clone)]
struct NormalizedFactoringMutation {
    factor_name: String,
    factor_account_ref: Option<String>,
    customer_name: Option<String>,
    invoice_ids: Vec<Uuid>,
    invoice_numbers: Vec<String>,
    batch_key: String,
    status: String,
    funding_status: String,
    advance_rate: BigDecimal,
    reserve_rate: BigDecimal,
    invoice_amount: BigDecimal,
    advance_amount: BigDecimal,
    reserve_amount: BigDecimal,
    rejection_reason: Option<String>,
    document_packet_refs: Vec<String>,
    eligibility_snapshot: Value,
    blockers: Vec<String>,
    reason: Option<String>,
}

async fn list_factoring(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FactoringQuery>,
) -> Response {
    let started = Instant::now();
    let user = match factoring_user(&state, &headers, FINANCE_FACTORING_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return factoring_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let limit = query.limit.unwrap_or(100).clamp(1, 250);
    let rows = sqlx::query_as::<_, FactoringRow>(
        r#"
        select id, factor_name, factor_account_ref, customer_name, invoice_ids, invoice_numbers,
               batch_key, status, funding_status, advance_rate, reserve_rate, invoice_amount,
               advance_amount, reserve_amount, rejection_reason, document_packet_refs,
               eligibility_snapshot, blockers, sent_at, funded_at, paid_at, version, created_at, updated_at
        from finance_factoring_submissions
        where company_name = $1
          and ($2::text is null or status = $2)
          and ($3::text is null or funding_status = $3)
          and ($4::text is null or lower(factor_name) like '%' || lower($4) || '%')
          and ($5::text is null or lower(factor_name || ' ' || batch_key || ' ' || coalesce(customer_name, '')) like '%' || lower($5) || '%')
        order by updated_at desc, id
        limit $6
        "#,
    )
    .bind(&company)
    .bind(blank_none(query.status))
    .bind(blank_none(query.funding_status))
    .bind(blank_none(query.factor))
    .bind(blank_none(query.q))
    .bind(limit)
    .fetch_all(db)
    .await;
    let rows = match rows {
        Ok(rows) => rows,
        Err(_) => {
            return factoring_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_factoring_query_failed",
            )
        }
    };
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let records: Vec<Value> = rows
        .iter()
        .map(|row| factoring_json(row, can_view_restricted))
        .collect();
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring",
        "finance_factoring_list",
        None,
        json!({"limit": limit}),
        records.len(),
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({
        "records": records,
        "count": records.len(),
        "views": ["eligibility_queue", "batch_builder", "submitted", "funded", "rejected", "paid"],
        "permissions": {
            "can_write": has_permission(&user, FINANCE_FACTORING_WRITE),
            "can_manage_funding": has_permission(&user, FINANCE_FACTORING_FUNDING),
            "can_export": has_permission(&user, FINANCE_FACTORING_EXPORT),
            "can_view_restricted": can_view_restricted
        }
    }))
    .into_response()
}

async fn get_factoring_submission(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(factoring_id): Path<Uuid>,
) -> Response {
    let user = match factoring_user(&state, &headers, FINANCE_FACTORING_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return factoring_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(row) = fetch_factoring_row(db, &company, factoring_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    Json(json!({"submission": factoring_json(&row, has_permission(&user, FINANCE_FACTORING_RESTRICTED))})).into_response()
}

async fn create_submission(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<FactoringMutation>,
) -> Response {
    let started = Instant::now();
    let user = match factoring_mutation_user(&state, &headers, FINANCE_FACTORING_WRITE).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return factoring_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let normalized = match normalize_factoring_mutation(request) {
        Ok(value) => value,
        Err(code) => return factoring_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    if factoring_duplicate(db, &company, None, &normalized.batch_key)
        .await
        .unwrap_or(true)
    {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_duplicate_batch",
        );
    }
    let id = Uuid::new_v4();
    let inserted = sqlx::query(
        r#"
        insert into finance_factoring_submissions (
            id, company_name, factor_name, factor_account_ref, customer_name, invoice_ids,
            invoice_numbers, batch_key, status, funding_status, advance_rate, reserve_rate,
            invoice_amount, advance_amount, reserve_amount, rejection_reason, document_packet_refs,
            eligibility_snapshot, blockers, created_by_user_id, idempotency_key, request_hash
        )
        values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18::jsonb,$19,$20,$21,$22)
        "#,
    )
    .bind(id)
    .bind(&company)
    .bind(&normalized.factor_name)
    .bind(&normalized.factor_account_ref)
    .bind(&normalized.customer_name)
    .bind(&normalized.invoice_ids)
    .bind(&normalized.invoice_numbers)
    .bind(&normalized.batch_key)
    .bind(&normalized.status)
    .bind(&normalized.funding_status)
    .bind(&normalized.advance_rate)
    .bind(&normalized.reserve_rate)
    .bind(&normalized.invoice_amount)
    .bind(&normalized.advance_amount)
    .bind(&normalized.reserve_amount)
    .bind(&normalized.rejection_reason)
    .bind(&normalized.document_packet_refs)
    .bind(normalized.eligibility_snapshot.to_string())
    .bind(&normalized.blockers)
    .bind(user.id)
    .bind(idempotency_key(&headers))
    .bind(request_hash(&format!("{}:{}", company, normalized.batch_key)))
    .execute(db)
    .await;
    if inserted.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_create_failed",
        );
    }
    let _ = insert_factoring_version(
        db,
        &company,
        id,
        1,
        "finance_factoring_submission_create",
        normalized.reason.as_deref(),
        &user,
    )
    .await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/submissions",
        "finance_factoring_submission_create",
        Some(id),
        json!({"idempotency_key": idempotency_key(&headers)}),
        1,
        started.elapsed().as_millis(),
    )
    .await;
    (
        StatusCode::CREATED,
        Json(json!({"submission_id": id, "created": true})),
    )
        .into_response()
}

async fn update_submission(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(submission_id): Path<Uuid>,
    Json(request): Json<FactoringMutation>,
) -> Response {
    let user = match factoring_mutation_user(&state, &headers, FINANCE_FACTORING_WRITE).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return factoring_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(existing) = fetch_factoring_row(db, &company, submission_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    if funding_fields_present(&request) && !has_permission(&user, FINANCE_FACTORING_FUNDING) {
        return factoring_error(
            &headers,
            StatusCode::FORBIDDEN,
            "finance_factoring_funding_state",
        );
    }
    let normalized = match merge_factoring_mutation(&existing, request) {
        Ok(value) => value,
        Err(code) => return factoring_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    if factoring_duplicate(db, &company, Some(submission_id), &normalized.batch_key)
        .await
        .unwrap_or(true)
    {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_duplicate_batch",
        );
    }
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set factor_name=$3, factor_account_ref=$4, customer_name=$5, invoice_ids=$6,
            invoice_numbers=$7, batch_key=$8, status=$9, funding_status=$10,
            advance_rate=$11, reserve_rate=$12, invoice_amount=$13, advance_amount=$14,
            reserve_amount=$15, rejection_reason=$16, document_packet_refs=$17,
            eligibility_snapshot=$18::jsonb, blockers=$19,
            funded_at=case when $10 = 'funded' and funded_at is null then now() else funded_at end,
            paid_at=case when $10 = 'paid' and paid_at is null then now() else paid_at end,
            version=version + 1, updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(submission_id)
    .bind(&normalized.factor_name)
    .bind(&normalized.factor_account_ref)
    .bind(&normalized.customer_name)
    .bind(&normalized.invoice_ids)
    .bind(&normalized.invoice_numbers)
    .bind(&normalized.batch_key)
    .bind(&normalized.status)
    .bind(&normalized.funding_status)
    .bind(&normalized.advance_rate)
    .bind(&normalized.reserve_rate)
    .bind(&normalized.invoice_amount)
    .bind(&normalized.advance_amount)
    .bind(&normalized.reserve_amount)
    .bind(&normalized.rejection_reason)
    .bind(&normalized.document_packet_refs)
    .bind(normalized.eligibility_snapshot.to_string())
    .bind(&normalized.blockers)
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_update_failed",
        );
    }
    let operation = if funding_fields_present_normalized(&existing, &normalized) {
        "finance_factoring_funding_state"
    } else {
        "finance_factoring_submission_update"
    };
    let _ = insert_factoring_version(
        db,
        &company,
        submission_id,
        existing.version + 1,
        operation,
        normalized.reason.as_deref(),
        &user,
    )
    .await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "PATCH /api/finance/factoring/submissions/:submission_id",
        operation,
        Some(submission_id),
        json!({"changed": true}),
        1,
        0,
    )
    .await;
    Json(json!({"submission_id": submission_id, "updated": true})).into_response()
}

async fn send_submission(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(submission_id): Path<Uuid>,
) -> Response {
    let user = match factoring_mutation_user(&state, &headers, FINANCE_FACTORING_WRITE).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return factoring_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(existing) = fetch_factoring_row(db, &company, submission_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    if !existing.blockers.is_empty() {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_not_eligible",
        );
    }
    let sent = sqlx::query(
        r#"
        update finance_factoring_submissions
        set status='submitted', funding_status='submitted', sent_at=coalesce(sent_at, now()),
            version=version + 1, updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(submission_id)
    .execute(db)
    .await;
    if sent.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_send_failed",
        );
    }
    let _ = insert_factoring_version(
        db,
        &company,
        submission_id,
        existing.version + 1,
        "finance_factoring_submission_send",
        Some("sent to factor"),
        &user,
    )
    .await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/submissions/:submission_id/send",
        "finance_factoring_submission_send",
        Some(submission_id),
        json!({"idempotency_key": idempotency_key(&headers)}),
        1,
        0,
    )
    .await;
    Json(json!({"submission_id": submission_id, "sent": true})).into_response()
}

async fn export_factoring(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FactoringQuery>,
) -> Response {
    let user = match factoring_user(&state, &headers, FINANCE_FACTORING_EXPORT).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return factoring_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let rows = fetch_factoring_rows(db, &company, query.limit.unwrap_or(500).clamp(1, 1000))
        .await
        .unwrap_or_default();
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let mut csv = String::from("Batch,Factor,Customer,Status,Funding Status,Invoices,Invoice Amount,Advance,Reserve,Rejection,Documents,Redaction\n");
    for row in &rows {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{},{},{}\n",
            csv_cell(&row.batch_key),
            csv_cell(&row.factor_name),
            csv_cell(row.customer_name.as_deref().unwrap_or_default()),
            row.status,
            row.funding_status,
            csv_cell(&row.invoice_numbers.join(";")),
            row.invoice_amount,
            if can_view_restricted {
                row.advance_amount.to_string()
            } else {
                "[redacted]".to_string()
            },
            if can_view_restricted {
                row.reserve_amount.to_string()
            } else {
                "[redacted]".to_string()
            },
            csv_cell(row.rejection_reason.as_deref().unwrap_or_default()),
            csv_cell(&row.document_packet_refs.join(";")),
            if can_view_restricted {
                "full"
            } else {
                "funding_restricted"
            }
        ));
    }
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/export",
        "finance_factoring_export",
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
                HeaderValue::from_static("attachment; filename=\"finance-factoring.csv\""),
            ),
        ],
        csv,
    )
        .into_response()
}

async fn factoring_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
) -> Result<AuthUser, Response> {
    let user = require_user(state, headers).await?;
    if !has_permission(&user, permission) {
        return Err(factoring_error(headers, StatusCode::FORBIDDEN, "forbidden"));
    }
    Ok(user)
}

async fn factoring_mutation_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
) -> Result<AuthUser, Response> {
    let user = factoring_user(state, headers, permission).await?;
    require_csrf(headers)?;
    if idempotency_key(headers).is_none() {
        return Err(factoring_error(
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
        .ok_or_else(|| factoring_error(headers, StatusCode::FORBIDDEN, "finance_csrf_required"))
}

fn company_scope(user: &AuthUser) -> Result<String, Response> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "missing_company_scope"))
}

fn factoring_error(headers: &HeaderMap, status: StatusCode, code: &'static str) -> Response {
    api_error_with_correlation(
        status,
        code,
        correlation_id_from_headers(headers).as_deref(),
    )
}

fn normalize_factoring_mutation(
    request: FactoringMutation,
) -> Result<NormalizedFactoringMutation, &'static str> {
    let factor_name = required_text(request.factor_name, "missing_factoring_factor")?;
    let batch_key = required_text(request.batch_key, "missing_factoring_batch_key")?;
    let invoice_ids = request.invoice_ids.unwrap_or_default();
    let invoice_amount =
        parse_money(request.invoice_amount.as_deref()).ok_or("missing_factoring_invoice_amount")?;
    let advance_rate =
        parse_money(request.advance_rate.as_deref()).unwrap_or_else(|| BigDecimal::from(85));
    let reserve_rate =
        parse_money(request.reserve_rate.as_deref()).unwrap_or_else(|| BigDecimal::from(15));
    let advance_amount = parse_money(request.advance_amount.as_deref())
        .unwrap_or_else(|| invoice_amount.clone() * advance_rate.clone() / BigDecimal::from(100));
    let reserve_amount = parse_money(request.reserve_amount.as_deref())
        .unwrap_or_else(|| invoice_amount.clone() - advance_amount.clone());
    let document_packet_refs =
        normalize_text_list(request.document_packet_refs.unwrap_or_default());
    let packet = FactoringEligibilityPacket {
        submission_id: Uuid::nil(),
        factor_name: Some(factor_name.clone()),
        invoice_ids: invoice_ids.clone(),
        invoice_amount: invoice_amount.clone(),
        document_packet_refs: document_packet_refs.clone(),
        funding_status: request
            .funding_status
            .clone()
            .unwrap_or_else(|| "draft".to_string()),
    };
    let blockers = factoring_eligibility_blockers(&packet)
        .into_iter()
        .map(str::to_string)
        .collect();
    Ok(NormalizedFactoringMutation {
        factor_name,
        factor_account_ref: blank_none(request.factor_account_ref),
        customer_name: blank_none(request.customer_name),
        invoice_ids,
        invoice_numbers: normalize_text_list(request.invoice_numbers.unwrap_or_default()),
        batch_key,
        status: request.status.unwrap_or_else(|| "draft".to_string()),
        funding_status: request
            .funding_status
            .unwrap_or_else(|| "draft".to_string()),
        advance_rate,
        reserve_rate,
        invoice_amount,
        advance_amount,
        reserve_amount,
        rejection_reason: blank_none(request.rejection_reason),
        document_packet_refs,
        eligibility_snapshot: request.eligibility_snapshot.unwrap_or_else(|| json!({})),
        blockers,
        reason: blank_none(request.reason),
    })
}

fn merge_factoring_mutation(
    existing: &FactoringRow,
    request: FactoringMutation,
) -> Result<NormalizedFactoringMutation, &'static str> {
    normalize_factoring_mutation(FactoringMutation {
        factor_name: request.factor_name.or(Some(existing.factor_name.clone())),
        factor_account_ref: request
            .factor_account_ref
            .or(existing.factor_account_ref.clone()),
        customer_name: request.customer_name.or(existing.customer_name.clone()),
        invoice_ids: request.invoice_ids.or(Some(existing.invoice_ids.clone())),
        invoice_numbers: request
            .invoice_numbers
            .or(Some(existing.invoice_numbers.clone())),
        batch_key: request.batch_key.or(Some(existing.batch_key.clone())),
        status: request.status.or(Some(existing.status.clone())),
        funding_status: request
            .funding_status
            .or(Some(existing.funding_status.clone())),
        advance_rate: request
            .advance_rate
            .or(Some(existing.advance_rate.to_string())),
        reserve_rate: request
            .reserve_rate
            .or(Some(existing.reserve_rate.to_string())),
        invoice_amount: request
            .invoice_amount
            .or(Some(existing.invoice_amount.to_string())),
        advance_amount: request
            .advance_amount
            .or(Some(existing.advance_amount.to_string())),
        reserve_amount: request
            .reserve_amount
            .or(Some(existing.reserve_amount.to_string())),
        rejection_reason: request
            .rejection_reason
            .or(existing.rejection_reason.clone()),
        document_packet_refs: request
            .document_packet_refs
            .or(Some(existing.document_packet_refs.clone())),
        eligibility_snapshot: request
            .eligibility_snapshot
            .or(Some(existing.eligibility_snapshot.clone())),
        reason: request.reason,
    })
}

fn funding_fields_present(request: &FactoringMutation) -> bool {
    request.funding_status.is_some()
        || request.advance_amount.is_some()
        || request.reserve_amount.is_some()
        || request.advance_rate.is_some()
        || request.reserve_rate.is_some()
}

fn funding_fields_present_normalized(
    existing: &FactoringRow,
    normalized: &NormalizedFactoringMutation,
) -> bool {
    existing.funding_status != normalized.funding_status
        || existing.advance_amount != normalized.advance_amount
        || existing.reserve_amount != normalized.reserve_amount
        || existing.advance_rate != normalized.advance_rate
        || existing.reserve_rate != normalized.reserve_rate
}

async fn fetch_factoring_row(
    db: &sqlx::PgPool,
    company: &str,
    id: Uuid,
) -> Result<Option<FactoringRow>, sqlx::Error> {
    sqlx::query_as::<_, FactoringRow>(FACTORING_SELECT_SQL)
        .bind(company)
        .bind(id)
        .fetch_optional(db)
        .await
}

async fn fetch_factoring_rows(
    db: &sqlx::PgPool,
    company: &str,
    limit: i64,
) -> Result<Vec<FactoringRow>, sqlx::Error> {
    sqlx::query_as::<_, FactoringRow>(
        r#"
        select id, factor_name, factor_account_ref, customer_name, invoice_ids, invoice_numbers,
               batch_key, status, funding_status, advance_rate, reserve_rate, invoice_amount,
               advance_amount, reserve_amount, rejection_reason, document_packet_refs,
               eligibility_snapshot, blockers, sent_at, funded_at, paid_at, version, created_at, updated_at
        from finance_factoring_submissions
        where company_name = $1
        order by updated_at desc, id
        limit $2
        "#,
    ).bind(company).bind(limit).fetch_all(db).await
}

const FACTORING_SELECT_SQL: &str = r#"
select id, factor_name, factor_account_ref, customer_name, invoice_ids, invoice_numbers,
       batch_key, status, funding_status, advance_rate, reserve_rate, invoice_amount,
       advance_amount, reserve_amount, rejection_reason, document_packet_refs,
       eligibility_snapshot, blockers, sent_at, funded_at, paid_at, version, created_at, updated_at
from finance_factoring_submissions
where company_name = $1 and id = $2
limit 1
"#;

async fn factoring_duplicate(
    db: &sqlx::PgPool,
    company: &str,
    excluded_id: Option<Uuid>,
    batch_key: &str,
) -> Result<bool, sqlx::Error> {
    let count: i64 = sqlx::query_scalar(
        r#"
        select count(*)
        from finance_factoring_submissions
        where company_name = $1 and lower(batch_key) = lower($2)
          and ($3::uuid is null or id <> $3)
        "#,
    )
    .bind(company)
    .bind(batch_key)
    .bind(excluded_id)
    .fetch_one(db)
    .await?;
    Ok(count > 0)
}

async fn insert_factoring_version(
    db: &sqlx::PgPool,
    company: &str,
    submission_id: Uuid,
    version: i32,
    operation: &str,
    reason: Option<&str>,
    user: &AuthUser,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into finance_factoring_submission_versions (
            id, company_name, submission_id, version, snapshot, changed_by_user_id,
            change_reason, operation
        )
        select $1, company_name, id, $3, to_jsonb(finance_factoring_submissions.*), $4, $5, $6
        from finance_factoring_submissions
        where company_name = $2 and id = $7
        on conflict (company_name, submission_id, version) do nothing
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company)
    .bind(version)
    .bind(user.id)
    .bind(reason)
    .bind(operation)
    .bind(submission_id)
    .execute(db)
    .await
    .map(|_| ())
}

async fn audit_factoring(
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
            "finance_factoring",
            filters,
            result_count,
            duration_ms,
        )
        .for_company(Some(company))
        .with_route(route)
        .with_operation(operation)
        .with_record(
            Some("finance_factoring_submission"),
            record_id.map(|id| id.to_string()).as_deref(),
        )
        .with_correlation_id(correlation_id_from_headers(headers).as_deref()),
    )
    .await
}

fn factoring_json(row: &FactoringRow, can_view_restricted: bool) -> Value {
    let presentation = FactoringSubmissionPresentation {
        submission_id: row.id,
        batch_key: row.batch_key.clone(),
        factor_name: row.factor_name.clone(),
        factor_account_ref: row.factor_account_ref.clone(),
        invoice_amount: row.invoice_amount.clone(),
        advance_amount: row.advance_amount.clone(),
        reserve_amount: row.reserve_amount.clone(),
        funding_status: row.funding_status.clone(),
    };
    let mut value = redact_factoring_for_restricted_permission(&presentation, can_view_restricted);
    if let Some(object) = value.as_object_mut() {
        object.insert("customer_name".to_string(), json!(row.customer_name));
        object.insert("invoice_ids".to_string(), json!(row.invoice_ids));
        object.insert("invoice_numbers".to_string(), json!(row.invoice_numbers));
        object.insert("status".to_string(), json!(row.status));
        object.insert(
            "advance_rate".to_string(),
            if can_view_restricted {
                json!(row.advance_rate.to_string())
            } else {
                Value::Null
            },
        );
        object.insert(
            "reserve_rate".to_string(),
            if can_view_restricted {
                json!(row.reserve_rate.to_string())
            } else {
                Value::Null
            },
        );
        object.insert("rejection_reason".to_string(), json!(row.rejection_reason));
        object.insert(
            "document_packet_refs".to_string(),
            json!(row.document_packet_refs),
        );
        object.insert(
            "eligibility_snapshot".to_string(),
            row.eligibility_snapshot.clone(),
        );
        object.insert("blockers".to_string(), json!(row.blockers));
        object.insert("sent_at".to_string(), json!(row.sent_at));
        object.insert("funded_at".to_string(), json!(row.funded_at));
        object.insert("paid_at".to_string(), json!(row.paid_at));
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
    fn finance_factoring_routes_require_submission_guards_and_docs() {
        let source = include_str!("finance_factoring.rs");
        let docs = include_str!("../../../apiroutes.md");
        for required in [
            "finance_factoring_routes",
            "GET /api/finance/factoring",
            "GET /api/finance/factoring/:factoring_id",
            "POST /api/finance/factoring/submissions",
            "PATCH /api/finance/factoring/submissions/:submission_id",
            "POST /api/finance/factoring/submissions/:submission_id/send",
            "GET /api/finance/factoring/export",
            "FINANCE_FACTORING_READ",
            "FINANCE_FACTORING_WRITE",
            "FINANCE_FACTORING_FUNDING",
            "FINANCE_FACTORING_EXPORT",
            "FINANCE_FACTORING_RESTRICTED",
            "finance.v1",
            "idempotency-key",
            "finance_factoring_duplicate_batch",
            "finance_factoring_funding_state",
            "funding_restricted",
        ] {
            assert!(
                source.contains(required),
                "missing factoring source contract {required}"
            );
            assert!(
                docs.contains(required),
                "missing factoring docs contract {required}"
            );
        }
    }

    #[test]
    fn factoring_mutation_calculates_advance_reserve_and_blockers() {
        let normalized = normalize_factoring_mutation(FactoringMutation {
            factor_name: Some("Northwind Factor".to_string()),
            batch_key: Some("BATCH-1".to_string()),
            invoice_ids: Some(vec![Uuid::from_u128(1)]),
            invoice_amount: Some("1000".to_string()),
            document_packet_refs: Some(vec!["packet-1".to_string()]),
            ..FactoringMutation::default()
        })
        .expect("normalized factoring");

        assert_eq!(normalized.advance_amount.to_string(), "850");
        assert_eq!(normalized.reserve_amount.to_string(), "150");
        assert!(normalized.blockers.is_empty());
    }
}
