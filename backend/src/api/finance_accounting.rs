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
            has_permission, FINANCE_ACCOUNTING_APPROVE, FINANCE_ACCOUNTING_EXPORT,
            FINANCE_ACCOUNTING_READ, FINANCE_ACCOUNTING_RESTRICTED, FINANCE_ACCOUNTING_SUBMIT,
            FINANCE_ACCOUNTING_SUPPORT, FINANCE_ACCOUNTING_VOID, FINANCE_ACCOUNTING_WRITE,
        },
    },
    domain::accounting::{
        invoice_packet_blockers, redact_invoice_for_restricted_permission, FinanceInvoicePacket,
        FinanceInvoicePresentation,
    },
    search::audit::{correlation_id_from_headers, write_search_audit, SearchAuditEvent},
    state::AppState,
};

const FINANCE_CSRF_HEADER: &str = "x-sabertms-csrf";
const FINANCE_CSRF_TOKEN: &str = "finance.v1";
const IDEMPOTENCY_HEADER: &str = "idempotency-key";
const EXPECTED_VERSION_HEADER: &str = "if-match";
const ACCOUNTING_LIFECYCLE_STATES: &[&str] = &[
    "draft",
    "issued",
    "sent",
    "partially paid",
    "paid",
    "overdue",
    "disputed",
    "adjusted",
    "voided",
    "written off",
    "closed",
];
const ACCOUNTING_IMMUTABLE_STATES: &[&str] = &["paid", "voided", "written off", "closed"];
const ACCOUNTING_CORRECTION_WORKFLOWS: &[&str] = &[
    "customer dispute",
    "adjustment",
    "credit memo",
    "write-off",
    "rebill",
];
const ACCOUNTING_CORRECTION_REQUIRED_EVIDENCE: &[&str] = &[
    "reason",
    "audit reference",
    "amount validation",
    "currency validation",
    "customer scope",
    "immutable prior evidence",
];
const ACCOUNTING_RECEIVABLES_STATES: &[&str] = &[
    "unpaid",
    "partially paid",
    "paid",
    "overdue",
    "disputed",
    "adjusted",
    "unreconciled",
];
const ACCOUNTING_AGING_BUCKETS: &[&str] = &["current", "1-30", "31-60", "61-90", "90+"];
const ACCOUNTING_RECONCILIATION_GUARDS: &[&str] = &[
    "company-scoped data",
    "amount sign validation",
    "currency validation",
    "due date logic",
    "partial payment logic",
    "duplicate payment prevention",
    "overpayment handling",
    "invoice payment state drift prevention",
];
const ACCOUNTING_EXPORT_SURFACES: &[&str] = &[
    "invoices",
    "aging",
    "disputes",
    "payments",
    "adjustments",
    "selected-invoice evidence",
];
const ACCOUNTING_EXPORT_REDACTED_FIELDS: &[&str] = &[
    "margin",
    "carrier cost",
    "bank references",
    "payment notes",
    "tax identifiers",
    "settlement values",
    "sensitive customer terms",
];
const ACCOUNTING_GUARD_PERMISSIONS: &[&str] = &[
    FINANCE_ACCOUNTING_READ,
    FINANCE_ACCOUNTING_WRITE,
    FINANCE_ACCOUNTING_APPROVE,
    FINANCE_ACCOUNTING_EXPORT,
    FINANCE_ACCOUNTING_RESTRICTED,
    FINANCE_ACCOUNTING_SUPPORT,
];
const ACCOUNTING_RATE_LIMIT_TIERS: &[&str] = &[
    "accounting_export",
    "accounting_support_diagnostics",
    "accounting_financial_mutation",
];
const ACCOUNTING_STABLE_ERRORS: &[&str] = &[
    "authentication_required",
    "missing_company_scope",
    "forbidden",
    "finance_csrf_required",
    "finance_idempotency_required",
    "finance_invoice_stale_version",
    "finance_invoice_invalid_transition",
    "finance_invoice_validation_failed",
    "database_unconfigured",
    "finance_accounting_audit_failed",
    "finance_accounting_export_failed",
];

pub fn finance_accounting_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_accounting))
        .route("/export", get(export_accounting))
        .route("/invoices", post(create_invoice))
        .route("/invoices/:invoice_id", patch(update_invoice))
        .route("/invoices/:invoice_id/submit", post(submit_invoice))
        .route("/invoices/:invoice_id/void", post(void_invoice))
        .route("/:accounting_id", get(get_accounting_invoice))
}

#[derive(Debug, Deserialize)]
struct AccountingQuery {
    status: Option<String>,
    billing_state: Option<String>,
    payment_state: Option<String>,
    customer: Option<String>,
    aging: Option<String>,
    q: Option<String>,
    limit: Option<i64>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct InvoiceMutation {
    customer_id: Option<Uuid>,
    customer_name: Option<String>,
    load_id: Option<Uuid>,
    load_number: Option<String>,
    invoice_number: Option<String>,
    status: Option<String>,
    billing_state: Option<String>,
    payment_state: Option<String>,
    aging_bucket: Option<String>,
    currency: Option<String>,
    invoice_amount: Option<String>,
    accessorial_amount: Option<String>,
    documents_required: Option<Vec<String>>,
    documents_present: Option<Vec<String>>,
    accessorial_evidence_required: Option<bool>,
    accessorial_evidence_present: Option<bool>,
    packet_snapshot: Option<Value>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct VoidInvoiceRequest {
    void_reason: Option<String>,
}

#[derive(Debug, FromRow)]
struct InvoiceRow {
    id: Uuid,
    customer_id: Option<Uuid>,
    customer_name: String,
    load_id: Option<Uuid>,
    load_number: Option<String>,
    invoice_number: String,
    status: String,
    billing_state: String,
    payment_state: String,
    aging_bucket: String,
    currency: String,
    invoice_amount: BigDecimal,
    accessorial_amount: BigDecimal,
    submitted_at: Option<chrono::DateTime<Utc>>,
    voided_at: Option<chrono::DateTime<Utc>>,
    void_reason: Option<String>,
    document_checklist: Value,
    packet_snapshot: Value,
    blockers: Vec<String>,
    version: i32,
    created_at: chrono::DateTime<Utc>,
    updated_at: chrono::DateTime<Utc>,
}

#[derive(Clone)]
struct NormalizedInvoiceMutation {
    customer_id: Option<Uuid>,
    customer_name: String,
    load_id: Option<Uuid>,
    load_number: Option<String>,
    invoice_number: String,
    status: String,
    billing_state: String,
    payment_state: String,
    aging_bucket: String,
    currency: String,
    invoice_amount: BigDecimal,
    accessorial_amount: BigDecimal,
    document_checklist: Value,
    packet_snapshot: Value,
    blockers: Vec<String>,
    reason: Option<String>,
}

async fn list_accounting(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AccountingQuery>,
) -> Response {
    let started = Instant::now();
    let user = match finance_accounting_user(&state, &headers, FINANCE_ACCOUNTING_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_accounting_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let limit = query.limit.unwrap_or(100).clamp(1, 250);
    let rows = sqlx::query_as::<_, InvoiceRow>(
        r#"
        select id, customer_id, customer_name, load_id, load_number, invoice_number, status,
               billing_state, payment_state, aging_bucket, currency, invoice_amount,
               accessorial_amount, submitted_at, voided_at, void_reason, document_checklist,
               packet_snapshot, blockers, version, created_at, updated_at
        from finance_accounting_invoices
        where company_name = $1
          and ($2::text is null or status = $2)
          and ($3::text is null or billing_state = $3)
          and ($4::text is null or payment_state = $4)
          and ($5::text is null or lower(customer_name) like '%' || lower($5) || '%')
          and ($6::text is null or aging_bucket = $6)
          and ($7::text is null or lower(customer_name || ' ' || invoice_number || ' ' || coalesce(load_number, '')) like '%' || lower($7) || '%')
        order by case billing_state when 'billing_hold' then 0 when 'needs_documents' then 1 when 'billing_ready' then 2 else 3 end,
                 updated_at desc,
                 id
        limit $8
        "#,
    )
    .bind(&company)
    .bind(blank_none(query.status))
    .bind(blank_none(query.billing_state))
    .bind(blank_none(query.payment_state))
    .bind(blank_none(query.customer))
    .bind(blank_none(query.aging))
    .bind(blank_none(query.q))
    .bind(limit)
    .fetch_all(db)
    .await;

    let rows = match rows {
        Ok(rows) => rows,
        Err(_) => {
            return finance_accounting_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_accounting_query_failed",
            )
        }
    };
    let can_view_restricted = has_permission(&user, FINANCE_ACCOUNTING_RESTRICTED);
    let records: Vec<Value> = rows
        .iter()
        .map(|row| invoice_json(row, can_view_restricted))
        .collect();

    let _ = audit_accounting(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/accounting",
        "finance_accounting_list",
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
            "can_write": has_permission(&user, FINANCE_ACCOUNTING_WRITE),
            "can_submit": has_permission(&user, FINANCE_ACCOUNTING_SUBMIT),
            "can_void": has_permission(&user, FINANCE_ACCOUNTING_VOID),
            "can_export": has_permission(&user, FINANCE_ACCOUNTING_EXPORT),
            "can_approve": has_permission(&user, FINANCE_ACCOUNTING_APPROVE),
            "can_support": has_permission(&user, FINANCE_ACCOUNTING_SUPPORT),
            "can_view_restricted": can_view_restricted
        },
        "views": ["invoice_queue", "billing_ready", "billing_hold", "needs_documents", "aging"],
        "receivables_contract": finance_invoice_receivables_contract_context(),
        "export_contract": finance_invoice_export_contract_context(),
        "guard_contract": finance_invoice_guard_contract_context(),
        "empty_state": if records.is_empty() { Some("No invoices") } else { None }
    }))
    .into_response()
}

async fn get_accounting_invoice(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(accounting_id): Path<Uuid>,
) -> Response {
    let user = match finance_accounting_user(&state, &headers, FINANCE_ACCOUNTING_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_accounting_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(row) = fetch_invoice_row(db, &company, accounting_id)
        .await
        .unwrap_or(None)
    else {
        return finance_accounting_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_accounting_not_found",
        );
    };

    let versions = sqlx::query_scalar::<_, Value>(
        r#"
        select coalesce(jsonb_agg(jsonb_build_object(
            'version', version,
            'operation', operation,
            'change_reason', change_reason,
            'created_at', created_at
        ) order by version desc), '[]'::jsonb)
        from finance_accounting_invoice_versions
        where company_name = $1 and invoice_id = $2
        "#,
    )
    .bind(&company)
    .bind(accounting_id)
    .fetch_one(db)
    .await
    .unwrap_or_else(|_| json!([]));

    Json(json!({
        "invoice": invoice_json(&row, has_permission(&user, FINANCE_ACCOUNTING_RESTRICTED)),
        "version_history": versions,
        "lifecycle_contract": finance_invoice_lifecycle_contract_context(),
        "correction_contract": finance_invoice_correction_contract_context(),
        "receivables_contract": finance_invoice_receivables_contract_context()
    }))
    .into_response()
}

async fn create_invoice(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<InvoiceMutation>,
) -> Response {
    let started = Instant::now();
    let user =
        match finance_accounting_mutation_user(&state, &headers, FINANCE_ACCOUNTING_WRITE).await {
            Ok(user) => user,
            Err(response) => return response,
        };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_accounting_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let normalized = match normalize_invoice_mutation(request) {
        Ok(invoice) => invoice,
        Err(code) => return finance_accounting_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    if invoice_duplicate(db, &company, None, &normalized.invoice_number)
        .await
        .unwrap_or(true)
    {
        return finance_accounting_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_invoice_duplicate",
        );
    }

    let invoice_id = Uuid::new_v4();
    let inserted = sqlx::query(
        r#"
        insert into finance_accounting_invoices (
            id, company_name, customer_id, customer_name, load_id, load_number,
            invoice_number, status, billing_state, payment_state, aging_bucket, currency,
            invoice_amount, accessorial_amount, document_checklist, packet_snapshot,
            blockers, created_by_user_id, idempotency_key, request_hash
        )
        values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15::jsonb,$16::jsonb,$17,$18,$19,$20)
        "#,
    )
    .bind(invoice_id)
    .bind(&company)
    .bind(normalized.customer_id)
    .bind(&normalized.customer_name)
    .bind(normalized.load_id)
    .bind(&normalized.load_number)
    .bind(&normalized.invoice_number)
    .bind(&normalized.status)
    .bind(&normalized.billing_state)
    .bind(&normalized.payment_state)
    .bind(&normalized.aging_bucket)
    .bind(&normalized.currency)
    .bind(&normalized.invoice_amount)
    .bind(&normalized.accessorial_amount)
    .bind(normalized.document_checklist.to_string())
    .bind(normalized.packet_snapshot.to_string())
    .bind(&normalized.blockers)
    .bind(user.id)
    .bind(idempotency_key(&headers))
    .bind(request_hash(&json!({"invoice_id": invoice_id, "invoice": normalized.invoice_number}).to_string()))
    .execute(db)
    .await;

    if inserted.is_err() {
        return finance_accounting_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_invoice_create_failed",
        );
    }
    let _ = insert_invoice_version(
        db,
        &company,
        invoice_id,
        1,
        "finance_invoice_create",
        normalized.reason.as_deref(),
        &user,
    )
    .await;
    if audit_accounting(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/accounting/invoices",
        "finance_invoice_create",
        Some(invoice_id),
        json!({"idempotency_key": idempotency_key(&headers)}),
        1,
        started.elapsed().as_millis(),
    )
    .await
    .is_err()
    {
        return finance_accounting_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_accounting_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(json!({"invoice_id": invoice_id, "created": true})),
    )
        .into_response()
}

async fn update_invoice(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
    Json(request): Json<InvoiceMutation>,
) -> Response {
    let started = Instant::now();
    let user =
        match finance_accounting_mutation_user(&state, &headers, FINANCE_ACCOUNTING_WRITE).await {
            Ok(user) => user,
            Err(response) => return response,
        };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_accounting_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(existing) = fetch_invoice_row(db, &company, invoice_id)
        .await
        .unwrap_or(None)
    else {
        return finance_accounting_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_invoice_not_found",
        );
    };
    if expected_version(&headers).is_some_and(|expected| expected != existing.version) {
        return finance_accounting_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_invoice_stale_version",
        );
    }
    if invoice_is_immutable(&existing.status) || existing.status == "submitted" {
        return finance_accounting_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_invoice_submitted_immutable",
        );
    }
    let normalized = match merge_invoice_mutation(&existing, request) {
        Ok(invoice) => invoice,
        Err(code) => return finance_accounting_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    if invoice_duplicate(db, &company, Some(invoice_id), &normalized.invoice_number)
        .await
        .unwrap_or(true)
    {
        return finance_accounting_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_invoice_duplicate",
        );
    }

    let updated = sqlx::query(
        r#"
        update finance_accounting_invoices
        set customer_id=$3, customer_name=$4, load_id=$5, load_number=$6,
            invoice_number=$7, status=$8, billing_state=$9, payment_state=$10,
            aging_bucket=$11, currency=$12, invoice_amount=$13, accessorial_amount=$14,
            document_checklist=$15::jsonb, packet_snapshot=$16::jsonb, blockers=$17,
            version=version + 1, updated_at=now()
        where company_name=$1 and id=$2 and version=$18
        "#,
    )
    .bind(&company)
    .bind(invoice_id)
    .bind(normalized.customer_id)
    .bind(&normalized.customer_name)
    .bind(normalized.load_id)
    .bind(&normalized.load_number)
    .bind(&normalized.invoice_number)
    .bind(&normalized.status)
    .bind(&normalized.billing_state)
    .bind(&normalized.payment_state)
    .bind(&normalized.aging_bucket)
    .bind(&normalized.currency)
    .bind(&normalized.invoice_amount)
    .bind(&normalized.accessorial_amount)
    .bind(normalized.document_checklist.to_string())
    .bind(normalized.packet_snapshot.to_string())
    .bind(&normalized.blockers)
    .bind(existing.version)
    .execute(db)
    .await;

    let updated = match updated {
        Ok(result) => result,
        Err(_) => {
            return finance_accounting_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_invoice_update_failed",
            )
        }
    };
    if updated.rows_affected() == 0 {
        return finance_accounting_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_invoice_stale_version",
        );
    }
    let _ = insert_invoice_version(
        db,
        &company,
        invoice_id,
        existing.version + 1,
        "finance_invoice_update",
        normalized.reason.as_deref(),
        &user,
    )
    .await;
    let _ = audit_accounting(
        db,
        &headers,
        &user,
        &company,
        "PATCH /api/finance/accounting/invoices/:invoice_id",
        "finance_invoice_update",
        Some(invoice_id),
        json!({"changed": true}),
        1,
        started.elapsed().as_millis(),
    )
    .await;

    Json(json!({"invoice_id": invoice_id, "updated": true})).into_response()
}

async fn submit_invoice(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
) -> Response {
    let user =
        match finance_accounting_mutation_user(&state, &headers, FINANCE_ACCOUNTING_SUBMIT).await {
            Ok(user) => user,
            Err(response) => return response,
        };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_accounting_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(existing) = fetch_invoice_row(db, &company, invoice_id)
        .await
        .unwrap_or(None)
    else {
        return finance_accounting_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_invoice_not_found",
        );
    };
    if expected_version(&headers).is_some_and(|expected| expected != existing.version) {
        return finance_accounting_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_invoice_stale_version",
        );
    }
    if invoice_is_immutable(&existing.status) || existing.status == "submitted" {
        return finance_accounting_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_invoice_submitted_immutable",
        );
    }
    if !existing.blockers.is_empty() || existing.billing_state != "billing_ready" {
        return finance_accounting_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_invoice_packet_not_ready",
        );
    }
    let submitted = sqlx::query(
        r#"
        update finance_accounting_invoices
        set status='submitted', submitted_at=now(), submitted_by_user_id=$3,
            billing_state='billing_ready', version=version + 1, updated_at=now()
        where company_name=$1 and id=$2 and version=$4
        "#,
    )
    .bind(&company)
    .bind(invoice_id)
    .bind(user.id)
    .bind(existing.version)
    .execute(db)
    .await;
    let submitted = match submitted {
        Ok(result) => result,
        Err(_) => {
            return finance_accounting_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_invoice_submit_failed",
            )
        }
    };
    if submitted.rows_affected() == 0 {
        return finance_accounting_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_invoice_stale_version",
        );
    }
    let _ = insert_invoice_version(
        db,
        &company,
        invoice_id,
        existing.version + 1,
        "finance_invoice_submit",
        Some("submitted invoice packet"),
        &user,
    )
    .await;
    let _ = audit_accounting(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/accounting/invoices/:invoice_id/submit",
        "finance_invoice_submit",
        Some(invoice_id),
        json!({"idempotency_key": idempotency_key(&headers)}),
        1,
        0,
    )
    .await;

    Json(json!({"invoice_id": invoice_id, "submitted": true})).into_response()
}

async fn void_invoice(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
    Json(request): Json<VoidInvoiceRequest>,
) -> Response {
    let user =
        match finance_accounting_mutation_user(&state, &headers, FINANCE_ACCOUNTING_VOID).await {
            Ok(user) => user,
            Err(response) => return response,
        };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let reason = match blank_none(request.void_reason) {
        Some(reason) => reason,
        None => {
            return finance_accounting_error(
                &headers,
                StatusCode::BAD_REQUEST,
                "finance_invoice_void_reason_required",
            )
        }
    };
    let Some(db) = &state.db else {
        return finance_accounting_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(existing) = fetch_invoice_row(db, &company, invoice_id)
        .await
        .unwrap_or(None)
    else {
        return finance_accounting_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_invoice_not_found",
        );
    };
    if expected_version(&headers).is_some_and(|expected| expected != existing.version) {
        return finance_accounting_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_invoice_stale_version",
        );
    }
    if invoice_is_immutable(&existing.status) && existing.status != "voided" {
        return finance_accounting_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_invoice_submitted_immutable",
        );
    }
    let voided = sqlx::query(
        r#"
        update finance_accounting_invoices
        set status='voided', voided_at=now(), voided_by_user_id=$3, void_reason=$4,
            payment_state='voided', version=version + 1, updated_at=now()
        where company_name=$1 and id=$2 and version=$5
        "#,
    )
    .bind(&company)
    .bind(invoice_id)
    .bind(user.id)
    .bind(&reason)
    .bind(existing.version)
    .execute(db)
    .await;
    let voided = match voided {
        Ok(result) => result,
        Err(_) => {
            return finance_accounting_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_invoice_void_failed",
            )
        }
    };
    if voided.rows_affected() == 0 {
        return finance_accounting_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_invoice_stale_version",
        );
    }
    let _ = insert_invoice_version(
        db,
        &company,
        invoice_id,
        existing.version + 1,
        "finance_invoice_void",
        Some(&reason),
        &user,
    )
    .await;
    let _ = audit_accounting(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/accounting/invoices/:invoice_id/void",
        "finance_invoice_void",
        Some(invoice_id),
        json!({"reason_present": true}),
        1,
        0,
    )
    .await;

    Json(json!({"invoice_id": invoice_id, "voided": true})).into_response()
}

async fn export_accounting(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AccountingQuery>,
) -> Response {
    let user = match finance_accounting_user(&state, &headers, FINANCE_ACCOUNTING_EXPORT).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_accounting_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let rows = fetch_invoice_rows(db, &company, query.limit.unwrap_or(500).clamp(1, 1000))
        .await
        .unwrap_or_default();
    let can_view_restricted = has_permission(&user, FINANCE_ACCOUNTING_RESTRICTED);
    let generated_at = Utc::now();
    let export_id = Uuid::new_v4();
    let redaction_state = if can_view_restricted {
        "unredacted"
    } else {
        "restricted_redacted"
    };
    let mut csv =
        String::from("Invoice,Customer,Load,Status,Billing State,Payment State,Aging,Amount,Accessorial,Blockers\n");
    for row in &rows {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{}\n",
            csv_cell(&row.invoice_number),
            csv_cell(&row.customer_name),
            csv_cell(row.load_number.as_deref().unwrap_or_default()),
            row.status,
            row.billing_state,
            row.payment_state,
            row.aging_bucket,
            if can_view_restricted {
                row.invoice_amount.to_string()
            } else {
                "[redacted]".to_string()
            },
            if can_view_restricted {
                row.accessorial_amount.to_string()
            } else {
                "[redacted]".to_string()
            },
            csv_cell(&row.blockers.join(";"))
        ));
    }
    let _ = audit_accounting(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/accounting/export",
        "finance_accounting_export",
        None,
        json!({
            "generated_at": generated_at,
            "actor_user_id": user.id,
            "company": company,
            "filters": query.q,
            "row_count": rows.len(),
            "export_id": export_id,
            "redaction_state": redaction_state
        }),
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
                HeaderValue::from_static("attachment; filename=\"finance-accounting.csv\""),
            ),
        ],
        csv,
    )
        .into_response()
}

async fn finance_accounting_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
) -> Result<AuthUser, Response> {
    let user = require_user(state, headers).await?;
    if !has_permission(&user, permission) {
        return Err(finance_accounting_error(
            headers,
            StatusCode::FORBIDDEN,
            "forbidden",
        ));
    }
    Ok(user)
}

async fn finance_accounting_mutation_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
) -> Result<AuthUser, Response> {
    let user = finance_accounting_user(state, headers, permission).await?;
    require_csrf(headers)?;
    if idempotency_key(headers).is_none() {
        return Err(finance_accounting_error(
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
            finance_accounting_error(headers, StatusCode::FORBIDDEN, "finance_csrf_required")
        })
}

fn company_scope(user: &AuthUser) -> Result<String, Response> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|company| !company.is_empty())
        .map(str::to_string)
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "missing_company_scope"))
}

fn finance_accounting_error(
    headers: &HeaderMap,
    status: StatusCode,
    code: &'static str,
) -> Response {
    api_error_with_correlation(
        status,
        code,
        correlation_id_from_headers(headers).as_deref(),
    )
}

fn normalize_invoice_mutation(
    request: InvoiceMutation,
) -> Result<NormalizedInvoiceMutation, &'static str> {
    let customer_name = required_text(request.customer_name, "missing_invoice_customer")?;
    let invoice_number = required_text(request.invoice_number, "missing_invoice_number")?;
    let invoice_amount =
        parse_money(request.invoice_amount.as_deref()).ok_or("missing_invoice_amount")?;
    let accessorial_amount =
        parse_money(request.accessorial_amount.as_deref()).unwrap_or_else(|| BigDecimal::from(0));
    let documents_required = normalize_text_list(request.documents_required.unwrap_or_default());
    let documents_present = normalize_text_list(request.documents_present.unwrap_or_default());
    let packet = FinanceInvoicePacket {
        invoice_id: Uuid::nil(),
        load_id: request.load_id,
        documents_required: documents_required.clone(),
        documents_present: documents_present.clone(),
        accessorial_evidence_required: request.accessorial_evidence_required.unwrap_or(false),
        accessorial_evidence_present: request.accessorial_evidence_present.unwrap_or(false),
        submitted: false,
    };
    let blockers = invoice_packet_blockers(&packet);
    let billing_state = request.billing_state.unwrap_or_else(|| {
        if blockers.is_empty() {
            "billing_ready".to_string()
        } else if blockers
            .iter()
            .any(|blocker| blocker.starts_with("missing_document"))
        {
            "needs_documents".to_string()
        } else {
            "billing_hold".to_string()
        }
    });

    Ok(NormalizedInvoiceMutation {
        customer_id: request.customer_id,
        customer_name,
        load_id: request.load_id,
        load_number: blank_none(request.load_number),
        invoice_number,
        status: request.status.unwrap_or_else(|| "draft".to_string()),
        billing_state,
        payment_state: request.payment_state.unwrap_or_else(|| "open".to_string()),
        aging_bucket: request
            .aging_bucket
            .unwrap_or_else(|| "current".to_string()),
        currency: blank_none(request.currency).unwrap_or_else(|| "USD".to_string()),
        invoice_amount,
        accessorial_amount,
        document_checklist: json!({
            "required": documents_required,
            "present": documents_present,
            "accessorial_evidence_required": packet.accessorial_evidence_required,
            "accessorial_evidence_present": packet.accessorial_evidence_present
        }),
        packet_snapshot: request.packet_snapshot.unwrap_or_else(|| json!({})),
        blockers,
        reason: blank_none(request.reason),
    })
}

fn merge_invoice_mutation(
    existing: &InvoiceRow,
    request: InvoiceMutation,
) -> Result<NormalizedInvoiceMutation, &'static str> {
    let required = existing
        .document_checklist
        .get("required")
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    let present = existing
        .document_checklist
        .get("present")
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();

    normalize_invoice_mutation(InvoiceMutation {
        customer_id: request.customer_id.or(existing.customer_id),
        customer_name: request
            .customer_name
            .or(Some(existing.customer_name.clone())),
        load_id: request.load_id.or(existing.load_id),
        load_number: request.load_number.or(existing.load_number.clone()),
        invoice_number: request
            .invoice_number
            .or(Some(existing.invoice_number.clone())),
        status: request.status.or(Some(existing.status.clone())),
        billing_state: request.billing_state,
        payment_state: request
            .payment_state
            .or(Some(existing.payment_state.clone())),
        aging_bucket: request.aging_bucket.or(Some(existing.aging_bucket.clone())),
        currency: request.currency.or(Some(existing.currency.clone())),
        invoice_amount: request
            .invoice_amount
            .or(Some(existing.invoice_amount.to_string())),
        accessorial_amount: request
            .accessorial_amount
            .or(Some(existing.accessorial_amount.to_string())),
        documents_required: request.documents_required.or(Some(required)),
        documents_present: request.documents_present.or(Some(present)),
        accessorial_evidence_required: request.accessorial_evidence_required.or_else(|| {
            existing
                .document_checklist
                .get("accessorial_evidence_required")
                .and_then(Value::as_bool)
        }),
        accessorial_evidence_present: request.accessorial_evidence_present.or_else(|| {
            existing
                .document_checklist
                .get("accessorial_evidence_present")
                .and_then(Value::as_bool)
        }),
        packet_snapshot: request
            .packet_snapshot
            .or(Some(existing.packet_snapshot.clone())),
        reason: request.reason,
    })
}

async fn fetch_invoice_row(
    db: &sqlx::PgPool,
    company: &str,
    invoice_id: Uuid,
) -> Result<Option<InvoiceRow>, sqlx::Error> {
    sqlx::query_as::<_, InvoiceRow>(INVOICE_SELECT_SQL)
        .bind(company)
        .bind(invoice_id)
        .fetch_optional(db)
        .await
}

async fn fetch_invoice_rows(
    db: &sqlx::PgPool,
    company: &str,
    limit: i64,
) -> Result<Vec<InvoiceRow>, sqlx::Error> {
    sqlx::query_as::<_, InvoiceRow>(
        r#"
        select id, customer_id, customer_name, load_id, load_number, invoice_number, status,
               billing_state, payment_state, aging_bucket, currency, invoice_amount,
               accessorial_amount, submitted_at, voided_at, void_reason, document_checklist,
               packet_snapshot, blockers, version, created_at, updated_at
        from finance_accounting_invoices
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

const INVOICE_SELECT_SQL: &str = r#"
select id, customer_id, customer_name, load_id, load_number, invoice_number, status,
       billing_state, payment_state, aging_bucket, currency, invoice_amount,
       accessorial_amount, submitted_at, voided_at, void_reason, document_checklist,
       packet_snapshot, blockers, version, created_at, updated_at
from finance_accounting_invoices
where company_name = $1 and id = $2
limit 1
"#;

async fn invoice_duplicate(
    db: &sqlx::PgPool,
    company: &str,
    excluded_id: Option<Uuid>,
    invoice_number: &str,
) -> Result<bool, sqlx::Error> {
    let count: i64 = sqlx::query_scalar(
        r#"
        select count(*)
        from finance_accounting_invoices
        where company_name = $1
          and lower(invoice_number) = lower($2)
          and ($3::uuid is null or id <> $3)
        "#,
    )
    .bind(company)
    .bind(invoice_number)
    .bind(excluded_id)
    .fetch_one(db)
    .await?;
    Ok(count > 0)
}

async fn insert_invoice_version(
    db: &sqlx::PgPool,
    company: &str,
    invoice_id: Uuid,
    version: i32,
    operation: &str,
    reason: Option<&str>,
    user: &AuthUser,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into finance_accounting_invoice_versions (
            id, company_name, invoice_id, version, snapshot, changed_by_user_id,
            change_reason, operation
        )
        select $1, company_name, id, $3, to_jsonb(finance_accounting_invoices.*), $4, $5, $6
        from finance_accounting_invoices
        where company_name = $2 and id = $7
        on conflict (company_name, invoice_id, version) do nothing
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company)
    .bind(version)
    .bind(user.id)
    .bind(reason)
    .bind(operation)
    .bind(invoice_id)
    .execute(db)
    .await
    .map(|_| ())
}

async fn audit_accounting(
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
            "finance_accounting",
            filters,
            result_count,
            duration_ms,
        )
        .for_company(Some(company))
        .with_route(route)
        .with_operation(operation)
        .with_record(
            Some("finance_accounting_invoice"),
            record_id.map(|id| id.to_string()).as_deref(),
        )
        .with_correlation_id(correlation_id_from_headers(headers).as_deref()),
    )
    .await
}

fn invoice_json(row: &InvoiceRow, can_view_restricted: bool) -> Value {
    let presentation = FinanceInvoicePresentation {
        invoice_id: row.id,
        invoice_number: row.invoice_number.clone(),
        customer_name: row.customer_name.clone(),
        load_number: row.load_number.clone(),
        invoice_amount: row.invoice_amount.clone(),
        accessorial_amount: row.accessorial_amount.clone(),
        payment_state: row.payment_state.clone(),
    };
    let mut value = redact_invoice_for_restricted_permission(&presentation, can_view_restricted);
    if let Some(object) = value.as_object_mut() {
        object.insert("customer_id".to_string(), json!(row.customer_id));
        object.insert("load_id".to_string(), json!(row.load_id));
        object.insert("status".to_string(), json!(row.status));
        object.insert("billing_state".to_string(), json!(row.billing_state));
        object.insert("aging_bucket".to_string(), json!(row.aging_bucket));
        object.insert("currency".to_string(), json!(row.currency));
        object.insert(
            "document_checklist".to_string(),
            row.document_checklist.clone(),
        );
        object.insert("packet_snapshot".to_string(), row.packet_snapshot.clone());
        object.insert("blockers".to_string(), json!(row.blockers));
        object.insert("submitted_at".to_string(), json!(row.submitted_at));
        object.insert("voided_at".to_string(), json!(row.voided_at));
        object.insert("void_reason".to_string(), json!(row.void_reason));
        object.insert("version".to_string(), json!(row.version));
        object.insert("created_at".to_string(), json!(row.created_at));
        object.insert("updated_at".to_string(), json!(row.updated_at));
    }
    value
}

fn finance_invoice_lifecycle_contract_context() -> Value {
    json!({
        "supported_states": ACCOUNTING_LIFECYCLE_STATES,
        "immutable_states": ACCOUNTING_IMMUTABLE_STATES,
        "selected_invoice_scope_required": true,
        "confirmation_required_for_financial_mutations": true,
        "stale_version_guard": EXPECTED_VERSION_HEADER,
        "stable_errors": [
            "finance_invoice_stale_version",
            "finance_invoice_submitted_immutable",
            "finance_invoice_packet_not_ready",
            "finance_invoice_void_reason_required"
        ],
        "audit_events": [
            "finance_invoice_update",
            "finance_invoice_submit",
            "finance_invoice_void"
        ]
    })
}

fn finance_invoice_correction_contract_context() -> Value {
    json!({
        "supported_workflows": ACCOUNTING_CORRECTION_WORKFLOWS,
        "required_evidence": ACCOUNTING_CORRECTION_REQUIRED_EVIDENCE,
        "selected_invoice_scope_required": true,
        "destructive_correction_paths_blocked": true,
        "permission_required": FINANCE_ACCOUNTING_WRITE,
        "approval_required_for": ["credit memo", "write-off", "material adjustment", "rebill"],
        "redacted_without_restricted_permission": [
            "sensitive notes",
            "customer financial terms",
            "margin",
            "carrier costs",
            "bank references",
            "tax identifiers"
        ],
        "audit_evidence": [
            "actor",
            "company",
            "invoice",
            "action",
            "reason",
            "before/after state",
            "amount",
            "currency",
            "correlation id"
        ],
        "stable_errors": [
            "finance_invoice_correction_route_unsupported",
            "finance_invoice_correction_reason_required",
            "finance_invoice_correction_amount_invalid",
            "finance_invoice_correction_currency_invalid",
            "finance_invoice_correction_prior_evidence_required"
        ]
    })
}

fn finance_invoice_receivables_contract_context() -> Value {
    json!({
        "states": ACCOUNTING_RECEIVABLES_STATES,
        "aging_buckets": ACCOUNTING_AGING_BUCKETS,
        "reconciliation_guards": ACCOUNTING_RECONCILIATION_GUARDS,
        "payment_mutation_route_supported": false,
        "payment_summary": [
            "invoice total",
            "paid total",
            "open balance",
            "payment state",
            "reconciliation state",
            "blockers",
            "evidence links"
        ],
        "restricted_without_permission": [
            "payment notes",
            "bank references",
            "settlement identifiers",
            "tax identifiers",
            "restricted financial values"
        ],
        "stable_errors": [
            "finance_payment_route_unsupported",
            "finance_payment_duplicate",
            "finance_payment_overpayment",
            "finance_payment_currency_mismatch",
            "finance_reconciliation_failed"
        ],
        "audit_events": [
            "finance_payment_state_change",
            "finance_payment_duplicate_attempt",
            "finance_reconciliation_failed"
        ]
    })
}

fn finance_invoice_export_contract_context() -> Value {
    json!({
        "surfaces": ACCOUNTING_EXPORT_SURFACES,
        "permission_required": FINANCE_ACCOUNTING_EXPORT,
        "generated_timestamp_required": true,
        "actor_required": true,
        "company_required": true,
        "filters_required": true,
        "row_count_required": true,
        "export_id_or_audit_reference_required": true,
        "redaction_state_required": true,
        "safe_empty_export": "header-only",
        "restricted_fields": ACCOUNTING_EXPORT_REDACTED_FIELDS,
        "stable_errors": [
            "finance_accounting_export_failed",
            "finance_accounting_export_not_permitted",
            "finance_accounting_export_empty",
            "finance_accounting_export_redacted"
        ],
        "audit_event": "finance_accounting_export"
    })
}

fn finance_invoice_guard_contract_context() -> Value {
    json!({
        "permissions": ACCOUNTING_GUARD_PERMISSIONS,
        "mutation_controls": ["CSRF", "idempotency", "company scope", "audit evidence"],
        "rate_limit_tiers": ACCOUNTING_RATE_LIMIT_TIERS,
        "stable_errors": ACCOUNTING_STABLE_ERRORS,
        "tenant_isolation": true,
        "restricted_financial_redaction": true,
        "support_details_collapsed": true,
        "support_details_support_safe": true,
        "protected_surfaces": [
            "list",
            "detail",
            "mutations",
            "exports",
            "support diagnostics",
            "audit evidence"
        ]
    })
}

fn invoice_is_immutable(status: &str) -> bool {
    ACCOUNTING_IMMUTABLE_STATES.contains(&status)
}

fn expected_version(headers: &HeaderMap) -> Option<i32> {
    headers
        .get(EXPECTED_VERSION_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .map(|value| value.trim_matches('"'))
        .and_then(|value| value.parse::<i32>().ok())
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
    fn finance_accounting_routes_require_invoice_guards_and_docs() {
        let source = include_str!("finance_accounting.rs");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "finance_accounting_routes",
            "GET /api/finance/accounting",
            "GET /api/finance/accounting/:accounting_id",
            "POST /api/finance/accounting/invoices",
            "PATCH /api/finance/accounting/invoices/:invoice_id",
            "POST /api/finance/accounting/invoices/:invoice_id/submit",
            "POST /api/finance/accounting/invoices/:invoice_id/void",
            "GET /api/finance/accounting/export",
            "FINANCE_ACCOUNTING_READ",
            "FINANCE_ACCOUNTING_WRITE",
            "FINANCE_ACCOUNTING_SUBMIT",
            "FINANCE_ACCOUNTING_VOID",
            "FINANCE_ACCOUNTING_EXPORT",
            "FINANCE_ACCOUNTING_RESTRICTED",
            "finance.v1",
            "idempotency-key",
            "finance_invoice_duplicate",
            "finance_invoice_packet_not_ready",
            "finance_invoice_submitted_immutable",
            "finance_invoice_void_reason_required",
            "finance_accounting_export",
            "financial_restricted",
        ] {
            assert!(
                source.contains(required),
                "missing accounting source contract {required}"
            );
            assert!(
                docs.contains(required),
                "missing accounting docs contract {required}"
            );
        }
    }

    #[test]
    fn accounting_mutation_defaults_block_incomplete_invoice_packets() {
        let normalized = normalize_invoice_mutation(InvoiceMutation {
            customer_id: None,
            customer_name: Some("Atlas Foods".to_string()),
            load_id: None,
            load_number: None,
            invoice_number: Some("INV-1".to_string()),
            status: None,
            billing_state: None,
            payment_state: None,
            aging_bucket: None,
            currency: None,
            invoice_amount: Some("1200.00".to_string()),
            accessorial_amount: None,
            documents_required: Some(vec!["pod".to_string()]),
            documents_present: Some(vec![]),
            accessorial_evidence_required: Some(true),
            accessorial_evidence_present: Some(false),
            packet_snapshot: None,
            reason: None,
        })
        .expect("normalized invoice");

        assert_eq!(normalized.billing_state, "needs_documents");
        assert!(normalized
            .blockers
            .contains(&"missing_load_link".to_string()));
        assert!(normalized
            .blockers
            .contains(&"missing_document_pod".to_string()));
        assert!(normalized
            .blockers
            .contains(&"missing_accessorial_evidence".to_string()));
    }
}
