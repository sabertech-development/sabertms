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
    "finance_accounting_missing_documents",
    "finance_accounting_duplicate_invoice",
    "finance_accounting_period_closed",
    "finance_accounting_sync_failed",
    "finance_accounting_payment_over_applied",
    "finance_accounting_dispute_blocked",
    "finance_accounting_credit_memo_guarded",
    "finance_accounting_credit_memo_apply_guarded",
    "finance_accounting_credit_memo_approval_required",
    "finance_accounting_credit_memo_void_guarded",
    "finance_accounting_statement_guarded",
    "finance_accounting_statement_not_found",
    "finance_accounting_statement_download_failed",
    "finance_accounting_tax_fee_policy_unsupported",
    "finance_accounting_tax_fee_policy_ambiguous",
    "finance_accounting_currency_policy_unsupported",
    "finance_accounting_currency_policy_mixed",
    "finance_accounting_currency_policy_fx_missing",
    "finance_accounting_revenue_policy_unsupported",
    "finance_accounting_revenue_period_boundary",
    "finance_accounting_revenue_historical_context_missing",
    "finance_accounting_gl_mapping_forbidden",
    "finance_accounting_gl_mapping_unmapped",
    "finance_accounting_gl_mapping_export_mismatch",
    "finance_accounting_invoice_number_collision",
    "finance_accounting_invoice_number_gap",
    "finance_accounting_invoice_number_override_forbidden",
    "finance_accounting_billing_profile_missing",
    "finance_accounting_billing_profile_invalid",
    "finance_accounting_billing_profile_contact_restricted",
    "finance_accounting_remittance_policy_forbidden",
    "finance_accounting_remittance_unmasked_forbidden",
    "finance_accounting_remittance_instruction_missing",
    "finance_accounting_adjustment_approval_required",
    "finance_accounting_adjustment_rejected_visible",
    "finance_accounting_adjustment_export_restricted",
    "finance_accounting_invoice_revision_lineage_missing",
    "finance_accounting_invoice_revision_double_count_blocked",
    "finance_accounting_invoice_revision_sync_reversal_required",
    "finance_accounting_refund_approval_required",
    "finance_accounting_refund_reconciliation_failed",
    "finance_accounting_refund_method_restricted",
    "finance_accounting_portal_exposure_forbidden",
    "finance_accounting_portal_internal_field_blocked",
    "finance_accounting_portal_access_audit_missing",
    "finance_accounting_dashboard_reconciliation_failed",
    "finance_accounting_dashboard_metric_unavailable",
    "finance_accounting_dashboard_drilldown_forbidden",
    "finance_accounting_data_quality_unavailable",
    "finance_accounting_data_quality_diagnostic_restricted",
    "finance_accounting_data_quality_action_missing",
    "finance_accounting_closeout_not_invoice_ready",
    "finance_accounting_closeout_rating_snapshot_missing",
    "finance_accounting_closeout_required_documents_missing",
    "finance_accounting_reconciliation_mismatch",
    "finance_accounting_reconciliation_retry_forbidden",
    "finance_accounting_reconciliation_audit_missing",
    "finance_accounting_notification_recipient_restricted",
    "finance_accounting_notification_route_unavailable",
    "finance_accounting_notification_audit_missing",
    "finance_accounting_role_view_forbidden",
    "finance_accounting_role_view_redacted",
    "finance_accounting_role_view_permission_mismatch",
    "finance_accounting_legal_hold_blocked",
    "finance_accounting_export_restricted",
    "finance_accounting_support_denied",
];
const ACCOUNTING_ENTERPRISE_ROUTE_FAMILY: &[&str] = &[
    "GET /api/finance/accounting/summary",
    "GET /api/finance/accounting/dashboard",
    "GET /api/finance/accounting/data-quality",
    "GET /api/finance/accounting/notifications",
    "GET /api/finance/accounting/role-views",
    "GET /api/finance/accounting/invoices",
    "GET /api/finance/accounting/invoices/:invoice_id",
    "GET /api/finance/accounting/invoices/:invoice_id/activity",
    "GET /api/finance/accounting/invoices/:invoice_id/documents",
    "GET /api/finance/accounting/invoices/:invoice_id/revisions",
    "GET /api/finance/accounting/billing-readiness",
    "GET /api/finance/accounting/loads/:load_id/billing-readiness",
    "POST /api/finance/accounting/invoices",
    "PATCH /api/finance/accounting/invoices/:invoice_id",
    "POST /api/finance/accounting/invoices/:invoice_id/send",
    "POST /api/finance/accounting/invoices/:invoice_id/void",
    "POST /api/finance/accounting/invoices/bulk",
    "GET /api/finance/accounting/aging",
    "PATCH /api/finance/accounting/invoices/:invoice_id/collections",
    "GET /api/finance/accounting/collections",
    "GET /api/finance/accounting/customers/:customer_id/collections",
    "POST /api/finance/accounting/invoices/:invoice_id/documents",
    "GET /api/finance/accounting/invoices/:invoice_id/payments",
    "GET /api/finance/accounting/payments",
    "POST /api/finance/accounting/payments",
    "POST /api/finance/accounting/payments/apply",
    "POST /api/finance/accounting/payments/:payment_id/reverse",
    "GET /api/finance/accounting/refunds",
    "POST /api/finance/accounting/refunds",
    "GET /api/finance/accounting/invoices/:invoice_id/disputes",
    "GET /api/finance/accounting/disputes",
    "POST /api/finance/accounting/invoices/:invoice_id/disputes",
    "PATCH /api/finance/accounting/disputes/:dispute_id",
    "GET /api/finance/accounting/credit-memos",
    "POST /api/finance/accounting/credit-memos",
    "POST /api/finance/accounting/credit-memos/:credit_memo_id/approve",
    "POST /api/finance/accounting/credit-memos/:credit_memo_id/apply",
    "POST /api/finance/accounting/credit-memos/:credit_memo_id/void",
    "GET /api/finance/accounting/credit-memos/:credit_memo_id/audit",
    "POST /api/finance/accounting/statements",
    "GET /api/finance/accounting/statements/:statement_id",
    "GET /api/finance/accounting/statements/:statement_id/download",
    "GET /api/finance/accounting/tax-fee-policy",
    "GET /api/finance/accounting/currency-policy",
    "GET /api/finance/accounting/revenue-recognition-policy",
    "GET /api/finance/accounting/gl-mapping",
    "GET /api/finance/accounting/invoice-numbering-policy",
    "GET /api/finance/accounting/remittance-policy",
    "GET /api/finance/accounting/customer-portal-exposure",
    "GET /api/finance/accounting/adjustments",
    "GET /api/finance/accounting/invoices/:invoice_id/line-items",
    "POST /api/finance/accounting/invoices/:invoice_id/line-items",
    "PATCH /api/finance/accounting/invoice-line-items/:line_item_id",
    "GET /api/finance/accounting/ar",
    "GET /api/finance/accounting/customers/:customer_id/ar",
    "GET /api/finance/accounting/customers/:customer_id/billing-profile",
    "POST /api/finance/accounting/invoices/duplicate-check",
    "GET /api/finance/accounting/periods",
    "POST /api/finance/accounting/periods/:period_id/reopen-request",
    "GET /api/finance/accounting/invoices/export",
    "GET /api/finance/accounting/aging/export",
    "GET /api/finance/accounting/ar/export",
    "GET /api/finance/accounting/payments/export",
    "GET /api/finance/accounting/disputes/export",
    "POST /api/finance/accounting/invoices/:invoice_id/pdf",
    "GET /api/finance/accounting/invoices/:invoice_id/pdf",
    "GET /api/finance/accounting/invoices/:invoice_id/sync",
    "POST /api/finance/accounting/invoices/:invoice_id/sync",
    "POST /api/finance/accounting/invoices/:invoice_id/sync/retry",
    "GET /api/finance/accounting/sync/reconciliation",
    "GET /api/finance/accounting/invoices/:invoice_id/audit",
    "GET /api/finance/accounting/payments/:payment_id/audit",
    "POST /api/finance/accounting/invoices/:invoice_id/legal-hold",
    "POST /api/finance/accounting/invoices/:invoice_id/release-hold",
    "GET /api/finance/accounting/invoices/:invoice_id/retention",
    "GET /api/finance/accounting/kill-switches",
    "PATCH /api/finance/accounting/kill-switches/:switch_id",
    "GET /api/finance/accounting/observability",
    "GET /api/finance/accounting/invoices/:invoice_id/diagnostics",
    "GET /api/finance/accounting/sync/policy",
    "POST /api/finance/accounting/sync/replay",
];
const ACCOUNTING_PERMISSIONS_V2: &[&str] = &[
    FINANCE_ACCOUNTING_READ,
    FINANCE_ACCOUNTING_WRITE,
    FINANCE_ACCOUNTING_SUBMIT,
    FINANCE_ACCOUNTING_VOID,
    FINANCE_ACCOUNTING_APPROVE,
    FINANCE_ACCOUNTING_EXPORT,
    FINANCE_ACCOUNTING_RESTRICTED,
    FINANCE_ACCOUNTING_SUPPORT,
    "finance.accounting.create",
    "finance.accounting.update",
    "finance.accounting.send",
    "finance.accounting.payment_apply",
    "finance.accounting.payment_reverse",
    "finance.accounting.dispute_manage",
    "finance.accounting.sync",
    "finance.accounting.legal_hold",
    "finance.accounting.admin",
];
const ACCOUNTING_KILL_SWITCHES: &[&str] = &[
    "invoice_creation",
    "invoice_send",
    "payments",
    "payment_reversal",
    "exports",
    "pdf_generation",
    "external_sync",
    "sync_retry",
    "voids",
    "disputes",
    "legal_hold",
    "bulk_actions",
    "support_diagnostics",
];

pub fn finance_accounting_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_accounting))
        .route("/summary", get(accounting_summary))
        .route("/dashboard", get(get_accounting_dashboard))
        .route("/data-quality", get(get_accounting_data_quality))
        .route("/notifications", get(get_accounting_notifications))
        .route("/role-views", get(get_accounting_role_views))
        .route("/export", get(export_accounting))
        .route("/invoices/export", get(export_accounting))
        .route("/invoices", get(list_accounting).post(create_invoice))
        .route(
            "/invoices/:invoice_id",
            get(get_accounting_invoice_by_invoice_id).patch(update_invoice),
        )
        .route(
            "/invoices/:invoice_id/activity",
            get(get_invoice_activity_contract),
        )
        .route(
            "/invoices/:invoice_id/documents",
            get(get_invoice_documents_contract).post(post_invoice_documents),
        )
        .route(
            "/invoices/:invoice_id/revisions",
            get(get_invoice_revisions_contract),
        )
        .route("/invoices/:invoice_id/submit", post(submit_invoice))
        .route("/invoices/:invoice_id/send", post(submit_invoice))
        .route("/invoices/:invoice_id/void", post(void_invoice))
        .route("/invoices/bulk", post(post_accounting_bulk_action))
        .route("/billing-readiness", get(get_billing_readiness))
        .route(
            "/loads/:load_id/billing-readiness",
            get(get_load_billing_readiness),
        )
        .route("/aging", get(get_accounting_aging))
        .route(
            "/invoices/:invoice_id/collections",
            patch(patch_invoice_collections),
        )
        .route("/collections", get(get_accounting_collections))
        .route("/customers/:customer_id/collections", get(get_customer_collections))
        .route(
            "/invoices/:invoice_id/payments",
            get(get_invoice_payments_contract),
        )
        .route(
            "/payments",
            get(get_accounting_payments).post(post_accounting_payment),
        )
        .route("/payments/apply", post(post_payment_apply))
        .route("/payments/:payment_id/reverse", post(post_payment_reverse))
        .route(
            "/refunds",
            get(get_accounting_refunds).post(post_accounting_refund),
        )
        .route(
            "/invoices/:invoice_id/disputes",
            get(get_invoice_disputes_contract).post(post_invoice_dispute),
        )
        .route("/disputes", get(get_accounting_disputes))
        .route("/disputes/:dispute_id", patch(patch_accounting_dispute))
        .route("/credit-memos", get(get_accounting_credit_memos).post(post_accounting_credit_memo))
        .route("/credit-memos/:credit_memo_id/approve", post(post_credit_memo_approve))
        .route("/credit-memos/:credit_memo_id/apply", post(post_credit_memo_apply))
        .route("/credit-memos/:credit_memo_id/void", post(post_credit_memo_void))
        .route("/credit-memos/:credit_memo_id/audit", get(get_credit_memo_audit_contract))
        .route("/statements", post(post_accounting_statement))
        .route("/statements/:statement_id", get(get_accounting_statement_contract))
        .route("/statements/:statement_id/download", get(download_accounting_statement))
        .route("/tax-fee-policy", get(get_tax_fee_policy))
        .route("/currency-policy", get(get_currency_policy))
        .route("/revenue-recognition-policy", get(get_revenue_recognition_policy))
        .route("/gl-mapping", get(get_gl_mapping))
        .route("/invoice-numbering-policy", get(get_invoice_numbering_policy))
        .route("/remittance-policy", get(get_remittance_policy))
        .route("/customer-portal-exposure", get(get_customer_portal_exposure))
        .route("/adjustments", get(get_accounting_adjustments))
        .route(
            "/invoices/:invoice_id/line-items",
            get(get_invoice_line_items_contract).post(post_invoice_line_item),
        )
        .route(
            "/invoice-line-items/:line_item_id",
            patch(patch_invoice_line_item),
        )
        .route("/ar", get(get_accounting_ar))
        .route("/customers/:customer_id/ar", get(get_customer_ar))
        .route(
            "/customers/:customer_id/billing-profile",
            get(get_customer_billing_profile),
        )
        .route(
            "/invoices/duplicate-check",
            post(post_duplicate_invoice_check),
        )
        .route("/periods", get(get_accounting_periods))
        .route(
            "/periods/:period_id/reopen-request",
            post(post_period_reopen_request),
        )
        .route("/aging/export", get(export_accounting))
        .route("/ar/export", get(export_accounting))
        .route("/payments/export", get(export_accounting))
        .route("/disputes/export", get(export_accounting))
        .route(
            "/invoices/:invoice_id/pdf",
            get(get_invoice_pdf).post(post_invoice_pdf),
        )
        .route(
            "/invoices/:invoice_id/sync",
            get(get_invoice_sync_contract).post(post_invoice_sync),
        )
        .route(
            "/invoices/:invoice_id/sync/retry",
            post(post_invoice_sync_retry),
        )
        .route("/sync/reconciliation", get(get_sync_reconciliation))
        .route("/sync/policy", get(get_sync_policy))
        .route("/sync/replay", post(post_sync_replay))
        .route(
            "/invoices/:invoice_id/audit",
            get(get_invoice_audit_contract),
        )
        .route(
            "/payments/:payment_id/audit",
            get(get_payment_audit_contract),
        )
        .route(
            "/invoices/:invoice_id/legal-hold",
            post(post_invoice_legal_hold),
        )
        .route(
            "/invoices/:invoice_id/release-hold",
            post(post_invoice_release_hold),
        )
        .route(
            "/invoices/:invoice_id/retention",
            get(get_invoice_retention_contract),
        )
        .route("/kill-switches", get(get_accounting_kill_switches))
        .route(
            "/kill-switches/:switch_id",
            patch(patch_accounting_kill_switch),
        )
        .route("/observability", get(get_accounting_observability))
        .route(
            "/invoices/:invoice_id/diagnostics",
            get(get_invoice_diagnostics),
        )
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
        "summary_contract": {
            "route": "GET /api/finance/accounting/summary",
            "kpis": ["billing_ready", "on_hold", "needs_docs", "aging", "overdue", "disputed", "paid_today"]
        },
        "billing_readiness_contract": finance_invoice_billing_readiness_contract_context(json!(null)),
        "bulk_contract": finance_invoice_bulk_contract_context(),
        "collections_contract": finance_invoice_collections_contract_context(),
        "document_contract": finance_invoice_document_contract_context(),
        "payment_contract": finance_invoice_payment_contract_context(),
        "dispute_contract": finance_invoice_dispute_contract_context(),
        "line_item_contract": finance_invoice_line_item_contract_context(),
        "ar_contract": finance_invoice_ar_contract_context(json!(null)),
        "duplicate_contract": finance_invoice_duplicate_contract_context(),
        "period_contract": finance_invoice_period_contract_context(),
        "pdf_contract": finance_invoice_pdf_contract_context(),
        "sync_contract": finance_invoice_sync_contract_context(),
        "snapshot_contract": finance_invoice_snapshot_contract_context(),
        "audit_timeline_contract": finance_invoice_audit_timeline_contract_context(),
        "retention_contract": finance_invoice_retention_contract_context(),
        "permission_contract": finance_invoice_permission_enforcement_contract_context(),
        "csrf_idempotency_contract": finance_invoice_csrf_idempotency_contract_context(),
        "tenant_redaction_contract": finance_invoice_tenant_redaction_contract_context(),
        "stale_write_contract": finance_invoice_stale_write_contract_context(),
        "rate_limit_contract": finance_invoice_rate_limit_contract_context(),
        "stable_error_contract": ACCOUNTING_STABLE_ERRORS,
        "kill_switch_contract": finance_invoice_kill_switch_contract_context(),
        "support_diagnostics_contract": finance_invoice_support_diagnostics_contract_context(),
        "external_sync_policy_contract": finance_invoice_external_sync_policy_contract_context(),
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
        "receivables_contract": finance_invoice_receivables_contract_context(),
        "billing_readiness_contract": finance_invoice_billing_readiness_contract_context(json!(row.load_id)),
        "document_contract": finance_invoice_document_contract_context(),
        "payment_contract": finance_invoice_payment_contract_context(),
        "dispute_contract": finance_invoice_dispute_contract_context(),
        "line_item_contract": finance_invoice_line_item_contract_context(),
        "duplicate_contract": finance_invoice_duplicate_contract_context(),
        "period_contract": finance_invoice_period_contract_context(),
        "pdf_contract": finance_invoice_pdf_contract_context(),
        "sync_contract": finance_invoice_sync_contract_context(),
        "snapshot_contract": finance_invoice_snapshot_contract_context(),
        "audit_timeline_contract": finance_invoice_audit_timeline_contract_context(),
        "retention_contract": finance_invoice_retention_contract_context(),
        "permission_contract": finance_invoice_permission_enforcement_contract_context(),
        "csrf_idempotency_contract": finance_invoice_csrf_idempotency_contract_context(),
        "tenant_redaction_contract": finance_invoice_tenant_redaction_contract_context(),
        "stale_write_contract": finance_invoice_stale_write_contract_context(),
        "rate_limit_contract": finance_invoice_rate_limit_contract_context(),
        "stable_error_contract": ACCOUNTING_STABLE_ERRORS,
        "kill_switch_contract": finance_invoice_kill_switch_contract_context(),
        "support_diagnostics_contract": finance_invoice_support_diagnostics_contract_context(),
        "external_sync_policy_contract": finance_invoice_external_sync_policy_contract_context()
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

async fn accounting_summary(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match finance_accounting_user(&state, &headers, FINANCE_ACCOUNTING_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    Json(json!({
        "company": company,
        "kpis": [
            {"key": "billing_ready", "label": "Billing Ready", "filter": "billing_state=billing_ready"},
            {"key": "on_hold", "label": "On Hold", "filter": "billing_state=billing_hold"},
            {"key": "needs_docs", "label": "Needs Docs", "filter": "document_state=missing"},
            {"key": "aging", "label": "Aging", "filter": "view=aging"},
            {"key": "overdue", "label": "Overdue", "filter": "aging_bucket=overdue"},
            {"key": "disputed", "label": "Disputed", "filter": "dispute_state=open"},
            {"key": "paid_today", "label": "Paid Today", "filter": "payment_state=paid_today"}
        ],
        "route_family": ACCOUNTING_ENTERPRISE_ROUTE_FAMILY,
        "permissions": accounting_permission_contract(&user),
        "response_states": accounting_response_state_contract(),
        "support_diagnostics_collapsed": true
    }))
    .into_response()
}

async fn get_accounting_invoice_by_invoice_id(
    state: State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
) -> Response {
    get_accounting_invoice(state, headers, Path(invoice_id)).await
}

async fn get_invoice_activity_contract(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
) -> Response {
    accounting_invoice_read_contract_response(
        &state,
        &headers,
        invoice_id,
        "GET /api/finance/accounting/invoices/:invoice_id/activity",
        json!({
            "activity": [],
            "audit_timeline": finance_invoice_audit_timeline_contract_context(),
            "redacted_payload_summary": true
        }),
    )
    .await
}

async fn get_invoice_documents_contract(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
) -> Response {
    accounting_invoice_read_contract_response(
        &state,
        &headers,
        invoice_id,
        "GET /api/finance/accounting/invoices/:invoice_id/documents",
        finance_invoice_document_contract_context(),
    )
    .await
}

async fn get_invoice_revisions_contract(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
) -> Response {
    accounting_invoice_read_contract_response(
        &state,
        &headers,
        invoice_id,
        "GET /api/finance/accounting/invoices/:invoice_id/revisions",
        finance_invoice_revision_contract_context(json!(invoice_id)),
    )
    .await
}

async fn get_billing_readiness(State(state): State<AppState>, headers: HeaderMap) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/billing-readiness",
        finance_invoice_billing_readiness_contract_context(json!(null)),
    )
    .await
}

async fn get_accounting_dashboard(State(state): State<AppState>, headers: HeaderMap) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/dashboard",
        finance_accounting_dashboard_contract_context(),
    )
    .await
}

async fn get_accounting_data_quality(State(state): State<AppState>, headers: HeaderMap) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/data-quality",
        finance_accounting_data_quality_contract_context(),
    )
    .await
}

async fn get_accounting_notifications(State(state): State<AppState>, headers: HeaderMap) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/notifications",
        finance_accounting_notification_contract_context(),
    )
    .await
}

async fn get_accounting_role_views(State(state): State<AppState>, headers: HeaderMap) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/role-views",
        finance_accounting_role_views_contract_context(),
    )
    .await
}

async fn get_load_billing_readiness(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(load_id): Path<Uuid>,
) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/loads/:load_id/billing-readiness",
        finance_invoice_billing_readiness_contract_context(json!(load_id)),
    )
    .await
}

async fn get_accounting_aging(State(state): State<AppState>, headers: HeaderMap) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/aging",
        json!({
            "aging_buckets": ACCOUNTING_AGING_BUCKETS,
            "collections": finance_invoice_collections_contract_context(),
            "views": ["customer", "owner", "due_date", "invoice_state"]
        }),
    )
    .await
}

async fn get_accounting_collections(State(state): State<AppState>, headers: HeaderMap) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/collections",
        finance_invoice_collections_cadence_contract_context(json!(null)),
    )
    .await
}

async fn get_customer_collections(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(customer_id): Path<Uuid>,
) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/customers/:customer_id/collections",
        finance_invoice_collections_cadence_contract_context(json!(customer_id)),
    )
    .await
}

async fn get_invoice_payments_contract(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
) -> Response {
    accounting_invoice_read_contract_response(
        &state,
        &headers,
        invoice_id,
        "GET /api/finance/accounting/invoices/:invoice_id/payments",
        finance_invoice_payment_contract_context(),
    )
    .await
}

async fn get_accounting_payments(State(state): State<AppState>, headers: HeaderMap) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/payments",
        finance_invoice_payment_contract_context(),
    )
    .await
}

async fn get_invoice_disputes_contract(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
) -> Response {
    accounting_invoice_read_contract_response(
        &state,
        &headers,
        invoice_id,
        "GET /api/finance/accounting/invoices/:invoice_id/disputes",
        finance_invoice_dispute_contract_context(),
    )
    .await
}

async fn get_accounting_disputes(State(state): State<AppState>, headers: HeaderMap) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/disputes",
        finance_invoice_dispute_contract_context(),
    )
    .await
}

async fn get_accounting_credit_memos(State(state): State<AppState>, headers: HeaderMap) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/credit-memos",
        finance_invoice_credit_memo_contract_context(json!(null)),
    )
    .await
}

async fn get_credit_memo_audit_contract(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(credit_memo_id): Path<Uuid>,
) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/credit-memos/:credit_memo_id/audit",
        json!({
            "credit_memo_id": credit_memo_id,
            "credit_memo": finance_invoice_credit_memo_contract_context(json!(credit_memo_id)),
            "audit": finance_invoice_audit_timeline_contract_context()
        }),
    )
    .await
}

async fn get_accounting_statement_contract(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(statement_id): Path<Uuid>,
) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/statements/:statement_id",
        finance_customer_statement_contract_context(json!(statement_id)),
    )
    .await
}

async fn download_accounting_statement(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(statement_id): Path<Uuid>,
) -> Response {
    let response = accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/statements/:statement_id/download",
        finance_customer_statement_contract_context(json!(statement_id)),
    )
    .await;
    if response.status() != StatusCode::OK {
        return response;
    }
    let pdf = format!(
        "%PDF-1.4\n1 0 obj << /Type /Catalog >> endobj\n2 0 obj << /Length 88 >> stream\nBT /F1 12 Tf 50 750 Td (Saber TMS Customer Statement {}) Tj ET\nendstream endobj\ntrailer << /Root 1 0 R >>\n%%EOF\n",
        statement_id
    )
    .into_bytes();
    (
        StatusCode::OK,
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/pdf"),
        )],
        pdf,
    )
        .into_response()
}

async fn get_tax_fee_policy(State(state): State<AppState>, headers: HeaderMap) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/tax-fee-policy",
        finance_invoice_tax_fee_policy_contract_context(),
    )
    .await
}

async fn get_currency_policy(State(state): State<AppState>, headers: HeaderMap) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/currency-policy",
        finance_invoice_currency_policy_contract_context(),
    )
    .await
}

async fn get_revenue_recognition_policy(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/revenue-recognition-policy",
        finance_invoice_revenue_recognition_policy_contract_context(),
    )
    .await
}

async fn get_gl_mapping(State(state): State<AppState>, headers: HeaderMap) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/gl-mapping",
        finance_invoice_gl_mapping_contract_context(),
    )
    .await
}

async fn get_invoice_numbering_policy(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/invoice-numbering-policy",
        finance_invoice_numbering_policy_contract_context(),
    )
    .await
}

async fn get_remittance_policy(State(state): State<AppState>, headers: HeaderMap) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/remittance-policy",
        finance_remittance_policy_contract_context(),
    )
    .await
}

async fn get_customer_portal_exposure(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/customer-portal-exposure",
        finance_customer_portal_exposure_contract_context(),
    )
    .await
}

async fn get_accounting_adjustments(State(state): State<AppState>, headers: HeaderMap) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/adjustments",
        finance_adjustment_approval_contract_context(),
    )
    .await
}

async fn get_invoice_line_items_contract(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
) -> Response {
    accounting_invoice_read_contract_response(
        &state,
        &headers,
        invoice_id,
        "GET /api/finance/accounting/invoices/:invoice_id/line-items",
        finance_invoice_line_item_contract_context(),
    )
    .await
}

async fn get_accounting_ar(State(state): State<AppState>, headers: HeaderMap) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/ar",
        finance_invoice_ar_contract_context(json!(null)),
    )
    .await
}

async fn get_customer_ar(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(customer_id): Path<Uuid>,
) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/customers/:customer_id/ar",
        finance_invoice_ar_contract_context(json!(customer_id)),
    )
    .await
}

async fn get_customer_billing_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(customer_id): Path<Uuid>,
) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/customers/:customer_id/billing-profile",
        finance_customer_billing_profile_contract_context(json!(customer_id)),
    )
    .await
}

async fn get_accounting_periods(State(state): State<AppState>, headers: HeaderMap) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/periods",
        finance_invoice_period_contract_context(),
    )
    .await
}

async fn get_invoice_pdf(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
) -> Response {
    let response = accounting_invoice_read_contract_response(
        &state,
        &headers,
        invoice_id,
        "GET /api/finance/accounting/invoices/:invoice_id/pdf",
        json!({"pdf_contract": finance_invoice_pdf_contract_context()}),
    )
    .await;
    if response.status() != StatusCode::OK {
        return response;
    }
    let pdf = b"%PDF-1.4\n1 0 obj << /Type /Catalog >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF\n"
        .to_vec();
    (
        StatusCode::OK,
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/pdf"),
        )],
        pdf,
    )
        .into_response()
}

async fn get_invoice_sync_contract(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
) -> Response {
    accounting_invoice_read_contract_response(
        &state,
        &headers,
        invoice_id,
        "GET /api/finance/accounting/invoices/:invoice_id/sync",
        finance_invoice_sync_contract_context(),
    )
    .await
}

async fn get_sync_reconciliation(State(state): State<AppState>, headers: HeaderMap) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/sync/reconciliation",
        finance_invoice_sync_contract_context(),
    )
    .await
}

async fn get_sync_policy(State(state): State<AppState>, headers: HeaderMap) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/sync/policy",
        finance_invoice_external_sync_policy_contract_context(),
    )
    .await
}

async fn get_invoice_audit_contract(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
) -> Response {
    accounting_invoice_read_contract_response(
        &state,
        &headers,
        invoice_id,
        "GET /api/finance/accounting/invoices/:invoice_id/audit",
        finance_invoice_audit_timeline_contract_context(),
    )
    .await
}

async fn get_payment_audit_contract(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(payment_id): Path<Uuid>,
) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/payments/:payment_id/audit",
        json!({
            "payment_id": payment_id,
            "audit": finance_invoice_audit_timeline_contract_context(),
            "restricted_payment_details_redacted": true
        }),
    )
    .await
}

async fn get_invoice_retention_contract(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
) -> Response {
    accounting_invoice_read_contract_response(
        &state,
        &headers,
        invoice_id,
        "GET /api/finance/accounting/invoices/:invoice_id/retention",
        finance_invoice_retention_contract_context(),
    )
    .await
}

async fn get_accounting_kill_switches(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/kill-switches",
        finance_invoice_kill_switch_contract_context(),
    )
    .await
}

async fn get_accounting_observability(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    accounting_support_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/observability",
        finance_invoice_support_diagnostics_contract_context(),
    )
    .await
}

async fn get_invoice_diagnostics(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
) -> Response {
    accounting_support_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/invoices/:invoice_id/diagnostics",
        json!({
            "invoice_id": invoice_id,
            "diagnostics": finance_invoice_support_diagnostics_contract_context()
        }),
    )
    .await
}

async fn post_accounting_bulk_action(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_APPROVE,
        "POST /api/finance/accounting/invoices/bulk",
        "finance_accounting_bulk_review_required",
        finance_invoice_bulk_contract_context(),
    )
    .await
}

async fn patch_invoice_collections(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_WRITE,
        "PATCH /api/finance/accounting/invoices/:invoice_id/collections",
        "finance_accounting_collections_route_guarded",
        json!({"invoice_id": invoice_id, "collections": finance_invoice_collections_contract_context()}),
    )
    .await
}

async fn post_invoice_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_WRITE,
        "POST /api/finance/accounting/invoices/:invoice_id/documents",
        "finance_accounting_document_link_guarded",
        json!({"invoice_id": invoice_id, "documents": finance_invoice_document_contract_context()}),
    )
    .await
}

async fn post_accounting_payment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_WRITE,
        "POST /api/finance/accounting/payments",
        "finance_accounting_payment_record_guarded",
        finance_invoice_payment_contract_context(),
    )
    .await
}

async fn post_payment_apply(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_WRITE,
        "POST /api/finance/accounting/payments/apply",
        "finance_accounting_payment_apply_guarded",
        finance_invoice_payment_contract_context(),
    )
    .await
}

async fn post_payment_reverse(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(payment_id): Path<Uuid>,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_WRITE,
        "POST /api/finance/accounting/payments/:payment_id/reverse",
        "finance_accounting_payment_reverse_guarded",
        json!({"payment_id": payment_id, "payment": finance_invoice_payment_contract_context()}),
    )
    .await
}

async fn get_accounting_refunds(State(state): State<AppState>, headers: HeaderMap) -> Response {
    accounting_read_contract_response(
        &state,
        &headers,
        "GET /api/finance/accounting/refunds",
        finance_refund_workflow_contract_context(),
    )
    .await
}

async fn post_accounting_refund(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_WRITE,
        "POST /api/finance/accounting/refunds",
        "finance_accounting_refund_approval_required",
        finance_refund_workflow_contract_context(),
    )
    .await
}

async fn post_invoice_dispute(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_WRITE,
        "POST /api/finance/accounting/invoices/:invoice_id/disputes",
        "finance_accounting_dispute_route_guarded",
        json!({"invoice_id": invoice_id, "dispute": finance_invoice_dispute_contract_context()}),
    )
    .await
}

async fn patch_accounting_dispute(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(dispute_id): Path<Uuid>,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_WRITE,
        "PATCH /api/finance/accounting/disputes/:dispute_id",
        "finance_accounting_dispute_update_guarded",
        json!({"dispute_id": dispute_id, "dispute": finance_invoice_dispute_contract_context()}),
    )
    .await
}

async fn post_accounting_credit_memo(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_WRITE,
        "POST /api/finance/accounting/credit-memos",
        "finance_accounting_credit_memo_guarded",
        finance_invoice_credit_memo_contract_context(json!(null)),
    )
    .await
}

async fn post_credit_memo_approve(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(credit_memo_id): Path<Uuid>,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_APPROVE,
        "POST /api/finance/accounting/credit-memos/:credit_memo_id/approve",
        "finance_accounting_credit_memo_approval_required",
        finance_invoice_credit_memo_contract_context(json!(credit_memo_id)),
    )
    .await
}

async fn post_credit_memo_apply(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(credit_memo_id): Path<Uuid>,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_WRITE,
        "POST /api/finance/accounting/credit-memos/:credit_memo_id/apply",
        "finance_accounting_credit_memo_apply_guarded",
        finance_invoice_credit_memo_contract_context(json!(credit_memo_id)),
    )
    .await
}

async fn post_credit_memo_void(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(credit_memo_id): Path<Uuid>,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_VOID,
        "POST /api/finance/accounting/credit-memos/:credit_memo_id/void",
        "finance_accounting_credit_memo_void_guarded",
        finance_invoice_credit_memo_contract_context(json!(credit_memo_id)),
    )
    .await
}

async fn post_accounting_statement(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_WRITE,
        "POST /api/finance/accounting/statements",
        "finance_accounting_statement_guarded",
        finance_customer_statement_contract_context(json!(null)),
    )
    .await
}

async fn post_invoice_line_item(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_WRITE,
        "POST /api/finance/accounting/invoices/:invoice_id/line-items",
        "finance_accounting_line_item_route_guarded",
        json!({"invoice_id": invoice_id, "line_items": finance_invoice_line_item_contract_context()}),
    )
    .await
}

async fn patch_invoice_line_item(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(line_item_id): Path<Uuid>,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_WRITE,
        "PATCH /api/finance/accounting/invoice-line-items/:line_item_id",
        "finance_accounting_line_item_update_guarded",
        json!({"line_item_id": line_item_id, "line_items": finance_invoice_line_item_contract_context()}),
    )
    .await
}

async fn post_duplicate_invoice_check(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_WRITE,
        "POST /api/finance/accounting/invoices/duplicate-check",
        "finance_accounting_duplicate_check_guarded",
        finance_invoice_duplicate_contract_context(),
    )
    .await
}

async fn post_period_reopen_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(period_id): Path<Uuid>,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_APPROVE,
        "POST /api/finance/accounting/periods/:period_id/reopen-request",
        "finance_accounting_period_reopen_guarded",
        json!({"period_id": period_id, "periods": finance_invoice_period_contract_context()}),
    )
    .await
}

async fn post_invoice_pdf(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_WRITE,
        "POST /api/finance/accounting/invoices/:invoice_id/pdf",
        "finance_accounting_pdf_generation_guarded",
        json!({"invoice_id": invoice_id, "pdf": finance_invoice_pdf_contract_context()}),
    )
    .await
}

async fn post_invoice_sync(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_WRITE,
        "POST /api/finance/accounting/invoices/:invoice_id/sync",
        "finance_accounting_sync_guarded",
        json!({"invoice_id": invoice_id, "sync": finance_invoice_sync_contract_context()}),
    )
    .await
}

async fn post_invoice_sync_retry(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_WRITE,
        "POST /api/finance/accounting/invoices/:invoice_id/sync/retry",
        "finance_accounting_sync_retry_guarded",
        json!({"invoice_id": invoice_id, "sync": finance_invoice_sync_contract_context()}),
    )
    .await
}

async fn post_sync_replay(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_SUPPORT,
        "POST /api/finance/accounting/sync/replay",
        "finance_accounting_sync_replay_guarded",
        finance_invoice_external_sync_policy_contract_context(),
    )
    .await
}

async fn post_invoice_legal_hold(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_APPROVE,
        "POST /api/finance/accounting/invoices/:invoice_id/legal-hold",
        "finance_accounting_legal_hold_guarded",
        json!({"invoice_id": invoice_id, "retention": finance_invoice_retention_contract_context()}),
    )
    .await
}

async fn post_invoice_release_hold(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_APPROVE,
        "POST /api/finance/accounting/invoices/:invoice_id/release-hold",
        "finance_accounting_legal_hold_release_guarded",
        json!({"invoice_id": invoice_id, "retention": finance_invoice_retention_contract_context()}),
    )
    .await
}

async fn patch_accounting_kill_switch(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(switch_id): Path<String>,
    Json(_request): Json<Value>,
) -> Response {
    accounting_governed_mutation_contract_response(
        &state,
        &headers,
        FINANCE_ACCOUNTING_SUPPORT,
        "PATCH /api/finance/accounting/kill-switches/:switch_id",
        "finance_accounting_kill_switch_guarded",
        json!({"switch_id": switch_id, "kill_switches": finance_invoice_kill_switch_contract_context()}),
    )
    .await
}

async fn accounting_read_contract_response(
    state: &AppState,
    headers: &HeaderMap,
    route: &'static str,
    contract: Value,
) -> Response {
    let user = match finance_accounting_user(state, headers, FINANCE_ACCOUNTING_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    Json(json!({
        "route": route,
        "company": company,
        "records": [],
        "contract": contract,
        "permissions": accounting_permission_contract(&user),
        "redaction": accounting_redaction_contract(&user),
        "empty_state": "No accounting records match this view"
    }))
    .into_response()
}

async fn accounting_invoice_read_contract_response(
    state: &AppState,
    headers: &HeaderMap,
    invoice_id: Uuid,
    route: &'static str,
    contract: Value,
) -> Response {
    let user = match finance_accounting_user(state, headers, FINANCE_ACCOUNTING_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    Json(json!({
        "route": route,
        "company": company,
        "invoice_id": invoice_id,
        "contract": contract,
        "permissions": accounting_permission_contract(&user),
        "redaction": accounting_redaction_contract(&user),
        "support_diagnostics_collapsed": true
    }))
    .into_response()
}

async fn accounting_support_contract_response(
    state: &AppState,
    headers: &HeaderMap,
    route: &'static str,
    contract: Value,
) -> Response {
    let user = match finance_accounting_user(state, headers, FINANCE_ACCOUNTING_SUPPORT).await {
        Ok(user) => user,
        Err(_) => {
            return finance_accounting_error(
                headers,
                StatusCode::FORBIDDEN,
                "finance_accounting_support_denied",
            )
        }
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    Json(json!({
        "route": route,
        "company": company,
        "contract": contract,
        "collapsed_by_default": true,
        "support_safe": true
    }))
    .into_response()
}

async fn accounting_governed_mutation_contract_response(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
    route: &'static str,
    code: &'static str,
    contract: Value,
) -> Response {
    let user = match finance_accounting_mutation_user(state, headers, permission).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    Json(json!({
        "route": route,
        "company": company,
        "accepted": false,
        "guarded": true,
        "code": code,
        "safe_next_action": "Review eligibility, approvals, period state, documents, duplicate risk, idempotency, and audit before retrying.",
        "contract": contract,
        "permissions": accounting_permission_contract(&user),
        "redaction": accounting_redaction_contract(&user)
    }))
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

fn finance_invoice_billing_readiness_contract_context(load_id: Value) -> Value {
    json!({
        "load_id": load_id,
        "checks": [
            "load_status",
            "closeout_state",
            "customer",
            "rate",
            "rating_snapshot",
            "documents",
            "accessorials",
            "closeout",
            "accounting_period",
            "duplicate_invoice_risk",
            "required_approvals"
        ],
        "returns": ["closeout_state", "blockers", "required_documents", "rating_snapshot", "accounting_period", "warnings", "eligible_actions", "owner", "safe_next_action"],
        "blocks_unsafe_create_or_send": true,
        "non_closeout_ready_loads_not_invoice_ready": true,
        "flags_reports_that_treat_non_closeout_ready_as_invoice_ready": true,
        "redacted": true,
        "stable_errors": [
            "finance_accounting_missing_documents",
            "finance_accounting_duplicate_invoice",
            "finance_accounting_period_closed",
            "finance_accounting_closeout_not_invoice_ready",
            "finance_accounting_closeout_rating_snapshot_missing",
            "finance_accounting_closeout_required_documents_missing"
        ]
    })
}

fn finance_invoice_bulk_contract_context() -> Value {
    json!({
        "selected_count_feedback": true,
        "clear_selection": true,
        "review_counts": ["eligible", "skipped", "blocked", "restricted", "high_risk", "approval_required"],
        "actions": ["approve", "send", "export", "hold", "release_hold", "assign_owner"],
        "confirmation_required": true,
        "blocked_or_restricted_never_mutated_silently": true,
        "audit_required": true
    })
}

fn finance_invoice_collections_contract_context() -> Value {
    json!({
        "aging_buckets": ACCOUNTING_AGING_BUCKETS,
        "overdue_flags": true,
        "promised_pay_date": true,
        "collections_owner": true,
        "collections_notes_permissioned": true,
        "follow_up_state": true,
        "views": ["customer", "owner", "due_date", "invoice_state"],
        "restricted_without_permission": ["collections_notes", "payment_notes", "private_customer_terms"]
    })
}

fn finance_invoice_collections_cadence_contract_context(customer_id: Value) -> Value {
    json!({
        "customer_id": customer_id,
        "cadence_state": [
            "not_due",
            "due_soon",
            "stage_1_reminder",
            "stage_2_reminder",
            "final_notice",
            "promised_pay",
            "escalated",
            "paused",
            "suppressed"
        ],
        "automated_reminder_stages": ["stage_1_reminder", "stage_2_reminder", "final_notice"],
        "templates": ["friendly_reminder", "past_due_notice", "final_notice", "promise_to_pay_followup"],
        "promised_pay_tracking": true,
        "escalation": ["collections_owner", "billing_manager", "controller"],
        "pause_rules": ["active_dispute", "promised_pay_active", "customer_hold", "manual_pause", "legal_hold"],
        "customer_contact_history": true,
        "surfaces": ["ar", "aging", "customer", "overdue_reports", "reporting_exports"],
        "permissioned_notes": true,
        "communication_history_permissioned": true,
        "restricted_without_permission": [
            "collections_notes",
            "private_customer_terms",
            "communication_body",
            "payment_notes",
            "bank_references"
        ],
        "stable_errors": ["forbidden", "missing_company_scope", "finance_accounting_collections_route_guarded"],
        "audit_events": [
            "finance_collections_cadence_read",
            "finance_customer_collections_cadence_read",
            "finance_collections_note_redacted"
        ]
    })
}

fn finance_invoice_tax_fee_policy_contract_context() -> Value {
    json!({
        "states": [
            "unsupported",
            "exempt",
            "taxable",
            "fee_included",
            "fee_excluded",
            "jurisdiction_required",
            "ambiguous_fail_closed"
        ],
        "unsupported_behavior": "fail_closed_without_partial_totals",
        "ambiguous_behavior": "fail_closed_without_partial_or_implied_tax_fee_totals",
        "jurisdiction_fields": ["country", "state", "county", "city", "tax_code", "fee_code"],
        "policy_surfaces": [
            "invoice",
            "line_items",
            "ar",
            "revenue",
            "statements",
            "exports",
            "pdfs",
            "accounting_sync"
        ],
        "report_output_fields": [
            "tax_fee_state",
            "taxable_status",
            "exemption_state",
            "fee_inclusion_state",
            "jurisdiction",
            "policy_result",
            "blocked_total_reason"
        ],
        "export_controls": [
            "preserve_exemption_state",
            "preserve_jurisdiction_state",
            "suppress_partial_totals_when_unsupported",
            "suppress_partial_totals_when_ambiguous"
        ],
        "stable_errors": [
            "finance_accounting_tax_fee_policy_unsupported",
            "finance_accounting_tax_fee_policy_ambiguous",
            "finance_accounting_period_closed"
        ],
        "redacted_without_permission": [
            "customer tax identifiers",
            "private exemption certificates",
            "support-only jurisdiction override notes"
        ],
        "audit_events": [
            "finance_tax_fee_policy_read",
            "finance_tax_fee_policy_fail_closed",
            "finance_tax_fee_policy_export_redacted"
        ]
    })
}

fn finance_invoice_currency_policy_contract_context() -> Value {
    json!({
        "default_policy": "USD_ONLY_UNLESS_FX_SNAPSHOT_PRESENT",
        "states": [
            "usd_only",
            "multi_currency_supported",
            "unsupported_currency",
            "mixed_currency_blocked",
            "fx_snapshot_required",
            "fx_source_missing",
            "historical_rate_snapshot_required"
        ],
        "covered_surfaces": [
            "invoices",
            "payments",
            "statements",
            "exports",
            "pdfs",
            "accounting_sync_reports"
        ],
        "fx_metadata_when_supported": [
            "source",
            "timestamp",
            "conversion_policy",
            "rounding_policy",
            "historical_rate_snapshot",
            "base_currency",
            "transaction_currency",
            "converted_amount"
        ],
        "silent_mixing_blocked": true,
        "export_safe_behavior": "emit_currency_state_and_block_totals_without_fx_evidence",
        "report_output_fields": [
            "currency_policy_state",
            "currency_code",
            "base_currency",
            "transaction_currency",
            "fx_source",
            "fx_timestamp",
            "conversion_policy",
            "rounding_policy",
            "historical_rate_snapshot_id"
        ],
        "stable_errors": [
            "finance_accounting_currency_policy_unsupported",
            "finance_accounting_currency_policy_mixed",
            "finance_accounting_currency_policy_fx_missing",
            "finance_payment_currency_mismatch"
        ],
        "audit_events": [
            "finance_currency_policy_read",
            "finance_currency_policy_mixed_blocked",
            "finance_currency_policy_fx_snapshot_required"
        ]
    })
}

fn finance_invoice_revenue_recognition_policy_contract_context() -> Value {
    json!({
        "date_basis_fields": [
            "invoice_date",
            "service_date",
            "ship_date",
            "delivery_date",
            "closeout_date",
            "accounting_period"
        ],
        "recognition_rules": [
            "recognize_on_delivery",
            "recognize_on_closeout",
            "defer_until_billing_ready",
            "exclude_voided",
            "reverse_credit_memos_in_original_period_when_required"
        ],
        "accrual_boundary": [
            "open_period",
            "closed_period",
            "crosses_closed_period_boundary",
            "historical_rerun"
        ],
        "period_assignment_fields": [
            "period_id",
            "period_label",
            "period_state",
            "period_closed_at",
            "assignment_reason",
            "historical_policy_version"
        ],
        "covered_surfaces": ["ar", "revenue", "invoice", "closeout", "exports", "reruns"],
        "historical_rerun_context_required": true,
        "closed_period_behavior": "preserve_original_period_context_and_block_silent_reassignment",
        "report_output_fields": [
            "date_basis",
            "period_policy",
            "accrual_boundary_state",
            "period_assignment",
            "historical_policy_version",
            "closed_period_status"
        ],
        "stable_errors": [
            "finance_accounting_revenue_policy_unsupported",
            "finance_accounting_revenue_period_boundary",
            "finance_accounting_revenue_historical_context_missing",
            "finance_accounting_period_closed"
        ],
        "audit_events": [
            "finance_revenue_recognition_policy_read",
            "finance_revenue_period_assignment_preserved",
            "finance_revenue_historical_rerun_context_used"
        ]
    })
}

fn finance_invoice_gl_mapping_contract_context() -> Value {
    json!({
        "permission_required": FINANCE_ACCOUNTING_RESTRICTED,
        "dimensions": [
            "gl_account",
            "department",
            "cost_center",
            "entity",
            "location",
            "product_service_code",
            "external_accounting_code"
        ],
        "mapped_records": [
            "invoice_line_items",
            "adjustments",
            "credits",
            "payments",
            "write_offs"
        ],
        "export_reconciliation": [
            "accounting_export",
            "sync_reconciliation",
            "external_accounting_id",
            "mapped_amount",
            "unmapped_amount",
            "redaction_state"
        ],
        "redacted_without_permission": [
            "internal_gl_account",
            "department",
            "cost_center",
            "entity",
            "location",
            "product_service_code",
            "external_accounting_code",
            "mapping_override_notes"
        ],
        "report_output_fields": [
            "mapping_state",
            "dimension_set",
            "mapped_record_type",
            "export_reconciliation_state",
            "unmapped_reason",
            "permission_state"
        ],
        "stable_errors": [
            "finance_accounting_gl_mapping_forbidden",
            "finance_accounting_gl_mapping_unmapped",
            "finance_accounting_gl_mapping_export_mismatch",
            "finance_accounting_export_restricted"
        ],
        "audit_events": [
            "finance_gl_mapping_read",
            "finance_gl_mapping_redacted",
            "finance_gl_mapping_export_reconciled"
        ]
    })
}

fn finance_invoice_numbering_policy_contract_context() -> Value {
    json!({
        "scope": "company",
        "policy_fields": [
            "prefix",
            "next_sequence",
            "sequence_width",
            "gap_policy",
            "manual_override_policy",
            "collision_handling",
            "voided_invoice_behavior",
            "external_numbering",
            "audit_state"
        ],
        "exception_states": [
            "gap_detected",
            "manual_override",
            "collision_blocked",
            "voided_number_retained",
            "external_number_pending",
            "external_number_conflict"
        ],
        "data_quality_surfaces": ["reporting", "audit", "duplicate_check", "invoice_queue", "exports"],
        "cross_company_sequence_hidden": true,
        "redacted_without_permission": [
            "next_sequence",
            "external_numbering_provider_detail",
            "manual_override_reason",
            "support_override_notes"
        ],
        "report_output_fields": [
            "numbering_state",
            "prefix",
            "gap_state",
            "override_state",
            "collision_state",
            "voided_number_behavior",
            "external_numbering_state",
            "audit_state"
        ],
        "stable_errors": [
            "finance_accounting_invoice_number_collision",
            "finance_accounting_invoice_number_gap",
            "finance_accounting_invoice_number_override_forbidden",
            "finance_accounting_duplicate_invoice"
        ],
        "audit_events": [
            "finance_invoice_numbering_policy_read",
            "finance_invoice_number_gap_detected",
            "finance_invoice_number_manual_override",
            "finance_invoice_number_collision_blocked"
        ]
    })
}

fn finance_customer_billing_profile_contract_context(customer_id: Value) -> Value {
    json!({
        "customer_id": customer_id,
        "profile_fields": [
            "customer_terms",
            "billing_contact",
            "delivery_method",
            "invoice_format",
            "po_requirements",
            "required_documents",
            "dispute_contact",
            "credit_hold",
            "portal_visibility"
        ],
        "blocker_states": [
            "missing_terms",
            "missing_billing_contact",
            "invalid_delivery_method",
            "invalid_invoice_format",
            "po_required_missing",
            "required_documents_missing",
            "dispute_contact_missing",
            "credit_hold_active",
            "portal_visibility_blocked"
        ],
        "reporting_surfaces": ["billing_readiness", "data_quality", "invoice", "customer", "exports"],
        "restricted_without_permission": [
            "billing_contact_private_phone",
            "billing_contact_private_email",
            "dispute_contact_private_phone",
            "dispute_contact_private_email",
            "internal_customer_notes",
            "credit_hold_reason_private"
        ],
        "report_output_fields": [
            "billing_profile_state",
            "invoice_blocker",
            "customer_requirement",
            "profile_field",
            "validation_state",
            "permission_state"
        ],
        "stable_errors": [
            "finance_accounting_billing_profile_missing",
            "finance_accounting_billing_profile_invalid",
            "finance_accounting_billing_profile_contact_restricted"
        ],
        "audit_events": [
            "finance_customer_billing_profile_read",
            "finance_customer_billing_profile_blocker_reported",
            "finance_customer_billing_profile_contact_redacted"
        ]
    })
}

fn finance_remittance_policy_contract_context() -> Value {
    json!({
        "payment_instruction_types": [
            "ach",
            "wire",
            "check",
            "lockbox",
            "remittance_email",
            "masked_bank_detail"
        ],
        "visibility_surfaces": ["pdfs", "statements", "exports", "portal_reports", "invoice"],
        "approved_visibility_rules": [
            "bank_detail_masked_by_default",
            "routing_number_masked_without_permission",
            "account_number_last4_only",
            "remittance_email_allowed",
            "lockbox_address_allowed",
            "portal_uses_approved_instruction_set"
        ],
        "redacted_without_permission": [
            "full_bank_account_number",
            "routing_number",
            "wire_reference_detail",
            "ach_originator_detail",
            "internal_bank_notes",
            "unmasked_remittance_payload"
        ],
        "report_output_fields": [
            "remittance_policy_state",
            "instruction_type",
            "visibility_surface",
            "masked_state",
            "approved_instruction_set",
            "permission_state"
        ],
        "unmasked_bank_data_exportable": false,
        "stable_errors": [
            "finance_accounting_remittance_policy_forbidden",
            "finance_accounting_remittance_unmasked_forbidden",
            "finance_accounting_remittance_instruction_missing"
        ],
        "audit_events": [
            "finance_remittance_policy_read",
            "finance_remittance_instruction_redacted",
            "finance_remittance_visibility_rule_applied"
        ]
    })
}

fn finance_adjustment_approval_contract_context() -> Value {
    json!({
        "adjustment_types": [
            "write_off",
            "discount",
            "rebill",
            "correction",
            "tax_change",
            "closed_period_change",
            "manual_line_item_edit"
        ],
        "approval_states": [
            "draft",
            "pending_approval",
            "approved",
            "rejected",
            "applied",
            "voided",
            "closed_period_blocked"
        ],
        "required_fields": [
            "approval_state",
            "approver",
            "reason",
            "amount",
            "source_invoice",
            "audit_evidence"
        ],
        "export_surfaces": ["adjustment_queue", "adjustment_history", "invoice", "audit", "reporting_exports"],
        "cannot_hide_states": ["pending_approval", "rejected"],
        "redacted_without_permission": [
            "approver_private_note",
            "internal_adjustment_note",
            "restricted_amount_detail",
            "support_evidence"
        ],
        "report_output_fields": [
            "adjustment_type",
            "approval_state",
            "approver",
            "reason",
            "amount",
            "source_invoice",
            "audit_evidence_state",
            "export_permission_state"
        ],
        "stable_errors": [
            "finance_accounting_adjustment_approval_required",
            "finance_accounting_adjustment_rejected_visible",
            "finance_accounting_adjustment_export_restricted",
            "finance_accounting_period_closed"
        ],
        "audit_events": [
            "finance_adjustment_approval_read",
            "finance_adjustment_pending_reported",
            "finance_adjustment_rejected_reported",
            "finance_adjustment_history_exported"
        ]
    })
}

fn finance_refund_workflow_contract_context() -> Value {
    json!({
        "refund_sources": [
            "customer_overpayment",
            "unapplied_cash",
            "statement_credit",
            "payment_reversal",
            "manual_refund_request"
        ],
        "workflow_fields": [
            "refund_approval",
            "refund_method",
            "refund_status",
            "gl_impact",
            "audit_evidence",
            "source_payment",
            "customer",
            "ar_impact",
            "statement_impact",
            "reconciliation_state"
        ],
        "statuses": [
            "requested",
            "pending_approval",
            "approved",
            "rejected",
            "processing",
            "completed",
            "reconciled",
            "voided"
        ],
        "related_reports": ["payment", "customer", "ar", "statement", "reconciliation", "gl_mapping"],
        "redacted_without_permission": [
            "payment_method_detail",
            "bank_reference",
            "refund_processor_reference",
            "private_approval_note",
            "restricted_gl_detail"
        ],
        "report_output_fields": [
            "refund_state",
            "approval_state",
            "method_state",
            "status",
            "gl_impact_state",
            "audit_evidence_state",
            "ar_reconciliation_state",
            "payment_reconciliation_state"
        ],
        "stable_errors": [
            "finance_accounting_refund_approval_required",
            "finance_accounting_refund_reconciliation_failed",
            "finance_accounting_refund_method_restricted"
        ],
        "audit_events": [
            "finance_refund_workflow_read",
            "finance_refund_requested",
            "finance_refund_approval_state_reported",
            "finance_refund_reconciled"
        ]
    })
}

fn finance_customer_portal_exposure_contract_context() -> Value {
    json!({
        "portal_surfaces": [
            "invoice_list",
            "pdf_download",
            "payment_status",
            "disputes",
            "statement_download",
            "restricted_field_rules"
        ],
        "visibility_states": [
            "visible",
            "hidden",
            "masked",
            "restricted",
            "blocked",
            "audit_required"
        ],
        "customer_visible_fields": [
            "invoice_number",
            "invoice_status",
            "due_date",
            "balance_due",
            "payment_status",
            "statement_available",
            "dispute_status",
            "pdf_available"
        ],
        "internal_only_fields": [
            "margin",
            "carrier_cost",
            "internal_notes",
            "support_diagnostics",
            "bank_references",
            "gl_mapping",
            "approval_notes",
            "provider_payloads"
        ],
        "access_audit_fields": ["portal_user", "customer_id", "route", "record_id", "action", "decision", "timestamp"],
        "report_output_fields": [
            "portal_visibility_state",
            "portal_surface",
            "customer_visible",
            "internal_only_blocked",
            "access_audit_state",
            "restricted_field_rule"
        ],
        "stable_errors": [
            "finance_accounting_portal_exposure_forbidden",
            "finance_accounting_portal_internal_field_blocked",
            "finance_accounting_portal_access_audit_missing"
        ],
        "audit_events": [
            "finance_customer_portal_exposure_read",
            "finance_customer_portal_internal_field_blocked",
            "finance_customer_portal_access_audit_reported"
        ]
    })
}

fn finance_accounting_dashboard_contract_context() -> Value {
    json!({
        "dashboard_metrics": [
            "ar_summary",
            "aging_totals",
            "overdue_trend",
            "dispute_exposure",
            "cash_applied_today",
            "billing_blockers",
            "sync_failures",
            "collections_queue",
            "high_risk_exports"
        ],
        "source_reports": [
            "ar",
            "aging",
            "payments",
            "disputes",
            "billing_readiness",
            "sync_reconciliation",
            "collections",
            "exports"
        ],
        "drilldown_routes": [
            "GET /api/finance/accounting/invoices",
            "GET /api/finance/accounting/payments",
            "GET /api/finance/accounting/disputes",
            "GET /api/finance/accounting/sync/reconciliation",
            "GET /api/finance/accounting/collections"
        ],
        "reconciliation_required": true,
        "source_backed": true,
        "redacted_without_permission": [
            "restricted_financial_values",
            "payment_method_detail",
            "support_sync_payload",
            "high_risk_export_reason_private"
        ],
        "report_output_fields": [
            "dashboard_metric",
            "metric_value_state",
            "source_report",
            "reconciliation_state",
            "drilldown_route",
            "permission_state"
        ],
        "stable_errors": [
            "finance_accounting_dashboard_reconciliation_failed",
            "finance_accounting_dashboard_metric_unavailable",
            "finance_accounting_dashboard_drilldown_forbidden"
        ],
        "audit_events": [
            "finance_accounting_dashboard_read",
            "finance_accounting_dashboard_reconciled",
            "finance_accounting_dashboard_drilldown_opened"
        ]
    })
}

fn finance_accounting_data_quality_contract_context() -> Value {
    json!({
        "issue_types": [
            "missing_customer_terms",
            "missing_billing_contact",
            "invalid_invoice_address",
            "missing_documents",
            "mismatched_totals",
            "duplicate_candidates",
            "failed_sync",
            "stale_invoices",
            "closed_period_conflicts"
        ],
        "required_issue_fields": [
            "issue_owner",
            "severity",
            "age",
            "safe_next_action",
            "affected_record_route"
        ],
        "affected_record_routes": [
            "GET /api/finance/accounting/invoices/:invoice_id",
            "GET /api/finance/accounting/invoices/:invoice_id/documents",
            "GET /api/finance/accounting/invoices/duplicate-check",
            "GET /api/finance/accounting/invoices/:invoice_id/sync",
            "GET /api/finance/accounting/periods"
        ],
        "actionable": true,
        "raw_diagnostics_exposed": false,
        "redacted_without_permission": [
            "support_diagnostics",
            "provider_payloads",
            "raw_sync_error",
            "internal_notes",
            "database_error_detail"
        ],
        "report_output_fields": [
            "issue_type",
            "issue_owner",
            "severity",
            "age",
            "safe_next_action",
            "affected_record_route",
            "redaction_state"
        ],
        "stable_errors": [
            "finance_accounting_data_quality_unavailable",
            "finance_accounting_data_quality_diagnostic_restricted",
            "finance_accounting_data_quality_action_missing"
        ],
        "audit_events": [
            "finance_accounting_data_quality_read",
            "finance_accounting_data_quality_action_presented",
            "finance_accounting_data_quality_diagnostics_redacted"
        ]
    })
}

fn finance_accounting_notification_contract_context() -> Value {
    json!({
        "notification_types": [
            "billing_ready",
            "invoice_sent",
            "payment_applied",
            "dispute_opened",
            "sync_failed",
            "overdue",
            "promised_pay_missed",
            "approval_needed",
            "export_ready"
        ],
        "required_fields": [
            "notification_owner",
            "route",
            "state",
            "delivery_channel",
            "audit_state"
        ],
        "delivery_channels": ["in_app", "email", "task", "webhook", "digest"],
        "tenant_scoped": true,
        "restricted_without_permission": [
            "recipient_email",
            "recipient_phone",
            "notification_preferences",
            "restricted_recipient_group",
            "private_delivery_failure"
        ],
        "report_output_fields": [
            "notification_type",
            "notification_owner",
            "route",
            "state",
            "delivery_channel",
            "audit_state",
            "recipient_visibility_state"
        ],
        "stable_errors": [
            "finance_accounting_notification_recipient_restricted",
            "finance_accounting_notification_route_unavailable",
            "finance_accounting_notification_audit_missing"
        ],
        "audit_events": [
            "finance_accounting_notification_read",
            "finance_accounting_notification_recipient_redacted",
            "finance_accounting_notification_delivery_state_reported"
        ]
    })
}

fn finance_accounting_role_views_contract_context() -> Value {
    json!({
        "roles": [
            "ar_clerk",
            "billing_specialist",
            "accounting_manager",
            "collections",
            "controller",
            "support",
            "read_only_executive"
        ],
        "view_controls": [
            "visible_metrics",
            "actions",
            "restricted_fields",
            "exports",
            "diagnostics",
            "drilldowns"
        ],
        "least_privilege_defaults": true,
        "role_defaults": {
            "ar_clerk": ["ar", "payments", "statements"],
            "billing_specialist": ["invoice_queue", "billing_readiness", "documents"],
            "accounting_manager": ["dashboard", "approvals", "exports"],
            "collections": ["aging", "overdue", "collections_queue"],
            "controller": ["reconciliation", "gl_mapping", "restricted_exports"],
            "support": ["diagnostics_redacted", "sync_failures", "audit_context"],
            "read_only_executive": ["summary_metrics", "dashboard", "no_mutations"]
        },
        "permission_alignment": ACCOUNTING_PERMISSIONS_V2,
        "redaction_policy": "backend_accounting_permission_contract",
        "report_output_fields": [
            "role_key",
            "visible_metric",
            "allowed_action",
            "restricted_field_state",
            "export_permission_state",
            "diagnostic_visibility_state",
            "redaction_state"
        ],
        "stable_errors": [
            "finance_accounting_role_view_forbidden",
            "finance_accounting_role_view_redacted",
            "finance_accounting_role_view_permission_mismatch"
        ],
        "audit_events": [
            "finance_accounting_role_views_read",
            "finance_accounting_role_view_redacted",
            "finance_accounting_role_view_permission_checked"
        ]
    })
}

fn finance_invoice_revision_contract_context(invoice_id: Value) -> Value {
    json!({
        "invoice_id": invoice_id,
        "revision_flows": [
            "void_and_reissue",
            "corrected_invoice",
            "revised_invoice",
            "revision_history",
            "customer_communication",
            "external_accounting_sync_reversal"
        ],
        "lineage_fields": [
            "original_invoice_id",
            "replacement_invoice_id",
            "revision_group_id",
            "revision_number",
            "superseded_at",
            "superseded_by",
            "sync_reversal_id"
        ],
        "reporting_surfaces": ["invoice", "ar", "customer", "dispute", "audit", "exports"],
        "double_count_controls": [
            "original_excluded_when_replaced",
            "replacement_counted_once",
            "revision_group_totals_deduplicated",
            "voided_original_reconciled_to_reversal"
        ],
        "redacted_without_permission": [
            "customer_communication_body",
            "internal_revision_note",
            "support_sync_payload",
            "restricted_amount_delta"
        ],
        "report_output_fields": [
            "rebill_state",
            "revision_lineage",
            "original_invoice",
            "replacement_invoice",
            "customer_communication_state",
            "sync_reversal_state",
            "double_count_control_state"
        ],
        "stable_errors": [
            "finance_accounting_invoice_revision_lineage_missing",
            "finance_accounting_invoice_revision_double_count_blocked",
            "finance_accounting_invoice_revision_sync_reversal_required"
        ],
        "audit_events": [
            "finance_invoice_revision_read",
            "finance_invoice_revision_lineage_preserved",
            "finance_invoice_revision_double_count_blocked",
            "finance_invoice_revision_sync_reversal_recorded"
        ]
    })
}

fn finance_invoice_document_contract_context() -> Value {
    json!({
        "document_types": [
            "invoice_pdf",
            "pod",
            "bol",
            "rate_confirmation",
            "lumper_receipt",
            "accessorial_backup",
            "customer_approval",
            "customer_communication",
            "payment_evidence",
            "other_required_evidence"
        ],
        "missing_documents_block_send": true,
        "owner_and_next_action_required": true,
        "tenant_scoped": true,
        "permissioned": true,
        "redacted": true,
        "retention_and_legal_hold": true,
        "audit_required": true
    })
}

fn finance_invoice_payment_contract_context() -> Value {
    json!({
        "records": [],
        "states": [
            "applied_payments",
            "partial_payments",
            "unapplied_cash",
            "balance_remaining",
            "payment_method",
            "payment_date",
            "reversal_state",
            "write_off_request",
            "adjustment_request"
        ],
        "guards": [
            "prevent_over_application",
            "prevent_wrong_company_application",
            "prevent_duplicate_application",
            "closed_period_control",
            "version_guard",
            "audit"
        ],
        "restricted_without_permission": ["bank_reference", "payment_notes", "tax_identifiers", "settlement_identifiers"]
    })
}

fn finance_invoice_dispute_contract_context() -> Value {
    json!({
        "fields": [
            "dispute_amount",
            "reason",
            "owner",
            "status",
            "evidence",
            "customer_communication",
            "resolution",
            "decision",
            "audit"
        ],
        "lifecycle": ["open", "updated", "resolved", "rejected", "reopened"],
        "affects": ["invoice_state", "aging", "collections", "export_behavior"],
        "version_guarded": true,
        "closed_period_control": true,
        "redacted_where_required": true,
        "stable_errors": ["finance_accounting_dispute_blocked"]
    })
}

fn finance_invoice_credit_memo_contract_context(credit_memo_id: Value) -> Value {
    json!({
        "credit_memo_id": credit_memo_id,
        "workflow": ["create", "approve", "apply", "void", "audit"],
        "related_records": [
            "invoice_id",
            "customer_id",
            "dispute_id",
            "payment_id",
            "ar_aging_bucket",
            "statement_id",
            "accounting_period_id"
        ],
        "states": ["draft", "pending_approval", "approved", "applied", "partially_applied", "voided"],
        "permissions": {
            "read": FINANCE_ACCOUNTING_READ,
            "create": FINANCE_ACCOUNTING_WRITE,
            "approve": FINANCE_ACCOUNTING_APPROVE,
            "apply": FINANCE_ACCOUNTING_WRITE,
            "void": FINANCE_ACCOUNTING_VOID
        },
        "mutation_controls": ["CSRF", "idempotency", "company scope", "audit evidence", "closed period check"],
        "approval_required": true,
        "closed_period_control": true,
        "statement_visibility": true,
        "ar_aging_visibility": true,
        "dispute_visibility": true,
        "payment_visibility": true,
        "redacted_without_restricted_permission": [
            "customer financial terms",
            "private dispute notes",
            "payment notes",
            "bank references",
            "tax identifiers",
            "restricted finance values"
        ],
        "audit_events": [
            "finance_credit_memo_created",
            "finance_credit_memo_approved",
            "finance_credit_memo_applied",
            "finance_credit_memo_voided",
            "finance_credit_memo_audit_read"
        ],
        "stable_errors": [
            "finance_accounting_credit_memo_guarded",
            "finance_accounting_credit_memo_approval_required",
            "finance_accounting_credit_memo_apply_guarded",
            "finance_accounting_credit_memo_void_guarded",
            "finance_accounting_period_closed"
        ]
    })
}

fn finance_customer_statement_contract_context(statement_id: Value) -> Value {
    json!({
        "statement_id": statement_id,
        "generation_scope": ["customer_id", "date_from", "date_to", "company_scope"],
        "required_inputs": ["customer_id", "date_from", "date_to"],
        "included_sections": [
            "open_invoices",
            "payments",
            "credits",
            "aging",
            "disputes",
            "statement_balance",
            "generated_timestamp",
            "statement_actor"
        ],
        "routes": [
            "POST /api/finance/accounting/statements",
            "GET /api/finance/accounting/statements/:statement_id",
            "GET /api/finance/accounting/statements/:statement_id/download"
        ],
        "download_formats": ["pdf"],
        "pdf_visibility": true,
        "export_visibility": true,
        "retention_rules": {
            "retention_class": "finance_customer_statement_7y",
            "legal_hold_supported": true,
            "purge_blocked_while_retained": true
        },
        "reconciliation": {
            "reconciles_to_ar_totals": true,
            "open_invoice_total_required": true,
            "payment_total_required": true,
            "credit_total_required": true,
            "statement_balance_formula": "open invoices - payments - credits"
        },
        "permissions": {
            "read": FINANCE_ACCOUNTING_READ,
            "generate": FINANCE_ACCOUNTING_WRITE,
            "download": FINANCE_ACCOUNTING_READ
        },
        "mutation_controls": ["CSRF", "idempotency", "company scope", "audit evidence"],
        "redacted_without_restricted_permission": [
            "private customer terms",
            "payment notes",
            "bank references",
            "tax identifiers",
            "restricted finance values"
        ],
        "audit_events": [
            "finance_customer_statement_generated",
            "finance_customer_statement_read",
            "finance_customer_statement_downloaded"
        ],
        "stable_errors": [
            "finance_accounting_statement_guarded",
            "finance_accounting_statement_not_found",
            "finance_accounting_statement_download_failed"
        ]
    })
}

fn finance_invoice_line_item_contract_context() -> Value {
    json!({
        "types": ["freight", "fuel", "accessorials", "detention", "lumper", "adjustments", "taxes", "fees", "discounts", "write_offs"],
        "fields": ["amount", "quantity", "rate", "source", "taxable_status", "evidence", "calculation_basis"],
        "customer_billable_separated_from_internal_or_carrier_pay": true,
        "immutable_after_send_except_governed_adjustment": true,
        "unsupported_tax_fee_policies_fail_closed": true,
        "audit_required": true,
        "redacted": true
    })
}

fn finance_invoice_ar_contract_context(customer_id: Value) -> Value {
    json!({
        "customer_id": customer_id,
        "fields": [
            "invoice_balance",
            "paid_amount",
            "unapplied_amount",
            "aging_bucket",
            "due_date",
            "payment_terms",
            "credit_status",
            "credit_hold",
            "collections_owner",
            "dispute_exposure"
        ],
        "totals_reconcile_to_invoice_payment_state": true,
        "company_scoped": true,
        "permission_redacted": true,
        "customer_drilldown": true
    })
}

fn finance_invoice_duplicate_contract_context() -> Value {
    json!({
        "duplicate_keys": ["load", "customer", "company", "invoice_number", "external_accounting_id", "source_snapshot"],
        "review_output": ["candidate_invoices", "conflict_reason", "safe_next_action", "override_policy"],
        "fails_closed_without_approved_override": true,
        "cross_company_candidates_hidden": true,
        "audit_before_create_and_send": true
    })
}

fn finance_invoice_period_contract_context() -> Value {
    json!({
        "period_state": ["open", "closed"],
        "closed_period_blocks": ["create", "send", "void", "payment", "reversal", "write_off"],
        "adjustment_workflow": true,
        "reopen_policy": true,
        "owner_approval": true,
        "audit_required": true,
        "stable_errors": ["finance_accounting_period_closed"]
    })
}

fn finance_invoice_pdf_contract_context() -> Value {
    json!({
        "valid_pdf_required": true,
        "includes": ["branding", "invoice_number", "customer", "remittance", "line_items", "totals", "terms", "due_date", "allowed_evidence_references"],
        "metadata": ["version", "actor", "timestamp", "audit"],
        "regenerate_supported": true,
        "voided_revised_behavior": true,
        "restricted_values_excluded_without_permission": true
    })
}

fn finance_invoice_sync_contract_context() -> Value {
    json!({
        "fields": ["sync_status", "external_accounting_id", "provider_name", "last_sync_timestamp", "retry", "failure_reason", "reconciliation_status", "dead_letter_state"],
        "safe_retry": true,
        "reconcile_routes": true,
        "reconciliation_workspace": {
            "compares": ["tms_invoice_data", "tms_payment_data", "external_accounting_system_records"],
            "mismatch_types": [
                "missing_external_id",
                "stale_sync",
                "failed_sync",
                "duplicate_external_record",
                "amount_variance",
                "status_variance"
            ],
            "retry_reconcile_links_permissioned": true,
            "support_safe": true,
            "audit_backed": true
        },
        "idempotency_required": true,
        "audit_required": true,
        "provider_payloads_credentials_tokens_raw_errors_redacted": true,
        "external_mutation_boundaries_defined": true,
        "stable_errors": [
            "finance_accounting_sync_failed",
            "finance_accounting_reconciliation_mismatch",
            "finance_accounting_reconciliation_retry_forbidden",
            "finance_accounting_reconciliation_audit_missing"
        ]
    })
}

fn finance_invoice_snapshot_contract_context() -> Value {
    json!({
        "snapshot_at_creation": ["load", "rate", "customer", "line_items", "terms", "documents", "tax_fee_policy", "accounting_period", "source_context"],
        "later_source_changes_do_not_rewrite_financial_basis": true,
        "governed_adjustment_required": true,
        "snapshot_version": true,
        "audit_required": true,
        "redaction_consistent": true
    })
}

fn finance_invoice_audit_timeline_contract_context() -> Value {
    json!({
        "events": [
            "invoice_created",
            "invoice_updated",
            "readiness_checked",
            "sent",
            "viewed",
            "voided",
            "held",
            "hold_released",
            "payment_applied",
            "payment_reversed",
            "disputed",
            "dispute_resolved",
            "exported",
            "synced",
            "retry_attempted",
            "document_linked",
            "pdf_generated"
        ],
        "fields": ["actor", "timestamp", "operation", "correlation_id", "safe_reason", "redacted_payload_summary"],
        "permissioned": true,
        "tenant_scoped": true,
        "sensitive_values_never_exposed": true
    })
}

fn finance_invoice_retention_contract_context() -> Value {
    json!({
        "records": ["invoices", "payments", "disputes", "documents", "pdfs", "exports", "sync_records", "audit"],
        "legal_hold_blocks": ["destructive_archive", "purge", "evidence_deletion", "unsafe_redaction", "pdf_deletion"],
        "hard_delete_blocked": true,
        "visible": true,
        "audited": true,
        "permissioned": true
    })
}

fn finance_invoice_permission_enforcement_contract_context() -> Value {
    json!({
        "permissions": ACCOUNTING_PERMISSIONS_V2,
        "ui_action_visibility_matches_backend": true,
        "denied_actions_disabled_with_reason": true,
        "forbidden_fails_closed": true
    })
}

fn finance_invoice_csrf_idempotency_contract_context() -> Value {
    json!({
        "csrf_header": FINANCE_CSRF_HEADER,
        "csrf_token": FINANCE_CSRF_TOKEN,
        "idempotency_header": IDEMPOTENCY_HEADER,
        "required_on": [
            "create_invoice",
            "send_invoice",
            "payment_apply",
            "payment_reverse",
            "void",
            "export_generation",
            "sync_retry",
            "dispute_mutation",
            "legal_hold",
            "retryable_routes"
        ],
        "replay_redacted": true,
        "stable_errors": ["finance_csrf_required", "finance_idempotency_required"]
    })
}

fn finance_invoice_tenant_redaction_contract_context() -> Value {
    json!({
        "tenant_scope_required": true,
        "cross_company_access_fails_closed": true,
        "redacted_fields": ["margin", "internal_notes", "restricted_payment_details", "support_diagnostics", "provider_payloads", "external_accounting_raw_details"],
        "applies_to": ["list", "detail", "inspector", "export", "pdf", "audit", "history", "sync", "support_diagnostics"]
    })
}

fn finance_invoice_stale_write_contract_context() -> Value {
    json!({
        "version_header": EXPECTED_VERSION_HEADER,
        "guarded_models": ["invoice", "line_item", "dispute", "payment", "document", "sync", "retention", "legal_hold"],
        "stale_mutations_fail_closed": true,
        "stable_error": "finance_invoice_stale_version",
        "safe_refresh_guidance": true
    })
}

fn finance_invoice_rate_limit_contract_context() -> Value {
    json!({
        "tiers": ACCOUNTING_RATE_LIMIT_TIERS,
        "limited_actions": ["create_invoice", "send_invoice", "payment_apply", "payment_reverse", "export_generation", "pdf_generation", "sync", "sync_retry", "void", "dispute_mutation", "support_diagnostics"],
        "fail_closed_without_partial_writes": true,
        "operator_safe_errors": true,
        "audit_observability_for_denials": true
    })
}

fn finance_invoice_kill_switch_contract_context() -> Value {
    json!({
        "switches": ACCOUNTING_KILL_SWITCHES,
        "fields": ["owner", "permission", "blast_radius", "default_state", "rollback_behavior", "audit", "observability", "route_docs", "operator_safe_disabled_explanation"],
        "fail_closed_without_partial_writes": true
    })
}

fn finance_invoice_support_diagnostics_contract_context() -> Value {
    json!({
        "permission_required": FINANCE_ACCOUNTING_SUPPORT,
        "collapsed_by_default": true,
        "surfaces": ["invoice", "payment", "dispute", "export", "pdf", "sync"],
        "redacted": ["raw_sql", "stack_traces", "credentials", "tokens", "provider_payloads", "database_urls", "private_notes", "unrestricted_restricted_values"],
        "non_support_denied": true
    })
}

fn finance_invoice_external_sync_policy_contract_context() -> Value {
    json!({
        "retry_policy": true,
        "dead_letter_behavior": true,
        "idempotent_delivery": true,
        "reconciliation": true,
        "backfill": true,
        "external_id_mapping": true,
        "provider_failure_redaction": true,
        "external_mutation_boundaries": true,
        "cannot_rewrite_tenant_scoped_records_without_owned_routes_and_audit": true,
        "cannot_bypass_permissions_idempotency_tenant_scope_redaction_or_audit": true
    })
}

fn accounting_response_state_contract() -> Value {
    json!([
        "loading",
        "empty",
        "no_results",
        "denied",
        "failed",
        "degraded",
        "stale",
        "support_denied",
        "accounting_period_closed",
        "duplicate_invoice",
        "missing_documents",
        "sync_failed",
        "payment_restricted",
        "legal_hold_blocked"
    ])
}

fn accounting_permission_contract(user: &AuthUser) -> Value {
    json!({
        "permissions": ACCOUNTING_PERMISSIONS_V2,
        "can_read": has_permission(user, FINANCE_ACCOUNTING_READ),
        "can_write": has_permission(user, FINANCE_ACCOUNTING_WRITE),
        "can_send": has_permission(user, FINANCE_ACCOUNTING_SUBMIT),
        "can_void": has_permission(user, FINANCE_ACCOUNTING_VOID),
        "can_export": has_permission(user, FINANCE_ACCOUNTING_EXPORT),
        "can_support": has_permission(user, FINANCE_ACCOUNTING_SUPPORT),
        "can_view_restricted": has_permission(user, FINANCE_ACCOUNTING_RESTRICTED)
    })
}

fn accounting_redaction_contract(user: &AuthUser) -> Value {
    json!({
        "restricted_redacted": !has_permission(user, FINANCE_ACCOUNTING_RESTRICTED),
        "tenant_redaction": finance_invoice_tenant_redaction_contract_context(),
        "support_diagnostics_collapsed": true,
        "provider_payloads_redacted": true,
        "raw_errors_redacted": true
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
